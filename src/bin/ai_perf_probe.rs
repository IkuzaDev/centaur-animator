use anim_studio::{
    keyframe::{Interp, Key2},
    project::Project,
    rig::Pose,
};
use std::{hint::black_box, time::Instant};
fn main() {
    let mut p = Project::default();
    let keys = (0..7201)
        .map(|i| {
            let mut k = Key2::new(i as f32 / 30.0, 0);
            k.interp = Interp::Step;
            k.capture_bones(&p.heroes[0]);
            k
        })
        .collect();
    p.anim.insert(0, keys);
    p.duration = 241.0;
    let start = Instant::now();
    for _ in 0..10 {
        black_box(p.to_json());
    }
    let serialize = start.elapsed();
    let keys = &p.anim[&0];
    let start = Instant::now();
    for i in 0..20000 {
        black_box(anim_studio::keyframe::sample(
            keys,
            |_| Pose::default(),
            (i % 7000) as f32 / 30.0,
        ));
    }
    let sample = start.elapsed();
    println!(
        "{{\"frames\":{},\"serialize_10_ms\":{},\"sample_20000_ms\":{}}}",
        keys.len(),
        serialize.as_secs_f64() * 1000.0,
        sample.as_secs_f64() * 1000.0
    );
}
