//! Where the desktop is, and what the sky is doing above it.
//!
//! Two small text files, both optional. `$XDG_CONFIG_HOME/ondine/ambience.conf`
//! says where the machine stands; `$XDG_CACHE_HOME/ondine/weather.conf` says
//! what the weather service last answered. Neither is written by the daemon:
//! the location is set by hand, and the cache is refreshed by
//! `scripts/fetch-weather.sh`, so a wallpaper never opens a socket of its own.
//!
//! A missing file leaves the signals at zero, which is what a scene with no
//! rule bound to them already shows.

use std::path::{Path, PathBuf};

/// A weather reading older than this is not worth showing.
pub const WEATHER_STALE_SECONDS: u64 = 2 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
}

/// Height of the sun over the horizon, the sweep of its arc, and how lit the
/// sky is: enough for a scene to tell dawn from noon from a winter afternoon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    /// `0` below the horizon, `1` straight overhead.
    pub height: f64,
    /// `0` at the horizon in the east, `0.5` at the top of the arc, `1` at the
    /// horizon in the west.
    pub azimuth: f64,
    /// `0` night, `1` full day, the twilight in between.
    pub phase: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weather {
    pub wind: f64,
    pub cloud: f64,
    pub temp: f64,
    pub rain: f64,
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from(".config"));
    base.join("ondine/ambience.conf")
}

pub fn cache_path() -> PathBuf {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache")))
        .unwrap_or_else(|| PathBuf::from(".cache"));
    base.join("ondine/weather.conf")
}

/// `key = value` lines, `#` for comments. Anything unparsable is ignored: a
/// half-written file should not take the wallpaper down with it.
fn entries(text: &str) -> Vec<(&str, &str)> {
    text.lines()
        .map(|line| line.split('#').next().unwrap_or("").trim())
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect()
}

fn number(entries: &[(&str, &str)], key: &str) -> Option<f64> {
    entries
        .iter()
        .find(|(name, _)| *name == key)
        .and_then(|(_, value)| value.parse::<f64>().ok())
        .filter(|value| value.is_finite())
}

pub fn read_place(path: &Path) -> Option<Place> {
    let text = std::fs::read_to_string(path).ok()?;
    let entries = entries(&text);
    let place = Place {
        latitude: number(&entries, "latitude")?,
        longitude: number(&entries, "longitude")?,
    };
    (place.latitude.abs() <= 90.0 && place.longitude.abs() <= 180.0).then_some(place)
}

/// Reads the weather cache. `None` when the file is missing, unreadable, or
/// older than [`WEATHER_STALE_SECONDS`], so a forgotten fetch script ages out
/// instead of showing yesterday's rain forever.
pub fn read_weather(path: &Path, now: u64) -> Option<Weather> {
    let text = std::fs::read_to_string(path).ok()?;
    let entries = entries(&text);
    let fetched = number(&entries, "fetched")?;
    if now.saturating_sub(fetched as u64) > WEATHER_STALE_SECONDS {
        return None;
    }
    let scale = |key: &str, low: f64, high: f64| {
        number(&entries, key)
            .map(|value| ((value - low) / (high - low)).clamp(0.0, 1.0))
            .unwrap_or(0.0)
    };
    Some(Weather {
        wind: scale("wind_kmh", 0.0, 100.0),
        cloud: scale("cloud_pct", 0.0, 100.0),
        temp: scale("temp_c", -20.0, 40.0),
        rain: scale("rain_mm", 0.0, 10.0),
    })
}

