//! F75 macro records use a little-endian directory and four-byte events.
//! Preserve unedited records byte-for-byte, including unsupported event types.
use crate::layout;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

pub const CAPACITY: usize = 4096;
pub const MAX_STEPS: usize = 250;
pub const MAX_SLOTS: usize = 100;
// Editor-only tags. The wire format uses one relative event with a signed
// displacement and no release for each pointer or wheel movement.
pub const MOTION: [(&str, u32); 3] = [
    ("Move X", 0xf3000000),
    ("Move Y", 0xf4000000),
    ("Wheel", 0xf5000000),
];
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub action: u32,
    pub hold_ms: u16,
    pub delay_ms: u16,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub delta: i8,
}
fn is_zero(value: &i8) -> bool {
    *value == 0
}
impl Step {
    pub fn motion(&self) -> Option<(&'static str, u8)> {
        MOTION
            .iter()
            .find(|(_, tag)| *tag == self.action)
            .map(|(name, tag)| (*name, (tag >> 24) as u8 & 7))
    }
    pub fn label(&self) -> String {
        self.motion()
            .map_or_else(|| layout::name(self.action), |(label, _)| label.to_owned())
    }
}
impl Default for Step {
    fn default() -> Self {
        Self {
            action: 4,
            hold_ms: 50,
            delay_ms: 50,
            delta: 0,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sequence {
    pub name: String,
    pub steps: Vec<Step>,
    pub repeats: u8,
    #[serde(default)]
    pub mode: PlaybackMode,
}
#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub enum PlaybackMode {
    #[default]
    Count,
    Held,
    Toggle,
}
impl PlaybackMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Count => "Repeat count",
            Self::Held => "While held",
            Self::Toggle => "Until next key",
        }
    }
}
impl Default for Sequence {
    fn default() -> Self {
        Self {
            name: "New macro".into(),
            steps: vec![],
            repeats: 1,
            mode: PlaybackMode::Count,
        }
    }
}

