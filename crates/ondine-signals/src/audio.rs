//! What the machine is playing, not how loud the dial is.
//!
//! `audio.volume` says where the volume slider sits; it does not move with the
//! music. Reacting to music needs the signal itself, so Ondine asks `cava` for a
//! spectrum: one small child process in raw pipe mode, read line by line, and
//! turned into a few band levels with a beat detector on top.
//!
//! `cava` is optional. Without it the bands stay at zero, which is what every
//! scene assumed before audio existed.

use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Bars asked of `cava`. Thirty-two is enough to separate bass from treble and
/// short enough that one bar is not a whole octave.
pub const BARS: usize = 32;

/// A reading older than this means `cava` stopped, and the bands go quiet
/// rather than freeze on the last chord.
const STALE: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Spectrum {
    /// 0..1 mean of the lowest third, where the kick and the bass line live.
    pub bass: f64,
    /// 0..1 mean of the middle third.
    pub mids: f64,
    /// 0..1 mean of the top third.
    pub highs: f64,
    /// 0..1 mean of every bar: how much music there is at all.
    pub level: f64,
    /// 1 on the frame a beat lands, 0 otherwise.
    pub beat: f64,
}

impl Spectrum {
    /// Turns the bars `cava` printed into band levels. Bars are `0..max` and
    /// bands are means, so a scene can pulse to the bass without knowing
    /// anything about the arrangement.
    pub fn from_bars(bars: &[f64], max: f64) -> Self {
        if bars.is_empty() || max <= 0.0 {
            return Self::default();
        }
        let mean = |slice: &[f64]| -> f64 {
            if slice.is_empty() {
                0.0
            } else {
                slice.iter().sum::<f64>() / slice.len() as f64 / max
            }
        };
        let third = (bars.len() / 3).max(1);
        Self {
            bass: mean(&bars[..third]),
            mids: mean(&bars[third..(third * 2).min(bars.len())]),
            highs: mean(&bars[(third * 2).min(bars.len())..]),
            level: mean(bars),
            beat: 0.0,
        }
    }
}

/// The usual energy detector: a beat is bass well above its own recent
/// average. The refractory window is what stops one kick from counting twice.
#[derive(Debug, Clone)]
pub struct BeatDetector {
    history: [f64; 43],
    cursor: usize,
    since_beat: Duration,
}

impl Default for BeatDetector {
    fn default() -> Self {
        Self {
            history: [0.0; 43],
            cursor: 0,
            since_beat: Duration::from_secs(10),
        }
    }
}

impl BeatDetector {
    /// One bar of bass energy at 30 Hz is one frame: `dt` is how long it has
    /// been since the last look.
    pub fn push(&mut self, bass: f64, dt: Duration) -> bool {
        let average = self.history.iter().sum::<f64>() / self.history.len() as f64;
        self.history[self.cursor] = bass;
        self.cursor = (self.cursor + 1) % self.history.len();
        self.since_beat += dt;

        // A silent room has an average of zero: without a floor every speck of
        // noise would be a beat.
        let threshold = (average * 1.4).max(0.08);
        let hit = bass > threshold && self.since_beat > Duration::from_millis(180);
        if hit {
            self.since_beat = Duration::ZERO;
        }
        hit
    }
}

/// The running listener: a `cava` process, a thread reading it, and the last
/// spectrum that thread built.
pub struct Listener {
    child: Child,
    latest: Arc<Mutex<Option<(Instant, Spectrum)>>>,
    /// The beat flag survives until the daemon has seen it, so a beat landing
    /// between two polls is not lost.
    beat: Arc<Mutex<Option<Instant>>>,
}

