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
    /// Rain still to come: what makes a scene darken before the shower
    /// arrives instead of after.
    pub soon: f64,
    pub humidity: f64,
    /// Falling pressure is the oldest storm warning there is.
    pub pressure: f64,
    /// Gusts run ahead of the mean wind, and that is what a shower leans into.
    pub gust: f64,
    pub snow: f64,
    /// The WMO code divided by a hundred, so `> 0.7` is snow and `> 0.6` is
    /// rain: a scene tests one number instead of a table.
    pub code: f64,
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
        soon: scale("rain_soon_mm", 0.0, 10.0),
        humidity: scale("humidity_pct", 0.0, 100.0),
        pressure: scale("pressure_hpa", 970.0, 1040.0),
        gust: scale("gust_kmh", 0.0, 100.0),
        snow: scale("snow_cm", 0.0, 5.0),
        code: scale("code", 0.0, 100.0),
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

/// Where the year stands: `0` at the December solstice, `0.25` at the March
/// equinox, `0.5` at the June solstice and `0.75` at the September equinox.
/// Only the day of the year matters, so no place is needed.
pub fn season(tm: &libc::tm) -> f64 {
    // Day 354 is 21 December, the solstice; the tropical year sets the scale.
    (tm.tm_yday as f64 - 354.0).rem_euclid(365.2422) / 365.2422
}

/// The moon over `place` at the broken-down local time in `tm`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moon {
    /// `0` below the horizon, `1` straight overhead.
    pub height: f64,
    /// `0` in the east, `0.5` at the top of its arc, `1` in the west.
    pub azimuth: f64,
    /// `0` new, `0.5` half, `1` full.
    pub phase: f64,
}

/// The moon runs on its own clock, about 29.5 days behind the sun's day, so
/// this is the sun's elevation sum with the moon's own longitude, latitude and
/// phase. A degree of accuracy is plenty: the signals land in a scene, not in
/// an almanac.
pub fn moon(place: Place, tm: &libc::tm) -> Moon {
    let days = days_since_j2000(tm);
    let mean_longitude = 218.316 + 13.176396 * days;
    let anomaly = (134.963 + 13.064993 * days).to_radians();
    let distance = (93.272 + 13.229350 * days).to_radians();
    let longitude = (mean_longitude + 6.289 * anomaly.sin()).to_radians();
    let latitude = 5.128 * distance.sin();

    let tilt: f64 = 23.4393_f64.to_radians();
    let (sin_l, cos_l) = longitude.sin_cos();
    let (sin_b, cos_b) = (latitude.to_radians()).sin_cos();
    let (sin_t, cos_t) = tilt.sin_cos();
    let right_ascension = (sin_l * cos_t - sin_b / cos_b * sin_t).atan2(cos_l);
    let declination = (sin_b * cos_t + cos_b * sin_t * sin_l).asin();

    // Sidereal time at Greenwich, plus the place's longitude: the sky's own
    // clock, which is what the moon's hour angle is measured against. `days`
    // already carries the time of day, so the hours are not counted twice.
    let sidereal = 280.46061837 + 360.98564736629 * days + place.longitude;
    let hour_angle = (sidereal - right_ascension.to_degrees()).to_radians();

    let (sin_lat, cos_lat) = place.latitude.to_radians().sin_cos();
    let (sin_dec, cos_dec) = declination.sin_cos();
    let sin_height = (sin_lat * sin_dec + cos_lat * cos_dec * hour_angle.cos()).clamp(-1.0, 1.0);

    // How far the moon stands from the sun along the ecliptic: that angle is
    // the phase, full when the two are opposite.
    let apart = (longitude.to_degrees() - sun_longitude(days)).to_radians();
    let phase = ((1.0 - apart.cos()) * 0.5).clamp(0.0, 1.0);

    Moon {
        height: sin_height.max(0.0),
        azimuth: ((hour_angle.to_degrees() + 90.0) / 180.0).clamp(0.0, 1.0),
        phase,
    }
}

/// Days since the epoch of 2000-01-01 12:00 UT, in the Gregorian calendar.
fn days_since_j2000(tm: &libc::tm) -> f64 {
    let mut year = tm.tm_year as f64 + 1900.0;
    let mut month = tm.tm_mon as f64 + 1.0;
    if month <= 2.0 {
        year -= 1.0;
        month += 12.0;
    }
    let century = (year / 100.0).floor();
    let calendar = 2.0 - century + (century / 4.0).floor();
    let hours = tm.tm_hour as f64 + tm.tm_min as f64 / 60.0 + tm.tm_sec as f64 / 3600.0
        - tm.tm_gmtoff as f64 / 3600.0;
    let julian = (365.25 * (year + 4716.0)).floor()
        + (30.6001 * (month + 1.0)).floor()
        + tm.tm_mday as f64
        + calendar
        - 1524.5
        + hours / 24.0;
    julian - 2451545.0
}

