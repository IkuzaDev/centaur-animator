use anim_studio::{
    export::{Canvas, Encoder},
    native_audio,
};
use std::{fs::File, io::BufReader, sync::atomic::AtomicBool};
fn root() -> std::path::PathBuf {
    let p = std::env::var_os("TMPDIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(format!("native-media-{}", std::process::id()));
    std::fs::create_dir_all(&p).unwrap();
    p
}
fn wave(path: &std::path::Path) {
    let count = 6000u32;
    let mut b = Vec::new();
    b.extend(b"RIFF");
    b.extend((36 + count * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(24000u32.to_le_bytes());
    b.extend(48000u32.to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let s = ((i as f32 * 440.0 * std::f32::consts::TAU / 24000.0).sin() * 8000.0) as i16;
        b.extend(s.to_le_bytes());
    }
    std::fs::write(path, b).unwrap();
}
#[test]
fn native_h264_aac_pads_short_audio_and_is_decodable() {
    let r = root();
    let video = r.join("video.mp4");
    let wav = r.join("tone.wav");
    let final_path = r.join("final.mp4");
    wave(&wav);
    let mut e = Encoder::new(video.to_str().unwrap(), 128, 128, 30.0).unwrap();
    for i in 0..30 {
        e.write(&Canvas::new(128, 128, [i * 5, 40, 80])).unwrap();
    }
    e.finish().unwrap();
    let result = anim_studio::mux::mux(
        video.to_str().unwrap(),
        wav.to_str().unwrap(),
        final_path.to_str().unwrap(),
    );
    assert!(result.ok, "{}", result.log);
    let f = File::open(&final_path).unwrap();
    let size = f.metadata().unwrap().len();
    let reader = mp4::Mp4Reader::read_header(BufReader::new(f), size).unwrap();
    assert_eq!(reader.tracks().len(), 2);
    let video_track = reader
        .tracks()
        .values()
        .find(|t| t.track_type().unwrap() == mp4::TrackType::Video)
        .unwrap();
    assert_eq!(video_track.sample_count(), 30);
    assert!((video_track.duration().as_secs_f64() - 1.0).abs() < 0.001);
    let a = reader
        .tracks()
        .values()
        .find(|t| t.track_type().unwrap() == mp4::TrackType::Audio)
        .unwrap();
    assert!((a.duration().as_secs_f64() - 1.0).abs() < 0.001);
    assert!(a.sample_count() > 20);
    let bytes = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(&final_path)
        .args(["-f", "f32le", "-ac", "1", "-ar", "24000", "-"])
        .output()
        .unwrap();
    assert!(
        bytes.status.success(),
        "{}",
        String::from_utf8_lossy(&bytes.stderr)
    );
    let pcm: Vec<f32> = bytes
        .stdout
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    assert!(pcm.len() >= 24000);
    let energy = |s: &[f32]| s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32;
    assert!(energy(&pcm[2000..4000]) > 0.001);
    assert!(energy(&pcm[18000..22000]) < 0.0001);
    println!("MP4 {}", final_path.display());
}
#[test]
fn decoder_rejects_bad_input_and_honours_limits() {
    assert!(native_audio::decode(std::io::Cursor::new(vec![0u8; 64]), None).is_err());
    let path = root().join("bounded.wav");
    wave(&path);
    assert!(
        native_audio::decode_pcm(File::open(&path).unwrap(), None, 128)
            .unwrap_err()
            .contains("batas PCM")
    );
    assert!(native_audio::decode_pcm(
        File::open(&path).unwrap(),
        Some(&AtomicBool::new(true)),
        128
    )
    .unwrap_err()
    .contains("dibatalkan"));
}
#[test]
fn tempo_preserves_pitch_and_length() {
    let x: Vec<f32> = (0..48000)
        .map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / 24000.0).sin())
        .collect();
    let out = native_audio::fit(&x, 2.0, &AtomicBool::new(false)).unwrap();
    assert_eq!(out.len(), 24000);
    let middle = &out[2000..22000];
    let crossings = middle
        .windows(2)
        .filter(|p| p[0] <= 0.0 && p[1] > 0.0)
        .count();
    let hz = crossings as f32 * 24000.0 / middle.len() as f32;
    assert!((hz - 440.0).abs() < 12.0, "{hz}");
}
#[test]
fn cancelled_tts_does_not_need_network() {
    let r = anim_studio::dub::Runner::discover().unwrap();
    assert!(r
        .synthesize("Test", &Default::default(), &AtomicBool::new(true))
        .unwrap_err()
        .contains("dibatalkan"));
}
#[test]
fn export_without_external_programs() {
    if std::env::var_os("ANIM_NATIVE_NO_TOOLS").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "export_without_external_programs", "--nocapture"])
            .env("PATH", "")
            .env("ANIM_NATIVE_NO_TOOLS", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let r = root();
    let wav = r.join("no-tools.wav");
    wave(&wav);
    let out = r.join("no-tools.mp4");
    let mut p = anim_studio::project::Project::default();
    p.width = 128;
    p.height = 128;
    p.duration = 0.2;
    let job = anim_studio::worker::start(
        p,
        out.to_string_lossy().into(),
        Some(wav.to_string_lossy().into()),
        1,
    );
    let start = std::time::Instant::now();
    loop {
        match job.poll() {
            Some(anim_studio::worker::Progress::Done { frames, .. }) => {
                assert_eq!(frames, 6);
                break;
            }
            Some(anim_studio::worker::Progress::Failed(e)) => panic!("{e}"),
            _ => {}
        }
        assert!(start.elapsed().as_secs() < 20);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(native_audio::file(out.to_str().unwrap(), None)
        .unwrap()
        .iter()
        .any(|v| v.abs() > 0.05));
}
