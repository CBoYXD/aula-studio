//! Temporary frames. Audio is an explicit opt-in, from the playback monitor only.
use crate::audio::Monitor;
use crate::{
    device::{Block::Settings, Device, pause},
    layout::KEYS,
};
use anyhow::{Result, ensure};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};
pub const NAMES: [&str; 28] = [
    "Wave",
    "Orbit",
    "Gradient",
    "Scanner",
    "Fire",
    "Starlight",
    "Matrix",
    "Plasma",
    "Radar",
    "Lightning",
    "Life",
    "Meteor",
    "Cycle",
    "Ripple",
    "Key heat",
    "Typewriter",
    "Equalizer",
    "Pulse",
    "VU meter",
    "Energy",
    "Spectrum",
    "Bass bloom",
    "Echo",
    "Waterfall",
    "Peaks",
    "Ribbon",
    "Treble rain",
    "Split EQ",
];
pub type Taps = Arc<Mutex<Vec<(usize, Instant)>>>;
fn noise(seed: f32) -> f32 {
    ((seed * 78.233).sin() * 43758.55).rem_euclid(1.)
}
fn hue(t: f32) -> [f32; 3] {
    [0., 4., 2.].map(|n| {
        ((t * 6. + n).rem_euclid(6.) - 3.)
            .abs()
            .sub(1.)
            .clamp(0., 1.)
    })
}
use std::ops::Sub;
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Options {
    #[serde(rename = "effect", with = "effect_name")]
    pub index: usize,
    pub speed: f32,
    pub gain: f32,
    pub color: [u8; 3],
    #[serde(default)]
    pub mirror: bool,
    #[serde(default)]
    pub smoothing: f32,
}
mod effect_name {
    use super::NAMES;
    pub fn serialize<S: serde::Serializer>(index: &usize, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(
            NAMES
                .get(*index)
                .ok_or_else(|| serde::ser::Error::custom("Unknown effect"))?,
        )
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<usize, D::Error> {
        let name = <String as serde::Deserialize>::deserialize(d)?;
        NAMES
            .iter()
            .position(|x| x.eq_ignore_ascii_case(&name))
            .ok_or_else(|| serde::de::Error::custom("Unknown effect"))
    }
}
impl Default for Options {
    fn default() -> Self {
        Self {
            index: 1,
            speed: 1.,
            gain: 1.,
            color: [84, 160, 255],
            mirror: false,
            smoothing: 0.25,
        }
    }
}
impl Options {
    pub fn validate(self) -> Result<Self> {
        ensure!(self.index < NAMES.len(), "Unknown effect");
        ensure!((0.1..=5.).contains(&self.speed), "Speed must be 0.1 to 5");
        ensure!((0.0..=2.).contains(&self.gain), "Intensity must be 0 to 2");
        ensure!(
            (0.0..=1.).contains(&self.smoothing),
            "Smoothing must be between 0 and 1"
        );
        Ok(self)
    }
    pub fn audio(self) -> bool {
        self.index >= 16
    }
    pub fn reactive(self) -> bool {
        (13..=15).contains(&self.index)
    }
    pub fn accent(self) -> bool {
        matches!(
            self.index,
            3 | 5 | 8 | 9 | 10 | 11 | 13..=15 | 17 | 19 | 21 | 24 | 26
        )
    }
    pub fn name(self) -> &'static str {
        NAMES[self.index]
    }
}
fn response(index: usize, same: bool, distance: f32, age: f32) -> f32 {
    match index {
        13 => 1. - (distance - age * 8.).abs() / 2. - age * 0.34,
        14 => {
            if same {
                1. - age / 3.
            } else {
                0.
            }
        }
        _ => 1. - distance * 0.55 - age * 2.,
    }
}
pub struct Scene {
    life: [[bool; 16]; 6],
    tick: i32,
    phase: f32,
    last_time: f32,
    bands: [f32; 16],
    peaks: [f32; 16],
    history: [[f32; 16]; 16],
    last_sample: f32,
}
impl Scene {
    pub fn new() -> Self {
        Self {
            life: std::array::from_fn(|y| {
                std::array::from_fn(|x| noise((x + 16 * y) as f32) > 0.6)
            }),
            tick: 0,
            phase: 0.,
            last_time: 0.,
            bands: [0.; 16],
            peaks: [0.; 16],
            history: [[0.; 16]; 16],
            last_sample: -1.,
        }
    }
    pub fn frame(
        &mut self,
        opts: Options,
        t: f32,
        bands: [f32; 16],
        taps: &[(usize, Instant)],
    ) -> [[u8; 3]; 126] {
        // Integrate speed so adjusting the slider doesn't jump to a different
        // part of the animation after a long preview.
        if t < self.last_time {
            self.phase = t * opts.speed;
        } else {
            self.phase += (t - self.last_time) * opts.speed;
        }
        let dt = (t - self.last_time).clamp(0.001, 1.);
        if opts.audio() {
            let decay = if opts.smoothing > 0. {
                (-dt / (0.35 * opts.smoothing)).exp()
            } else {
                0.
            };
            for (i, level) in bands.iter().enumerate() {
                self.bands[i] = decay * self.bands[i] + (1. - decay) * level;
                if self.bands[i] < 0.0005 {
                    self.bands[i] = 0.;
                }
                self.peaks[i] = self.bands[i].max(self.peaks[i] - dt * 0.65);
            }
            if t - self.last_sample >= 0.075 {
                self.history.rotate_right(1);
                self.history[0] = self.bands;
                self.last_sample = t;
            }
        }
        let bands = self.bands;
        self.last_time = t;
        let t = self.phase;
        let energy = bands.iter().sum::<f32>() / 16.;
        let bass = bands[..5].iter().sum::<f32>() * 0.2;
        let high = bands[10..].iter().sum::<f32>() / 6.;
        if opts.index == 10 && self.tick != (t * 4.) as i32 {
            self.tick = (t * 4.) as i32;
            let prev = self.life;
            for y in 0..6 {
                for x in 0..16 {
                    let mut n = 0;
                    for a in 0..3 {
                        for b in 0..3 {
                            if (a != 1 || b != 1) && prev[(y + a + 5) % 6][(x + b + 15) % 16] {
                                n += 1
                            }
                        }
                    }
                    self.life[y][x] =
                        n == 3 || n == 2 && prev[y][x] || noise((x + y * 16) as f32 + t) > 0.986
                }
            }
        }
        let mut out = [[0; 3]; 126];
        for &(i, _, _, x, y, width) in KEYS {
            let x = x + width / 2.;
            let x = if opts.mirror && !opts.reactive() {
                16. - x
            } else {
                x
            };
            let col = (x as usize).min(15);
            let dx = x - 8.;
            let dy = y - 2.5;
            let angle = dy.atan2(dx) / std::f32::consts::TAU;
            let r = dx.hypot(dy);
            let random = noise(i as f32 + (t * 7.).floor() * 126.);
            let bar = bands[col];
            let mut tint = None;
            let level = match opts.index {
                // With the window closed, periodic virtual taps keep the
                // reactive scenes moving without monitoring global keystrokes.
                13..=15
                    if taps
                        .last()
                        .is_none_or(|(_, at)| at.elapsed().as_secs_f32() > 3.) =>
                {
                    let rate = match opts.index {
                        13 => 1.1,
                        14 => 5.,
                        _ => 3.5,
                    };
                    let beat = (t * rate).floor();
                    (0..12)
                        .map(|step| {
                            let k =
                                KEYS[((beat as usize + KEYS.len() - step) * 37 + 31) % KEYS.len()];
                            let distance = (k.3 + k.5 / 2. - x).hypot(k.4 - y);
                            let age = ((t * rate).fract() + step as f32) / rate;
                            response(opts.index, k.0 == i, distance, age)
                        })
                        .fold(0f32, f32::max)
                }
                0 => {
                    tint = Some(x / 16. - t / 4.);
                    1.
                }
                1 => {
                    tint = Some(angle + t / 3.);
                    1.
                }
                2 => {
                    tint = Some(0.55 + 0.22 * (x / 5. + t).sin());
                    1.
                }
                3 => 1. - (dx - 7. * t.sin()).abs() / 3.,
                4 => {
                    tint = Some(0.02 + y * 0.019);
                    (y + 1.) / 6. + random - 0.45
                }
                5 => random.powi(12),
                6 => {
                    tint = Some(0.36);
                    1. - (t * 6. + noise(x.floor()) * 13. - y).rem_euclid(10.) / 5.
                }
                7 => {
                    tint = Some(((x * 0.4 + t).sin() + (y + t).cos() + (r - t).sin()) * 0.22);
                    1.
                }
                8 => 1. - (angle - t / 2.).rem_euclid(1.) * 4.,
                9 => {
                    if noise((t * 4.).floor()) > 0.73 {
                        1. - (dx - y + random * 3.).abs() / 4.
                    } else {
                        0.03
                    }
                }
                10 => {
                    if self.life[y as usize][col] {
                        1.
                    } else {
                        0.
                    }
                }
                11 => 1. - (t * 15. - x - y * 1.7).rem_euclid(23.) / 7.,
                12 => {
                    tint = Some(t / 4.);
                    1.
                }
                13..=15 => taps
                    .iter()
                    .map(|&(key, when)| {
                        let k = KEYS.iter().find(|k| k.0 == key).unwrap();
                        let d = (k.3 + k.5 / 2. - x).hypot(k.4 - y);
                        let age = when.elapsed().as_secs_f32() * opts.speed;
                        response(opts.index, i == key, d, age)
                    })
                    .fold(0f32, f32::max),
                16 => {
                    tint = Some(0.07 * y);
                    bar * 6. - (5. - y)
                }
                17 => energy * 2.,
                18 => {
                    tint = Some(0.33 - dx.abs() / 26.);
                    energy * 14. - dx.abs()
                }
                19 => energy * 12. - r,
                20 => {
                    tint = Some(x / 16.);
                    bar
                }
                21 => (1.6 - (r - bass * 7.).abs()) * (bass * 3.).min(1.),
                22 => {
                    let age = (15 - col).min(15);
                    let energy = self.history[age].iter().sum::<f32>() / 16.;
                    tint = Some(0.5 + age as f32 * 0.026);
                    energy * 4. - dy.abs() * 0.65
                }
                23 => {
                    let value = self.history[y as usize][col];
                    tint = Some(0.74 - value * 0.6);
                    value * 1.5
                }
                24 => {
                    (1.2 - (self.peaks[col] * 5. - (5. - y)).abs()) * (self.peaks[col] * 4.).min(1.)
                }
                25 => {
                    tint = Some(0.52 + bar * 0.4 + x * 0.01);
                    (1.35 - (dy - (x * 0.7 + t * 3.).sin() * bar * 3.).abs()) * (energy + bar)
                }
                26 => {
                    (1.5 - (t * 7. + noise(col as f32) * 11. - y).rem_euclid(7.) * 0.55)
                        * (high * 1.6 + bar * 0.45)
                }
                _ => {
                    let peak = if dx < 0. { bass } else { high };
                    tint = Some(if dx < 0. { 0.96 } else { 0.53 });
                    peak * 9. - dx.abs() + bar
                }
            };
            let scale = (level * opts.gain).clamp(0., 1.);
            let base = tint
                .map(hue)
                .unwrap_or_else(|| opts.color.map(|v| v as f32 / 255.));
            out[i] = base.map(|v| (scale * v * 255.).round() as u8);
        }
        out
    }
}
/// The service and the interactive player share the same renderer. Only
/// foreground previews receive taps, and only from the focused window.
pub struct Player {
    start: Instant,
    scene: Scene,
    index: usize,
    monitor: Option<Monitor>,
}
impl Player {
    pub fn new(options: Options) -> Result<Self> {
        options.validate()?;
        Ok(Self {
            start: Instant::now(),
            scene: Scene::new(),
            index: options.index,
            monitor: if options.audio() {
                Some(Monitor::start()?)
            } else {
                None
            },
        })
    }
    pub fn send(
        &mut self,
        d: &Device,
        opts: Options,
        taps: &[(usize, Instant)],
    ) -> Result<[[u8; 3]; 126]> {
        if self.index != opts.index {
            *self = Self::new(opts)?
        }
        let levels = if let Some(m) = &mut self.monitor {
            m.levels()?
        } else {
            [0.; 16]
        };
        let frame = self
            .scene
            .frame(opts, self.start.elapsed().as_secs_f32(), levels, taps);
        let frame = d.live(&frame)?;
        pause(if d.usb { 42 } else { 15 });
        Ok(frame)
    }
}
pub fn restore(d: &Device, saved: &[u8]) -> Result<()> {
    if !d.usb && d.read(Settings)? == saved {
        d.write(Settings, saved)?
    }
    Ok(())
}

