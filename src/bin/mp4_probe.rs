use anim_studio::{
    keyframe::{Interp, Key2},
    project::Project,
    scene::{Line, Script},
    worker::{self, Progress},
};
use std::time::{Duration, Instant};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = args.get(1).expect("mp4_probe OUTPUT [AUDIO]").clone();
    let mut p = Project::default();
    p.duration = 2.0;
    p.fps = 30.0;
    p.script = Script::from_lines(
        vec![Line {
            id: "probe".into(),
            text: "Ekspor MP4 — Mas Kacamata".into(),
            say: String::new(),
            dur: 2.0,
        }],
        0.0,
    );
    let mut a = Key2::new(0.0, 0);
    a.capture_bones(&p.heroes[0]);
    a.jaw = Some(0.0);
    let mut b = a.clone();
    b.t = 1.0;
    b.jaw = Some(0.7);
    b.interp = Interp::Smooth;
    p.anim.insert(0, vec![a, b]);
    let started = Instant::now();
    let job = worker::start(p, out, args.get(2).cloned(), 1);
    loop {
        match job.poll() {
            Some(Progress::Done { frames, .. }) => {
                println!(
                    "frames={frames} elapsed_ms={}",
                    started.elapsed().as_millis()
                );
                break;
            }
            Some(Progress::Failed(e)) => panic!("export failed: {e}"),
            Some(Progress::Cancelled) => panic!("unexpected cancellation"),
            _ => {}
        }
        if started.elapsed() > Duration::from_secs(120) {
            job.cancel();
            panic!("export timeout");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}
