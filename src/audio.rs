//! Local spectrum analysis. Only output devices are selectable.
use anyhow::{Context, Result, ensure};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const WINDOW: usize = 512;
struct Levels {
    bins: [f32; 16],
    updated: Instant,
}
impl Default for Levels {
    fn default() -> Self {
        Self {
            bins: [0.; 16],
            updated: Instant::now(),
        }
    }
}
type Shared = Arc<Mutex<Levels>>;

struct Analyzer {
    samples: [f32; WINDOW],
    filled: usize,
    rate: f32,
    target: Shared,
}
impl Analyzer {
    fn new(rate: f32, target: Shared) -> Self {
        Self {
            samples: [0.; WINDOW],
            filled: 0,
            rate,
            target,
        }
    }
    fn push(&mut self, value: f32) {
        self.samples[self.filled] = value;
        self.filled += 1;
        if self.filled != WINDOW {
            return;
        }
        self.filled = 0;
        let mut bins = [0f32; 16];
        for (i, band) in bins.iter_mut().enumerate() {
            let freq = 65. * 1.35f32.powi(i as i32);
            let k = (std::f32::consts::TAU * freq / self.rate).cos() * 2.;
            let (mut a, mut b) = (0., 0.);
            for sample in self.samples {
                let next = sample + k * a - b;
                b = a;
                a = next;
            }
            *band = ((a * a + b * b - k * a * b).max(0.).sqrt() / 7.)
                .sqrt()
                .min(1.);
        }
        if let Ok(mut out) = self.target.lock() {
            let decay = 0.87_f32.powf(16_000. / self.rate);
            for (dst, new) in out.bins.iter_mut().zip(bins) {
                *dst = new.max(*dst * decay);
            }
            out.updated = Instant::now();
        }
    }
}

pub struct Monitor {
    source: system::Source,
    levels: Shared,
}
impl Monitor {
    pub fn start() -> Result<Self> {
        let levels = Shared::default();
        let source = system::start(levels.clone())?;
        Ok(Self { source, levels })
    }
    pub fn levels(&mut self) -> Result<[f32; 16]> {
        self.source.check()?;
        let levels = self.levels.lock().unwrap();
        // WASAPI stops delivering frames while the device is silent.
        Ok(if levels.updated.elapsed() > Duration::from_millis(250) {
            [0.; 16]
        } else {
            levels.bins
        })
    }
}
pub use system::list;

#[cfg(not(windows))]
mod system {
    use super::*;
    use std::{
        io::Read,
        process::{Child, Command, Stdio},
    };
    pub(super) struct Source(Child);
    impl Source {
        pub fn check(&mut self) -> Result<()> {
            ensure!(self.0.try_wait()?.is_none(), "Playback monitor stopped");
            Ok(())
        }
    }
    impl Drop for Source {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    pub fn list() -> Result<()> {
        ensure!(
            Command::new("pactl")
                .args(["list", "short", "sinks"])
                .status()?
                .success(),
            "Cannot list playback devices"
        );
        Ok(())
    }
    pub(super) fn start(levels: Shared) -> Result<Source> {
        let sink = Command::new("pactl")
            .arg("get-default-sink")
            .output()
            .context("Audio effects require pactl and parec")?;
        ensure!(sink.status.success(), "No playback device");
        let name = std::env::var("AULA_SINK").unwrap_or(String::from_utf8(sink.stdout)?);
        let mut child = Command::new("parec")
            .args([
                "--channels=1",
                "--rate=16000",
                "--format=s16le",
                "--latency-msec=40",
                "-d",
                &format!("{}.monitor", name.trim()),
            ])
            .stdout(Stdio::piped())
            .spawn()
            .context("Cannot start the playback monitor with parec")?;
        let mut stream = child.stdout.take().context("Audio unavailable")?;
        std::thread::spawn(move || {
            let mut analyzer = Analyzer::new(16_000., levels);
            let mut chunk = [0; WINDOW * 2];
            while stream.read_exact(&mut chunk).is_ok() {
                for s in chunk.chunks_exact(2) {
                    analyzer.push(i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.);
                }
            }
        });
        Ok(Source(child))
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use cpal::{
        FromSample, Sample, SampleFormat, SizedSample,
        traits::{DeviceTrait, HostTrait, StreamTrait},
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    pub(super) struct Source {
        _stream: cpal::Stream,
        failed: Arc<AtomicBool>,
    }
    impl Source {
        pub fn check(&mut self) -> Result<()> {
            ensure!(
                !self.failed.load(Ordering::Acquire),
                "Windows playback device is unavailable"
            );
            Ok(())
        }
    }
    pub fn list() -> Result<()> {
        for output in cpal::default_host().output_devices()? {
            println!("{}  {}", output.id()?, output.description()?.name());
        }
        Ok(())
    }
    pub(super) fn start(levels: Shared) -> Result<Source> {
        let host = cpal::default_host();
        let output = if let Ok(id) = std::env::var("AULA_SINK") {
            host.output_devices()?
                .find(|d| d.id().is_ok_and(|v| v.to_string() == id))
        } else {
            host.default_output_device()
        }
        .context("No matching Windows audio output")?;
        let format = output.default_output_config()?;
        match format.sample_format() {
            SampleFormat::F32 => capture::<f32>(output, format.into(), levels),
            SampleFormat::I16 => capture::<i16>(output, format.into(), levels),
            SampleFormat::I32 => capture::<i32>(output, format.into(), levels),
            ty => anyhow::bail!("Unsupported Windows playback format {ty}"),
        }
    }
    fn capture<T: SizedSample>(
        output: cpal::Device,
        config: cpal::StreamConfig,
        levels: Shared,
    ) -> Result<Source>
    where
        f32: FromSample<T>,
    {
        let channels = usize::from(config.channels);
        ensure!(channels > 0, "The playback device has no channels");
        let mut analyzer = Analyzer::new(config.sample_rate as f32, levels);
        let failed = Arc::new(AtomicBool::new(false));
        let error = failed.clone();
        // An input stream on a WASAPI output endpoint uses loopback capture.
        let stream = output.build_input_stream(
            config,
            move |data: &[T], _| {
                for frame in data.chunks_exact(channels) {
                    let mono =
                        frame.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32;
                    analyzer.push(mono);
                }
            },
            move |_| error.store(true, Ordering::Release),
            None,
        )?;
        stream.play()?;
        Ok(Source {
            _stream: stream,
            failed,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn analyzer_tracks_a_tone_and_decays_on_silence() {
        for rate in [16_000., 48_000.] {
            let dest = Shared::default();
            let mut a = Analyzer::new(rate, dest.clone());
            let band = 8;
            let frequency = 65. * 1.35f32.powi(band);
            for i in 0..WINDOW {
                a.push(0.02 * (i as f32 * std::f32::consts::TAU * frequency / rate).sin());
            }
            assert!(dest.lock().unwrap().bins[band as usize] > 0.7);
            for _ in 0..WINDOW * 80 {
                a.push(0.)
            }
            assert!(dest.lock().unwrap().bins.iter().all(|b| *b < 0.04));
        }
    }
}