fn parts(action: u32) -> Result<Vec<(u8, u8)>> {
    let [kind, mods, other, key] = action.to_be_bytes();
    if kind == 1 && (1..=5).contains(&mods) && other == 1 && key == 0 {
        return Ok(vec![(2, 1 << (mods - 1))]);
    }
    ensure!(
        kind == 0 && other == 0 && (key == 0 || (4..=0x73).contains(&key)),
        "Choose a keyboard key, shortcut or mouse button"
    );
    let mut out: Vec<_> = (0..8)
        .filter(|i| mods & (1 << i) != 0)
        .map(|i| (1, 0xe0 + i))
        .collect();
    if key != 0 {
        out.push((0, key))
    }
    ensure!(!out.is_empty(), "Choose a key");
    Ok(out)
}
pub fn actions() -> impl Iterator<Item = (&'static str, u32)> {
    MOTION
        .into_iter()
        .chain(layout::actions().filter(|(_, v)| parts(*v).is_ok()))
}
fn event(record: &mut Vec<u8>, (kind, key): (u8, u8), up: bool, wait: u16) {
    let [hi, lo] = wait.to_be_bytes();
    record.extend([kind << 4 | u8::from(up) << 7, hi, lo, key]);
}
impl Sequence {
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let s: Self = crate::model::read_json(path)?;
        s.encode()?;
        Ok(s)
    }
    pub fn duration(&self) -> u32 {
        self.steps
            .iter()
            .map(|s| u32::from(s.hold_ms) + u32::from(s.delay_ms))
            .sum()
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        let name = self.name.trim();
        ensure!(
            !name.is_empty()
                && name.encode_utf16().count() <= 30
                && !name.chars().any(char::is_control),
            "Use a macro name of 1–30 characters"
        );
        ensure!(
            (1..=MAX_STEPS).contains(&self.steps.len()),
            "Add between 1 and {MAX_STEPS} steps"
        );
        ensure!(self.repeats > 0, "Repeat count must be at least one");
        let mut record = vec![(name.encode_utf16().count() * 2) as u8];
        for c in name.encode_utf16() {
            record.extend(c.to_le_bytes())
        }
        for step in &self.steps {
            if let Some((_, kind)) = step.motion() {
                ensure!(
                    step.delta != 0 && step.hold_ms == 0,
                    "Use a nonzero movement and no hold time"
                );
                event(&mut record, (kind, step.delta as u8), false, step.delay_ms);
                continue;
            }
            ensure!(step.delta == 0, "Only movements have a distance");
            ensure!(step.hold_ms > 0, "Hold time must be at least 1 ms");
            let keys = parts(step.action)?;
            for (i, &button) in keys.iter().enumerate() {
                event(
                    &mut record,
                    button,
                    false,
                    if i + 1 == keys.len() { step.hold_ms } else { 0 },
                );
            }
            for (i, &button) in keys.iter().enumerate().rev() {
                event(
                    &mut record,
                    button,
                    true,
                    if i == 0 { step.delay_ms } else { 0 },
                );
            }
        }
        ensure!(
            record.len() + 4 <= CAPACITY,
            "Macro exceeds the 4 KiB limit"
        );
        Ok(record)
    }
    pub fn binding(&self, index: u8) -> u32 {
        let (mode, count) = match self.mode {
            PlaybackMode::Count => (1, self.repeats),
            PlaybackMode::Held => (2, 1),
            PlaybackMode::Toggle => (4, 1),
        };
        u32::from_be_bytes([3, mode, count, index])
    }
    /// Only convert records we can re-encode without losing an event. This
    /// leaves overlapping OEM recordings intact if the user edits other keys.
    fn from_record(name: String, record: &[u8], binding: u32) -> Result<Self> {
        let [3, mode, repeats, index] = binding.to_be_bytes() else {
            bail!("Select a macro key");
        };
        let mode = match mode {
            1 => PlaybackMode::Count,
            2 => PlaybackMode::Held,
            4 => PlaybackMode::Toggle,
            _ => bail!("Unsupported repeat mode"),
        };
        let mut seq = Sequence {
            name,
            repeats,
            mode,
            steps: vec![],
        };
        let mut events = record[1 + name_len(record)?..].chunks_exact(4);
        let delay = |e: &[u8]| u16::from_be_bytes([e[1], e[2]]);
        while let Some(mut down) = events.next() {
            let kind = down[0] >> 4;
            if (3..=5).contains(&kind) {
                seq.steps.push(Step {
                    action: MOTION[kind as usize - 3].1,
                    hold_ms: 0,
                    delta: down[3] as i8,
                    delay_ms: delay(down),
                });
                continue;
            }
            let mut action = 0u32;
            let mut count = 0;
            loop {
                count += 1;
                action |= match (down[0] >> 4, down[3]) {
                    (0, key) => key as u32,
                    (1, key @ 0xe0..=0xe7) => 1 << (16 + key - 0xe0),
                    (2, key @ (1 | 2 | 4 | 8 | 16)) => {
                        0x01000100 | ((key.trailing_zeros() + 1) << 16)
                    }
                    _ => bail!("Unsupported macro event"),
                };
                if delay(down) != 0 {
                    break;
                }
                down = events.next().context("Missing key press")?;
            }
            let last = events.nth(count - 1).context("Missing key release")?;
            seq.steps.push(Step {
                action,
                hold_ms: delay(down),
                delay_ms: delay(last),
                delta: 0,
            });
        }
        ensure!(
            seq.binding(index) == binding && seq.encode()? == record,
            "Unsupported macro timing or key order"
        );
        Ok(seq)
    }
}
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bank(Vec<Vec<u8>>);

