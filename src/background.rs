//! Desktop defaults belong to the signed-in user. They never replace the
//! keyboard's stored effect. This unit is installed only by Set as default.
use crate::{
    device::{Block, Device, pause},
    home,
    live::{self, Options},
};
use anyhow::{Context, Result, bail, ensure};
use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

#[cfg(windows)]
pub(crate) mod windows;
#[cfg(any(not(windows), test))]
const UNIT: &str = "aula-studio-effects.service";
#[cfg(any(not(windows), test))]
const MARKER: &str = "# Managed by Aula Studio (live effects)\n";

struct Files {
    prefs: PathBuf,
    #[cfg(any(not(windows), test))]
    unit: PathBuf,
    lock: PathBuf,
}
impl Files {
    fn locate() -> Result<Self> {
        let app = home()?.join("playback");
        #[cfg(any(not(windows), test))]
        let config = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .unwrap_or_else(|| app.parent().unwrap().parent().unwrap().to_owned());
        Ok(Self {
            prefs: app.join("default.json"),
            #[cfg(any(not(windows), test))]
            unit: config.join("systemd/user").join(UNIT),
            lock: app.join("change.lock"),
        })
    }
    fn read(&self) -> Result<Option<Options>> {
        match fs::read(&self.prefs) {
            Ok(b) => Ok(Some(serde_json::from_slice::<Options>(&b)?.validate()?)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
    #[cfg(any(not(windows), test))]
    fn change(&self, opts: Option<Options>, ctl: impl Fn(&str) -> Result<()>) -> Result<()> {
        if let Some(choice) = opts {
            choice.validate()?;
        }
        fs::create_dir_all(self.prefs.parent().unwrap())?;
        let lock = crate::open_lock(&self.lock)?;
        lock.try_lock()
            .context("Another lighting change is in progress")?;
        let previous = optional_file(&self.prefs)?;
        let unit = optional_file(&self.unit)?;
        if let Some(text) = &unit {
            ensure!(
                text.starts_with(MARKER.as_bytes()),
                "An unrelated unit uses {UNIT}"
            )
        }
        if let Some(choice) = opts {
            let definition = unit_text(&std::env::current_exe()?)?;
            let changed = unit.as_deref() != Some(definition.as_bytes());
            let install = (|| -> Result<()> {
                if changed {
                    replace(&self.unit, definition.as_bytes())?;
                    ctl("daemon-reload")?;
                }
                replace(&self.prefs, &serde_json::to_vec_pretty(&choice)?)?;
                ctl("enable")?;
                ctl(if changed && unit.is_some() {
                    "restart"
                } else {
                    "start"
                })
            })();
            if let Err(e) = install {
                if unit.is_none() && self.unit.exists() {
                    let _ = ctl("disable");
                }
                restore(&self.prefs, previous.as_deref())?;
                if changed {
                    restore(&self.unit, unit.as_deref())?;
                    let _ = ctl("daemon-reload");
                }
                return Err(e);
            }
        } else {
            if unit.is_some() {
                ctl("stop")?;
                ctl("disable")?;
                fs::remove_file(&self.unit)?;
            }
            restore(&self.prefs, None)?;
            if unit.is_some() {
                ctl("daemon-reload")?;
            }
        }
        Ok(())
    }
}
fn optional_file(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}
fn restore(path: &Path, data: Option<&[u8]>) -> Result<()> {
    if let Some(data) = data {
        replace(path, data)
    } else {
        if path.try_exists()? {
            fs::remove_file(path)?;
        }
        Ok(())
    }
}
fn replace(path: &Path, data: &[u8]) -> Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, data)?;
    fs::rename(tmp, path)?;
    Ok(())
}
#[cfg(any(not(windows), test))]
fn unit_text(path: &Path) -> Result<String> {
    let path = path
        .to_str()
        .context("Install Aula Studio in a UTF-8 path")?;
    ensure!(!path.contains(['\n', '\r']), "Invalid application path");
    let path = path
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    Ok(format!(
        "{MARKER}# Player v{}\n[Unit]\nDescription=Aula Studio keyboard lighting\nPartOf=graphical-session.target\n\n[Service]\nType=exec\nExecStart=\"{path}\" anim resume\nRestart=on-failure\nRestartSec=5s\nTimeoutStopSec=8s\n\n[Install]\nWantedBy=graphical-session.target\n",
        env!("CARGO_PKG_VERSION")
    ))
}
#[cfg(not(windows))]
fn control(operation: &str) -> Result<()> {
    let mut c = std::process::Command::new("systemctl");
    c.args(["--user", operation]);
    if operation != "daemon-reload" {
        c.arg(UNIT);
    }
    let out = c.output().context("A systemd user session is required")?;
    ensure!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(())
}
pub fn current() -> Result<Option<Options>> {
    Files::locate()?.read()
}
pub fn set(opts: Option<Options>) -> Result<()> {
    let files = Files::locate()?;
    #[cfg(windows)]
    return windows::set(&files, opts);
    #[cfg(not(windows))]
    files.change(opts, control)
}
#[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Playback {
    #[default]
    Stopped,
    Starting,
    Playing,
    Paused,
    Waiting(String),
}
impl Playback {
    pub fn active(&self) -> bool {
        !matches!(self, Self::Stopped)
    }
    pub fn description(&self) -> &str {
        match self {
            Self::Stopped => "Saved, player stopped",
            Self::Starting => "Starting player…",
            Self::Playing => "Playing",
            Self::Paused => "Paused for keyboard access",
            Self::Waiting(message) => message,
        }
    }
}
// The status is meaningful only while this exact file is locked. If the
// process dies, a stale “Playing” can never survive the worker's lifetime.
struct Worker {
    _lock: File,
    status: PathBuf,
    state: Playback,
}
impl Worker {
    fn start(path: &Path) -> Result<Self> {
        let lock = crate::open_lock(path)?;
        lock.try_lock()
            .context("Background playback is already active")?;
        let mut worker = Self {
            _lock: lock,
            status: path.with_extension("state"),
            state: Playback::Stopped,
        };
        worker.report(Playback::Starting)?;
        Ok(worker)
    }
    fn report(&mut self, state: Playback) -> Result<()> {
        if state != self.state {
            // Windows file locks are mandatory, so readers use a separate snapshot.
            replace(&self.status, &serde_json::to_vec(&state)?)?;
            self.state = state;
        }
        Ok(())
    }
    fn read(path: &Path) -> Playback {
        let Ok(file) = File::options().read(true).write(true).open(path) else {
            return Playback::Stopped;
        };
        if !matches!(file.try_lock(), Err(std::fs::TryLockError::WouldBlock)) {
            return Playback::Stopped;
        }
        // Releases before 0.4 stored the status inside the lock itself.
        #[cfg(not(windows))]
        if file
            .metadata()
            .is_ok_and(|m| m.len() > 0 && m.len() <= 4096)
            && !path.with_extension("state").exists()
        {
            return serde_json::from_reader(file).unwrap_or(Playback::Starting);
        }
        fs::read(path.with_extension("state"))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Playback::Starting)
    }
}
pub fn status() -> Playback {
    home()
        .map(|h| Worker::read(&h.join("playback/worker.lock")))
        .unwrap_or_default()
}
pub fn resume() -> Result<()> {
    let files = Files::locate()?;
    if files.read()?.is_none() {
        return Ok(());
    }
    let mut worker = Worker::start(&files.prefs.with_file_name("worker.lock"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let quitting = stop.clone();
    ctrlc::set_handler(move || quitting.store(true, Ordering::Release))?;
    let mut error = None;
    while !stop.load(Ordering::Acquire) {
        let Some(opts) = files.read()? else { break };
        let result = stream_default(&files, opts, &stop, &mut worker);
        match result {
            Ok(()) => {
                error = None;
                pause(75)
            }
            Err(e) => {
                let msg = format!("{e:#}");
                if error.as_ref() != Some(&msg) {
                    eprintln!("Playback will retry: {msg}");
                    worker.report(Playback::Waiting(msg.clone()))?;
                    error = Some(msg);
                }
                for _ in 0..30 {
                    if stop.load(Ordering::Acquire) || !files.prefs.exists() {
                        break;
                    }
                    pause(100)
                }
            }
        }
    }
    Ok(())
}
fn stream_default(
    files: &Files,
    opts: Options,
    stop: &AtomicBool,
    worker: &mut Worker,
) -> Result<()> {
    let Some(dev) = Device::background()? else {
        worker.report(Playback::Paused)?;
        return Ok(());
    };
    let saved = dev.read(Block::Settings)?;
    let mut sent = false;
    let mut next_check = Instant::now() + Duration::from_secs(4);
    let mut next_reload = Instant::now();
    let mut player = live::Player::new(opts).context("Unable to start effect")?;
    while !stop.load(Ordering::Acquire) {
        // Yield at a frame boundary. A GUI preview or a profile read must never
        // interleave its HID packets with this frame.
        if dev.foreground_waiting()? {
            worker.report(Playback::Paused)?;
            return Ok(());
        }
        if Instant::now() >= next_reload {
            match files.read()? {
                None => break,
                Some(next) if next != opts => return Ok(()),
                _ => {}
            }
            next_reload = Instant::now() + Duration::from_millis(350);
        }
        if !dev.usb && Instant::now() >= next_check {
            if dev.read(Block::Online)? != [1] {
                bail!("Keyboard asleep")
            }
            next_check = Instant::now() + Duration::from_secs(4);
        }
        player.send(&dev, opts, &[])?;
        sent = true;
        worker.report(Playback::Playing)?;
    }
    if sent {
        live::restore(&dev, &saved)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, sync::atomic::AtomicUsize};

    struct Sandbox(PathBuf);
    impl Sandbox {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!(
                "aula-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn files(&self) -> Files {
            Files {
                prefs: self.0.join("playback/default.json"),
                unit: self.0.join(UNIT),
                lock: self.0.join("playback/change.lock"),
            }
        }
    }
    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn every_default_round_trips_by_name_and_clears() {
        let sandbox = Sandbox::new();
        let files = sandbox.files();
        let calls = RefCell::new(Vec::new());
        let control = |op: &str| {
            calls.borrow_mut().push(op.to_string());
            Ok(())
        };
        for (index, name) in live::NAMES.iter().enumerate() {
            let o = Options {
                index,
                speed: 1.25,
                gain: 0.7,
                color: [1, 125, 243],
                mirror: true,
                smoothing: 0.6,
            };
            files.change(Some(o), control).unwrap();
            assert_eq!(files.read().unwrap(), Some(o));
            let json: serde_json::Value =
                serde_json::from_slice(&fs::read(&files.prefs).unwrap()).unwrap();
            assert_eq!(json["effect"], *name);
            let observed = calls.take();
            if index == 0 {
                assert_eq!(observed, ["daemon-reload", "enable", "start"]);
            } else {
                assert_eq!(observed, ["enable", "start"]);
            }
        }
        files.change(None, control).unwrap();
        assert_eq!(calls.take(), ["stop", "disable", "daemon-reload"]);
        assert_eq!(files.read().unwrap(), None);
        assert!(!files.unit.exists());
        files
            .change(None, |_| panic!("nothing left to stop"))
            .unwrap();
    }

    #[test]
    fn failed_start_preserves_previous_default_and_removes_incomplete_install() {
        let sandbox = Sandbox::new();
        let files = sandbox.files();
        let fail = |op: &str| {
            ensure!(op != "start", "No user session");
            Ok(())
        };
        let o = Options::default();
        assert!(files.change(Some(o), fail).is_err());
        assert!(!files.unit.exists() && !files.prefs.exists());
        files.change(Some(o), |_| Ok(())).unwrap();
        let unit = fs::read(&files.unit).unwrap();
        assert!(
            files
                .change(Some(Options { index: 15, ..o }), fail)
                .is_err()
        );
        assert_eq!(files.read().unwrap(), Some(o));
        assert_eq!(fs::read(&files.unit).unwrap(), unit);
    }

    #[test]
    fn errors_leave_an_unmanaged_service_intact() {
        let sandbox = Sandbox::new();
        let files = sandbox.files();
        fs::write(&files.unit, b"unmanaged").unwrap();
        for value in [None, Some(Options::default())] {
            assert!(
                files
                    .change(value, |_| panic!("must not control an unrelated unit"))
                    .is_err()
            );
        }
        assert_eq!(fs::read(&files.unit).unwrap(), b"unmanaged");
        assert!(!files.prefs.exists());
    }

    #[test]
    fn status_expires_with_worker_and_cannot_be_overwritten_by_a_second_player() {
        let sandbox = Sandbox::new();
        let path = sandbox.0.join("worker.lock");
        let mut player = Worker::start(&path).unwrap();
        player.report(Playback::Waiting("Asleep".into())).unwrap();
        assert_eq!(Worker::read(&path), Playback::Waiting("Asleep".into()));
        player.report(Playback::Playing).unwrap();
        assert!(Worker::start(&path).is_err());
        assert_eq!(Worker::read(&path), Playback::Playing);
        drop(player);
        assert_eq!(Worker::read(&path), Playback::Stopped);
    }

    #[test]
    fn rejects_invalid_defaults_before_installing_player() {
        let sandbox = Sandbox::new();
        let files = sandbox.files();
        let bad = Options {
            index: live::NAMES.len(),
            ..Default::default()
        };
        assert!(
            files
                .change(Some(bad), |_| panic!("no service calls"))
                .is_err()
        );
        assert!(
            serde_json::from_str::<Options>(
                r#"{"effect":"missing","speed":1,"gain":1,"color":[0,0,0]}"#
            )
            .is_err()
        );
        assert!(!files.prefs.exists() && !files.unit.exists());
    }
}
