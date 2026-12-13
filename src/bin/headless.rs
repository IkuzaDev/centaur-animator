use std::path::Path;
use anim_studio::export::{self, Canvas};
use anim_studio::film;
use anim_studio::lipsync;
use anim_studio::mux;
use anim_studio::project::Project;
use anim_studio::rig::Pose;
use anim_studio::scene::{self, Line, Script};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    const KNOWN: [&str; 8] = [
        "--out", "--wav", "--script", "--preview", "--width", "--height", "--fps", "--tts",
    ];
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "CAH — render film Centaur Animator tanpa GUI\n\n\
             Penggunaan: CAH [opsi]\n\n\
             --out <path>      file MP4 tujuan (default: film.mp4)\n\
             --script <path>   naskah JSON (default: demo bawaan)\n\
             --wav <path>      audio narasi untuk lipsync dan mux\n\
             --tts             ukur durasi baris lewat Edge TTS\n\
             --preview <path>  PNG frame pertama (default: preview.png)\n\
             --width <px>      lebar kanvas (default: 1080)\n\
             --height <px>     tinggi kanvas (default: 1920)\n\
             --fps <n>         frame per detik (default: 30)\n\
             -h, --help        tampilkan bantuan ini"
        );
        return;
    }
    if let Some(bad) = args
        .iter()
        .filter(|a| a.starts_with("--") && !KNOWN.contains(&a.as_str()))
        .next()
    {
        eprintln!("opsi tidak dikenal: {bad}\nlihat: CAH --help");
        std::process::exit(2);
    }
    let get = |key: &str| -> Option<String> {
        args.iter()
            .position(|a| a == key)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let has = |key: &str| args.iter().any(|a| a == key);
    let out = get("--out").unwrap_or_else(|| "film.mp4".into());
    let wav = get("--wav");
    let script_path = get("--script");
    let preview = get("--preview").unwrap_or_else(|| "preview.png".into());
    let width: u32 = get("--width").and_then(|v| v.parse().ok()).unwrap_or(1080);
    let height: u32 = get("--height").and_then(|v| v.parse().ok()).unwrap_or(1920);
    let fps: f32 = get("--fps").and_then(|v| v.parse().ok()).unwrap_or(30.0);
    let mut project = Project::default();
    project.fps = fps;
    let design = (project.width, project.height);
    let _ = design;
    let mut script = match &script_path {
        Some(p) => match std::fs::read_to_string(p) {
            Ok(body) => match serde_json::from_str::<Script>(&body) {
                Ok(s) => {
                    println!("naskah: {} baris, {} adegan", s.lines.len(), s.scenes.len());
                    s
                }
                Err(e) => {
                    eprintln!("naskah tidak valid: {e}");
                    std::process::exit(1);
                }
            },
            Err(e) => {
                eprintln!("baca {p}: {e}");
                std::process::exit(1);
            }
        },
        None => demo_script(),
    };
    let mut wav = wav;
    if has("--tts") || script.lines.iter().any(|l| l.dur <= 0.0) {
        for line in &mut script.lines {
            if line.dur <= 0.0 {
                line.dur = (line.speech().chars().count() as f32 / 12.0).max(2.0);
            }
        }
        if script.scenes.is_empty() {
            script = Script::from_lines(script.lines.clone(), 1.2);
        } else {
            rebuild_scenes(&mut script);
        }
        let mut dub_project = project.clone();
        dub_project.duration = script.duration();
        dub_project.script = script.clone();
        match anim_studio::dub::Runner::discover().and_then(|runner| {
            anim_studio::dub::generate(
                &dub_project,
                &runner,
                &anim_studio::dub::cache_root(),
                &std::sync::atomic::AtomicBool::new(false),
                |d, t, s| println!("{s}: {d}/{t}"),
            )
        }) {
            Ok(result) => {
                project.envelope = result.envelope;
                wav = Some(result.audio.to_string_lossy().into());
                println!("TTS Rust: {} scene selesai", result.scenes);
            }
            Err(e) => {
                eprintln!("TTS: {e}");
                std::process::exit(1);
            }
        }
    }
    if script.scenes.is_empty() || script.duration() <= 0.0 {
        eprintln!("naskah tidak punya durasi — isi `dur` per baris atau pakai --tts");
        std::process::exit(1);
    }
    if let Some(w) = &wav {
        match lipsync::read_wav(w) {
            Ok(wavf) => {
                let env = wavf.to_envelope(fps, script.duration());
                let speech = env.jaw.iter().filter(|v| **v > 0.05).count();
                let mean = env.jaw.iter().sum::<f32>() / env.jaw.len().max(1) as f32;
                println!(
                    "lipsync: {} frame · mean jaw {:.3} · bicara {}/{}",
                    env.jaw.len(),
                    mean,
                    speech,
                    env.jaw.len()
                );
                project.envelope = env;
            }
            Err(e) => eprintln!("wav: {e}"),
        }
    }
    if std::env::var("ANIM_STUDIO_NOCAP").is_ok() {
        project.caption.enabled = false;
    }
    project.script = script.clone();
    project.duration = script.duration();
    let half_w = width;
    let half_h = height;
    let still_t = (script.duration() * 0.25).min(3.0);
    let still = film::draw_frame(&project, &script, still_t, half_w, half_h, |_, _| {
        Pose::default()
    });
    match still.to_png() {
        Ok(png) => match std::fs::write(&preview, &png) {
            Ok(_) => println!("preview: {preview} ({} bytes) t={still_t:.2}s", png.len()),
            Err(e) => eprintln!("tulis preview: {e}"),
        },
        Err(e) => eprintln!("png: {e}"),
    }
    drop(still);
    let srt = scene::to_srt(&script);
    let srt_path = Path::new(&out).with_extension("srt");
    if let Err(e) = std::fs::write(&srt_path, &srt) {
        eprintln!("tulis srt: {e}");
    } else {
        println!(
            "srt: {} cue → {}",
            script.srt_cues().len(),
            srt_path.display()
        );
    }
    let pic = std::env::temp_dir().join("anim-studio-picture.mp4");
    let pic_s = pic.to_string_lossy().to_string();
    let frames = (script.duration() * fps).round() as u32;
    println!("render {frames} frame @ {fps} fps {width}x{height} → {pic_s}");
    let mut encoder = match export::Encoder::new(&pic_s, width, height, fps) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let library = anim_studio::parts::PartLibrary::default();
    let mut canvas = Canvas::new(width, height, [0, 0, 0]);
    for f in 0..frames {
        let t = f as f32 / fps;
        film::draw_frame_into(
            &mut canvas,
            &library,
            &project,
            &script,
            t,
            |pi, tt| anim_studio::anim::pose_resolved(&project, pi, tt),
            |pi| {
                let keys = project.anim.get(&pi)?;
                let placement = project.hero_placements.get(pi)?;
                let hero = project.heroes.get(placement.hero_index)?;
                anim_studio::keyframe::sample_skeleton(keys, &hero.skeleton, t)
            },
        );
        if let Err(e) = encoder.write(&canvas) {
            eprintln!("frame {f}: {e}");
            drop(encoder);
            let _ = std::fs::remove_file(&pic_s);
            std::process::exit(1);
        }
        if f > 0 && f % (fps as u32 * 10) == 0 {
            println!("  {f}/{frames}");
        }
    }
    match encoder.finish() {
        Ok(()) => println!("picture selesai"),
        Err(e) => {
            eprintln!("Encoder internal: {e}");
            std::process::exit(1);
        }
    }
    match &wav {
        Some(a) => {
            let r = mux::mux(&pic_s, a, &out);
            print!("{}", r.log);
            if !r.ok {
                let _ = std::fs::remove_file(&pic_s);
                std::process::exit(1);
            }
            if let Some((i, lra, peak)) = mux::measure_lufs(&out) {
                println!("audio: {i:.1} LUFS · LRA {lra:.1} · peak {peak:.1} dBFS");
            }
        }
        None => {
            let _ = std::fs::copy(&pic_s, &out);
            println!("tanpa audio: {out} (pakai --wav untuk menyertakan suara)");
        }
    }
    let _ = std::fs::remove_file(&pic_s);
    println!("selesai: {out}");
}
fn rebuild_scenes(script: &mut Script) {
    let gap = 1.2;
    let mut at = 0.5f32;
    for sc in script.scenes.iter_mut() {
        if let Some(li) = sc.line {
            if let Some(l) = script.lines.get(li) {
                sc.t0 = at;
                sc.t1 = at + l.dur.max(0.5) + gap;
                at = sc.t1;
            }
        }
    }
}
fn demo_script() -> Script {
    let lines = vec![
        Line {
            id: "hook".into(),
            text: "Halo, aku Mas Kacamata. Hari ini kita belajar animasi.".into(),
            say: String::new(),
            dur: 4.4,
        },
        Line {
            id: "asal".into(),
            text: "Semua bagian tubuh bisa digerakkan: lengan, kaki, dan tulang punggung.".into(),
            say: String::new(),
            dur: 5.2,
        },
        Line {
            id: "tutup".into(),
            text: "Subtitle ini dibaca dari naskah, bukan diketik manual.".into(),
            say: String::new(),
            dur: 4.6,
        },
    ];
    let mut s = Script::from_lines(lines, 1.2);
    s.scenes[0].title = "MULUT & EKSPRESI".into();
    s.scenes[0].tag = "rig wajah · lipsync dari audio".into();
    s.scenes[1].title = "TUBUH PENUH".into();
    s.scenes[1].tag = "lengan · kaki · punggung".into();
    s.scenes[1].bg = "#D8E4DC".into();
    s.scenes[2].title = "SUBTITLE".into();
    s.scenes[2].tag = "panel krem bawah".into();
    s.scenes[2].bg = "#E4DCD4".into();
    s
}
