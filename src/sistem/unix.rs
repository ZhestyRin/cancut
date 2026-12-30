//! Bagian khusus Linux / Unix desktop (non-Android).
use super::{News, VoiceInfo};
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::os::fd::OwnedFd;
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

pub const NAMA: &str = "Linux";
pub const PERANGKAT: &str = "komputer";
pub const IZIN_MIK: &str = "Periksa izin mikrofon di pengaturan sistem.";

// ---------- Proses dan file ----------

pub fn read_at(f: &File, b: &mut [u8], at: u64) -> std::io::Result<usize> {
    FileExt::read_at(f, b, at)
}
pub fn quiet(_c: &mut Command) {}
pub fn background(c: &mut Command) {
    use std::os::unix::process::CommandExt;
    unsafe {
        c.pre_exec(|| {
            libc::setpriority(libc::PRIO_PROCESS, 0, 5);
            Ok(())
        });
    }
}
pub fn program_file(name: &str) -> String {
    name.to_string()
}
pub fn home() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf))
}
pub fn adopt(_child: &Child) {}
pub fn pipe() -> Result<(File, File)> {
    let (r, w) = std::io::pipe()?;
    Ok((File::from(OwnedFd::from(r)), File::from(OwnedFd::from(w))))
}
pub fn free_bytes(dir: &Path) -> Option<u64> {
    use std::os::unix::ffi::OsStrExt;
    let p = std::ffi::CString::new(dir.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    (unsafe { libc::statvfs(p.as_ptr(), &mut s) } == 0).then(|| s.f_bavail as u64 * s.f_frsize as u64)
}

// ---------- Folder ----------

pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("XDG_DATA_HOME")
        && !d.is_empty()
    {
        return PathBuf::from(d).join("cancut");
    }
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".local/share/cancut")
}
pub fn cache_dir() -> PathBuf {
    if let Ok(d) = std::env::var("XDG_CACHE_HOME")
        && !d.is_empty()
    {
        return PathBuf::from(d).join("cancut");
    }
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".cache/cancut")
}
pub fn video_dir() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("Videos")
}

// ---------- Huruf ----------

pub fn ui_fonts() -> [Option<(Vec<u8>, f32)>; 2] {
    let regular = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ]
    .into_iter()
    .find_map(|p| std::fs::read(p).ok())
    .map(|b| (b, 0.0));
    let bold = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ]
    .into_iter()
    .find_map(|p| std::fs::read(p).ok())
    .map(|b| (b, 0.0));
    [regular, bold]
}
pub fn load_fonts(_: &mut cosmic_text::fontdb::Database) {}
pub fn font(name: &str) -> &str {
    match name {
        "Segoe UI" | "Arial" | "Arial Black" | "Impact" | "Calibri" | "Verdana" | "Tahoma" | "Bahnschrift" => "DejaVu Sans",
        "Georgia" | "Times New Roman" | "Cambria" => "DejaVu Serif",
        "Consolas" | "Courier New" => "DejaVu Sans Mono",
        n => n,
    }
}

// ---------- File pilihan pengguna ----------

pub fn pick(_title: &str, _label: &str, _ext: &[&str], _many: bool) -> Option<Vec<PathBuf>> {
    Some(vec![])
}
pub fn save_as(_name: &str, _label: &str, _ext: &str, _dir: Option<&Path>) -> Option<PathBuf> {
    None
}
pub fn publish(p: &Path) -> Result<String> {
    Ok(p.display().to_string())
}
pub fn reveal(p: &str) {
    let path = Path::new(p);
    let dir = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    let _ = Command::new("xdg-open").arg(dir).spawn();
}
pub fn browse(url: &str) -> Result<()> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        bail!("Alamat tidak valid");
    }
    Command::new("xdg-open").arg(url).spawn().context("Browser tidak bisa dibuka")?;
    Ok(())
}
pub fn news() -> Vec<News> {
    vec![]
}
pub fn microphone() -> bool {
    true
}
pub fn busy(_: bool) {}

// ---------- Rahasia ----------

fn secret_path(name: &str) -> Result<PathBuf> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        bail!("Nama kunci tidak valid");
    }
    Ok(data_dir().join("rahasia").join(format!("{name}.key")))
}
pub fn secret_save(name: &str, secret: &str) -> Result<()> {
    let p = secret_path(name)?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    crate::store::write_atomic(&p, secret.trim().as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}
pub fn secret_load(name: &str) -> Option<String> {
    let p = secret_path(name).ok()?;
    std::fs::read_to_string(p).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}
pub fn secret_delete(name: &str) -> Result<()> {
    let p = secret_path(name)?;
    match std::fs::remove_file(p) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

// ---------- Suara ----------

pub fn voices() -> Vec<VoiceInfo> {
    vec![]
}
pub fn speak(_out: &Path, _text: &str, _voice: &str, _rate: f32) -> Result<()> {
    bail!("TTS bawaan belum tersedia di Linux")
}

// ---------- Pembaruan ----------

pub fn install(_p: &Path) -> Result<bool> {
    bail!("Pembaruan otomatis belum tersedia di Linux")
}
pub fn install_on_exit(_p: &Path) -> Result<()> {
    Ok(())
}
