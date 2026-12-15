use crate::util::short_id;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};

#[derive(Debug, Serialize, Deserialize)]
struct IpcInfo {
    port: u16,
    token: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct ForwardPayload {
    token: String,
    url: Option<String>,
}

pub enum AcquireOutcome {
    Primary(SingleInstanceGuard),
    ForwardedToExisting,
}

/// Enforces a single ViBrowse process per user profile directory so multiple launches
/// never contend over the same WebView2 UserDataFolder (which causes Win32 keyboard focus jams)
/// or overwrite each other's SQLite/download state.
pub struct SingleInstanceGuard {
    #[allow(dead_code)]
    lock_file: Mutex<Option<File>>,
    listener: Mutex<Option<TcpListener>>,
    port: u16,
    token: String,
    ipc_path: PathBuf,
    stopped: Arc<AtomicBool>,
}

impl SingleInstanceGuard {
    pub fn start_listener(&self, app: AppHandle) {
        let Some(listener) = self.listener.lock().unwrap().take() else {
            return;
        };
        let token = self.token.clone();
        let stopped = self.stopped.clone();

        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stopped.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(mut conn) = stream else {
                    continue;
                };
                let _ = conn.set_read_timeout(Some(Duration::from_secs(2)));
                let _ = conn.set_write_timeout(Some(Duration::from_secs(2)));

                let mut line = String::new();
                let mut reader = BufReader::new(&conn);
                if reader.read_line(&mut line).is_err() || line.len() > 8192 {
                    continue;
                }
                let Ok(payload) = serde_json::from_str::<ForwardPayload>(line.trim()) else {
                    continue;
                };
                if payload.token != token {
                    continue;
                }
                let _ = conn.write_all(b"OK\n");
                let _ = conn.flush();

                let app_handle = app.clone();
                let url_opt = payload
                    .url
                    .map(|u| u.trim().to_string())
                    .filter(|u| !u.is_empty());

                tauri::async_runtime::spawn(async move {
                    if let Some(window) = app_handle.get_window("main") {
                        let _ = window.unminimize();
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                    if let Some(url) = url_opt {
                        crate::tabs::open_external_arg(&app_handle, url);
                    }
                    crate::tabs::layout_webviews(&app_handle);
                    crate::tabs::focus_active_webview(&app_handle);
                    crate::tabs::emit_state(&app_handle);
                });
            }
        });
    }

    /// Releases the single-instance lock & IPC socket cleanly (used before `app.restart()`).
    pub fn release(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        let _ = std::fs::remove_file(&self.ipc_path);
        let _ = self.listener.lock().unwrap().take();
        if self.port > 0 {
            let addr = SocketAddr::from(([127, 0, 0, 1], self.port));
            let _ = TcpStream::connect_timeout(&addr, Duration::from_millis(100));
        }
        let _ = self.lock_file.lock().unwrap().take();
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        self.release();
    }
}

fn try_forward(ipc_path: &Path, url_arg: Option<&str>) -> bool {
    let Ok(raw) = std::fs::read_to_string(ipc_path) else {
        return false;
    };
    let Ok(info) = serde_json::from_str::<IpcInfo>(&raw) else {
        return false;
    };
    if info.port == 0 || info.token.is_empty() {
        return false;
    }
    let addr = SocketAddr::from(([127, 0, 0, 1], info.port));
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));

    let payload = ForwardPayload {
        token: info.token,
        url: url_arg.map(|s| s.to_string()),
    };
    let Ok(mut line) = serde_json::to_string(&payload) else {
        return false;
    };
    line.push('\n');
    if stream.write_all(line.as_bytes()).is_err() || stream.flush().is_err() {
        return false;
    }
    let mut ack = String::new();
    let mut reader = BufReader::new(&stream);
    reader.read_line(&mut ack).is_ok() && ack.trim() == "OK"
}

