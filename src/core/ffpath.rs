use std::path::PathBuf;
fn sibling(name: &str) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let win = dir.join(format!("{name}.exe"));
    if win.is_file() {
        return Some(win);
    }
    let plain = dir.join(name);
    if plain.is_file() {
        return Some(plain);
    }
    None
}
pub fn ffmpeg() -> PathBuf {
    if let Ok(p) = std::env::var("ANIM_STUDIO_FFMPEG") {
        let b = PathBuf::from(p);
        if b.is_file() {
            return b;
        }
    }
    sibling("ffmpeg").unwrap_or_else(|| PathBuf::from("ffmpeg"))
}
pub fn ffprobe() -> PathBuf {
    if let Ok(p) = std::env::var("ANIM_STUDIO_FFPROBE") {
        let b = PathBuf::from(p);
        if b.is_file() {
            return b;
        }
    }
    if let Some(f) = sibling("ffmpeg") {
        if let Some(p) = f.parent() {
            let probe = p.join(if cfg!(windows) {
                "ffprobe.exe"
            } else {
                "ffprobe"
            });
            if probe.is_file() {
                return probe;
            }
        }
    }
    sibling("ffprobe").unwrap_or_else(|| PathBuf::from("ffprobe"))
}
pub fn missing_hint() -> String {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(|p| p.to_path_buf()))
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "folder aplikasi".into());
    format!(
        "ffmpeg tidak ditemukan. Salin ffmpeg.exe (dan ffprobe.exe) ke folder yang sama dengan aplikasi:\n  {exe_dir}\natau tambahkan ke PATH, atau set ANIM_STUDIO_FFMPEG ke lokasi lengkapnya."
    )
}
