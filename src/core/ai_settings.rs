use serde::{Deserialize, Serialize};
use std::{
    io::Write,
    path::{Path, PathBuf},
};
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub base_url: String,
    pub model: String,
    pub api_key: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stored {
    version: u32,
    base_url: String,
    model: String,
    secret: Vec<u8>,
}
pub fn path() -> PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
    };
    base.or_else(|| std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("anim-studio")
        .join("provider-settings.json")
}
impl Settings {
    fn validate(&self) -> Result<(), String> {
        if self.base_url.len() > 4096 || self.model.len() > 512 || self.api_key.len() > 16384 {
            return Err("Konfigurasi provider melebihi batas".into());
        }
        Ok(())
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        let metadata = match std::fs::metadata(path) {
            Ok(v) => v,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(_) => return Err("Tidak dapat membaca konfigurasi provider".into()),
        };
        if metadata.len() > 128 * 1024 {
            return Err("File konfigurasi provider terlalu besar".into());
        }
        let bytes = std::fs::read(path).map_err(|_| "Tidak dapat membaca konfigurasi provider")?;
        let stored: Stored = serde_json::from_slice(&bytes)
            .map_err(|_| "Format konfigurasi provider tidak valid")?;
        if stored.version != 1 {
            return Err("Versi konfigurasi provider tidak didukung".into());
        }
        let result = Self {
            base_url: stored.base_url,
            model: stored.model,
            api_key: String::from_utf8(unprotect(&stored.secret)?)
                .map_err(|_| "API key tersimpan tidak valid")?,
        };
        result.validate()?;
        Ok(result)
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let stored = Stored {
            version: 1,
            base_url: self.base_url.clone(),
            model: self.model.clone(),
            secret: protect(self.api_key.as_bytes())?,
        };
        let bytes =
            serde_json::to_vec(&stored).map_err(|_| "Tidak dapat menyusun konfigurasi provider")?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|_| "Tidak dapat membuat folder konfigurasi")?;
        }
        let suffix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| "Jam sistem tidak valid")?
            .as_nanos();
        let tmp = path.with_extension(format!("{}.{}.saving", std::process::id(), suffix));
        let result = (|| -> Result<(), String> {
            let mut options = std::fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut file = options
                .open(&tmp)
                .map_err(|_| "Tidak dapat menulis konfigurasi provider")?;
            file.write_all(&bytes)
                .and_then(|_| file.sync_all())
                .map_err(|_| "Gagal menyimpan konfigurasi provider")?;
            drop(file);
            replace(&tmp, path)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                    .map_err(|_| "Gagal membatasi izin konfigurasi")?;
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result
    }
}
#[cfg(not(windows))]
fn protect(input: &[u8]) -> Result<Vec<u8>, String> {
    Ok(input.to_vec())
}
#[cfg(not(windows))]
fn unprotect(input: &[u8]) -> Result<Vec<u8>, String> {
    Ok(input.to_vec())
}
#[cfg(not(windows))]
fn replace(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::rename(from, to).map_err(|_| "Gagal mengganti konfigurasi provider".into())
}
#[cfg(windows)]
mod windows {
    use super::*;
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr};
    #[repr(C)]
    struct Blob {
        len: u32,
        data: *mut u8,
    }
    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            input: *const Blob,
            description: *const u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
        fn CryptUnprotectData(
            input: *const Blob,
            description: *mut *mut u16,
            entropy: *const Blob,
            reserved: *mut c_void,
            prompt: *mut c_void,
            flags: u32,
            output: *mut Blob,
        ) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(ptr: *mut c_void) -> *mut c_void;
        fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    }
    pub fn crypt(input: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
        if input.is_empty() {
            return Ok(Vec::new());
        }
        let source = Blob {
            len: input.len() as u32,
            data: input.as_ptr() as *mut u8,
        };
        let mut output = Blob {
            len: 0,
            data: ptr::null_mut(),
        };
        let ok = unsafe {
            if encrypt {
                CryptProtectData(
                    &source,
                    ptr::null(),
                    ptr::null(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    1,
                    &mut output,
                )
            } else {
                CryptUnprotectData(
                    &source,
                    ptr::null_mut(),
                    ptr::null(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    1,
                    &mut output,
                )
            }
        };
        if ok == 0 {
            return Err(
                "Proteksi API key Windows gagal; gunakan akun Windows yang menyimpan konfigurasi"
                    .into(),
            );
        }
        let bytes = unsafe {
            let bytes = std::slice::from_raw_parts(output.data, output.len as usize).to_vec();
            LocalFree(output.data as *mut c_void);
            bytes
        };
        Ok(bytes)
    }
    pub fn replace(from: &Path, to: &Path) -> Result<(), String> {
        let from: Vec<u16> = from.as_os_str().encode_wide().chain(Some(0)).collect();
        let to: Vec<u16> = to.as_os_str().encode_wide().chain(Some(0)).collect();
        if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 1 | 8) } == 0 {
            return Err("Gagal mengganti konfigurasi provider".into());
        }
        Ok(())
    }
}
#[cfg(windows)]
fn protect(input: &[u8]) -> Result<Vec<u8>, String> {
    windows::crypt(input, true)
}
#[cfg(windows)]
fn unprotect(input: &[u8]) -> Result<Vec<u8>, String> {
    windows::crypt(input, false)
}
#[cfg(windows)]
fn replace(from: &Path, to: &Path) -> Result<(), String> {
    windows::replace(from, to)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn persists_replaces_and_clears_key_without_touching_project() {
        let root = std::env::var_os("TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(format!(
                "anim-settings-test-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        let path = root.join("provider.json");
        assert!(Settings::load(&path).unwrap().model.is_empty());
        let mut s = Settings {
            base_url: "http://localhost:8080/v1".into(),
            model: "test-model".into(),
            api_key: "test-only-dummy-secret".into(),
        };
        s.save(&path).unwrap();
        let saved = Settings::load(&path).unwrap();
        assert!(saved == s);
        s.api_key.clear();
        s.model = "updated".into();
        s.save(&path).unwrap();
        assert!(Settings::load(&path).unwrap() == s);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        std::fs::write(&path, b"broken").unwrap();
        assert!(Settings::load(&path).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