impl Listener {
    /// Starts `cava` on a generated pipe config, or `None` when the binary is
    /// not installed. The caller keeps the listener alive; dropping it kills
    /// the child.
    pub fn start() -> Option<Self> {
        let config = write_config()?;
        let mut child = Command::new("cava")
            .args(["-p", &config.to_string_lossy()])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let stdout = child.stdout.take()?;

        let latest: Arc<Mutex<Option<(Instant, Spectrum)>>> = Arc::new(Mutex::new(None));
        let beat: Arc<Mutex<Option<Instant>>> = Arc::new(Mutex::new(None));
        {
            let latest = Arc::clone(&latest);
            let beat = Arc::clone(&beat);
            std::thread::spawn(move || {
                let mut detector = BeatDetector::default();
                let mut last = Instant::now();
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    let Some(bars) = parse_bars(&line) else {
                        continue;
                    };
                    let now = Instant::now();
                    let mut spectrum = Spectrum::from_bars(&bars, 100.0);
                    if detector.push(spectrum.bass, now - last) {
                        spectrum.beat = 1.0;
                        *beat.lock().expect("beat lock") = Some(now);
                    }
                    last = now;
                    *latest.lock().expect("spectrum lock") = Some((now, spectrum));
                }
            });
        }

        Some(Self {
            child,
            latest,
            beat,
        })
    }

    /// The last spectrum, or `None` when `cava` has gone quiet. A beat seen
    /// since the previous call is reported once.
    pub fn latest(&self) -> Option<Spectrum> {
        let mut spectrum = {
            let guard = self.latest.lock().expect("spectrum lock");
            let (at, spectrum) = (*guard)?;
            if at.elapsed() > STALE {
                return None;
            }
            spectrum
        };
        let mut beat = self.beat.lock().expect("beat lock");
        if beat.take().is_some() {
            spectrum.beat = 1.0;
        }
        Some(spectrum)
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// `cava` reads its config from a file only, so one is written next to the
/// socket. Raw ASCII bars keep the parser to `split(';')`.
fn write_config() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CACHE_HOME").map(std::path::PathBuf::from))
        .or_else(|| {
            std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".cache"))
        })?;
    let dir = base.join("ondine");
    std::fs::create_dir_all(&dir).ok()?;
    let path = dir.join("cava.conf");
    let text = format!(
        "[general]\nbars = {BARS}\nframerate = 30\n\n[output]\nmethod = raw\n\
         raw_target = /dev/stdout\ndata_format = ascii\nascii_max_range = 100\n\
         bar_delimiter = 59\nframe_delimiter = 10\n"
    );
    std::fs::write(&path, text).ok()?;
    Some(path)
}

/// A line of `cava`'s ASCII output: `12;45;3;...`. Anything unparseable is one
/// dropped frame, not an error.
fn parse_bars(line: &str) -> Option<Vec<f64>> {
    let bars: Vec<f64> = line
        .trim()
        .split(';')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.trim().parse::<f64>().ok())
        .collect();
    if bars.len() < 3 {
        None
    } else {
        Some(bars)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ramp() -> Vec<f64> {
        (0..BARS).map(|i| (i as f64) * 3.0).collect()
    }

    #[test]
    fn the_bands_describe_the_spectrum() {
        let spectrum = Spectrum::from_bars(&ramp(), 100.0);
        assert!(spectrum.bass < spectrum.mids, "a ramp starts quiet");
        assert!(spectrum.mids < spectrum.highs);
        assert!(spectrum.level > 0.0 && spectrum.level < 1.0);
        assert_eq!(Spectrum::from_bars(&[], 100.0), Spectrum::default());
    }

    #[test]
    fn a_beat_is_a_jump_above_the_recent_average() {
        let mut detector = BeatDetector::default();
        // A steady quiet passage: nothing beats.
        for _ in 0..60 {
            assert!(!detector.push(0.05, Duration::from_millis(33)));
        }
        assert!(
            detector.push(0.6, Duration::from_millis(33)),
            "the kick lands"
        );

        // The same kick a frame later is the same kick.
        assert!(!detector.push(0.6, Duration::from_millis(33)));
    }

    #[test]
    fn silence_is_not_a_beat() {
        let mut detector = BeatDetector::default();
        for _ in 0..120 {
            assert!(!detector.push(0.0, Duration::from_millis(33)));
        }
    }

    #[test]
    fn cava_lines_parse_and_junk_is_dropped() {
        assert_eq!(parse_bars("1;2;3;4\n"), Some(vec![1.0, 2.0, 3.0, 4.0]));
        assert_eq!(parse_bars(""), None);
        assert_eq!(parse_bars("noise"), None);
    }
}
