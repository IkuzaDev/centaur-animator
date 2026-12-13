use anim_studio::{film, project::Project, rig::Pose};
use std::time::Instant;
fn main() {
    let mut p = Project::default();
    p.duration = 5.0;
    let script = p.script.clone();
    let lib = anim_studio::parts::PartLibrary::default();
    for (label, w, h) in [
        ("367x653 (0.34x)", 367u32, 653u32),
        ("540x960 (0.50x)", 540, 960),
        ("270x480 (0.25x)", 270, 480),
    ] {
        let _ = film::draw_frame(&p, &script, 0.5, w, h, |_, _| Pose::default());
        let n = 20;
        let t0 = Instant::now();
        for i in 0..n {
            let t = i as f32 / 30.0;
            let c = film::draw_frame(&p, &script, t, w, h, |pi, tt| {
                anim_studio::anim::pose_at(&p, pi, tt)
            });
            std::hint::black_box(&c);
        }
        let ms = t0.elapsed().as_secs_f64() * 1000.0 / n as f64;
        println!(
            "{label:18} {ms:7.2} ms/frame  → {:5.1} fps max",
            1000.0 / ms
        );
    }
    let _ = lib;
}
