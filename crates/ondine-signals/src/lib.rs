//! Reads the machine's state and turns it into [`SignalValues`].
//!
//! Every source is a pure function over the text it reads, so a scene author can
//! see exactly what a signal means (`SignalId::describe`) and the tests can feed
//! synthetic samples. All continuous signals are normalised to `0..1`.

pub mod ambience;
pub mod audio;
pub mod session;

use ondine_lang::ir::SignalId;
use ondine_vm::SignalValues;
use std::path::Path;
use std::time::Instant;

/// Bytes per second that maps to `1.0` on `net.rx` and `net.tx`.
pub const NET_FULL_SCALE: f64 = 12_500_000.0;
/// Temperature mapped to `0.0`.
pub const TEMP_COLD_C: f64 = 20.0;
/// Temperature mapped to `1.0`.
pub const TEMP_HOT_C: f64 = 100.0;
/// Screen widths per second that maps to `1.0` on `pointer.speed`.
pub const POINTER_FULL_SPEED: f64 = 2.0;
/// How quickly `pointer.speed` forgets a flick, as a time constant in seconds.
const POINTER_SPEED_TAU: f64 = 0.25;

/// One reading of the pointer, as the KWin script reports it. `x` and `y` are
/// `0..1` across the whole desktop; `active` is false once a window has focus,
/// and the daemon keeps the last position so the values never jump.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PointerSample {
    pub x: f64,
    pub y: f64,
    pub active: bool,
}

/// Distance covered in `seconds`, in screen widths per second, mapped to `0..1`.
/// A negative or zero interval carries no information and reports no motion.
pub fn pointer_speed(previous: (f64, f64), next: (f64, f64), seconds: f64) -> f64 {
    if seconds <= 0.0 {
        return 0.0;
    }
    let (dx, dy) = (next.0 - previous.0, next.1 - previous.1);
    clamp_unit(dx.hypot(dy) / seconds / POINTER_FULL_SPEED)
}

fn clamp_unit(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// Busy fraction of the aggregate CPU line between two `/proc/stat` snapshots.
pub fn cpu_used_fraction(previous: &str, current: &str) -> Option<f64> {
    let (previous_total, previous_idle) = cpu_totals(previous)?;
    let (current_total, current_idle) = cpu_totals(current)?;
    let total_delta = current_total.checked_sub(previous_total)? as f64;
    let idle_delta = current_idle.checked_sub(previous_idle)? as f64;
    if total_delta <= 0.0 {
        return None;
    }
    Some(clamp_unit(1.0 - idle_delta / total_delta))
}

fn cpu_totals(text: &str) -> Option<(u64, u64)> {
    let line = text.lines().find(|line| line.starts_with("cpu "))?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .filter_map(|field| field.parse().ok())
        .collect();
    if fields.len() < 4 {
        return None;
    }
    let total: u64 = fields.iter().sum();
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);
    Some((total, idle))
}

pub fn mem_used_fraction(meminfo: &str) -> Option<f64> {
    let field = |name: &str| -> Option<f64> {
        meminfo
            .lines()
            .find(|line| line.starts_with(name))?
            .split_whitespace()
            .nth(1)?
            .parse::<f64>()
            .ok()
    };
    let total = field("MemTotal:")?;
    let available = field("MemAvailable:")?;
    if total <= 0.0 {
        return None;
    }
    Some(clamp_unit(1.0 - available / total))
}

/// Receive and transmit bytes per second between two `/proc/net/dev` snapshots.
/// Loopback is ignored, and a counter that went backwards means the interface
/// list changed, so the pair is unusable.
pub fn net_rates(previous: &str, current: &str, seconds: f64) -> Option<(f64, f64)> {
    if seconds <= 0.0 {
        return None;
    }
    let (previous_rx, previous_tx) = net_totals(previous)?;
    let (current_rx, current_tx) = net_totals(current)?;
    let rx = current_rx.checked_sub(previous_rx)? as f64 / seconds;
    let tx = current_tx.checked_sub(previous_tx)? as f64 / seconds;
    Some((rx, tx))
}

fn net_totals(text: &str) -> Option<(u64, u64)> {
    let mut rx = 0u64;
    let mut tx = 0u64;
    let mut seen = false;
    for line in text.lines() {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let name = name.trim();
        if name == "lo" || name.is_empty() {
            continue;
        }
        let fields: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|field| field.parse().ok())
            .collect();
        if fields.len() < 9 {
            continue;
        }
        rx += fields[0];
        tx += fields[8];
        seen = true;
    }
    seen.then_some((rx, tx))
}

