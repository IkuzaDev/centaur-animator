use crate::{export, film, project::Project, rig::Pose};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::thread;
#[derive(Debug, Clone)]
pub enum Progress {
    Frame(u32, u32),
    Muxing,
    Done {
        path: String,
        frames: u32,
        secs: f32,
    },
    Failed(String),
    Cancelled,
}
pub struct Job {
    rx: Receiver<Progress>,
    cancel: Arc<AtomicBool>,
}
impl Job {
    pub fn poll(&self) -> Option<Progress> {
        let mut last = None;
        while let Ok(p) = self.rx.try_recv() {
            let terminal = matches!(
                p,
                Progress::Done { .. } | Progress::Failed(_) | Progress::Cancelled
            );
            last = Some(p);
            if terminal {
                break;
            }
        }
        last
    }
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        self.cancel();
    }
}
struct Workspace(std::path::PathBuf);
impl Workspace {
    fn beside(out: &str) -> Result<Self, String> {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let parent = std::path::Path::new(out)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(std::path::Path::new("."));
        for _ in 0..100 {
            let path = parent.join(format!(
                ".anim-export-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(format!("Folder ekspor: {e}")),
            }
        }
        Err("Tidak dapat membuat folder ekspor unik".into())
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
pub fn start(project: Project, out: String, audio: Option<String>, reps: u32) -> Job {
    let (tx, rx) = channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = Arc::clone(&cancel);
    thread::spawn(move || {
        let work = || -> Result<Progress, String> {
            let began = std::time::Instant::now();
            let (w, h, fps) = (project.width, project.height, project.fps);
            if !project.duration.is_finite()
                || project.duration <= 0.0
                || !fps.is_finite()
                || fps <= 0.0
            {
                return Err("Durasi/FPS ekspor tidak valid".into());
            }
            let frames = project.render_frames();
            let reps = reps.max(1);
            let output_frames = frames
                .checked_mul(reps)
                .ok_or("Jumlah frame terlalu besar")?;
            let workspace = Workspace::beside(&out)?;
            let pic = workspace.0.join("picture.mp4");
            let pic_s = pic.to_string_lossy();
            let mut encoder = export::Encoder::new(&pic_s, w, h, fps)?;
            let mut canvas = export::Canvas::new(w, h, [0, 0, 0]);
            let library = crate::parts::PartLibrary::default();
            let mut progress_at = std::time::Instant::now();
            for f in 0..frames {
                if flag.load(Ordering::Relaxed) {
                    return Ok(Progress::Cancelled);
                }
                let t = f as f32 / fps;
                film::draw_frame_into(
                    &mut canvas,
                    &library,
                    &project,
                    &project.script,
                    t,
                    |pi, tt| crate::anim::pose_resolved(&project, pi, tt),
                    |pi| {
                        let keys = project.anim.get(&pi)?;
                        let placement = project.hero_placements.get(pi)?;
                        let hero = project.heroes.get(placement.hero_index)?;
                        crate::keyframe::sample_skeleton(keys, &hero.skeleton, t)
                    },
                );
                for _ in 0..reps {
                    if flag.load(Ordering::Relaxed) {
                        return Ok(Progress::Cancelled);
                    }
                    encoder
                        .write(&canvas)
                        .map_err(|e| format!("Frame {f}: {e}"))?;
                }
                if f == 0 || progress_at.elapsed() >= std::time::Duration::from_millis(100) {
                    let _ = tx.send(Progress::Frame((f + 1) * reps, output_frames));
                    progress_at = std::time::Instant::now();
                }
            }
            let _ = tx.send(Progress::Frame(output_frames, output_frames));
            encoder.finish_cancellable(Some(&flag))?;
            drop(canvas);
            if flag.load(Ordering::Relaxed) {
                return Ok(Progress::Cancelled);
            }
            let result = if let Some(a) = &audio {
                let _ = tx.send(Progress::Muxing);
                let muxed = workspace.0.join("final.mp4");
                let report =
                    crate::mux::mux_cancellable(&pic_s, a, &muxed.to_string_lossy(), Some(&flag));
                if !report.ok {
                    return Err(report.log);
                }
                muxed
            } else {
                pic.clone()
            };
            if flag.load(Ordering::Relaxed) {
                return Ok(Progress::Cancelled);
            }
            replace_output(&result, std::path::Path::new(&out))?;
            Ok(Progress::Done {
                path: out.clone(),
                frames: output_frames,
                secs: began.elapsed().as_secs_f32(),
            })
        };
        let message = match work() {
            Ok(p) => p,
            Err(_) if flag.load(Ordering::Relaxed) => Progress::Cancelled,
            Err(e) => Progress::Failed(e),
        };
        let _ = tx.send(message);
    });
    Job { rx, cancel }
}
pub(crate) fn replace_output(from: &std::path::Path, to: &std::path::Path) -> Result<(), String> {
    #[cfg(not(windows))]
    {
        std::fs::rename(from, to).map_err(|e| format!("Simpan MP4: {e}"))
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        extern "system" {
            fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
        }
        let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 1 | 8) } == 0 {
            Err(format!("Simpan MP4: {}", std::io::Error::last_os_error()))
        } else {
            Ok(())
        }
    }
}
pub fn render_still(project: &Project, t: f32, w: u32, h: u32) -> export::Canvas {
    film::draw_frame(project, &project.script, t, w, h, |pi, tt| {
        crate::anim::pose_resolved(project, pi, tt)
    })
}
pub fn preview_pose(project: &Project, placement: usize, t: f32, live: Pose) -> Pose {
    let _ = placement;
    crate::anim::with_envelope(project, live, t)
}
