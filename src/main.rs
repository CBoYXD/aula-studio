#![cfg_attr(all(windows, feature = "windows-gui"), windows_subsystem = "windows")]
mod audio;
mod background;
mod device;
mod layout;
mod library;
mod macros;
mod model;
mod notices;
use anyhow::{Context, Result, ensure};
use device::{Block::*, Device};
use library::Kind;
use model::*;
fn open_lock(path: impl AsRef<std::path::Path>) -> std::io::Result<std::fs::File> {
    std::fs::File::options()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)
}
fn home() -> Result<std::path::PathBuf> {
    #[cfg(windows)]
    let path = std::path::PathBuf::from(std::env::var_os("APPDATA").context("Missing APPDATA")?)
        .join("Aula Studio");
    #[cfg(not(windows))]
    let path = std::path::PathBuf::from(std::env::var_os("HOME").context("Missing home")?)
        .join(".config/aula-studio");
    std::fs::create_dir_all(&path)?;
    Ok(path)
}
mod gui;
mod live;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    match a.as_slice() {
        [] => return gui::run(),
        ["--help"] | ["help"] => {
            println!("{}", include_str!("../commands.txt"));
            return Ok(());
        }
        ["licenses"] | ["--licenses"] => {
            return match notices::write_all(std::io::stdout().lock()) {
                Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
                result => result.map_err(Into::into),
            };
        }
        ["macro", "check", filename] => {
            let seq = macros::Sequence::load(filename)?;
            println!(
                "{} steps · {} ms · {} bytes",
                seq.steps.len(),
                seq.duration(),
                seq.encode()?.len() + 4
            );
            return Ok(());
        }
        [
            domain @ ("profile" | "macro" | "preset"),
            operation @ ("list" | "check" | "import" | "export"),
            rest @ ..,
        ] => {
            let kind = match *domain {
                "profile" => Kind::Keyboard,
                "preset" => Kind::Effect,
                _ => Kind::Macro,
            };
            match (*operation, rest) {
                ("list", []) => {
                    for name in kind.entries()? {
                        println!("{name}");
                    }
                }
                ("check", [input]) => {
                    kind.read(input.as_ref())?;
                    println!("Valid {domain}");
                }
                ("import", [input, name]) => {
                    kind.save_new(name, &kind.read(input.as_ref())?)?;
                    println!("Imported {name}");
                }
                ("export", [name, dest]) => {
                    kind.read(&kind.file(name)?)?.export(dest.as_ref())?;
                    println!("Exported {name}");
                }
                _ => anyhow::bail!("See aula --help for file commands"),
            }
            return Ok(());
        }
        ["keys", "types"] => {
            for (n, _) in layout::actions() {
                println!("{n}")
            }
            return Ok(());
        }
        ["audio", "list"] => return audio::list(),
        ["--version"] | ["-V"] => {
            println!("Aula Studio {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ["effect", "list"] => {
            for (_, name) in EFFECTS {
                println!("{name}")
            }
            return Ok(());
        }
        ["anim", "list"] => {
            for name in live::NAMES {
                println!("{name}")
            }
            return Ok(());
        }
        ["anim", "default"] => {
            if let Some(o) = background::current()? {
                println!(
                    "{} · speed {} · intensity {} · {}",
                    o.name(),
                    o.speed,
                    o.gain,
                    background::status().description()
                )
            } else {
                println!("Onboard lighting")
            }
            return Ok(());
        }
        ["anim", "clear"] => return background::set(None),
        ["anim", "resume"] => return background::resume(),
        #[cfg(windows)]
        ["anim", "stop"] => return background::windows::stop_temporary(),
        #[cfg(not(windows))]
        ["anim", "stop"] => {
            ensure!(
                std::process::Command::new("systemctl")
                    .args(["--user", "stop", "aula-live.service"])
                    .status()?
                    .success(),
                "No background animation"
            );
            return Ok(());
        }
        ["anim", action @ ("start" | "default"), name, rest @ ..] => {
            let (mut opts, rest) = if *name == "--preset" {
                let (preset, rest) = rest.split_first().context("Choose a preset name")?;
                let file = Kind::Effect.file(preset)?;
                (read_json::<live::Options>(file)?.validate()?, rest)
            } else {
                let index = live::NAMES
                    .iter()
                    .position(|s| s.eq_ignore_ascii_case(name))
                    .context("Unknown animation")?;
                (
                    live::Options {
                        index,
                        ..Default::default()
                    },
                    rest,
                )
            };
            let mut duration = None;
            let mut daemon = false;
            #[cfg(windows)]
            let mut temporary = false;
            let mut flags = rest.iter();
            while let Some(flag) = flags.next() {
                #[cfg(windows)]
                if *flag == "--temporary-player" && *action == "start" {
                    temporary = true;
                    continue;
                }
                if *flag == "--mirror" {
                    opts.mirror = true;
                    continue;
                }
                if *flag == "--daemon" {
                    daemon = true;
                    continue;
                }
                let value = flags
                    .next()
                    .with_context(|| format!("Missing value for {flag}"))?;
                match *flag {
                    "--smoothing" => opts.smoothing = value.parse()?,
                    "--speed" => opts.speed = value.parse()?,
                    "--brightness" => opts.gain = value.parse()?,
                    "--time" => {
                        let seconds: f32 = value.parse()?;
                        ensure!(seconds.is_finite() && seconds >= 0., "Invalid duration");
                        duration = Some(seconds);
                    }
                    "--color" => {
                        let hex = value.trim_start_matches('#');
                        ensure!(
                            hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()),
                            "Use RRGGBB"
                        );
                        opts.color
                            .copy_from_slice(&u32::from_str_radix(hex, 16)?.to_be_bytes()[1..]);
                    }
                    _ => anyhow::bail!("Unknown animation option {flag}"),
                }
            }
            opts.validate()?;
            if *action == "default" {
                ensure!(
                    duration.is_none() && !daemon,
                    "A default runs until cleared"
                );
                return background::set(Some(opts));
            }
            #[cfg(windows)]
            if temporary {
                return background::windows::run_temporary(opts, duration.unwrap_or_default());
            }
            #[cfg(windows)]
            if daemon {
                return background::windows::temporary(&a);
            }
            #[cfg(not(windows))]
            if daemon {
                let status = std::process::Command::new("systemd-run")
                    .args(["--user", "--collect", "--unit=aula-live"])
                    .arg(std::env::current_exe()?)
                    .args(a.iter().filter(|s| **s != "--daemon"))
                    .status()?;
                ensure!(status.success(), "Could not start background animation");
                return Ok(());
            }
            let stop = Arc::new(AtomicBool::new(false));
            let end = stop.clone();
            ctrlc::set_handler(move || end.store(true, Ordering::Relaxed))?;
            return live::play(
                opts,
                stop,
                Arc::new(Mutex::new(vec![])),
                duration.unwrap_or(0.),
            );
        }
        ["anim", ..] => anyhow::bail!("See aula --help for animation commands"),
        _ => (),
    }
    let d = Device::open()?;
    if a == ["doctor"] {
        println!("AULA F75 · {}", if d.usb { "USB" } else { "2.4 GHz" });
        for block in [Settings, Keys, Fn, Fn2, Tap, Palette, Colors, Battery] {
            match d.read(block) {
                Ok(b) => println!("{block:?}  OK ({} bytes)", b.len()),
                Err(e) => println!("{block:?}  unavailable ({e})"),
            }
        }
        match d.macro_bank() {
            Ok(bank) => println!(
                "Macro memory  OK ({} slots, {} bytes)",
                bank.len(),
                bank.used()
            ),
            Err(e) => println!("Macro memory  unavailable ({e})"),
        }
        return Ok(());
    }
    if matches!(
        a.as_slice(),
        ["status"] | ["battery"] | ["sleep"] | ["sleep", "get"]
    ) {
        let s = d.read(Settings)?;
        println!(
            "AULA F75  |  {}  |  {}%  |  Sleep {}  |  Debounce {} ms  |  {}",
            if d.usb { "USB" } else { "2.4 GHz" },
            d.read(Battery)?[0],
            if s[24] == 0 {
                "off".to_string()
            } else {
                format!("{}s", s[24] as u16 * 30)
            },
            s[3],
            EFFECTS
                .iter()
                .find(|v| v.0 == s[10])
                .map_or("Other", |v| v.1)
        );
        return Ok(());
    }
    let old = Profile::fetch(&d)?;
    let mut p = old.clone();
    let key = |name: &str| {
        layout::KEYS
            .iter()
            .find(|k| layout::physical(k.0).eq_ignore_ascii_case(name))
            .map(|k| k.0)
            .context("Unknown key")
    };
    let layer = |args: &[&str]| -> Result<usize> {
        let l = match args {
            [] => 0,
            [s] => layer_index(s)?,
            _ => anyhow::bail!("Choose a single layer"),
        };
        ensure!(old.available(l), "Layer unavailable on this connection");
        Ok(l)
    };
    match a.as_slice() {
        ["debounce", n] => {
            let ms = n.parse::<u8>()?;
            ensure!((1..=5).contains(&ms), "Choose 1 to 5 ms");
            p.data[4][3] = ms;
        }
        ["macro", "assign", filename, k, rest @ ..] => {
            p.assign_macro(layer(rest)?, key(k)?, &macros::Sequence::load(filename)?)?;
        }
        ["sleep", n] | ["sleep", "set", n] => {
            let seconds = if *n == "never" { 0 } else { n.parse()? };
            ensure!(TIMES.contains(&seconds), "Choose {TIMES:?} seconds");
            p.data[4][24] = (seconds / 30) as u8
        }
        ["profile", "diff", n] => {
            p.stage(&Profile::load(n)?)?;
            let changes = p.differences(&old);
            if changes.is_empty() {
                println!("No changes");
            }
            for line in changes {
                println!("{line}");
            }
            return Ok(());
        }
        ["backup", n] => {
            ensure!(
                !path(n)?.exists() && !reserved(n),
                "Choose a new profile name"
            );
            return p.save(n);
        }
        ["restore", n] => p.stage(&Profile::load(n)?)?,
        ["restore"] => p.stage(&Profile::load("Original")?)?,
        ["keys", "show", rest @ ..] => {
            let l = layer(rest)?;
            for &(i, ..) in layout::KEYS {
                println!("{:12} {}", layout::physical(i), p.key_label(l, i))
            }
            return Ok(());
        }
        ["keys", "reset-layer", rest @ ..] => {
            let l = layer(rest)?;
            p.copy_layer(l, &Profile::baseline(l)?)?;
        }
        ["keys", "reset-key", k, rest @ ..] => {
            let l = layer(rest)?;
            let i = key(k)?;
            p.copy_key(l, i, &Profile::baseline(l)?)?;
        }
        ["keys", "set", k, v, rest @ ..] => {
            let i = key(k)?;
            ensure!(i != 53, "Fn is reserved");
            p.bind(layer(rest)?, i, layout::parse(v)?)
        }
        ["color", hex, rest @ ..] => {
            let v = hex.trim_start_matches('#');
            ensure!(v.len() == 6, "Use RRGGBB");
            let c = u32::from_str_radix(v, 16)?.to_be_bytes();
            let c = [c[1], c[2], c[3]];
            if rest.is_empty() {
                for &(i, ..) in layout::KEYS {
                    p.paint(i, c)
                }
            } else {
                for k in rest {
                    p.paint(key(k)?, c)
                }
            }
        }
        ["effect", "set", name, rest @ ..] => {
            let mode = EFFECTS
                .iter()
                .find(|e| e.1.eq_ignore_ascii_case(name))
                .context("Unknown effect")?
                .0;
            p.effect(mode);
            for pair in rest.chunks(2) {
                let arg = pair.get(1).context("Missing value")?;
                if pair[0] == "--color" {
                    ensure!(has_palette(mode), "Effect has no palette");
                    let slot = p.slot() + 1;
                    let index = p.data[4][slot] & 15;
                    ensure!(index < 7, "Choose --color-index 0 through 6 first");
                    let x = arg.trim_start_matches('#');
                    ensure!(x.len() == 6, "Use RRGGBB");
                    let start = mode as usize * 21 + index as usize * 3;
                    p.data[2][start..start + 3]
                        .copy_from_slice(&u32::from_str_radix(x, 16)?.to_be_bytes()[1..]);
                    continue;
                }
                let v: u8 = arg.parse()?;
                let i = p.slot();
                match pair[0] {
                    "--brightness" if mode != 0 && v <= 9 => p.data[4][i] = v,
                    "--speed" if matches!(mode, 2..=18) && v <= 4 => {
                        p.data[4][i + 1] = v * 16 + (p.data[4][i + 1] & 15)
                    }
                    "--color-index" if has_palette(mode) && v <= 7 => {
                        p.data[4][i + 1] = (p.data[4][i + 1] & 240) + v
                    }
                    _ => anyhow::bail!("Invalid effect parameter"),
                }
            }
        }
        _ => anyhow::bail!("Run aula --help"),
    }
    p.commit(&d, &old)?;
    println!("Verified");
    Ok(())
}