pub fn normalise_rate(bytes_per_second: f64) -> f64 {
    clamp_unit(bytes_per_second / NET_FULL_SCALE)
}

/// Millidegrees Celsius to `0..1` over [`TEMP_COLD_C`]..[`TEMP_HOT_C`].
pub fn temp_fraction(millidegrees: f64) -> f64 {
    let celsius = millidegrees / 1000.0;
    clamp_unit((celsius - TEMP_COLD_C) / (TEMP_HOT_C - TEMP_COLD_C))
}

pub fn battery_from(capacity: &str, status: &str) -> Option<(f64, f64)> {
    let percent: f64 = capacity.trim().parse().ok()?;
    let charging = matches!(status.trim(), "Charging" | "Full");
    Some((
        clamp_unit(percent / 100.0),
        if charging { 1.0 } else { 0.0 },
    ))
}

pub fn disk_used_fraction(total_blocks: u64, available_blocks: u64) -> Option<f64> {
    if total_blocks == 0 {
        return None;
    }
    Some(clamp_unit(
        1.0 - available_blocks as f64 / total_blocks as f64,
    ))
}

pub fn parse_wpctl_volume(text: &str) -> Option<f64> {
    let value = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("Volume:"))?
        .trim();
    let level: f64 = value.split_whitespace().next()?.parse().ok()?;
    Some(if value.contains("[MUTED]") {
        0.0
    } else {
        clamp_unit(level)
    })
}

/// Fraction of the local day, `0.0` at midnight and `0.5` at noon.
pub fn day_fraction(seconds_since_midnight: f64) -> f64 {
    let day = 86_400.0;
    ((seconds_since_midnight % day) / day).rem_euclid(1.0)
}

fn read(path: impl AsRef<Path>) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Hottest `temp*_input` under `root` (normally `/sys/class/hwmon`).
pub fn read_temperature(root: &Path) -> Option<f64> {
    let mut hottest: Option<f64> = None;
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let device = entry.path();
        let Ok(files) = std::fs::read_dir(&device) else {
            continue;
        };
        for file in files.flatten() {
            let name = file.file_name();
            let Some(name) = name.to_str() else { continue };
            if !name.starts_with("temp") || !name.ends_with("_input") {
                continue;
            }
            let Some(value) = read(file.path()).and_then(|text| text.trim().parse::<f64>().ok())
            else {
                continue;
            };
            hottest = Some(hottest.map_or(value, |best: f64| best.max(value)));
        }
    }
    hottest.map(temp_fraction)
}

/// First battery under `root` (normally `/sys/class/power_supply`): level and
/// whether it is charging.
pub fn read_battery(root: &Path) -> Option<(f64, f64)> {
    let entries = std::fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let device = entry.path();
        let Some(name) = device.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !name.starts_with("BAT") {
            continue;
        }
        let capacity = read(device.join("capacity"))?;
        let status = read(device.join("status")).unwrap_or_default();
        return battery_from(&capacity, &status);
    }
    None
}

pub fn read_disk_used(path: &Path) -> Option<f64> {
    let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).ok()?;
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
        return None;
    }
    disk_used_fraction(stats.f_blocks, stats.f_bavail)
}

/// Busiest `card*/device/gpu_busy_percent` under `root` (normally
/// `/sys/class/drm`), the AMD and Intel Xe way of reporting GPU use.
pub fn read_gpu_load(sysfs: &Path) -> Option<f64> {
    let mut busiest: Option<f64> = None;
    let cards = std::fs::read_dir(sysfs).ok()?;
    for card in cards.flatten() {
        let name = card.file_name();
        let Some(name) = name.to_str() else { continue };
        if !name.starts_with("card") || name.contains('-') {
            continue;
        }
        let path = card.path().join("device").join("gpu_busy_percent");
        let Some(percent) = read(path).and_then(|text| text.trim().parse::<f64>().ok()) else {
            continue;
        };
        let load = clamp_unit(percent / 100.0);
        busiest = Some(busiest.map_or(load, |best: f64| best.max(load)));
    }
    busiest
}

/// `nvidia-smi` fallback, for machines whose driver exposes no sysfs counter.
pub fn read_nvidia_load() -> Option<f64> {
    let output = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=utilization.gpu",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .filter_map(|line| line.trim().parse::<f64>().ok())
        .max_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|percent| clamp_unit(percent / 100.0))
}

