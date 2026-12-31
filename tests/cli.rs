//! Exercise the released CLI format with private storage and no HID access.
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static INDEX: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "aula-cli-{}-{}",
            std::process::id(),
            INDEX.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str], success: bool) -> String {
        let response = Command::new(env!("CARGO_BIN_EXE_aula"))
            .env("HOME", &self.0)
            .env("APPDATA", &self.0)
            .env("XDG_CONFIG_HOME", &self.0)
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            response.status.success(),
            success,
            "{args:?} produced {response:?}"
        );
        String::from_utf8(response.stdout)
            .unwrap()
            .replace("\r\n", "\n")
    }
}
impl Drop for Home {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn json_library_round_trips_with_no_overwrites() {
    let home = Home::new();
    for (kind, json) in [
        ("preset", include_str!("../examples/blue-scanner.json")),
        ("macro", include_str!("../examples/select-and-copy.json")),
    ] {
        fs::write(home.0.join("in.json"), json).unwrap();
        home.run(&[kind, "check", "in.json"], true);
        for reserved in [
            "Previous",
            "original",
            "EXTENDED",
            "../outside",
            "CON",
            "ending ",
        ] {
            home.run(&[kind, "import", "in.json", reserved], false);
        }
        home.run(&[kind, "import", "in.json", "My setup"], true);
        home.run(&[kind, "import", "in.json", "My setup"], false);
        assert_eq!(home.run(&[kind, "list"], true), "My setup\n");
        let out = format!("{kind}.json");
        home.run(&[kind, "export", "My setup", &out], true);
        home.run(&[kind, "export", "My setup", &out], false);
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&fs::read(home.0.join(out)).unwrap())
                .unwrap(),
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
    }
    home.run(&["macro", "check", "preset.json"], false);
    home.run(&["preset", "check", "macro.json"], false);
    home.run(&["anim", "start", "--preset", "Missing"], false);
}
#[test]
fn original_profile_format_and_invalid_lengths_are_distinct() {
    let home = Home::new();
    let mut data = [504, 504, 490, 378, 128].map(|n| vec![0u8; n]);
    data[4][126..].copy_from_slice(&[90, 165]);
    let write = |data: &[Vec<u8>; 5]| {
        fs::write(
            home.0.join("p.json"),
            serde_json::json!({"data":data}).to_string(),
        )
        .unwrap()
    };
    write(&data);
    home.run(&["profile", "check", "p.json"], true);
    home.run(&["profile", "import", "p.json", "Studio"], true);
    home.run(&["profile", "export", "Studio", "q.json"], true);
    home.run(&["profile", "check", "q.json"], true);
    data[0].pop();
    write(&data);
    home.run(&["profile", "check", "p.json"], false);
    fs::write(home.0.join("p.json"), vec![b' '; 1024 * 1024 + 1]).unwrap();
    home.run(&["profile", "import", "p.json", "Large"], false);
    assert_eq!(home.run(&["profile", "list"], true), "Studio\n");
}
#[test]
fn licenses_are_available_offline_from_a_standalone_binary() {
    let home = Home::new();
    let output = home.run(&["licenses"], true);
    assert_eq!(home.run(&["--licenses"], true), output);
    for document in [
        include_str!("../LICENSE"),
        include_str!("../licenses/aula-f75-MIT.txt"),
        include_str!("../licenses/f75-protocol-MIT.txt"),
        include_str!("../licenses/THIRD_PARTY.txt"),
        include_str!("../licenses/SUPPLEMENTAL-NOTICES.txt"),
    ] {
        assert!(!document.is_empty());
        assert!(output.contains(&document.replace("\r\n", "\n")));
    }
    assert_eq!(std::fs::read_dir(&home.0).unwrap().count(), 0);
}
#[test]
fn command_lists_work_without_hardware() {
    let home = Home::new();
    assert_eq!(
        home.run(&["--version"], true).trim(),
        format!("Aula Studio {}", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(home.run(&["effect", "list"], true).lines().count(), 20);
    assert_eq!(home.run(&["anim", "list"], true).lines().count(), 28);
    assert!(
        home.run(&["keys", "types"], true)
            .lines()
            .any(|s| s == "Right Ctrl")
    );
    assert_eq!(
        home.run(&["anim", "default"], true).trim(),
        "Onboard lighting"
    );
}
