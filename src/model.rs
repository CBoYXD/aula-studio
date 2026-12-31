use crate::{
    device::{
        Block::{self, *},
        Device,
    },
    home,
    macros::{Bank, MAX_SLOTS, Sequence},
};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
// Reads and verified writes share this small boundary so transaction tests
// can simulate a disappearing receiver without opening a real HID device.
trait ProfileIo {
    fn read(&self, block: Block) -> Result<Vec<u8>>;
    fn write(&self, block: Block, value: &[u8]) -> Result<()>;
    fn macro_bank(&self) -> Result<Bank>;
    fn write_bank(&self, bank: &Bank) -> Result<()>;
}
impl ProfileIo for Device {
    fn read(&self, b: Block) -> Result<Vec<u8>> {
        Device::read(self, b)
    }
    fn write(&self, b: Block, v: &[u8]) -> Result<()> {
        Device::write(self, b, v)
    }
    fn macro_bank(&self) -> Result<Bank> {
        Device::macro_bank(self)
    }
    fn write_bank(&self, bank: &Bank) -> Result<()> {
        Device::write_bank(self, bank)
    }
}
pub const TIMES: [u16; 10] = [0, 60, 90, 120, 180, 240, 300, 600, 900, 1200];
pub const EFFECTS: &[(u8, &str)] = &[
    (0, "Off"),
    (1, "Static"),
    (2, "Breathing"),
    (3, "Rainbow"),
    (4, "Flash away"),
    (5, "Raindrops"),
    (6, "Rainbow wheel"),
    (7, "Ripples"),
    (8, "Stars"),
    (9, "Shadow fade"),
    (10, "Snake"),
    (11, "Neon stream"),
    (12, "Reactive"),
    (13, "Sine wave"),
    (14, "Scanning"),
    (15, "Windmill"),
    (16, "Waterfall"),
    (17, "Blossom"),
    (18, "Storm"),
    (21, "Custom"),
];
pub fn has_palette(mode: u8) -> bool {
    matches!(mode, 1 | 2 | 4..=14 | 18)
}
pub const LAYERS: [&str; 4] = ["Default", "FN1", "FN2", "Tap"];
pub const LAYER_BLOCKS: [Block; 4] = [Keys, Fn, Fn2, Tap];
pub fn layer_index(name: &str) -> Result<usize> {
    if name.eq_ignore_ascii_case("fn") {
        return Ok(1);
    }
    LAYERS
        .iter()
        .position(|s| s.eq_ignore_ascii_case(name))
        .context("Choose Default, FN1, FN2 or Tap")
}
pub const BLOCKS: [Block; 5] = [Keys, Fn, Palette, Colors, Settings];
#[derive(PartialEq, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    pub data: [Vec<u8>; 5],
    #[serde(default)]
    pub extra: [Vec<u8>; 2],
    #[serde(default)]
    pub macros: Option<Bank>,
}
impl Profile {
    pub fn fetch(d: &Device) -> Result<Self> {
        let mut p = Self::default();
        for (i, b) in BLOCKS.iter().enumerate() {
            p.data[i] = d.read(*b).with_context(|| format!("Cannot read {b:?}"))?
        }
        for (slot, b) in p.extra.iter_mut().zip([Fn2, Tap]) {
            if let Ok(bytes) = d.read(b)
                && bytes != p.data[0]
                && (bytes != p.data[1] || bytes.iter().all(|v| *v == 0))
            {
                *slot = bytes;
            }
        }
        // A device without working macro reads is still usable for lighting.
        p.macros = d.macro_bank().ok();
        p.valid()?;
        if !path("Original")?.exists() {
            p.save("Original")?;
        }
        // Keep pre-0.4 snapshots immutable. Capture any newly supported
        // layers before their first edit in a separate local baseline.
        if !path("Extended")?.exists()
            && p.extra.iter().all(|l| !l.is_empty())
            && p.macros.is_some()
        {
            p.save("Extended")?;
        }
        Ok(p)
    }
    pub fn valid(&self) -> Result<()> {
        ensure!(
            self.data.each_ref().map(Vec::len) == [504, 504, 490, 378, 128]
                && self.data[4].ends_with(&[90, 165]),
            "Invalid F75 profile"
        );
        ensure!(
            self.extra.iter().all(|l| l.is_empty() || l.len() == 504),
            "Invalid additional layer length"
        );
        if let Some(bank) = &self.macros {
            bank.encode()?;
        }
        Ok(())
    }
    pub fn save(&self, n: &str) -> Result<()> {
        self.valid()?;
        let file = path(n)?;
        let temp = file.with_extension("tmp");
        std::fs::write(&temp, serde_json::to_vec(self)?)?;
        std::fs::rename(temp, file)?;
        Ok(())
    }
    pub fn load(n: &str) -> Result<Self> {
        Self::from_file(path(n)?)
    }
    pub fn baseline(layer: usize) -> Result<Self> {
        let mut p = Self::load("Original")?;
        if !p.available(layer) {
            p = Self::load("Extended")?;
        }
        ensure!(p.available(layer), "No backup for this layer");
        Ok(p)
    }
    pub fn from_file(file: impl AsRef<std::path::Path>) -> Result<Self> {
        let p: Self = read_json(file)?;
        p.valid()?;
        Ok(p)
    }
    pub fn stage(&mut self, other: &Self) -> Result<()> {
        self.valid()?;
        other.valid()?;
        let mut next = self.clone();
        for layer in 0..4 {
            if other.available(layer) {
                next.copy_layer(layer, other)?;
            }
        }
        for i in [2, 3] {
            next.data[i].clone_from(&other.data[i])
        }
        let settings = &other.data[4];
        if (1..=5).contains(&settings[3]) {
            next.data[4][3] = settings[3]
        }
        ensure!(
            EFFECTS.iter().any(|(id, _)| *id == settings[10]) && settings[9] <= 1,
            "Unsupported lighting mode"
        );
        ensure!(
            TIMES.contains(&(settings[24] as u16 * 30)),
            "Unsupported sleep timer"
        );
        for pair in settings[58..96].chunks_exact(2) {
            ensure!(
                pair[0] <= 9 && pair[1] >> 4 <= 4 && pair[1] & 15 <= 7,
                "Invalid lighting settings"
            );
        }
        for i in [9, 10, 24].into_iter().chain(58..96) {
            next.data[4][i] = settings[i]
        }
        *self = next;
        Ok(())
    }
    pub fn differences(&self, old: &Self) -> Vec<String> {
        let mut changes = Vec::new();
        for (index, what, unit) in [(24, "Sleep", "s"), (3, "Debounce", " ms")] {
            let n = |p: &Profile| match (index, p.data[4][index]) {
                (24, 0) => "Never".to_string(),
                (24, v) => format!("{}{unit}", v as u16 * 30),
                (_, v) => format!("{v}{unit}"),
            };
            if n(self) != n(old) {
                changes.push(format!("{what}   {} → {}", n(old), n(self)));
            }
        }
        if self.mode() != old.mode() {
            let label = |p: &Profile| {
                EFFECTS
                    .iter()
                    .find(|(id, _)| *id == p.mode())
                    .map_or("Other", |v| v.1)
            };
            changes.push(format!("Lighting   {} → {}", label(old), label(self)));
        }
        if self.data[2] != old.data[2] || self.data[4][58..96] != old.data[4][58..96] {
            changes.push("Onboard palette or effect settings changed".into());
        }
        if self.data[3] != old.data[3] {
            let count = (0..126).filter(|&i| self.rgb(i) != old.rgb(i)).count();
            changes.push(format!("Custom colors   {count} changed"));
        }
        if self.macros != old.macros {
            changes.push("Macro memory changed".into());
        }
        for (layer, name) in LAYERS.iter().enumerate() {
            if !self.available(layer) || !old.available(layer) {
                continue;
            }
            for &(key, ..) in crate::layout::KEYS {
                if self.key(layer, key) != old.key(layer, key) {
                    let physical = crate::layout::physical(key);
                    changes.push(format!(
                        "{name}  ·  {physical}   {} → {}",
                        old.key_label(layer, key),
                        self.key_label(layer, key)
                    ));
                }
            }
        }
        changes
    }
    pub fn commit(&self, d: &Device, old: &Self) -> Result<()> {
        self.commit_to(d, old, || old.save("Previous"))
    }
    fn commit_to(
        &self,
        d: &impl ProfileIo,
        old: &Self,
        backup: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        self.valid()?;
        old.valid()?;
        let mut dirty = Vec::new();
        for (layer, block) in LAYER_BLOCKS.iter().enumerate() {
            if self.layer(layer) != old.layer(layer) {
                ensure!(
                    self.available(layer) && old.available(layer),
                    "Layer was not read"
                );
                ensure!(self.key(layer, 53) == old.key(layer, 53), "Fn is reserved");
                dirty.push((*block, old.layer(layer), self.layer(layer)));
            }
        }
        for (i, block) in BLOCKS.iter().enumerate().skip(2) {
            if self.data[i] != old.data[i] {
                dirty.push((*block, old.data[i].as_slice(), self.data[i].as_slice()))
            }
        }
        if dirty.is_empty() && old.macros == self.macros {
            return Ok(());
        }
        for &(b, before, _) in &dirty {
            ensure!(
                d.read(b)? == before,
                "Settings changed. Refresh before writing"
            )
        }
        let changing_bank = old.macros != self.macros;
        if changing_bank || self.has_new_macro_bindings(old) {
            let bank = self.macros.as_ref().context("Cannot verify macro memory")?;
            self.check_bindings(bank)?;
            let previous = old
                .macros
                .as_ref()
                .context("Missing original macro memory")?;
            for (layer, &block) in LAYER_BLOCKS.iter().enumerate() {
                ensure!(
                    self.available(layer) && old.available(layer),
                    "Read all layers before changing macros"
                );
                if self.layer(layer) == old.layer(layer) {
                    ensure!(
                        d.read(block)? == old.layer(layer),
                        "Key bindings changed. Refresh before applying"
                    );
                }
                for slot in old.layer(layer).chunks_exact(4).filter(|slot| slot[0] == 3) {
                    ensure!(
                        bank.unchanged(previous, slot[3]),
                        "Apply and refresh before reusing a previously bound macro slot"
                    );
                }
            }
            ensure!(
                old.macros.as_ref() == Some(&d.macro_bank()?),
                "Macro memory changed. Refresh before applying"
            );
        }
        backup()?;
        // Never activate a new binding until the matching table was verified.
        if changing_bank {
            d.write_bank(self.macros.as_ref().context("Missing macro bank")?)?;
        }
        for (b, _, after) in dirty {
            d.write(b, after)?
        }
        Ok(())
    }
    fn has_new_macro_bindings(&self, old: &Self) -> bool {
        (0..4).any(|i| {
            self.layer(i)
                .chunks_exact(4)
                .zip(old.layer(i).chunks_exact(4))
                .any(|(a, b)| a[0] == 3 && a != b)
        })
    }
    fn check_bindings(&self, bank: &Bank) -> Result<[bool; MAX_SLOTS]> {
        let mut used = [false; MAX_SLOTS];
        for layer in 0..4 {
            for slot in self.layer(layer).chunks_exact(4).filter(|r| r[0] == 3) {
                let index = slot[3] as usize;
                ensure!(index < bank.len(), "Key refers to a missing macro");
                used[index] = true;
            }
        }
        Ok(used)
    }
    pub fn assign_macro(&mut self, layer: usize, key: usize, seq: &Sequence) -> Result<()> {
        ensure!(
            key != 53 && crate::layout::KEYS.iter().any(|k| k.0 == key),
            "Select a programmable key"
        );
        ensure!(
            layer < 4 && (0..4).all(|i| self.available(i)),
            "Refresh all four keyboard layers first"
        );
        let mut bank = self
            .macros
            .clone()
            .context("Macro memory unavailable. Refresh or connect via USB")?;
        let used = self.check_bindings(&bank)?;
        let slot = bank.insert(seq, &used)?;
        self.bind(layer, key, seq.binding(slot));
        self.macros = Some(bank);
        Ok(())
    }
    pub fn layer(&self, i: usize) -> &[u8] {
        if i < 2 {
            &self.data[i]
        } else {
            &self.extra[i - 2]
        }
    }
    pub fn available(&self, layer: usize) -> bool {
        layer < 4 && self.layer(layer).len() == 504
    }
    pub fn copy_layer(&mut self, layer: usize, source: &Self) -> Result<()> {
        let mut next = self.clone();
        for &(i, ..) in crate::layout::KEYS {
            next.copy_key(layer, i, source)?;
        }
        *self = next;
        Ok(())
    }
    pub fn copy_key(&mut self, layer: usize, key: usize, source: &Self) -> Result<()> {
        ensure!(
            self.available(layer) && source.available(layer),
            "Layer unavailable. Refresh the keyboard"
        );
        if key == 53 {
            return Ok(());
        }
        let code = source.key(layer, key);
        if code >> 24 == 3 {
            let bank = source
                .macros
                .as_ref()
                .context("This profile has a macro binding without macro data")?;
            if code == self.key(layer, key)
                && self
                    .macros
                    .as_ref()
                    .is_some_and(|b| b.unchanged(bank, code as u8))
            {
                return Ok(());
            }
            // Resolve by contents, never by another keyboard's slot number.
            self.assign_macro(layer, key, &bank.sequence(code)?)?;
        } else if code != self.key(layer, key) {
            let [kind, _, page, usage] = code.to_be_bytes();
            ensure!(
                match kind {
                    0 => page == 0 && (usage == 0 || (4..=0x73).contains(&usage)),
                    1 | 2 | 7 | 8 | 13 =>
                        crate::layout::actions().any(|(_, value)| value == code)
                            || matches!(code, 0x07000000..=0x0700001f | 0x08000001 | 0x08020000),
                    _ => false,
                },
                "Unsupported assignment {code:08X}"
            );
            self.bind(layer, key, code);
        }
        Ok(())
    }
    pub fn key_label(&self, layer: usize, i: usize) -> String {
        let code = self.key(layer, i);
        if code >> 24 == 3
            && let Some(name) = self.macros.as_ref().and_then(|b| b.name(code as u8))
        {
            return format!("Macro · {name}");
        }
        crate::layout::name(code)
    }
    pub fn mode(&self) -> u8 {
        self.data[4][10]
    }
    pub fn effect(&mut self, n: u8) {
        self.data[4][9] = (n == 21) as u8;
        self.data[4][10] = n
    }
    pub fn slot(&self) -> usize {
        58 + 2 * usize::from(if self.mode() == 21 {
            18
        } else {
            self.mode().saturating_sub(1).min(17)
        })
    }
    pub fn rgb(&self, i: usize) -> [u8; 3] {
        [0, 1, 2].map(|j| self.data[3][126 * j + i])
    }
    pub fn freeze(&mut self, frame: &[[u8; 3]; 126]) {
        for &(key, ..) in crate::layout::KEYS {
            self.paint(key, frame[key]);
        }
    }
    pub fn paint(&mut self, i: usize, c: [u8; 3]) {
        self.effect(21);
        for (j, value) in c.into_iter().enumerate() {
            self.data[3][126 * j + i] = value
        }
    }
    pub fn key(&self, layer: usize, i: usize) -> u32 {
        u32::from_be_bytes(self.layer(layer)[4 * i..4 * i + 4].try_into().unwrap())
    }
    pub fn bind(&mut self, layer: usize, i: usize, n: u32) {
        if i != 53 {
            let matrix = if layer < 2 {
                &mut self.data[layer]
            } else {
                &mut self.extra[layer - 2]
            };
            matrix[4 * i..4 * i + 4].copy_from_slice(&n.to_be_bytes())
        }
    }
}
pub fn reserved(n: &str) -> bool {
    ["Original", "Previous", "Extended"]
        .iter()
        .any(|s| s.eq_ignore_ascii_case(n.trim()))
}
pub fn read_json<T: serde::de::DeserializeOwned>(file: impl AsRef<std::path::Path>) -> Result<T> {
    use std::io::Read;
    let mut bytes = Vec::new();
    let file = std::fs::File::open(file)?;
    ensure!(file.metadata()?.is_file(), "Select a regular JSON file");
    file.take(1024 * 1024 + 1).read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 1024 * 1024, "File exceeds 1 MiB");
    Ok(serde_json::from_slice(&bytes)?)
}
pub fn export_new(file: impl AsRef<std::path::Path>, value: &impl Serialize) -> Result<()> {
    use std::io::Write;
    let bytes = serde_json::to_vec_pretty(value)?;
    let mut out = std::fs::File::create_new(file).context("Choose a new file name")?;
    out.write_all(&bytes)?;
    Ok(())
}
pub fn path(n: &str) -> Result<std::path::PathBuf> {
    ensure!(
        !n.is_empty()
            && n.trim() == n
            && !matches!(
                n.to_ascii_uppercase().as_str(),
                "CON"
                    | "PRN"
                    | "AUX"
                    | "NUL"
                    | "COM1"
                    | "COM2"
                    | "COM3"
                    | "COM4"
                    | "COM5"
                    | "COM6"
                    | "COM7"
                    | "COM8"
                    | "COM9"
                    | "LPT1"
                    | "LPT2"
                    | "LPT3"
                    | "LPT4"
                    | "LPT5"
                    | "LPT6"
                    | "LPT7"
                    | "LPT8"
                    | "LPT9"
            )
            && n.len() < 64
            && n.chars().all(|c| c.is_alphanumeric() || " -_".contains(c)),
        "Use a short profile name without punctuation"
    );
    Ok(home()?.join(format!("{n}.json")))
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Profile {
        let mut p = Profile {
            data: [504, 504, 490, 378, 128].map(|s| vec![0; s]),
            ..Default::default()
        };
        p.data[4][126..].copy_from_slice(&[90, 165]);
        p
    }
    fn extended() -> Profile {
        let mut p = fixture();
        p.extra = [vec![0; 504], vec![0; 504]];
        p.macros = Some(Bank::default());
        p
    }
    fn sequence(name: &str) -> Sequence {
        Sequence {
            name: name.into(),
            steps: vec![crate::macros::Step::default()],
            ..Default::default()
        }
    }
    struct Mock {
        live: Profile,
        writes: std::cell::RefCell<Vec<String>>,
        fail_bank: bool,
    }
    impl Mock {
        fn new(live: Profile) -> Self {
            Self {
                live,
                writes: Default::default(),
                fail_bank: false,
            }
        }
        fn backup(&self) -> Result<()> {
            self.writes.borrow_mut().push("Backup".into());
            Ok(())
        }
    }
    impl ProfileIo for Mock {
        fn read(&self, block: Block) -> Result<Vec<u8>> {
            if let Some(layer) = LAYER_BLOCKS.iter().position(|&b| b == block) {
                return Ok(self.live.layer(layer).to_vec());
            }
            Ok(self.live.data[BLOCKS.iter().position(|&b| b == block).unwrap()].clone())
        }
        fn write(&self, block: Block, _: &[u8]) -> Result<()> {
            self.writes.borrow_mut().push(format!("{block:?}"));
            Ok(())
        }
        fn macro_bank(&self) -> Result<Bank> {
            self.live.macros.clone().context("Missing table")
        }
        fn write_bank(&self, _: &Bank) -> Result<()> {
            self.writes.borrow_mut().push("Bank".into());
            ensure!(!self.fail_bank, "Verification failed");
            Ok(())
        }
    }
    #[test]
    fn macro_transaction_checks_every_layer_and_verifies_table_before_bindings() {
        let initial = extended();
        let mut draft = initial.clone();
        draft.assign_macro(3, 9, &sequence("A")).unwrap();
        let mut device = Mock::new(initial.clone());
        draft
            .commit_to(&device, &initial, || device.backup())
            .unwrap();
        assert_eq!(*device.writes.borrow(), ["Backup", "Bank", "Tap"]);
        device.writes.borrow_mut().clear();
        device.fail_bank = true;
        assert!(
            draft
                .commit_to(&device, &initial, || device.backup())
                .is_err()
        );
        assert_eq!(*device.writes.borrow(), ["Backup", "Bank"]);
        for l in 0..4 {
            let mut device = Mock::new(initial.clone());
            device.live.bind(l, 9, 15);
            assert!(
                draft
                    .commit_to(&device, &initial, || device.backup())
                    .is_err()
            );
            assert!(device.writes.borrow().is_empty());
        }
        let mut device = Mock::new(initial.clone());
        device.live.macros = draft.macros.clone();
        assert!(
            draft
                .commit_to(&device, &initial, || device.backup())
                .is_err()
        );
        assert!(device.writes.borrow().is_empty());
    }
    #[test]
    fn failed_backups_or_stale_blocks_stop_writes() {
        let old = extended();
        let mut draft = old.clone();
        let mut device = Mock::new(old.clone());
        draft.commit_to(&device, &old, || device.backup()).unwrap();
        draft.data[4][24] = 40;
        draft.paint(9, [21, 22, 23]);
        assert!(
            draft
                .commit_to(&device, &old, || anyhow::bail!("No disk space"))
                .is_err()
        );
        device.live.data[4][24] = 10;
        assert!(draft.commit_to(&device, &old, || device.backup()).is_err());
        assert!(device.writes.borrow().is_empty());
        device.live = old.clone();
        draft.commit_to(&device, &old, || device.backup()).unwrap();
        assert_eq!(*device.writes.borrow(), ["Backup", "Colors", "Settings"]);
    }
    #[test]
    fn old_profiles_keep_new_layers_and_reject_bindings_with_missing_macros() {
        let mut current = extended();
        current.assign_macro(2, 9, &sequence("New")).unwrap();
        let mut old: Profile =
            serde_json::from_value(serde_json::json!({"data":fixture().data})).unwrap();
        old.data[4][24] = 20;
        current.stage(&old).unwrap();
        assert_eq!(current.key_label(2, 9), "Macro · New");
        assert_eq!(current.data[4][24], 20);
        let before = current.clone();
        old.bind(0, 9, 0x03010100);
        assert!(current.stage(&old).is_err());
        assert!(before == current);
    }
    #[test]
    fn profile_migrates_macros_by_content_and_preserves_fn() {
        let mut current = extended();
        current.assign_macro(3, 9, &sequence("Existing")).unwrap();
        let mut other = extended();
        other.assign_macro(0, 9, &sequence("Incoming")).unwrap();
        other.extra[1][4 * 53] = 0xff;
        let before = current.clone();
        current.stage(&other).unwrap();
        assert_eq!(current.key_label(0, 9), "Macro · Incoming");
        assert_eq!(current.key(3, 53), 0);
        assert!(
            current
                .differences(&before)
                .iter()
                .any(|d| d.contains("Incoming"))
        );
        let device = Mock::new(before.clone());
        current
            .commit_to(&device, &before, || device.backup())
            .unwrap();
        other.extra[1][4 * 9] = 255;
        assert!(current.stage(&other).is_err());
        assert_eq!(current.key_label(0, 9), "Macro · Incoming");
    }
    #[test]
    fn staged_restore_preserves_unrelated_settings() {
        let mut p = fixture();
        let mut edited = p.clone();
        edited.data[4][24] = 40;
        edited.data[4][3] = 7;
        edited.bind(1, 9, 22);
        edited.paint(9, [1, 2, 3]);
        p.stage(&edited).unwrap();
        assert_eq!(p.data[4][3], 0);
        assert_eq!(p.data[4][24], 40);
        assert_eq!(p.rgb(9), [1, 2, 3]);
        assert_eq!(p.key(1, 9), 22);
        assert_eq!(p.key(0, 9), 0);
        assert_eq!(p.mode(), 21);
    }
    #[test]
    fn invalid_data() {
        let mut p = fixture();
        p.data[3].pop();
        assert!(p.valid().is_err());
        assert!(path("../test").is_err())
    }
    #[test]
    fn frozen_frames_touch_only_physical_colors_and_custom_mode() {
        let mut p = extended();
        let mut expected = p.clone();
        let pixels = std::array::from_fn(|i| [i as u8, 91, 213]);
        p.freeze(&pixels);
        expected.effect(21);
        for &(id, ..) in crate::layout::KEYS {
            assert_eq!(p.rgb(id), pixels[id]);
            expected.paint(id, pixels[id]);
        }
        assert!(p == expected);
        assert_eq!(p.rgb(125), [0; 3]);
    }
    #[test]
    fn lighting_modes_have_a_unique_settings_pair() {
        let mut p = fixture();
        for id in 1..=18 {
            assert_eq!(EFFECTS.iter().filter(|e| e.0 == id).count(), 1);
            p.effect(id);
            assert_eq!(p.slot(), 56 + 2 * id as usize);
            assert!(!has_palette(id) || id as usize * 21 + 21 <= p.data[2].len());
        }
        p.effect(21);
        assert_eq!(p.slot(), 94);
    }
    #[test]
    fn protect_fn() {
        let mut p = fixture();
        p.bind(0, 53, 4);
        assert_eq!(p.key(0, 53), 0)
    }
}