/// `1` when any MPRIS player reports `Playing`, else `0`.
pub fn playing_from_statuses<'a>(statuses: impl IntoIterator<Item = &'a str>) -> f64 {
    if statuses.into_iter().any(|status| status == "Playing") {
        1.0
    } else {
        0.0
    }
}

/// Asks every MPRIS player on the session bus. `None` when there is no bus, so
/// a machine without D-Bus simply keeps the signal at `0`.
pub fn read_media_playing() -> Option<f64> {
    let connection = zbus::blocking::Connection::session().ok()?;
    let bus = zbus::blocking::Proxy::new(
        &connection,
        "org.freedesktop.DBus",
        "/org/freedesktop/DBus",
        "org.freedesktop.DBus",
    )
    .ok()?;
    let names: Vec<String> = bus.call("ListNames", &()).ok()?;

    let mut statuses = Vec::new();
    for name in names
        .iter()
        .filter(|name| name.starts_with("org.mpris.MediaPlayer2."))
    {
        let Ok(player) = zbus::blocking::Proxy::new(
            &connection,
            name.as_str(),
            "/org/mpris/MediaPlayer2",
            "org.mpris.MediaPlayer2.Player",
        ) else {
            continue;
        };
        if let Ok(status) = player.get_property::<String>("PlaybackStatus") {
            statuses.push(status);
        }
    }
    Some(playing_from_statuses(statuses.iter().map(String::as_str)))
}

pub fn read_audio_volume() -> Option<f64> {
    let output = std::process::Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SINK@"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_wpctl_volume(&String::from_utf8_lossy(&output.stdout))
}

/// The local clock, broken down. `None` only when the C library refuses to
/// answer, which leaves the time signals at zero.
pub fn local_time() -> Option<(libc::tm, u64)> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let mut broken: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&(now as libc::time_t), &mut broken) }.is_null() {
        return None;
    }
    Some((broken, now))
}

pub fn local_day_fraction() -> Option<f64> {
    let (broken, _) = local_time()?;
    let seconds =
        broken.tm_hour as f64 * 3600.0 + broken.tm_min as f64 * 60.0 + broken.tm_sec as f64;
    Some(day_fraction(seconds))
}

/// Samples every source on each [`Sampler::poll`]. Sources that cannot be read
/// keep their previous value (or `0`), so a desktop without a battery simply
/// never sees `battery.level` move.
pub struct Sampler {
    previous_stat: Option<String>,
    previous_net: Option<(String, Instant)>,
    audio: Option<(Instant, f64)>,
    gpu: Option<(Instant, f64)>,
    media: Option<(Instant, f64)>,
    pointer: Option<((f64, f64), Instant)>,
    pointer_speed: f64,
    place: Option<ambience::Place>,
    place_read: bool,
    weather: Option<(Instant, Option<ambience::Weather>)>,
    /// Started on demand: the daemon asks for audio, a one-shot `ondine
    /// signals` does not.
    listener: Option<audio::Listener>,
    idle: Option<(Instant, Option<f64>)>,
    locked: Option<(Instant, Option<bool>)>,
    on_battery: Option<(Instant, Option<bool>)>,
}

/// How often the weather cache is re-read: the fetcher writes it on its own
/// schedule, so there is no point looking more often than this.
const WEATHER_POLL: std::time::Duration = std::time::Duration::from_secs(60);

impl Sampler {
    pub fn new() -> Self {
        Self {
            previous_stat: None,
            previous_net: None,
            audio: None,
            gpu: None,
            media: None,
            pointer: None,
            pointer_speed: 0.0,
            place: None,
            place_read: false,
            weather: None,
            listener: None,
            idle: None,
            locked: None,
            on_battery: None,
        }
    }

    /// Starts listening to what the machine plays, if `cava` is installed.
    /// Returns whether a listener was started.
    pub fn listen_to_audio(&mut self) -> bool {
        if self.listener.is_some() {
            return true;
        }
        self.listener = audio::Listener::start();
        self.listener.is_some()
    }

