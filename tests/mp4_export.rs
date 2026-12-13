use anim_studio::{
    export::{Canvas, Encoder},
    film,
    project::Project,
    worker::{self, Progress},
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
struct TestDir(PathBuf);
impl TestDir {
    fn new() -> Self {
        static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let root = std::env::var_os("TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(format!(
                "mp4-tests-{}-{}",
                std::process::id(),
                ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
        std::fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn small() -> Project {
    let mut p = Project::default();
    p.width = 270;
    p.height = 480;
    p.duration = 0.6;
    p.fps = 10.0;
    p
}
fn wait(job: &worker::Job) -> Progress {
    let at = Instant::now();
    loop {
        if let Some(p) = job.poll() {
            if matches!(
                p,
                Progress::Done { .. } | Progress::Failed(_) | Progress::Cancelled
            ) {
                return p;
            }
        }
        assert!(at.elapsed() < Duration::from_secs(30), "export timeout");
        std::thread::sleep(Duration::from_millis(5));
    }
}
fn probe(path: &Path) -> serde_json::Value {
    let out = Command::new(anim_studio::ffpath::ffprobe())
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=codec_name,width,height,nb_frames,duration",
            "-show_entries",
            "format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
#[test]
fn reused_canvas_matches_preview_and_retains_allocation() {
    let mut p = small();
    p.script = anim_studio::scene::Script::from_lines(
        vec![anim_studio::scene::Line {
            id: "a".into(),
            text: "Halo".into(),
            say: String::new(),
            dur: 1.0,
        }],
        0.0,
    );
    p.script.scenes[0].bg = "#336699".into();
    let lib = anim_studio::parts::PartLibrary::default();
    let mut c = Canvas::new(270, 480, [0, 0, 0]);
    let pointer = c.px.as_ptr();
    for t in [0.0, 0.15, 0.5, 1.5] {
        film::draw_frame_into(
            &mut c,
            &lib,
            &p,
            &p.script,
            t,
            |pi, tt| anim_studio::anim::pose_resolved(&p, pi, tt),
            |_| None,
        );
        let expected = worker::render_still(&p, t, 270, 480);
        assert_eq!(c.px, expected.px);
        assert_eq!(pointer, c.px.as_ptr());
    }
}
#[test]
fn real_mp4_has_expected_frames_and_atomic_replacement() {
    let dir = TestDir::new();
    let out = dir.0.join("video.mp4");
    std::fs::write(&out, b"previous").unwrap();
    let job = worker::start(small(), out.to_string_lossy().into(), None, 2);
    assert!(matches!(wait(&job), Progress::Done { frames: 12, .. }));
    let meta = probe(&out);
    assert_eq!(meta["streams"][0]["codec_name"], "h264");
    assert_eq!(meta["streams"][0]["nb_frames"], "12");
    assert!(
        (meta["format"]["duration"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap()
            - 1.2)
            .abs()
            < 0.01
    );
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}
#[test]
fn cancel_and_invalid_input_preserve_existing_output() {
    let dir = TestDir::new();
    let out = dir.0.join("keep.mp4");
    std::fs::write(&out, b"keep-existing").unwrap();
    let mut p = small();
    p.duration = 120.0;
    let job = worker::start(p, out.to_string_lossy().into(), None, 1);
    job.cancel();
    assert!(matches!(wait(&job), Progress::Cancelled));
    assert_eq!(std::fs::read(&out).unwrap(), b"keep-existing");
    let mut p = small();
    p.width = 271;
    let job = worker::start(p, out.to_string_lossy().into(), None, 1);
    assert!(matches!(wait(&job), Progress::Failed(_)));
    assert_eq!(std::fs::read(&out).unwrap(), b"keep-existing");
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);
}
#[test]
fn short_audio_is_padded_and_video_is_not_cut() {
    let dir = TestDir::new();
    let wav = dir.0.join("short.wav");
    let status = Command::new(anim_studio::ffpath::ffmpeg())
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=0.2",
            "-y",
        ])
        .arg(&wav)
        .status()
        .unwrap();
    assert!(status.success());
    let out = dir.0.join("audio.mp4");
    let job = worker::start(
        small(),
        out.to_string_lossy().into(),
        Some(wav.to_string_lossy().into()),
        1,
    );
    let result = wait(&job);
    assert!(matches!(result, Progress::Done { .. }), "{result:?}");
    let meta = probe(&out);
    let streams = meta["streams"].as_array().unwrap();
    assert!(streams.iter().any(|s| s["codec_name"] == "aac"));
    assert_eq!(
        streams.iter().find(|s| s["codec_name"] == "h264").unwrap()["nb_frames"],
        "6"
    );
    let duration = meta["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()
        .unwrap();
    assert!((duration - 0.6).abs() < 0.05);
}
#[test]
fn encoder_rejects_bad_sizes_and_drains_errors() {
    assert!(Encoder::new("ignored", 271, 480, 30.0).is_err());
    assert!(Encoder::new("ignored", 270, 480, f32::NAN).is_err());
    let dir = TestDir::new();
    let mut e = Encoder::new(
        &dir.0.join("file.badformat").to_string_lossy(),
        270,
        480,
        30.0,
    )
    .unwrap();
    // The in-process writer selects MP4 explicitly, independent of file suffix.
    e.write(&Canvas::new(270, 480, [0, 0, 0])).unwrap();
    e.finish().unwrap();
    let f = std::fs::File::open(dir.0.join("file.badformat")).unwrap();
    let len = f.metadata().unwrap().len();
    let reader = mp4::Mp4Reader::read_header(std::io::BufReader::new(f), len).unwrap();
    assert_eq!(reader.tracks().values().next().unwrap().sample_count(), 1);
    let mut e = Encoder::new(&dir.0.join("size.mp4").to_string_lossy(), 270, 480, 30.0).unwrap();
    assert!(e.write(&Canvas::new(128, 128, [0, 0, 0])).is_err());
    assert!(e.finish().is_err());
}
#[test]
fn cancellation_during_audio_mux_preserves_previous_output() {
    let dir = TestDir::new();
    let wav = dir.0.join("long.wav");
    assert!(Command::new(anim_studio::ffpath::ffmpeg())
        .args([
            "-v",
            "error",
            "-f",
            "lavfi",
            "-i",
            "sine=frequency=440:duration=60",
            "-y"
        ])
        .arg(&wav)
        .status()
        .unwrap()
        .success());
    let out = dir.0.join("keep.mp4");
    std::fs::write(&out, b"existing").unwrap();
    let job = worker::start(
        small(),
        out.to_string_lossy().into(),
        Some(wav.to_string_lossy().into()),
        1,
    );
    let at = Instant::now();
    loop {
        match job.poll() {
            Some(Progress::Muxing) => {
                job.cancel();
                break;
            }
            Some(Progress::Failed(e)) => panic!("{e}"),
            Some(Progress::Done { .. }) => panic!("mux completed before cancel"),
            _ => {}
        }
        assert!(at.elapsed() < Duration::from_secs(30));
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(matches!(wait(&job), Progress::Cancelled));
    assert_eq!(std::fs::read(out).unwrap(), b"existing");
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 2);
}
#[test]
fn simultaneous_jobs_do_not_share_temporary_paths() {
    let dir = TestDir::new();
    let a = worker::start(
        small(),
        dir.0.join("a.mp4").to_string_lossy().into(),
        None,
        1,
    );
    let b = worker::start(
        small(),
        dir.0.join("b.mp4").to_string_lossy().into(),
        None,
        1,
    );
    assert!(matches!(wait(&a), Progress::Done { .. }));
    assert!(matches!(wait(&b), Progress::Done { .. }));
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 2);
}