/// The sun's own longitude, only ever used to measure the moon's distance
/// from it.
fn sun_longitude(days: f64) -> f64 {
    let mean = 280.460 + 0.9856474 * days;
    let anomaly = (357.528 + 0.9856003 * days).to_radians();
    (mean + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()).rem_euclid(360.0)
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

    fn date(year: i32, month: i32, day: i32, hour: i32) -> libc::tm {
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        tm.tm_year = year - 1900;
        tm.tm_mon = month - 1;
        tm.tm_mday = day;
        tm.tm_hour = hour;
        tm
    }

    #[test]
    fn the_moon_is_new_when_it_sits_with_the_sun() {
        // 2000-01-06 18:14 UT was a new moon; 2000-01-21 04:40 UT a full one.
        let new = moon(PARIS, &date(2000, 1, 6, 18));
        let full = moon(PARIS, &date(2000, 1, 21, 4));
        assert!(new.phase < 0.02, "new moon: {}", new.phase);
        assert!(full.phase > 0.97, "full moon: {}", full.phase);
    }

    #[test]
    fn the_moon_goes_the_whole_way_round_in_a_month() {
        let mut low: f64 = 1.0;
        let mut high: f64 = 0.0;
        for day in 1..31 {
            for hour in [0, 6, 12, 18] {
                let phase = moon(PARIS, &date(2026, 12, day, hour)).phase;
                low = low.min(phase);
                high = high.max(phase);
            }
        }
        assert!(low < 0.05, "a new moon in the month: {low}");
        assert!(high > 0.95, "and a full one: {high}");
    }

    #[test]
    fn the_moon_rises_over_a_day_like_the_sun() {
        // A waning gibbous in late December stands high after midnight and is
        // gone by noon, which is the shape a wallpaper wants, not an almanac.
        let night = moon(PARIS, &date(2026, 12, 26, 3)).height;
        let noon = moon(PARIS, &date(2026, 12, 26, 12)).height;
        assert!(night > 0.6, "high at night: {night}");
        assert_eq!(noon, 0.0, "below the horizon at noon");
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
            "fetched = 1000\nwind_kmh = 50\ncloud_pct = 80\ntemp_c = 10\nrain_mm = 20\nrain_soon_mm = 2.5\n",
        )
        .unwrap();
        let weather = read_weather(&path, 1000).expect("fresh");
        assert!((weather.wind - 0.5).abs() < 1e-9);
        assert!((weather.cloud - 0.8).abs() < 1e-9);
        assert!((weather.temp - 0.5).abs() < 1e-9);
        assert!((weather.rain - 1.0).abs() < 1e-9, "rain is capped");
        assert!((weather.soon - 0.25).abs() < 1e-9, "rain still to come");
        assert_eq!(
            read_weather(&path, 1000 + WEATHER_STALE_SECONDS + 1),
            None,
            "an old reading is dropped"
        );
    }

    #[test]
    fn the_year_turns_from_the_december_solstice() {
        // 21 December is the solstice, 20 March the equinox, 21 June the other
        // solstice. A season has to land on each of them in turn.
        assert!(
            (season(&tm(354, 12)) - 0.0).abs() < 0.02 || (season(&tm(354, 12)) - 1.0).abs() < 0.02
        );
        let spring = season(&tm(78, 12));
        assert!((spring - 0.25).abs() < 0.03, "March equinox reads {spring}");
        let summer = season(&tm(171, 12));
        assert!((summer - 0.5).abs() < 0.03, "June solstice reads {summer}");
        let autumn = season(&tm(265, 12));
        assert!(
            (autumn - 0.75).abs() < 0.03,
            "September equinox reads {autumn}"
        );
    }

    #[test]
    fn a_weather_cache_with_the_new_fields_reads_them() {
        let path = std::env::temp_dir().join(format!("ondine-weather-{}", std::process::id()));
        std::fs::write(
            &path,
            "fetched = 1000\nwind_kmh = 25\ngust_kmh = 50\nhumidity_pct = 80\n\
             pressure_hpa = 1005\nsnow_cm = 2.5\ncode = 71\n",
        )
        .expect("write");
        let weather = read_weather(&path, 1000).expect("reads");
        assert!((weather.gust - 0.5).abs() < 1e-9, "{}", weather.gust);
        assert!((weather.humidity - 0.8).abs() < 1e-9);
        assert!(
            (weather.pressure - 0.5).abs() < 1e-9,
            "{}",
            weather.pressure
        );
        assert!((weather.snow - 0.5).abs() < 1e-9);
        assert!((weather.code - 0.71).abs() < 1e-9);
        let _ = std::fs::remove_file(&path);
    }
}