    /// Samples every source. `pointer` is the last report from the KWin script,
    /// or `None` when nothing owns the D-Bus name.
    pub fn poll(&mut self, pointer: Option<PointerSample>) -> SignalValues {
        let mut values = SignalValues::default();

        if let Some(pointer) = pointer {
            values.set(SignalId::PointerX, clamp_unit(pointer.x));
            values.set(SignalId::PointerY, clamp_unit(pointer.y));
            values.set(
                SignalId::PointerActive,
                if pointer.active { 1.0 } else { 0.0 },
            );
            self.track_pointer(pointer);
            values.set(SignalId::PointerSpeed, self.pointer_speed);
        }

        if let Some(stat) = read("/proc/stat") {
            if let Some(previous) = &self.previous_stat {
                if let Some(used) = cpu_used_fraction(previous, &stat) {
                    values.set(SignalId::CpuLoad, used);
                }
            }
            self.previous_stat = Some(stat);
        }

        if let Some(meminfo) = read("/proc/meminfo") {
            if let Some(used) = mem_used_fraction(&meminfo) {
                values.set(SignalId::RamUsed, used);
            }
        }

        if let Some(used) = read_disk_used(Path::new("/")) {
            values.set(SignalId::DiskUsed, used);
        }

        if let Some(net) = read("/proc/net/dev") {
            if let Some((previous, at)) = &self.previous_net {
                let seconds = at.elapsed().as_secs_f64();
                if let Some((rx, tx)) = net_rates(previous, &net, seconds) {
                    values.set(SignalId::NetRx, normalise_rate(rx));
                    values.set(SignalId::NetTx, normalise_rate(tx));
                }
            }
            self.previous_net = Some((net, Instant::now()));
        }

        if let Some(temp) = read_temperature(Path::new("/sys/class/hwmon")) {
            values.set(SignalId::CpuTemp, temp);
        }

        if let Some((level, charging)) = read_battery(Path::new("/sys/class/power_supply")) {
            values.set(SignalId::BatteryLevel, level);
            values.set(SignalId::BatteryCharging, charging);
        }

        if let Some(on_battery) = self.on_battery() {
            values.set(SignalId::PowerSaving, if on_battery { 1.0 } else { 0.0 });
        }
        if let Some(idle) = self.idle_seconds() {
            values.set(
                SignalId::IdleSeconds,
                (idle / session::IDLE_FULL_SECONDS).clamp(0.0, 1.0),
            );
        }
        if let Some(locked) = self.locked() {
            values.set(SignalId::ScreenLocked, if locked { 1.0 } else { 0.0 });
        }

        if let Some(level) = self.audio_volume() {
            values.set(SignalId::AudioVolume, level);
        }
        if let Some(spectrum) = self
            .listener
            .as_ref()
            .and_then(|listener| listener.latest())
        {
            values.set(SignalId::AudioLevel, spectrum.level);
            values.set(SignalId::AudioBass, spectrum.bass);
            values.set(SignalId::AudioMids, spectrum.mids);
            values.set(SignalId::AudioHighs, spectrum.highs);
            values.set(SignalId::AudioBeat, spectrum.beat);
        }

        if let Some(load) = self.gpu_load() {
            values.set(SignalId::GpuLoad, load);
        }

        if let Some(playing) = self.media_playing() {
            values.set(SignalId::MediaPlaying, playing);
        }

        if let Some((broken, now)) = local_time() {
            let seconds =
                broken.tm_hour as f64 * 3600.0 + broken.tm_min as f64 * 60.0 + broken.tm_sec as f64;
            values.set(SignalId::TimeDay, day_fraction(seconds));
            values.set(SignalId::TimeSeason, ambience::season(&broken));

            if let Some(place) = self.place() {
                let sun = ambience::sun(place, &broken);
                values.set(SignalId::SunHeight, sun.height);
                values.set(SignalId::SunAzimuth, sun.azimuth);
                values.set(SignalId::SunPhase, sun.phase);
                let moon = ambience::moon(place, &broken);
                values.set(SignalId::MoonHeight, moon.height);
                values.set(SignalId::MoonPhase, moon.phase);
                values.set(SignalId::MoonAzimuth, moon.azimuth);
            }

            if let Some(weather) = self.weather(now) {
                values.set(SignalId::WeatherWind, weather.wind);
                values.set(SignalId::WeatherCloud, weather.cloud);
                values.set(SignalId::WeatherTemp, weather.temp);
                values.set(SignalId::WeatherRain, weather.rain);
                values.set(SignalId::WeatherSoon, weather.soon);
                values.set(SignalId::WeatherHumidity, weather.humidity);
                values.set(SignalId::WeatherPressure, weather.pressure);
                values.set(SignalId::WeatherGust, weather.gust);
                values.set(SignalId::WeatherSnow, weather.snow);
                values.set(SignalId::WeatherCode, weather.code);
            }
        }

        values
    }

