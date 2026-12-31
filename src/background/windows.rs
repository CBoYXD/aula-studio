//! Per-user, opt-in sign-in playback. Only remove an entry previously created
//! by this installation. A change to the preset does not spawn another worker.
use super::*;
use std::{
    os::windows::process::CommandExt,
    process::{Command, Stdio},
};
use winreg::{
    RegKey,
    enums::{HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE},
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "AulaStudioLighting";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn executable() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let desktop = exe.with_file_name("Aula Studio.exe");
    Ok(
        if desktop.is_file()
            && exe
                .file_name()
                .is_some_and(|s| s.eq_ignore_ascii_case("aula.exe"))
        {
            desktop
        } else {
            exe
        },
    )
}
fn start(args: &[&str]) -> Result<()> {
    let mut process = Command::new(executable()?);
    process
        .creation_flags(CREATE_NO_WINDOW)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Could not start the lighting player")?;
    Ok(())
}
fn registered(key: &RegKey) -> Result<Option<String>> {
    match key.get_value(NAME) {
        Ok(v) => Ok(Some(v)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}
fn register(key: &RegKey, value: Option<&str>) -> Result<()> {
    if let Some(v) = value {
        key.set_value(NAME, &v)?;
    } else if registered(key)?.is_some() {
        key.delete_value(NAME)?;
    }
    Ok(())
}
pub(super) fn set(files: &Files, opts: Option<Options>) -> Result<()> {
    if let Some(v) = opts {
        v.validate()?;
    }
    fs::create_dir_all(files.prefs.parent().unwrap())?;
    let guard = crate::open_lock(&files.lock)?;
    guard
        .try_lock()
        .context("Another lighting change is in progress")?;
    let previous = optional_file(&files.prefs)?;
    let owned_path = files.prefs.with_file_name("startup.txt");
    let owned = optional_file(&owned_path)?;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey_with_flags(RUN, KEY_QUERY_VALUE | KEY_SET_VALUE)?;
    let old = registered(&key)?;
    ensure!(
        old.as_ref()
            .is_none_or(|s| Some(s.as_bytes()) == owned.as_deref()),
        "An unrelated Windows startup entry uses {NAME}"
    );
    let update = (|| -> Result<()> {
        if let Some(o) = opts {
            let exe = executable()?;
            let path = exe.to_str().context("Invalid program path")?;
            let command = format!("\"{path}\" anim resume");
            ensure!(
                command.encode_utf16().count() < 260,
                "Move Aula Studio to a shorter path for sign-in playback"
            );
            replace(&owned_path, command.as_bytes())?;
            register(&key, Some(&command))?;
            replace(&files.prefs, &serde_json::to_vec_pretty(&o)?)?;
            if !status().active() {
                start(&["anim", "resume"])?;
                wait_for(|| status().active(), "The background player did not start")?;
            }
        } else {
            register(&key, None)?;
            restore(&files.prefs, None)?;
            wait_for(|| !status().active(), "The background player did not stop")?;
            restore(&owned_path, None)?;
        }
        Ok(())
    })();
    if let Err(e) = update {
        restore(&files.prefs, previous.as_deref())?;
        restore(&owned_path, owned.as_deref())?;
        register(&key, old.as_deref())?;
        return Err(e);
    }
    Ok(())
}
fn wait_for(check: impl Fn() -> bool, error: &str) -> Result<()> {
    let start = Instant::now();
    while !check() {
        ensure!(start.elapsed() < Duration::from_secs(10), "{error}");
        pause(40);
    }
    Ok(())
}

pub(crate) fn temporary(args: &[&str]) -> Result<()> {
    let marker = home()?.join("temporary-player");
    let lock = crate::open_lock(marker.with_extension("lock"))?;
    lock.try_lock()
        .context("A temporary preview is already running")?;
    ensure!(
        !marker.exists(),
        "A temporary preview is already running. Use aula anim stop first"
    );
    fs::write(&marker, [])?;
    let mut argv: Vec<_> = args.iter().copied().filter(|s| *s != "--daemon").collect();
    argv.push("--temporary-player");
    if let Err(e) = start(&argv) {
        restore(&marker, None)?;
        return Err(e);
    }
    Ok(())
}
pub(crate) fn stop_temporary() -> Result<()> {
    let path = home()?.join("temporary-player");
    ensure!(path.exists(), "No temporary preview");
    restore(&path, None)
}

pub(crate) fn run_temporary(opts: Options, limit: f32) -> Result<()> {
    let marker = home()?.join("temporary-player");
    let guard = crate::open_lock(marker.with_extension("lock"))?;
    guard.lock()?;
    if !marker.exists() {
        return Ok(());
    }
    let stop = Arc::new(AtomicBool::new(false));
    let done = stop.clone();
    let watch = marker.clone();
    let watcher = std::thread::spawn(move || {
        while !done.load(Ordering::Acquire) && watch.exists() {
            pause(80)
        }
        done.store(true, Ordering::Release);
    });
    let result = live::play(opts, stop.clone(), Arc::default(), limit);
    stop.store(true, Ordering::Release);
    let _ = watcher.join();
    restore(&marker, None)?;
    result
}
