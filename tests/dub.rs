use anim_studio::{
    dub::{self, Runner, Settings},
    dub_voices,
    project::Project,
    scene::{Line, Script},
};
#[test]
fn catalog_is_international_searchable_and_persists() {
    let all = dub_voices::bundled();
    assert!(all.len() > 100);
    for locale in [
        "id-ID", "en-US", "ja-JP", "ar-SA", "de-DE", "fr-FR", "zh-CN",
    ] {
        assert!(
            !dub_voices::matching(&all, locale, "").is_empty(),
            "{locale}"
        );
    }
    assert!(!dub_voices::matching(&all, "", "nanami").is_empty());
    assert!(dub_voices::matching(&all, "id-ID", "nanami").is_empty());
    for v in all {
        Settings {
            voice: v.name,
            ..Default::default()
        }
        .validate()
        .unwrap();
    }
    let mut p = Project::default();
    p.dub.voice = "ja-JP-NanamiNeural".into();
    assert_eq!(Project::from_json(&p.to_json()).unwrap().dub, p.dub);
}
#[test]
fn cli_catalog_parser_handles_headers_and_duplicates() {
    let data="Name Gender Content\n--- ---\nja-JP-NanamiNeural Female General\nen-US-GuyNeural Male General\nja-JP-NanamiNeural Female General";
    let v = dub_voices::parse_cli(data).unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v[1].locale, "ja-JP");
    assert!(dub_voices::parse_cli("network error").is_err());
}
#[test]
fn dub_validation_and_legacy_project() {
    assert!(Settings {
        voice: "--bad;command".into(),
        ..Default::default()
    }
    .validate()
    .is_err());
    assert!(dub::atempo(f64::NAN).is_err());
    assert!(dub::atempo(3.0).unwrap().contains("atempo=2.0"));
    let mut value = serde_json::to_value(Project::default()).unwrap();
    value.as_object_mut().unwrap().remove("dub");
    value.as_object_mut().unwrap().remove("audio_file");
    let p: Project = serde_json::from_value(value).unwrap();
    assert_eq!(p.dub, Settings::default());
    assert!(dub::clips(&p).is_err());
}
#[test]
#[ignore = "live Edge TTS network required; no Python or FFmpeg"]
fn live_international_dub() {
    let runner = Runner::discover().unwrap();
    let voices = runner.voices().unwrap();
    assert!(voices.iter().any(|v| v.locale == "ja-JP"));
    let mut p = Project::default();
    p.duration = 5.0;
    p.dub.voice = "en-US-JennyNeural".into();
    p.script = Script::from_lines(
        vec![Line {
            id: "dub-test".into(),
            text: "Hello. This is the animation studio.".into(),
            say: String::new(),
            dur: 4.0,
        }],
        0.0,
    );
    let root = std::env::var_os("TMPDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("anim-dub-live");
    let out = dub::generate(
        &p,
        &runner,
        &root,
        &std::sync::atomic::AtomicBool::new(false),
        |_, _, _| {},
    )
    .unwrap();
    assert!(out.audio.is_file());
    assert_eq!(out.scenes, 1);
    assert!(out.envelope.jaw.iter().any(|v| *v > 0.05));
    let wav = anim_studio::lipsync::read_wav(&out.audio.to_string_lossy()).unwrap();
    assert!((wav.samples.len() as f32 / wav.rate as f32 - 5.0).abs() < 0.02);
    out.discard();
}