    /// Motion only counts while the desktop is focused: a pointer that stops
    /// moving loses speed with a time constant, and a pointer hidden behind a
    /// window drops to rest at once.
    fn track_pointer(&mut self, pointer: PointerSample) {
        let now = Instant::now();
        let elapsed = self.pointer.and_then(|(_, at)| {
            let seconds = now.duration_since(at).as_secs_f64();
            (seconds > 0.0).then_some(seconds)
        });
        let position = (pointer.x, pointer.y);
        let decay = match elapsed {
            Some(seconds) => (-seconds / POINTER_SPEED_TAU).exp(),
            None => 0.0,
        };
        self.pointer_speed *= decay;
        if pointer.active {
            if let (Some(((px, py), _)), Some(seconds)) = (self.pointer, elapsed) {
                let instant = pointer_speed((px, py), position, seconds);
                self.pointer_speed = self.pointer_speed.max(instant);
            }
            self.pointer = Some((position, now));
        } else {
            self.pointer_speed = 0.0;
        }
    }

    /// `wpctl` forks, so it is asked at most once a second.
    /// The screensaver answers in milliseconds and forks to do it, so it is
    /// asked twice a second at most.
    fn idle_seconds(&mut self) -> Option<f64> {
        if let Some((at, value)) = self.idle {
            if at.elapsed().as_secs_f64() < 0.5 {
                return value;
            }
        }
        let value = session::read_idle_seconds();
        self.idle = Some((Instant::now(), value));
        value
    }

    /// The lock state changes rarely: once every two seconds is plenty.
    fn locked(&mut self) -> Option<bool> {
        if let Some((at, value)) = self.locked {
            if at.elapsed().as_secs_f64() < 2.0 {
                return value;
            }
        }
        let value = session::read_locked();
        self.locked = Some((Instant::now(), value));
        value
    }

    /// Which way the power is flowing barely moves: ten seconds is generous.
    fn on_battery(&mut self) -> Option<bool> {
        if let Some((at, value)) = self.on_battery {
            if at.elapsed().as_secs_f64() < 10.0 {
                return value;
            }
        }
        let value = session::read_on_battery(Path::new("/sys/class/power_supply"));
        self.on_battery = Some((Instant::now(), value));
        value
    }

    fn audio_volume(&mut self) -> Option<f64> {
        if let Some((at, value)) = self.audio {
            if at.elapsed().as_secs_f64() < 1.0 {
                return Some(value);
            }
        }
        let value = read_audio_volume()?;
        self.audio = Some((Instant::now(), value));
        Some(value)
    }
}

impl Sampler {
    /// Read once: the file is edited by hand and never moves under us.
    fn place(&mut self) -> Option<ambience::Place> {
        if !self.place_read {
            self.place = ambience::read_place(&ambience::config_path());
            self.place_read = true;
        }
        self.place
    }

    /// Re-read at most once a minute: the fetcher writes it on its own clock.
    fn weather(&mut self, now: u64) -> Option<ambience::Weather> {
        if let Some((at, weather)) = self.weather {
            if at.elapsed() < WEATHER_POLL {
                return weather;
            }
        }
        let weather = ambience::read_weather(&ambience::cache_path(), now);
        self.weather = Some((Instant::now(), weather));
        weather
    }
}

impl Sampler {
    /// MPRIS needs a round trip per player, so it is asked at most every two
    /// seconds.
    fn media_playing(&mut self) -> Option<f64> {
        if let Some((at, playing)) = self.media {
            if at.elapsed().as_secs_f64() < 2.0 {
                return Some(playing);
            }
        }
        let playing = read_media_playing()?;
        self.media = Some((Instant::now(), playing));
        Some(playing)
    }

    /// `nvidia-smi` forks, so it is asked at most once a second. sysfs is cheap
    /// and read every poll.
    fn gpu_load(&mut self) -> Option<f64> {
        if let Some(load) = read_gpu_load(Path::new("/sys/class/drm")) {
            return Some(load);
        }
        if let Some((at, load)) = self.gpu {
            if at.elapsed().as_secs_f64() < 1.0 {
                return Some(load);
            }
        }
        let load = read_nvidia_load()?;
        self.gpu = Some((Instant::now(), load));
        Some(load)
    }
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}
