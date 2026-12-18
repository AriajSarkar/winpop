use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};

#[cfg(unix)]
pub struct SingleInstanceGuard {
    path: PathBuf,
    listener: Option<UnixListener>,
}

#[cfg(unix)]
impl SingleInstanceGuard {
    pub fn spawn_focus_listener<F>(&mut self, on_focus: F)
    where
        F: Fn() + Send + 'static,
    {
        let Some(listener) = self.listener.take() else {
            return;
        };
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                let mut buf = [0u8; 16];
                let _ = stream.read(&mut buf);
                on_focus();
            }
        });
    }

    pub fn remove_socket(&self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[cfg(unix)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        self.remove_socket();
    }
}

#[cfg(unix)]
pub enum AcquireResult {
    Primary(SingleInstanceGuard),
    AlreadyRunning,
    Unavailable,
}

#[cfg(unix)]
fn socket_path() -> Option<PathBuf> {
    if let Ok(rt) = env::var("XDG_RUNTIME_DIR") {
        if !rt.is_empty() {
            return Some(PathBuf::from(rt).join("winpop-taskmgr.sock"));
        }
    }
    env::var("HOME")
        .ok()
        .filter(|h| !h.is_empty())
        .map(|h| PathBuf::from(h).join(".cache/winpop-taskmgr.sock"))
}

#[cfg(unix)]
fn notify_existing(path: &Path) -> bool {
    let Ok(mut stream) = UnixStream::connect(path) else {
        return false;
    };
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    stream.write_all(b"focus\n").is_ok() && stream.flush().is_ok()
}

#[cfg(unix)]
pub fn acquire() -> AcquireResult {
    let Some(path) = socket_path() else {
        return AcquireResult::Unavailable;
    };
    acquire_at(&path)
}

#[cfg(unix)]
pub fn acquire_at(path: &Path) -> AcquireResult {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    for _ in 0..2 {
        match UnixListener::bind(path) {
            Ok(listener) => {
                return AcquireResult::Primary(SingleInstanceGuard {
                    path: path.to_path_buf(),
                    listener: Some(listener),
                });
            }
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => {
                if notify_existing(path) {
                    return AcquireResult::AlreadyRunning;
                }
                let _ = fs::remove_file(path);
            }
            Err(_) => return AcquireResult::Unavailable,
        }
    }
    AcquireResult::Unavailable
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };

    fn test_sock(label: &str) -> PathBuf {
        env::temp_dir().join(format!("winpop-si-{label}-{}.sock", std::process::id()))
    }

    #[test]
    fn enforces_single_instance_and_forwards_focus() {
        let path = test_sock("focus");
        let _ = fs::remove_file(&path);

        let AcquireResult::Primary(mut guard) = acquire_at(&path) else {
            panic!("first acquire should succeed");
        };
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_clone = Arc::clone(&hits);
        guard.spawn_focus_listener(move || {
            hits_clone.fetch_add(1, Ordering::SeqCst);
        });

        assert!(matches!(acquire_at(&path), AcquireResult::AlreadyRunning));
        std::thread::sleep(Duration::from_millis(60));
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        drop(guard);
        assert!(!path.exists());
    }

    #[test]
    fn recovers_from_stale_socket_file() {
        let path = test_sock("stale");
        let _ = fs::remove_file(&path);
        fs::write(&path, b"").expect("create stale file");

        let AcquireResult::Primary(guard) = acquire_at(&path) else {
            panic!("stale socket should be replaced");
        };
        drop(guard);
        assert!(!path.exists());
    }
}
