//! Commit a completed file on the same volume. Never truncate the previous file.
use std::{fs, io::{self, Write}, path::{Path, PathBuf}, sync::atomic::{AtomicU64, Ordering}};
use crate::win::wide;
use windows_sys::Win32::Storage::FileSystem::{MoveFileW, ReplaceFileW};

pub fn move_new(src: &Path, dst: &Path) -> io::Result<()> {
    // Unlike std::fs::rename on Windows this fails if a destination appeared meanwhile.
    if unsafe { MoveFileW(wide(src).as_ptr(), wide(dst).as_ptr()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn temporary(dst: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    dst.with_file_name(format!(".wep-{}-{}.tmp", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)))
}

pub fn replace(tmp: &Path, dst: &Path) -> io::Result<()> {
    let ok = unsafe {
        ReplaceFileW(wide(dst).as_ptr(), wide(tmp).as_ptr(), std::ptr::null(), 0, std::ptr::null(), std::ptr::null())
    };
    if ok == 0 { return Err(io::Error::last_os_error()); }
    Ok(())
}

pub fn save(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = temporary(path);
    let mut file = fs::File::create_new(&tmp)?;
    let result = (|| {
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        if path.try_exists()? { replace(&tmp, path) } else { move_new(&tmp, path) }
    })();
    if result.is_err() { let _ = fs::remove_file(tmp); }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;
    #[test]
    fn move_does_not_replace_a_new_destination() {
        let src = temporary(&std::env::temp_dir().join("src"));
        let dst = temporary(&src);
        fs::write(&src, b"source").unwrap();
        fs::write(&dst, b"target").unwrap();
        assert!(move_new(&src, &dst).is_err());
        assert_eq!(fs::read(&dst).unwrap(), b"target");
        assert_eq!(fs::read(&src).unwrap(), b"source");
        fs::remove_file(src).unwrap();
        fs::remove_file(dst).unwrap();
    }

    #[test]
    fn locked_destination_survives() {
        let p = temporary(&std::env::temp_dir().join("settings"));
        save(&p, b"old").unwrap();
        let lock = fs::OpenOptions::new().read(true).share_mode(0).open(&p).unwrap();
        assert!(save(&p, b"bad").is_err());
        drop(lock);
        assert_eq!(fs::read(&p).unwrap(), b"old");
        save(&p, b"new").unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"new");
        fs::remove_file(p).unwrap();
    }
}
