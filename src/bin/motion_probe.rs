use anim_studio::{
    ai_actions,
    project::Project,
    scene::{Line, Script},
    worker::{self, Progress},
};
fn main() {
    let out = std::env::args().nth(1).expect("motion_probe OUTPUT.mp4");
    let mut p = Project::default();
    p.duration = 3.0;
    p.fps = 30.0;
    p.script = Script::from_lines(
        vec![Line {
            id: "gesture".into(),
            text: "Anticipation · Gesture · Hold · Recovery".into(),
            say: String::new(),
            dur: 3.0,
        }],
        0.0,
    );
    let t=ai_actions::parse(r#"{"message":"Gesture demo","actions":[{"action":"animate_motion","placement":0,"keys":[{"time":0,"angles":{"UpperArmR":0,"LowerArmR":0},"channels":{"head_tilt":0}},{"time":0.2,"angles":{"UpperArmR":0.1}},{"time":0.75,"angles":{"UpperArmR":-0.8}},{"time":1.1,"angles":{"UpperArmR":-0.75}},{"time":1.8,"angles":{"UpperArmR":-0.75}},{"time":2.7,"angles":{"UpperArmR":0}}]},{"action":"animate_motion","placement":0,"keys":[{"time":0.12,"angles":{"LowerArmR":0}},{"time":0.9,"angles":{"LowerArmR":-0.45}},{"time":1.9,"angles":{"LowerArmR":-0.45}},{"time":2.85,"angles":{"LowerArmR":0}}]},{"action":"animate_motion","placement":0,"keys":[{"time":0,"channels":{"head_tilt":0,"look_x":0}},{"time":0.95,"channels":{"head_tilt":0.05,"look_x":8}},{"time":1.9,"channels":{"head_tilt":0.05,"look_x":8}},{"time":2.9,"channels":{"head_tilt":0,"look_x":0}}]},{"action":"animate_motion","placement":0,"keys":[{"time":1.3,"channels":{"blink":0}},{"time":1.3666667,"channels":{"blink":1}},{"time":1.4666667,"channels":{"blink":0}}]}]}"#).unwrap();
    p = ai_actions::apply(&p, &t).unwrap().project;
    let job = worker::start(p, out, None, 1);
    let start = std::time::Instant::now();
    loop {
        match job.poll() {
            Some(Progress::Done { frames, .. }) => {
                println!("Rendered {frames} motion frames");
                break;
            }
            Some(Progress::Failed(e)) => panic!("{e}"),
            _ => {}
        }
        assert!(start.elapsed().as_secs() < 120);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}
