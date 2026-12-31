//! Native HID transports. Block payloads exclude the report headers.
use anyhow::{Context, Result, bail, ensure};
use hidapi::{HidApi, HidDevice};
use std::{
    thread::sleep,
    time::{Duration, Instant},
};
pub fn pause(n: u64) {
    sleep(Duration::from_millis(n))
}
pub struct Device {
    port: HidDevice,
    pub usb: bool,
    _lock: std::fs::File,
    priority: std::fs::File,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Block {
    Settings,
    Keys,
    Fn,
    Fn2,
    Tap,
    MacroPage(u8, u8),
    Colors,
    Palette,
    Battery,
    Online,
}
use Block::*;
impl Block {
    fn sub(self) -> u8 {
        match self {
            Fn => 1,
            Fn2 => 2,
            Tap => 3,
            MacroPage(i, _) => i,
            _ => 0,
        }
    }
    fn info(self) -> (u8, u8, usize) {
        match self {
            Settings => (4, 4, 128),
            Keys | Fn | Fn2 | Tap => (1, 3, 504),
            MacroPage(_, _) => (3, 5, 512),
            Colors => (2, 6, 378),
            Palette => (9, 10, 490),
            Battery => (10, 7, 2),
            Online => (7, 0, 1),
        }
    }
}
fn packet(cmd: u8, layer: u8, total: usize, i: usize, data: &[u8]) -> [u8; 20] {
    let mut out = [0; 20];
    out[..5].copy_from_slice(&[
        0x13,
        cmd,
        total as u8,
        i as u8,
        layer << 4 | data.len() as u8,
    ]);
    out[5..5 + data.len()].copy_from_slice(data);
    out[19] = out[..19].iter().copied().fold(0, u8::wrapping_add);
    out
}
fn usb_report(b: Block, write: bool) -> [u8; 520] {
    let (_, id, n) = b.info();
    let mut r = [0; 520];
    let len: u16 = match b {
        Palette | Keys | Fn | Fn2 | Tap => 512,
        Colors => {
            if write {
                382
            } else {
                384
            }
        }
        _ => n as u16,
    };
    r[..8].copy_from_slice(&[
        6,
        id | if write { 0 } else { 128 },
        b.sub(),
        0,
        1,
        0,
        len as u8,
        (len >> 8) as u8,
    ]);
    if let MacroPage(index, total) = b {
        r[2] = 0;
        r[4] = total;
        r[5] = index;
    }
    r
}
fn collect(
    b: Block,
    cmd: u8,
    size: usize,
    mut next: impl FnMut() -> Result<[u8; 20]>,
) -> Result<Vec<u8>> {
    let n = size.div_ceil(14);
    let mut data = Vec::with_capacity(size);
    for i in 0..n {
        let r = next()?;
        let len = (size - data.len()).min(14);
        ensure!(
            r[1] & 127 == cmd
                && r[2] as usize == n
                && r[3] as usize == i
                && (r[4] & 15) as usize == len,
            "Incomplete {b:?} transfer"
        );
        data.extend_from_slice(&r[5..5 + len])
    }
    Ok(data)
}

const ALL_FRAGMENTS: u64 = (1 << 37) - 1;
struct Fragments {
    bytes: [u8; 512],
    once: u64,
    twice: u64,
}
impl Default for Fragments {
    fn default() -> Self {
        Self {
            bytes: [0; 512],
            once: 0,
            twice: 0,
        }
    }
}
impl Fragments {
    fn add(&mut self, r: &[u8; 20], pass: &mut u64) -> Result<()> {
        let index = r[3] as usize;
        let size = if index == 36 { 8 } else { 14 };
        ensure!(
            r[1] & 0x7f == 0x43 && r[2] == 37 && index < 37 && r[4] & 15 == size,
            "Unexpected macro response"
        );
        let bit = 1u64 << index;
        let range = index * 14..index * 14 + size as usize;
        let part = &r[5..5 + size as usize];
        if self.once & bit != 0 {
            ensure!(
                &self.bytes[range.clone()] == part,
                "Macro data changed during read"
            );
            if *pass & bit == 0 {
                self.twice |= bit;
            }
        }
        self.bytes[range].copy_from_slice(part);
        self.once |= bit;
        *pass |= bit;
        Ok(())
    }
    fn complete(&self, pass: u64) -> bool {
        pass == ALL_FRAGMENTS || self.twice == ALL_FRAGMENTS
    }
}

fn wants_access(f: &std::fs::File) -> Result<bool> {
    match f.try_lock() {
        Ok(()) => {
            f.unlock()?;
            Ok(false)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(true),
        Err(e) => Err(e.into()),
    }
}
/// A radio frame has room for 200 bytes: one per illuminated key and
/// four per RGB group. Keep full precision whenever a frame fits.
pub fn radio_colors(input: &[[u8; 3]; 126]) -> [[u8; 3]; 126] {
    let lit = input.iter().filter(|c| **c != [0; 3]).count();
    let capacity = (200 - lit) / 4;
    let mut colors: Vec<_> = input.iter().copied().filter(|c| *c != [0; 3]).collect();
    colors.sort_unstable();
    colors.dedup();
    if colors.len() <= capacity {
        return *input;
    }

    // Median cut in the original brightness range. A dim rainbow must not
    // collapse to black or jump to full brightness to fit the dongle.
    let mut spans = Vec::with_capacity(capacity);
    spans.push(0..colors.len());
    while spans.len() < capacity {
        let (_, index, channel) = spans
            .iter()
            .enumerate()
            .filter(|(_, span)| span.len() > 1)
            .flat_map(|(i, span)| {
                let entries = &colors[span.clone()];
                (0..3).map(move |axis| {
                    let (low, high) = entries.iter().fold((255, 0), |(lo, hi), rgb| {
                        (lo.min(rgb[axis]), hi.max(rgb[axis]))
                    });
                    (high - low, i, axis)
                })
            })
            .max()
            .expect("more colors than groups");
        let span = spans.swap_remove(index);
        let mid = span.start + span.len() / 2;
        colors[span.clone()].sort_unstable_by_key(|rgb| rgb[channel]);
        spans.push(span.start..mid);
        spans.push(mid..span.end);
    }
    // Use a real color from each group so a lit key always remains lit.
    let mut palette = std::collections::BTreeMap::new();
    for span in spans {
        let group = &colors[span];
        let center = [0, 1, 2]
            .map(|axis| group.iter().map(|c| c[axis] as i32).sum::<i32>() / group.len() as i32);
        let representative = group
            .iter()
            .min_by_key(|c| {
                (0..3)
                    .map(|i| (c[i] as i32 - center[i]).pow(2))
                    .sum::<i32>()
            })
            .unwrap();
        for &c in group {
            palette.insert(c, *representative);
        }
    }
    input.map(|c| palette.get(&c).copied().unwrap_or(c))
}
fn control_interface(info: &hidapi::DeviceInfo, _usb: bool) -> bool {
    #[cfg(windows)]
    {
        // Windows enumerates individual collections, including media and mouse.
        // Select only the vendor collection that carries configuration reports.
        let usage = if _usb { (0xff00, 1) } else { (0xff02, 2) };
        (info.usage_page(), info.usage()) == usage && matches!(info.interface_number(), 1 | -1)
    }
    #[cfg(not(windows))]
    {
        info.interface_number() == 1
    }
}
impl Device {
    pub fn open() -> Result<Self> {
        let home = crate::home()?;
        let priority = crate::open_lock(home.join("foreground.lock"))?;
        // The background player briefly probes this lock at frame boundaries.
        // Retry once so a probe cannot look like a second preview.
        if let Err(err) = priority.try_lock() {
            if !matches!(err, std::fs::TryLockError::WouldBlock) {
                return Err(err.into());
            }
            pause(15);
            priority
                .try_lock()
                .context("Device busy. Stop the keyboard preview first.")?;
        }
        let lock = crate::open_lock(home.join("device.lock"))?;
        let since = Instant::now();
        while let Err(error) = lock.try_lock() {
            if since.elapsed() > Duration::from_secs(3) {
                return Err(error).context("Another application is using the keyboard");
            }
            pause(20);
        }
        Self::connect(lock, priority)
    }
    pub fn background() -> Result<Option<Self>> {
        let home = crate::home()?;
        let lock = crate::open_lock(home.join("device.lock"))?;
        if lock.try_lock().is_err() {
            return Ok(None);
        }
        let priority = crate::open_lock(home.join("foreground.lock"))?;
        if wants_access(&priority)? {
            return Ok(None);
        }
        Ok(Some(Self::connect(lock, priority)?))
    }
    pub fn foreground_waiting(&self) -> Result<bool> {
        wants_access(&self.priority)
    }
    fn connect(lock: std::fs::File, priority: std::fs::File) -> Result<Self> {
        let api = HidApi::new()?;
        let choice = std::env::var("AULA_TRANSPORT").unwrap_or_default();
        for (vid, pid, usb) in [(0x258a, 0x010c, true), (0x3554, 0xfa09, false)] {
            if choice == if usb { "radio" } else { "usb" } {
                continue;
            }
            if let Some(i) = api.device_list().find(|i| {
                i.vendor_id() == vid && i.product_id() == pid && control_interface(i, usb)
            }) {
                let d = Self {
                    port: i.open_device(&api).context(if cfg!(windows) {
                        "Close other F75 software and reconnect the keyboard"
                    } else {
                        "Check the F75 udev rules"
                    })?,
                    usb,
                    _lock: lock,
                    priority,
                };
                if !usb {
                    ensure!(
                        d.read(Online)? == [1],
                        "Press a key to wake your F75, then refresh"
                    )
                }
                return Ok(d);
            }
        }
        bail!("Connect your F75 via USB or 2.4 GHz")
    }
    fn reply(&self, id: u8) -> Result<[u8; 20]> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(500) {
            let mut r = [0; 20];
            if self.port.read_timeout(&mut r, 50)? == 20
                && r[0] == 19
                && r[1] & 127 == id
                && r[2] < 128
                && r[..19].iter().copied().fold(0, u8::wrapping_add) == r[19]
            {
                return Ok(r);
            }
        }
        bail!("Receiver timeout. Wake your keyboard and retry")
    }
    fn send(&self, r: [u8; 20]) -> Result<()> {
        ensure!(self.port.write(&r)? == 20, "Short wireless transfer");
        Ok(())
    }
    fn radio(&self, b: Block) -> Result<Vec<u8>> {
        let (id, _, size) = b.info();
        let cmd = if b == Online { 7 } else { id | 64 };
        self.send(packet(cmd, b.sub(), 1, 0, &[]))?;
        collect(b, cmd, size, || self.reply(cmd))
    }
    fn usb_get(&self, b: Block) -> Result<Vec<u8>> {
        let req = usb_report(b, false);
        self.port.send_feature_report(&req)?;
        pause(25);
        let mut r = [0; 520];
        r[0] = 6;
        let n = self.port.get_feature_report(&mut r)?;
        ensure!(
            n >= 8 + b.info().2 && r[..8] == req[..8],
            "Unexpected USB {b:?} response"
        );
        Ok(r[8..n].to_vec())
    }
    pub fn read(&self, b: Block) -> Result<Vec<u8>> {
        let mut data = if self.usb {
            self.usb_get(b)?
        } else if let MacroPage(index, _) = b {
            self.radio_macro_page(index)?
        } else {
            let mut res = self.radio(b);
            let retries = match b {
                Online => 1,
                Fn2 | Tap => 3,
                _ => 7,
            };
            for _ in 0..retries {
                if res.is_ok() {
                    break;
                }
                pause(85);
                for _ in 0..100 {
                    if self.port.read_timeout(&mut [0; 20], 8)? == 0 {
                        break;
                    }
                }
                res = self.radio(b)
            }
            res?
        };
        data.truncate(b.info().2);
        ensure!(
            b != Settings || data.ends_with(&[90, 165]),
            "Bad settings signature"
        );
        Ok(data)
    }
    fn radio_write(&self, b: Block, id: u8, v: &[u8]) -> Result<()> {
        for (i, chunk) in v.chunks(14).enumerate() {
            let req = packet(id, b.sub(), v.len().div_ceil(14), i, chunk);
            let mut ok = false;
            for _ in 0..4 {
                self.send(req)?;
                if self.reply(id).is_ok_and(|r| r[3] as usize == i) {
                    ok = true;
                    break;
                }
                pause(80)
            }
            ensure!(
                ok,
                "{b:?} packet {i} was not acknowledged. Refresh before retrying"
            );
            pause(18)
        }
        Ok(())
    }
    fn radio_macro_page(&self, page: u8) -> Result<Vec<u8>> {
        // A 512-byte directory comes in 37 reports. Some receiver revisions
        // occasionally omit interior reports. Retain a complete pass, or
        // require two matching observations of every fragment across retries.
        let mut fragments = Fragments::default();
        for attempt in 0..8 {
            if attempt > 0 {
                pause(50);
            }
            self.send(packet(0x43, page, 1, 0, &[]))?;
            let mut pass = 0u64;
            let started = Instant::now();
            while started.elapsed() < Duration::from_millis(900) {
                let Ok(r) = self.reply(0x43) else { break };
                fragments.add(&r, &mut pass)?;
                if r[3] == 36 {
                    break;
                }
            }
            if fragments.complete(pass) {
                return Ok(fragments.bytes.to_vec());
            }
        }
        bail!("Incomplete macro page. Reconnect or try USB")
    }
    pub fn macro_bank(&self) -> Result<crate::macros::Bank> {
        use crate::macros::Bank;
        let mut data = self.read(MacroPage(0, 1))?;
        let count = Bank::extent(&data)?.div_ceil(512) as u8;
        for i in 1..count {
            data.extend(self.read(MacroPage(i, count))?);
        }
        Bank::decode(&data)
    }
    pub fn write_bank(&self, bank: &crate::macros::Bank) -> Result<()> {
        let bytes = bank.encode()?;
        ensure!(!bytes.is_empty(), "Refusing an empty macro transfer");
        let total = bytes.len().div_ceil(512) as u8;
        for (i, payload) in bytes.chunks(512).enumerate() {
            let b = MacroPage(i as u8, total);
            if self.usb {
                let mut req = usb_report(b, true);
                req[6..8].copy_from_slice(&(payload.len() as u16).to_le_bytes());
                req[8..8 + payload.len()].copy_from_slice(payload);
                self.port.send_feature_report(&req)?;
            } else {
                self.radio_write(b, 3, payload)?;
            }
            pause(100);
        }
        ensure!(
            &self.macro_bank()? == bank,
            "Macro verification failed. Refresh before retrying"
        );
        Ok(())
    }
    pub fn write(&self, b: Block, v: &[u8]) -> Result<()> {
        let (id, _, size) = b.info();
        ensure!(
            !matches!(b, Battery | Online | MacroPage(..)) && v.len() == size,
            "Invalid block"
        );
        if self.usb {
            let mut r = usb_report(b, true);
            if matches!(b, Colors | Palette | Keys | Fn | Fn2 | Tap) {
                let prev = self.usb_get(b)?;
                r[8..8 + prev.len()].copy_from_slice(&prev);
            }
            r[8..8 + size].copy_from_slice(v);
            if matches!(b, Keys | Fn | Fn2 | Tap) {
                r[518..].copy_from_slice(&[90, 165])
            }
            if b == Palette {
                r[514..516].copy_from_slice(&[90, 165])
            }
            self.port.send_feature_report(&r)?;
        } else {
            self.radio_write(b, id, v)?
        }
        pause(100);
        ensure!(
            self.read(b)? == v,
            "{b:?} readback mismatch. Refresh before retrying"
        );
        Ok(())
    }
    pub fn live(&self, pixels: &[[u8; 3]; 126]) -> Result<[[u8; 3]; 126]> {
        if self.usb {
            let mut r = [0; 520];
            r[..8].copy_from_slice(&[6, 8, 0, 0, 1, 0, 122, 1]);
            for (slot, c) in r[8..].chunks_exact_mut(3).zip(pixels) {
                slot.copy_from_slice(c)
            }
            self.port.send_feature_report(&r)?;
            Ok(*pixels)
        } else {
            let pixels = radio_colors(pixels);
            let mut groups = std::collections::BTreeMap::<[u8; 3], Vec<u8>>::new();
            for (i, c) in pixels.iter().enumerate() {
                if *c != [0; 3] {
                    groups.entry(*c).or_default().push(i as u8)
                }
            }
            let mut data = vec![];
            for (c, ids) in groups {
                data.extend(c);
                data.push(ids.len() as u8);
                data.extend(ids)
            }
            let layer = if data.is_empty() {
                data.resize(3, 0);
                2
            } else {
                1
            };
            ensure!(data.len() <= 200, "Too many live colors");
            for (i, x) in data.chunks(14).enumerate() {
                self.send(packet(136, layer, data.len().div_ceil(14), i, x))?;
                pause(10)
            }
            Ok(pixels)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dim_gradients_preserve_brightness_and_unlit_keys() {
        let mut frame = [[0; 3]; 126];
        for (i, c) in frame[..82].iter_mut().enumerate() {
            *c = [i as u8 / 6, (i % 6) as u8 + 1, 12];
        }
        let sent = radio_colors(&frame);
        assert!(
            sent[..82]
                .iter()
                .all(|c| c[2] == 12 && c[0] <= 13 && c[1] <= 6)
        );
        assert!(sent[82..].iter().all(|c| *c == [0; 3]));
        frame[..82].fill([13, 7, 12]);
        assert_eq!(frame, radio_colors(&frame));
    }

    #[test]
    fn foreground_request_yields_only_while_locked() {
        let path = std::env::temp_dir().join(format!("aula-lock-test-{}", std::process::id()));
        let front = std::fs::File::create_new(&path).unwrap();
        let back = crate::open_lock(&path).unwrap();
        assert!(!wants_access(&back).unwrap());
        front.try_lock().unwrap();
        assert!(wants_access(&back).unwrap());
        drop(front);
        assert!(!wants_access(&back).unwrap());
        drop(back);
        std::fs::remove_file(&path).unwrap();
    }
    #[test]
    fn incomplete_blocks_fail_closed() {
        let p = packet(68, 0, 10, 0, &[0; 14]);
        assert!(collect(Settings, 68, 128, || Ok(p)).is_err());
        assert!(collect(Settings, 68, 128, || Ok(packet(68, 0, 10, 0, &[0; 13]))).is_err());
        let mut i = 0;
        let data = collect(Settings, 68, 128, || {
            let r = packet(68, 0, 10, i, &[7; 14][..if i == 9 { 2 } else { 14 }]);
            i += 1;
            Ok(r)
        })
        .unwrap();
        assert_eq!(data, vec![7; 128]);
    }
    #[test]
    fn macro_page_requires_one_complete_pass_or_two_consistent_samples() {
        let mut fragments = Fragments::default();
        let fragment = |i: usize| {
            packet(
                0x43,
                0,
                37,
                i,
                &[i as u8; 14][..if i == 36 { 8 } else { 14 }],
            )
        };
        for (pass_id, missing) in [3, 4, 5].into_iter().enumerate() {
            let mut pass = 0;
            for i in (0..37).rev().filter(|&v| v != missing) {
                fragments.add(&fragment(i), &mut pass).unwrap();
                fragments.add(&fragment(i), &mut pass).unwrap();
            }
            assert_eq!(fragments.complete(pass), pass_id == 2);
        }
        assert_eq!(&fragments.bytes[504..], &[36; 8]);
        assert!(
            fragments
                .add(&packet(0x43, 0, 37, 3, &[99; 14]), &mut 0)
                .is_err()
        );
        assert!(
            fragments
                .add(&packet(0x43, 0, 37, 37, &[0; 14]), &mut 0)
                .is_err()
        );
        let mut single = Fragments::default();
        let mut pass = 0;
        for i in 0..37 {
            single.add(&fragment(i), &mut pass).unwrap();
        }
        assert!(single.complete(pass));
    }
    #[test]
    fn matrix_and_macro_headers_use_different_subfields() {
        for (i, b) in [Keys, Fn, Fn2, Tap].into_iter().enumerate() {
            assert_eq!(
                &usb_report(b, false)[..8],
                &[6, 0x83, i as u8, 0, 1, 0, 0, 2]
            );
            assert_eq!(&usb_report(b, true)[..8], &[6, 3, i as u8, 0, 1, 0, 0, 2]);
            assert_eq!(packet(65, b.sub(), 1, 0, &[])[4], (i as u8) << 4);
        }
        assert_eq!(
            &usb_report(MacroPage(2, 5), true)[..8],
            &[6, 5, 0, 0, 5, 2, 0, 2]
        );
        assert_eq!(
            &usb_report(MacroPage(2, 5), false)[..8],
            &[6, 0x85, 0, 0, 5, 2, 0, 2]
        );
        assert_eq!(packet(3, MacroPage(2, 5).sub(), 37, 0, &[1; 14])[4], 0x2e);
    }
    #[test]
    fn packets() {
        assert_eq!(packet(7, 0, 1, 0, &[])[19], 27);
        assert_eq!(
            &usb_report(Settings, false)[..8],
            &[6, 132, 0, 0, 1, 0, 128, 0]
        );
        assert_eq!(packet(65, 1, 1, 0, &[])[4], 16);
    }
}