fn word(data: &[u8]) -> usize {
    u16::from_le_bytes([data[0], data[1]]) as usize
}
fn name_len(record: &[u8]) -> Result<usize> {
    let len = *record.first().context("Empty macro record")? as usize;
    ensure!(
        len <= 60
            && len.is_multiple_of(2)
            && record.len() >= len + 5
            && (record.len() - 1 - len).is_multiple_of(4),
        "Invalid macro record"
    );
    Ok(len)
}
impl Bank {
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn used(&self) -> usize {
        self.0.iter().map(|r| r.len() + 4).sum()
    }
    pub fn name(&self, index: u8) -> Option<String> {
        let record = self.0.get(index as usize)?;
        let n = name_len(record).ok()?;
        let letters: Vec<_> = record[1..1 + n]
            .chunks_exact(2)
            .map(|b| word(b) as u16)
            .collect();
        Some(String::from_utf16_lossy(&letters))
    }
    pub fn sequence(&self, binding: u32) -> Result<Sequence> {
        let index = binding as u8;
        let name = self.name(index).context("Macro slot is empty")?;
        Sequence::from_record(name, &self.0[index as usize], binding)
    }
    pub fn unchanged(&self, other: &Self, slot: u8) -> bool {
        self.0
            .get(slot as usize)
            .is_some_and(|r| other.0.get(slot as usize) == Some(r))
    }
    pub fn insert(&mut self, seq: &Sequence, used: &[bool; MAX_SLOTS]) -> Result<u8> {
        let record = seq.encode()?;
        if let Some(i) = self.0.iter().position(|r| *r == record) {
            return Ok(i as u8);
        }
        let i = (0..self.len()).find(|&k| !used[k]).unwrap_or(self.len());
        ensure!(i < MAX_SLOTS, "All macro slots are occupied");
        let mut next = self.clone();
        if i == next.len() {
            next.0.push(record)
        } else {
            next.0[i] = record
        }
        ensure!(
            next.used() <= CAPACITY,
            "Not enough space in the 4 KiB macro bank"
        );
        *self = next;
        Ok(i as u8)
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        ensure!(
            self.len() <= MAX_SLOTS && self.used() <= CAPACITY,
            "Macro bank exceeds device capacity"
        );
        let mut data = vec![0u8; self.len() * 4];
        for (i, rec) in self.0.iter().enumerate() {
            name_len(rec)?;
            let offset = (data.len() as u16).to_le_bytes();
            data[i * 4..i * 4 + 2].copy_from_slice(&offset);
            data[i * 4 + 2..i * 4 + 4].copy_from_slice(&(rec.len() as u16).to_le_bytes());
            data.extend(rec);
        }
        Ok(data)
    }
    pub fn extent(page: &[u8]) -> Result<usize> {
        ensure!(page.len() >= 4, "Truncated macro directory");
        if page.iter().all(|&v| v == 0) || page.iter().all(|&v| v == 255) {
            return Ok(0);
        }
        let table = word(page);
        ensure!(
            table.is_multiple_of(4) && (4..=MAX_SLOTS * 4).contains(&table) && table <= page.len(),
            "Unrecognized macro directory"
        );
        let mut end = table;
        for entry in page[..table].chunks_exact(4) {
            ensure!(word(entry) == end, "Non-contiguous macro records");
            end += word(&entry[2..]);
            ensure!(end <= CAPACITY, "Invalid macro record length");
        }
        Ok(end)
    }
    pub fn decode(data: &[u8]) -> Result<Self> {
        let end = Self::extent(data)?;
        if end == 0 {
            return Ok(Self::default());
        }
        if end > data.len() {
            bail!("Incomplete macro bank")
        }
        let mut records = vec![];
        for entry in data[..word(data)].chunks_exact(4) {
            let start = word(entry);
            let record = &data[start..start + word(&entry[2..])];
            name_len(record)?;
            records.push(record.to_vec());
        }
        Ok(Self(records))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> Sequence {
        Sequence {
            name: "A".into(),
            steps: vec![Step {
                action: 4,
                hold_ms: 70,
                delay_ms: 300,
                delta: 0,
            }],
            ..Default::default()
        }
    }
    #[test]
    fn wire_layout_has_absolute_offsets_and_balanced_key_events() {
        let mut bank = Bank::default();
        let s = example();
        assert_eq!(bank.insert(&s, &[false; MAX_SLOTS]).unwrap(), 0);
        let data = bank.encode().unwrap();
        assert_eq!(data, [4, 0, 11, 0, 2, 65, 0, 0, 0, 70, 4, 128, 1, 44, 4]);
        assert_eq!(Bank::decode(&data).unwrap(), bank);
        assert_eq!(s.binding(0), 0x03010100);
        assert_eq!(bank.name(0).as_deref(), Some("A"));
    }
    #[test]
    fn released_modifiers_are_in_reverse_order_and_names_use_utf16() {
        let mut seq = example();
        seq.name = "⭐ Δ".into();
        seq.steps[0].action = 0x00030016;
        let record = seq.encode().unwrap();
        let events: Vec<_> = record[7..].chunks_exact(4).map(|b| (b[0], b[3])).collect();
        assert_eq!(
            events,
            [
                (16, 224),
                (16, 225),
                (0, 22),
                (128, 22),
                (144, 225),
                (144, 224)
            ]
        );
        let mut bank = Bank::default();
        bank.insert(&seq, &[false; MAX_SLOTS]).unwrap();
        assert_eq!(bank.name(0).unwrap(), seq.name);
    }
    #[test]
    fn all_editor_actions_round_trip_and_bad_releases_are_rejected() {
        for (_, value) in actions() {
            let mut seq = example();
            let step = &mut seq.steps[0];
            step.action = value;
            if step.motion().is_some() {
                step.hold_ms = 0;
                step.delta = -21;
            }
            for mode in [
                PlaybackMode::Count,
                PlaybackMode::Held,
                PlaybackMode::Toggle,
            ] {
                seq.mode = mode;
                let mut bank = Bank::default();
                bank.insert(&seq, &[false; MAX_SLOTS]).unwrap();
                assert_eq!(bank.sequence(seq.binding(0)).unwrap(), seq);
            }
        }
        let mut bank = Bank::default();
        let seq = example();
        bank.insert(&seq, &[false; MAX_SLOTS]).unwrap();
        *bank.0[0].last_mut().unwrap() = 6;
        assert!(bank.sequence(seq.binding(0)).is_err());
        assert!(bank.sequence(seq.binding(1)).is_err());
    }
    #[test]
    fn macros_can_cross_usb_pages_but_never_overrun_the_directory() {
        let mut seq = example();
        seq.steps = vec![Step::default(); MAX_STEPS];
        let mut bank = Bank::default();
        bank.insert(&seq, &[true; MAX_SLOTS]).unwrap();
        seq.name = "Second".into();
        bank.insert(&seq, &[true; MAX_SLOTS]).unwrap();
        let data = bank.encode().unwrap();
        assert_eq!(Bank::extent(&data[..512]).unwrap(), data.len());
        assert_eq!(Bank::decode(&data).unwrap(), bank);
        assert!(Bank::decode(&data[..512]).is_err());
        seq.name = "Third".into();
        assert!(bank.insert(&seq, &[true; MAX_SLOTS]).is_err());
        assert_eq!(bank.len(), 2);
    }
    #[test]
    fn incomplete_or_oversized_data_never_replaces_existing_records() {
        assert!(Bank::decode(&[4, 0, 11, 0, 2, 65]).is_err());
        assert!(Bank::decode(&[4, 0, 0xff, 0xff]).is_err());
        assert!(Bank::decode(&[1, 0, 0, 0]).is_err());
        assert!(Bank::decode(&[0; 512]).unwrap().0.is_empty());
        let mut bank = Bank::default();
        let seq = example();
        bank.insert(&seq, &[true; MAX_SLOTS]).unwrap();
        let before = bank.clone();
        let mut huge = seq.clone();
        huge.steps = vec![
            Step {
                action: 0x000f0004,
                ..Default::default()
            };
            MAX_STEPS
        ];
        assert!(bank.insert(&huge, &[true; MAX_SLOTS]).is_err());
        assert_eq!(bank, before);
        let mut seq = seq;
        seq.name = "B".into();
        assert_eq!(bank.insert(&seq, &[true; MAX_SLOTS]).unwrap(), 1);
        assert_eq!(bank.name(0).unwrap(), "A");
        assert_eq!(Bank::decode(&bank.encode().unwrap()).unwrap(), bank);
    }
}
