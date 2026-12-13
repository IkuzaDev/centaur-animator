use std::time::Instant;
use anim_studio::project::Project;
use anim_studio::worker::{start, Progress};
fn main() {
    let mut ok = 0u32;
    let mut fail = 0u32;
    macro_rules! check {
        ($name:expr, $cond:expr, $detail:expr) => {{
            if $cond {
                ok += 1;
                println!("  PASS {}: {}", $name, $detail);
            } else {
                fail += 1;
                println!("  FAIL {}: {}", $name, $detail);
            }
        }};
    }
    let mut project = Project::default();
    project.width = 270;
    project.height = 480;
    project.fps = 30.0;
    project.duration = 2.0;
    let out = std::env::temp_dir().join("anim-studio-worker-test.mp4");
    let out_s = out.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&out_s);
    let t_spawn = Instant::now();
    let job = start(project.clone(), out_s.clone(), None, 1);
    let spawn_ms = t_spawn.elapsed().as_millis();
    check!(
        "start() tidak memblokir",
        spawn_ms < 100,
        format!("{spawn_ms} ms")
    );
    let mut got_progress: Vec<(u32, u32)> = Vec::new();
    let mut done = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(120);
    while Instant::now() < deadline {
        if let Some(msg) = job.poll() {
            match msg {
                Progress::Frame(d, t) => {
                    got_progress.push((d, t));
                }
                Progress::Muxing => {}
                Progress::Done { frames, secs, .. } => {
                    println!("  worker selesai: {frames} frame dalam {secs:.2}s");
                    done = true;
                    break;
                }
                Progress::Failed(e) => {
                    println!("  FAIL worker: {e}");
                    fail += 1;
                    break;
                }
                Progress::Cancelled => break,
            }
        } else {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    check!(
        "selesai",
        done,
        format!("{} update progres diterima", got_progress.len())
    );
    check!(
        "progres bertahap",
        got_progress.len() >= 3,
        format!("{} pembaruan", got_progress.len())
    );
    check!(
        "progres monoton",
        got_progress.windows(2).all(|w| w[1].0 >= w[0].0),
        "tidak pernah mundur".to_string()
    );
    check!(
        "file ada",
        std::path::Path::new(&out_s).exists(),
        out_s.clone()
    );
    let out2 = std::env::temp_dir().join("anim-studio-worker-cancel.mp4");
    let out2_s = out2.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&out2_s);
    let mut big = project.clone();
    big.duration = 20.0;
    let job2 = start(big, out2_s.clone(), None, 1);
    std::thread::sleep(std::time::Duration::from_millis(150));
    let t_cancel = Instant::now();
    job2.cancel();
    let mut cancelled = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        if let Some(msg) = job2.poll() {
            match msg {
                Progress::Cancelled => {
                    cancelled = true;
                    break;
                }
                Progress::Done { .. } => break,
                Progress::Failed(e) => {
                    println!("  cancel → gagal: {e}");
                    break;
                }
                _ => {}
            }
        } else {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    check!(
        "batal",
        cancelled,
        format!("{} ms setelah cancel()", t_cancel.elapsed().as_millis())
    );
    let out3 = std::env::temp_dir().join("anim-studio-worker-resp.mp4");
    let out3_s = out3.to_string_lossy().to_string();
    let _ = std::fs::remove_file(&out3_s);
    let mut long = project.clone();
    long.width = 1080;
    long.height = 1920;
    long.duration = 30.0;
    let job3 = start(long.clone(), out3_s.clone(), None, 1);
    std::thread::sleep(std::time::Duration::from_millis(120));
    let mut worst_ms = 0u128;
    let mut total_ms = 0u128;
    let mut samples = 0u32;
    let sample_deadline = Instant::now() + std::time::Duration::from_secs(8);
    while Instant::now() < sample_deadline {
        let t = Instant::now();
        let _px = anim_studio::worker::render_still(&long, 1.0, 270, 480);
        let _poll = job3.poll();
        let ms = t.elapsed().as_millis();
        worst_ms = worst_ms.max(ms);
        total_ms += ms;
        samples += 1;
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    let avg = if samples > 0 {
        total_ms / samples as u128
    } else {
        0
    };
    check!(
        "UI tetap responsif saat render",
        samples >= 20 && worst_ms < 100,
        format!("{samples} sampel · rata-rata {avg} ms · terburuk {worst_ms} ms")
    );
    job3.cancel();
    let deadline = Instant::now() + std::time::Duration::from_secs(30);
    while Instant::now() < deadline {
        match job3.poll() {
            Some(Progress::Done { .. }) | Some(Progress::Failed(_)) | Some(Progress::Cancelled) => {
                break
            }
            _ => std::thread::sleep(std::time::Duration::from_millis(20)),
        }
    }
    let _ = std::fs::remove_file(&out_s);
    let _ = std::fs::remove_file(&out2_s);
    let _ = std::fs::remove_file(&out3_s);
    println!("\n{ok} pass, {fail} fail");
    if fail > 0 {
        std::process::exit(1);
    }
}