/// The sun over `place` at the broken-down local time in `tm`.
///
/// The usual low-precision solar position: good to a fraction of a degree,
/// which is all a wallpaper needs, and it needs no ephemeris table.
pub fn sun(place: Place, tm: &libc::tm) -> Sun {
    let day = (tm.tm_yday + 1) as f64;
    let hour = tm.tm_hour as f64 + tm.tm_min as f64 / 60.0 + tm.tm_sec as f64 / 3600.0
        - tm.tm_gmtoff as f64 / 3600.0;
    let day_angle = 2.0 * std::f64::consts::PI / 365.0 * (day - 1.0 + (hour - 12.0) / 24.0);
    let (sin_g, cos_g) = day_angle.sin_cos();
    let (sin_2g, cos_2g) = (2.0 * day_angle).sin_cos();
    let (sin_3g, cos_3g) = (3.0 * day_angle).sin_cos();

    let equation_of_time = 229.18
        * (0.000075 + 0.001868 * cos_g - 0.032077 * sin_g - 0.014615 * cos_2g - 0.040849 * sin_2g);
    let declination = 0.006918 - 0.399912 * cos_g + 0.070257 * sin_g - 0.006758 * cos_2g
        + 0.000907 * sin_2g
        - 0.002697 * cos_3g
        + 0.001480 * sin_3g;

    let minutes = tm.tm_hour as f64 * 60.0 + tm.tm_min as f64 + tm.tm_sec as f64 / 60.0;
    let offset = equation_of_time + 4.0 * place.longitude - tm.tm_gmtoff as f64 / 60.0;
    let hour_angle = (minutes + offset) / 4.0 - 180.0;

    let (lat, ha) = (place.latitude.to_radians(), hour_angle.to_radians());
    let (sin_lat, cos_lat) = lat.sin_cos();
    let (sin_dec, cos_dec) = declination.sin_cos();
    let cos_zenith = (sin_lat * sin_dec + cos_lat * cos_dec * ha.cos()).clamp(-1.0, 1.0);
    let elevation = std::f64::consts::FRAC_PI_2 - cos_zenith.acos();
    let sin_elevation = elevation.sin();

    // The sweep is the hour angle: the sun sits at 0.5 straight south (in the
    // north) and travels at a steady rate either side of it, which is what a
    // scene wants to see. The compass bearing would need the zenith angle and
    // folds at the top of the arc, where nothing is visible anyway.
    let azimuth = ((hour_angle + 90.0) / 180.0).clamp(0.0, 1.0);

    Sun {
        height: sin_elevation.clamp(0.0, 1.0),
        azimuth,
        phase: ((sin_elevation + 0.18) / 0.30).clamp(0.0, 1.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tm(yday: i32, hour: i32) -> libc::tm {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        tm.tm_yday = yday;
        tm.tm_hour = hour;
        tm
    }

    const PARIS: Place = Place {
        latitude: 48.85,
        longitude: 2.35,
    };

    #[test]
    fn the_sun_is_higher_at_noon_than_at_midnight() {
        let noon = sun(PARIS, &tm(171, 13));
        let midnight = sun(PARIS, &tm(171, 1));
        assert!(noon.height > 0.8, "summer noon: {}", noon.height);
        assert_eq!(midnight.height, 0.0, "the sun is down");
        assert!(noon.phase > 0.95);
        assert_eq!(midnight.phase, 0.0);
    }

    #[test]
    fn a_summer_noon_stands_higher_than_a_winter_one() {
        let june = sun(PARIS, &tm(171, 13)).height;
        let december = sun(PARIS, &tm(355, 13)).height;
        assert!(june > december + 0.4, "june {june} vs december {december}");
    }

    #[test]
    fn the_arc_runs_from_rising_to_setting() {
        let morning = sun(PARIS, &tm(171, 8)).azimuth;
        let evening = sun(PARIS, &tm(171, 20)).azimuth;
        assert!(morning < 0.35, "morning: {morning}");
        assert!(evening > 0.65, "evening: {evening}");
        assert!(morning < evening);
    }

    #[test]
    fn the_northern_lights_never_set() {
        let tromso = Place {
            latitude: 69.65,
            longitude: 18.96,
        };
        let midnight = sun(tromso, &tm(171, 0));
        assert!(midnight.height > 0.0, "midnight sun: {}", midnight.height);
    }

    #[test]
    fn a_place_needs_both_numbers() {
        let root = std::env::temp_dir().join(format!("ondine-place-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("ambience.conf");
        std::fs::write(&path, "# where\nlatitude = 48.85\n").unwrap();
        assert_eq!(read_place(&path), None, "no longitude, no place");
        std::fs::write(&path, "latitude = 48.85\nlongitude = 2.35\n").unwrap();
        assert_eq!(read_place(&path), Some(PARIS));
        std::fs::write(&path, "latitude = 120\nlongitude = 2.35\n").unwrap();
        assert_eq!(read_place(&path), None, "latitude stops at the poles");
    }

    #[test]
    fn weather_is_normalised_and_goes_stale() {
        let root = std::env::temp_dir().join(format!("ondine-weather-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("weather.conf");
        std::fs::write(
            &path,
            "fetched = 1000\nwind_kmh = 50\ncloud_pct = 80\ntemp_c = 10\nrain_mm = 20\n",
        )
        .unwrap();
        let weather = read_weather(&path, 1000).expect("fresh");
        assert!((weather.wind - 0.5).abs() < 1e-9);
        assert!((weather.cloud - 0.8).abs() < 1e-9);
        assert!((weather.temp - 0.5).abs() < 1e-9);
        assert!((weather.rain - 1.0).abs() < 1e-9, "rain is capped");
        assert_eq!(
            read_weather(&path, 1000 + WEATHER_STALE_SECONDS + 1),
            None,
            "an old reading is dropped"
        );
    }
}