#[cfg(target_os = "windows")]
fn try_acquire_os_lock(lock_path: &Path) -> Option<File> {
    use std::os::windows::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .share_mode(0)
        .open(lock_path)
        .ok()
}

#[cfg(not(target_os = "windows"))]
fn try_acquire_os_lock(lock_path: &Path) -> Option<File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)
        .ok()
}

pub fn acquire_or_forward(app_data_dir: &Path, url_arg: Option<&str>) -> AcquireOutcome {
    let _ = std::fs::create_dir_all(app_data_dir);
    let lock_path = app_data_dir.join("instance.lock");
    let ipc_path = app_data_dir.join("instance.ipc");

    // Fast path: if an existing instance is already listening, hand off immediately.
    if try_forward(&ipc_path, url_arg) {
        return AcquireOutcome::ForwardedToExisting;
    }

    // Retry briefly so an in-progress `cmd_restart_app` or simultaneous double-click
    // cleanly hands off or acquires the kernel lock without spawning two instances.
    let mut acquired_lock: Option<File> = None;
    for _ in 0..8 {
        if let Some(f) = try_acquire_os_lock(&lock_path) {
            acquired_lock = Some(f);
            break;
        }
        if try_forward(&ipc_path, url_arg) {
            return AcquireOutcome::ForwardedToExisting;
        }
        std::thread::sleep(Duration::from_millis(150));
    }

    // If lock is still held on Windows, do one final forward attempt and exit instead of
    // starting a conflicting second WebView2 instance.
    #[cfg(target_os = "windows")]
    if acquired_lock.is_none() {
        let _ = try_forward(&ipc_path, url_arg);
        return AcquireOutcome::ForwardedToExisting;
    }

    let listener = TcpListener::bind("127.0.0.1:0").ok();
    let port = listener
        .as_ref()
        .and_then(|l| l.local_addr().ok())
        .map(|a| a.port())
        .unwrap_or(0);
    let token = format!("{}{}", short_id(), short_id());

    if port > 0 {
        let info = IpcInfo {
            port,
            token: token.clone(),
        };
        if let Ok(json) = serde_json::to_string(&info) {
            let _ = std::fs::write(&ipc_path, json);
        }
    }

    AcquireOutcome::Primary(SingleInstanceGuard {
        lock_file: Mutex::new(acquired_lock),
        listener: Mutex::new(listener),
        port,
        token,
        ipc_path,
        stopped: Arc::new(AtomicBool::new(false)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_instance_forwards_second_launch_and_reacquires_after_release() {
        let dir = std::env::temp_dir().join(format!("vibrowse_si_test_{}", short_id()));
        let first = acquire_or_forward(&dir, None);
        let guard = match first {
            AcquireOutcome::Primary(g) => g,
            AcquireOutcome::ForwardedToExisting => panic!("First launch should be primary"),
        };

        // Simulate active listener accepting a forwarded URL from second instance
        let listener = guard.listener.lock().unwrap().take().unwrap();
        let expected_token = guard.token.clone();
        let srv = std::thread::spawn(move || {
            let (mut conn, _) = listener.accept().unwrap();
            let mut line = String::new();
            let mut reader = BufReader::new(&conn);
            reader.read_line(&mut line).unwrap();
            let p: ForwardPayload = serde_json::from_str(line.trim()).unwrap();
            assert_eq!(p.token, expected_token);
            assert_eq!(p.url.as_deref(), Some("https://example.com"));
            conn.write_all(b"OK\n").unwrap();
            conn.flush().unwrap();
        });

        let second = acquire_or_forward(&dir, Some("https://example.com"));
        assert!(matches!(second, AcquireOutcome::ForwardedToExisting));
        srv.join().unwrap();

        // After releasing (as in `cmd_restart_app`), a new instance can acquire primary cleanly.
        guard.release();
        let third = acquire_or_forward(&dir, None);
        assert!(matches!(third, AcquireOutcome::Primary(_)));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