#[derive(Clone)]
pub struct Preview {
    pub stop: Arc<AtomicBool>,
    pub choice: Arc<Mutex<Options>>,
    pub pixels: Arc<Mutex<Option<[[u8; 3]; 126]>>>,
}
impl Preview {
    pub fn new(options: Options) -> Self {
        Self {
            stop: Arc::default(),
            choice: Arc::new(Mutex::new(options)),
            pixels: Arc::default(),
        }
    }
    pub fn run(&self, taps: Taps, limit: f32) -> Result<()> {
        let d = Device::open()?;
        let saved = d.read(Settings)?;
        let mut player = Player::new(*self.choice.lock().unwrap())?;
        let start = Instant::now();
        let result = (|| -> Result<()> {
            while !self.stop.load(Ordering::Acquire)
                && (limit == 0. || start.elapsed().as_secs_f32() < limit)
            {
                let opts = *self.choice.lock().unwrap();
                let taps = taps.lock().unwrap().clone();
                let frame = player.send(&d, opts, &taps)?;
                *self.pixels.lock().unwrap() = Some(frame);
            }
            Ok(())
        })();
        if self.pixels.lock().unwrap().is_some() && !crate::background::status().active() {
            restore(&d, &saved)?
        }
        result
    }
}
pub fn play(opts: Options, stop: Arc<AtomicBool>, taps: Taps, limit: f32) -> Result<()> {
    let mut preview = Preview::new(opts);
    preview.stop = stop;
    preview.run(taps, limit)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn speed_change_keeps_the_current_phase() {
        let mut scene = Scene::new();
        let slow = Options::default();
        let fast = Options { speed: 2., ..slow };
        let frame = scene.frame(slow, 121., [0.; 16], &[]);
        assert_eq!(frame, scene.frame(fast, 121., [0.; 16], &[]));
        assert_ne!(frame, scene.frame(fast, 121.1, [0.; 16], &[]));
    }
    #[test]
    fn all_scenes_animate_without_a_window_or_keystrokes() {
        for (index, name) in NAMES.iter().enumerate() {
            let mut scene = Scene::new();
            let opt = Options {
                index,
                ..Default::default()
            };
            let first = scene.frame(opt, 0., [0.; 16], &[]);
            let moving = (1..=48).any(|i| {
                let t = i as f32 / 8.;
                let frame = scene.frame(opt, t, [(t / 3.).min(1.); 16], &[]);
                frame != first && frame.iter().any(|c| *c != [0; 3])
            });
            assert!(moving, "{name} stuck on its first frame");
        }
    }
    #[test]
    fn every_animation_fits_radio() {
        let mut scene = Scene::new();
        for (index, _) in NAMES.iter().enumerate() {
            let opt = Options {
                index,
                gain: 1.,
                speed: 1.,
                color: [41, 129, 228],
                ..Default::default()
            };
            for t in 0..40 {
                let p = scene.frame(opt, t as f32 / 4., [0.64; 16], &[(9, Instant::now())]);
                let output = crate::device::radio_colors(&p);
                let lit: Vec<_> = output.iter().filter(|c| **c != [0; 3]).collect();
                let groups = lit.iter().collect::<std::collections::BTreeSet<_>>();
                assert!(lit.len() + 4 * groups.len() <= 200, "{}", NAMES[index]);
            }
        }
    }
}
