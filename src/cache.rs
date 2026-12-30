//! Lifetime of caches shared by CCRE instances in one portable installation.
use std::{
    fs::{self, File},
    io::{self, ErrorKind},
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};

const REPARSE: u32 = 0x400;
// Never clear an entire browser profile: Local Storage contains the panel layout.
// Components, preferences, local databases and crash reports are not caches.
const WEB: &[&str] = &[
    "component_crx_cache",
    "extensions_crx_cache",
    "GPUPersistentCache",
    "ShaderCache",
    "GrShaderCache",
    "GraphiteDawnCache",
    "Default/Cache",
    "Default/Code Cache",
    "Default/GPUCache",
    "Default/DawnGraphiteCache",
    "Default/DawnWebGPUCache",
    "Default/GraphiteDawnCache",
    "Default/Shared Dictionary/cache",
];

pub struct Runtime {
    data: PathBuf,
    users: File,
}

impl Runtime {
    pub fn begin() -> io::Result<Self> {
        let root = std::env::current_exe()?;
        Self::enter(&root.with_file_name("Data"))
    }

    fn enter(data: &Path) -> io::Result<Self> {
        fs::create_dir_all(data)?;
        check_dir(data)?;
        let users = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(data.join("ccre.runtime.lock"))?;
        users.lock_shared()?;
        Ok(Self {
            data: data.to_owned(),
            users,
        })
    }

    // Never wait for another running copy to close. A concurrent new launch
    // waits for this short exclusive section before it opens the same profile.
    pub fn finish(self, browser_stopped: impl FnOnce() -> bool) -> io::Result<()> {
        self.users.unlock()?;
        match self.users.try_lock() {
            Err(fs::TryLockError::WouldBlock) => return Ok(()),
            Err(fs::TryLockError::Error(e)) => return Err(e),
            Ok(()) => {}
        }
        let data = &self.data;
        let mut errors = Vec::new();
        let mut note = |result: io::Result<()>| {
            if let Err(e) = result {
                errors.push(e.to_string());
            }
        };
        note(clear(data, Path::new("Photo/Kernels")));
        // A previous process may have crashed before disconnect. Require
        // both the exact private directory name and the session marker.
        note(clear_sessions(data));
        if browser_stopped() {
            for rel in WEB {
                note(clear(data, &Path::new("WebView/EBWebView").join(rel)));
            }
        } else {
            errors.push("浏览器仍在使用缓存，保留到下次退出".into());
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(errors.join(" · ")))
        }
    }
}

fn clear_sessions(data: &Path) -> io::Result<()> {
    let Some(root) = directory(data, Path::new("Photo"))? else {
        return Ok(());
    };
    let mut result = Ok(());
    for entry in fs::read_dir(root)? {
        let dir = entry?.path();
        if is_session_name(&dir) {
            result = result.and(clear_photo(&dir, false));
        }
    }
    result
}

fn is_session_name(path: &Path) -> bool {
    path.file_name().and_then(|s| s.to_str()).is_some_and(|s| {
        s.len() == 32
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

fn check_dir(path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_dir() || meta.file_attributes() & REPARSE != 0 {
        return Err(io::Error::other("缓存路径含链接或非常规目录，未清理"));
    }
    Ok(())
}

fn directory(data: &Path, rel: &Path) -> io::Result<Option<PathBuf>> {
    let mut path = data.to_owned();
    // Only private descendants of the installation's Data folder are eligible.
    if !data.is_absolute()
        || !data.ends_with("Data")
        || rel.as_os_str().is_empty()
        || rel
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return Err(io::Error::other("缓存路径无效"));
    }
    check_dir(data)?;
    for component in rel.iter() {
        path.push(component);
        match check_dir(&path) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            result => result?,
        }
    }
    Ok(Some(path))
}

fn clear(data: &Path, rel: &Path) -> io::Result<()> {
    if let Some(dir) = directory(data, rel)? {
        // Rust's Windows remove_dir_all unlinks nested reparse points without
        // following them. The containing chain has already been checked above.
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

pub(crate) fn clear_photo(dir: &Path, owned: bool) -> io::Result<()> {
    if !is_session_name(dir) || !dir.parent().is_some_and(|p| p.ends_with("Data/Photo")) {
        return Err(io::Error::other("暗房临时目录标识无效"));
    }
    let data = dir.parent().unwrap().parent().unwrap();
    let rel = Path::new("Photo").join(dir.file_name().unwrap());
    let Some(dir) = directory(data, &rel)? else {
        return Ok(());
    };
    if !owned {
        let marker = dir.join("session");
        match fs::symlink_metadata(&marker) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
            Ok(m) if !m.is_file() || m.file_attributes() & REPARSE != 0 || m.len() != 4 => {
                return Ok(());
            }
            _ => {}
        }
        if fs::read(marker)? != b"ccre" {
            return Ok(());
        }
    }
    // A locked temporary RAW can prevent cleanup. Keep the session marker
    // until all its contents have gone so a later exit can recognise it.
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if entry.file_name() == "session" {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            check_dir(&path)?;
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    fs::remove_dir_all(dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    fn fixture() -> PathBuf {
        let root = std::env::temp_dir().join(format!("ccre-cache-{}", uuid::Uuid::new_v4()));
        assert!(root.is_absolute());
        fs::create_dir(&root).unwrap();
        root
    }

    #[test]
    fn only_last_instance_cleans_and_waits_for_browser() {
        let root = fixture();
        let data = root.join("Data");
        let a = Runtime::enter(&data).unwrap();
        let b = Runtime::enter(&data).unwrap();
        let web = data.join("WebView/EBWebView/Default");
        fs::create_dir_all(web.join("Cache")).unwrap();
        fs::create_dir_all(web.join("Local Storage")).unwrap();
        fs::create_dir_all(data.join("Photo/Kernels")).unwrap();
        a.finish(|| panic!("browser still shared")).unwrap();
        assert!(data.join("Photo/Kernels").exists());
        assert!(b.finish(|| false).is_err());
        assert!(!data.join("Photo/Kernels").exists());
        assert!(web.join("Cache").exists());
        Runtime::enter(&data).unwrap().finish(|| true).unwrap();
        assert!(!web.join("Cache").exists());
        assert!(web.join("Local Storage").exists());
        assert!(clear(&data, Path::new("../Exports")).is_err());
        assert!(clear(&data, &root).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn locked_work_copy_keeps_marker_for_recovery() {
        let root = fixture();
        let data = root.join("Data");
        let dir = data
            .join("Photo")
            .join(uuid::Uuid::new_v4().simple().to_string());
        fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("session");
        let raw = dir.join("image-1.DNG");
        fs::write(&marker, b"ccre").unwrap();
        fs::write(&raw, b"pixels").unwrap();
        let locked = File::options().read(true).share_mode(0).open(&raw).unwrap();
        assert!(Runtime::enter(&data).unwrap().finish(|| true).is_err());
        assert!(marker.exists());
        drop(locked);
        fs::write(&marker, b"user").unwrap();
        Runtime::enter(&data).unwrap().finish(|| true).unwrap();
        assert!(raw.exists());
        fs::write(&marker, b"ccre").unwrap();
        Runtime::enter(&data).unwrap().finish(|| true).unwrap();
        assert!(!dir.exists());
        fs::remove_dir_all(root).unwrap();
    }
}
