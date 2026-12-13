#[test]
fn existing_regression_executables_pass() {
    for executable in [
        env!("CARGO_BIN_EXE_anim_test"),
        env!("CARGO_BIN_EXE_frame_test"),
        env!("CARGO_BIN_EXE_stage_test"),
        env!("CARGO_BIN_EXE_part_test"),
        env!("CARGO_BIN_EXE_anim_play_test"),
        env!("CARGO_BIN_EXE_rig_test"),
        env!("CARGO_BIN_EXE_preset_test"),
    ] {
        let result = std::process::Command::new(executable).output().unwrap();
        assert!(
            result.status.success(),
            "{executable}\n{}\n{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        println!("{}", String::from_utf8_lossy(&result.stdout));
    }
}
