use crate::ast::{CmpOp, Finish, Modifier, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Energy,
    Reach,
    Phase,
    Spread,
    Tint,
    Glow,
}

impl Channel {
    pub const ORDER: [Channel; 6] = [
        Channel::Energy,
        Channel::Reach,
        Channel::Phase,
        Channel::Spread,
        Channel::Tint,
        Channel::Glow,
    ];

    pub fn index(self) -> usize {
        match self {
            Channel::Energy => 0,
            Channel::Reach => 1,
            Channel::Phase => 2,
            Channel::Spread => 3,
            Channel::Tint => 4,
            Channel::Glow => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Channel::Energy => "energy",
            Channel::Reach => "reach",
            Channel::Phase => "phase",
            Channel::Spread => "spread",
            Channel::Tint => "tint",
            Channel::Glow => "glow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalId {
    CpuLoad,
    CpuTemp,
    RamUsed,
    DiskUsed,
    NetRx,
    NetTx,
    BatteryLevel,
    BatteryCharging,
    AudioVolume,
    TimeDay,
    GpuLoad,
    MediaPlaying,
    FocusChanged,
    PointerX,
    PointerY,
    PointerSpeed,
    PointerActive,
    SunHeight,
    SunAzimuth,
    SunPhase,
    WeatherWind,
    WeatherCloud,
    WeatherTemp,
    WeatherRain,
    WeatherSoon,
    MoonPhase,
    MoonHeight,
    MoonAzimuth,
    TimeSeason,
    WeatherHumidity,
    WeatherPressure,
    WeatherGust,
    WeatherSnow,
    WeatherCode,
    IdleSeconds,
    ScreenLocked,
    PowerSaving,
    AudioLevel,
    AudioBass,
    AudioMids,
    AudioHighs,
    AudioBeat,
}

impl SignalId {
    pub const ALL: [SignalId; 42] = [
        SignalId::CpuLoad,
        SignalId::CpuTemp,
        SignalId::RamUsed,
        SignalId::DiskUsed,
        SignalId::NetRx,
        SignalId::NetTx,
        SignalId::BatteryLevel,
        SignalId::BatteryCharging,
        SignalId::AudioVolume,
        SignalId::TimeDay,
        SignalId::GpuLoad,
        SignalId::MediaPlaying,
        SignalId::FocusChanged,
        SignalId::PointerX,
        SignalId::PointerY,
        SignalId::PointerSpeed,
        SignalId::PointerActive,
        SignalId::SunHeight,
        SignalId::SunAzimuth,
        SignalId::SunPhase,
        SignalId::WeatherWind,
        SignalId::WeatherCloud,
        SignalId::WeatherTemp,
        SignalId::WeatherRain,
        SignalId::WeatherSoon,
        SignalId::MoonPhase,
        SignalId::MoonHeight,
        SignalId::MoonAzimuth,
        SignalId::TimeSeason,
        SignalId::WeatherHumidity,
        SignalId::WeatherPressure,
        SignalId::WeatherGust,
        SignalId::WeatherSnow,
        SignalId::WeatherCode,
        SignalId::IdleSeconds,
        SignalId::ScreenLocked,
        SignalId::PowerSaving,
        SignalId::AudioLevel,
        SignalId::AudioBass,
        SignalId::AudioMids,
        SignalId::AudioHighs,
        SignalId::AudioBeat,
    ];

    pub const COUNT: usize = Self::ALL.len();

    pub fn index(self) -> usize {
        match self {
            SignalId::CpuLoad => 0,
            SignalId::CpuTemp => 1,
            SignalId::RamUsed => 2,
            SignalId::DiskUsed => 3,
            SignalId::NetRx => 4,
            SignalId::NetTx => 5,
            SignalId::BatteryLevel => 6,
            SignalId::BatteryCharging => 7,
            SignalId::AudioVolume => 8,
            SignalId::TimeDay => 9,
            SignalId::GpuLoad => 10,
            SignalId::MediaPlaying => 11,
            SignalId::FocusChanged => 12,
            SignalId::PointerX => 13,
            SignalId::PointerY => 14,
            SignalId::PointerSpeed => 15,
            SignalId::PointerActive => 16,
            SignalId::SunHeight => 17,
            SignalId::SunAzimuth => 18,
            SignalId::SunPhase => 19,
            SignalId::WeatherWind => 20,
            SignalId::WeatherCloud => 21,
            SignalId::WeatherTemp => 22,
            SignalId::WeatherRain => 23,
            SignalId::WeatherSoon => 24,
            SignalId::MoonPhase => 25,
            SignalId::MoonHeight => 26,
            SignalId::MoonAzimuth => 27,
            SignalId::TimeSeason => 28,
            SignalId::WeatherHumidity => 29,
            SignalId::WeatherPressure => 30,
            SignalId::WeatherGust => 31,
            SignalId::WeatherSnow => 32,
            SignalId::WeatherCode => 33,
            SignalId::IdleSeconds => 34,
            SignalId::ScreenLocked => 35,
            SignalId::PowerSaving => 36,
            SignalId::AudioLevel => 37,
            SignalId::AudioBass => 38,
            SignalId::AudioMids => 39,
            SignalId::AudioHighs => 40,
            SignalId::AudioBeat => 41,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SignalId::CpuLoad => "cpu.load",
            SignalId::CpuTemp => "cpu.temp",
            SignalId::RamUsed => "ram.used",
            SignalId::DiskUsed => "disk.used",
            SignalId::NetRx => "net.rx",
            SignalId::NetTx => "net.tx",
            SignalId::BatteryLevel => "battery.level",
            SignalId::BatteryCharging => "battery.charging",
            SignalId::AudioVolume => "audio.volume",
            SignalId::TimeDay => "time.day",
            SignalId::GpuLoad => "gpu.load",
            SignalId::MediaPlaying => "media.playing",
            SignalId::FocusChanged => "focus.changed",
            SignalId::PointerX => "pointer.x",
            SignalId::PointerY => "pointer.y",
            SignalId::PointerSpeed => "pointer.speed",
            SignalId::PointerActive => "pointer.active",
            SignalId::SunHeight => "sun.height",
            SignalId::SunAzimuth => "sun.azimuth",
            SignalId::SunPhase => "sun.phase",
            SignalId::WeatherWind => "weather.wind",
            SignalId::WeatherCloud => "weather.cloud",
            SignalId::WeatherTemp => "weather.temp",
            SignalId::WeatherRain => "weather.rain",
            SignalId::WeatherSoon => "weather.soon",
            SignalId::MoonPhase => "moon.phase",
            SignalId::MoonHeight => "moon.height",
            SignalId::MoonAzimuth => "moon.azimuth",
            SignalId::TimeSeason => "time.season",
            SignalId::WeatherHumidity => "weather.humidity",
            SignalId::WeatherPressure => "weather.pressure",
            SignalId::WeatherGust => "weather.gust",
            SignalId::WeatherSnow => "weather.snow",
            SignalId::WeatherCode => "weather.code",
            SignalId::IdleSeconds => "idle.seconds",
            SignalId::ScreenLocked => "screen.locked",
            SignalId::PowerSaving => "power.saving",
            SignalId::AudioLevel => "audio.level",
            SignalId::AudioBass => "audio.bass",
            SignalId::AudioMids => "audio.mids",
            SignalId::AudioHighs => "audio.highs",
            SignalId::AudioBeat => "audio.beat",
        }
    }

    /// What the value means and where it comes from, for `ondine signals`.
    pub fn describe(self) -> &'static str {
        match self {
            SignalId::CpuLoad => "0..1 busy fraction, /proc/stat",
            SignalId::CpuTemp => "0..1, 20 C..100 C, hwmon",
            SignalId::RamUsed => "0..1 used, /proc/meminfo",
            SignalId::DiskUsed => "0..1 used on /, statvfs",
            SignalId::NetRx => "0..1, 12.5 MB/s, /proc/net/dev",
            SignalId::NetTx => "0..1, 12.5 MB/s, /proc/net/dev",
            SignalId::BatteryLevel => "0..1 charge, power_supply",
            SignalId::BatteryCharging => "1 charging, 0 not, power_supply",
            SignalId::AudioVolume => "0..1 sink volume, wpctl",
            SignalId::TimeDay => "0..1 of the local day, 0.5 is noon",
            SignalId::GpuLoad => "0..1 busy, gpu_busy_percent or nvidia-smi",
            SignalId::MediaPlaying => "1 while a player is playing, MPRIS",
            SignalId::FocusChanged => "1 for one tick after the active window changed",
            SignalId::PointerX => "0..1 cursor across the desktop, KWin script",
            SignalId::PointerY => "0..1 cursor across the desktop, KWin script",
            SignalId::PointerSpeed => "0..1, 2 screen widths per second, KWin script",
            SignalId::PointerActive => "1 while the desktop has focus, KWin script",
            SignalId::SunHeight => "0..1 elevation of the sun, 0 below the horizon",
            SignalId::SunAzimuth => "0..1 of the sun's arc, 0.5 at the top",
            SignalId::SunPhase => "0 night, 1 full day, twilight between",
            SignalId::WeatherWind => "0..1, 0..100 km/h, weather cache",
            SignalId::WeatherCloud => "0..1 cloud cover, weather cache",
            SignalId::WeatherTemp => "0..1, -20 C..40 C, weather cache",
            SignalId::WeatherRain => "0..1 precipitation, weather cache",
            SignalId::WeatherSoon => "0..1 rain due within three hours, weather cache",
            SignalId::MoonPhase => "0 new moon, 0.5 half, 1 full",
            SignalId::MoonHeight => "0..1 elevation of the moon, 0 below the horizon",
            SignalId::MoonAzimuth => "0..1 of the moon's arc, 0.5 at the top",
            SignalId::TimeSeason => "0..1 of the year from the December solstice",
            SignalId::WeatherHumidity => "0..1 relative humidity, weather cache",
            SignalId::WeatherPressure => "0..1, 970..1040 hPa, weather cache",
            SignalId::WeatherGust => "0..1, 0..100 km/h gust, weather cache",
            SignalId::WeatherSnow => "0..1 snowfall, 5 cm/h maps to 1, weather cache",
            SignalId::WeatherCode => {
                "WMO weather code, /100 so rain reads 0.6..0.7 and snow 0.7..0.8"
            }
            SignalId::IdleSeconds => "0..1, 0..30 min without input, screensaver over D-Bus",
            SignalId::ScreenLocked => "1 while the session is locked, logind or screensaver",
            SignalId::PowerSaving => "1 while running on battery, power_supply",
            SignalId::AudioLevel => "0..1 mean spectrum level, cava",
            SignalId::AudioBass => "0..1 lowest third of the spectrum, cava",
            SignalId::AudioMids => "0..1 middle third of the spectrum, cava",
            SignalId::AudioHighs => "0..1 top third of the spectrum, cava",
            SignalId::AudioBeat => "1 on the frame a beat lands, cava",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ease {
    Linear,
    InQuad,
    OutQuad,
    InOutQuad,
    InCubic,
    OutCubic,
    InOutCubic,
    InSine,
    OutSine,
    InOutSine,
    InBack,
    OutBack,
}

impl Ease {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "linear" => Ease::Linear,
            "in_quad" => Ease::InQuad,
            "out_quad" => Ease::OutQuad,
            "in_out_quad" => Ease::InOutQuad,
            "in_cubic" => Ease::InCubic,
            "out_cubic" => Ease::OutCubic,
            "in_out_cubic" => Ease::InOutCubic,
            "in_sine" => Ease::InSine,
            "out_sine" => Ease::OutSine,
            "in_out_sine" => Ease::InOutSine,
            "in_back" => Ease::InBack,
            "out_back" => Ease::OutBack,
            _ => return None,
        })
    }
}

impl Ease {
    pub fn apply(self, x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        match self {
            Ease::Linear => x,
            Ease::InQuad => x * x,
            Ease::OutQuad => 1.0 - (1.0 - x) * (1.0 - x),
            Ease::InOutQuad => {
                if x < 0.5 {
                    2.0 * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(2) / 2.0
                }
            }
            Ease::InCubic => x * x * x,
            Ease::OutCubic => 1.0 - (1.0 - x).powi(3),
            Ease::InOutCubic => {
                if x < 0.5 {
                    4.0 * x * x * x
                } else {
                    1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
                }
            }
            Ease::InSine => 1.0 - (x * std::f64::consts::FRAC_PI_2).cos(),
            Ease::OutSine => (x * std::f64::consts::FRAC_PI_2).sin(),
            Ease::InOutSine => -((std::f64::consts::PI * x).cos() - 1.0) / 2.0,
            Ease::InBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                c3 * x * x * x - c1 * x * x
            }
            Ease::OutBack => {
                let c1 = 1.70158;
                let c3 = c1 + 1.0;
                1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ActionKind {
    Push {
        value: Value,
        decay_s: f64,
        ease: Ease,
    },
    Hold(Value),
    Release,
}

/// What an action may steer. The strands are the logo, the other four are the
/// luminous layers; a scene that never names a layer keeps it still.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Strands,
    Filaments,
    Stars,
    Ripple,
    Caustic,
    Smoke,
    Crystal,
    Ocean,
    Aurora,
    Moon,
    Precip,
    Ridge,
    Bolt,
    Frond,
    Surface,
}

/// A value a rule hands to a channel. A literal is settled at build time; a
/// formula over signals and `let` bindings is recomputed at every tick, which
/// is what lets wind drive an amount continuously instead of in steps.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Fixed(f64),
    Formula(Formula),
}

impl Value {
    pub fn fixed(&self) -> Option<f64> {
        match self {
            Value::Fixed(value) => Some(*value),
            Value::Formula(_) => None,
        }
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Value::Fixed(value)
    }
}

/// An expression the daemon evaluates each tick: a signal, a `let` binding, or
/// arithmetic and functions over the two.
#[derive(Debug, Clone, PartialEq)]
pub enum Formula {
    Lit(f64),
    Signal(SignalId),
    Let(String),
    Neg(Box<Formula>),
    Binary(crate::ast::Op, Box<Formula>, Box<Formula>),
    Call(String, Vec<Formula>),
}

/// The functions a formula may call. Shared with the build-time evaluator so a
/// constant and a live value cannot disagree.
pub fn call(name: &str, args: &[f64]) -> Option<f64> {
    let n = args.len();
    Some(match name {
        "abs" if n == 1 => args[0].abs(),
        "min" if n == 2 => args[0].min(args[1]),
        "max" if n == 2 => args[0].max(args[1]),
        "pow" if n == 2 => args[0].powf(args[1]),
        "floor" if n == 1 => args[0].floor(),
        "clamp" if n == 3 => args[0].clamp(args[1], args[2]),
        "lerp" if n == 3 => args[0] + (args[1] - args[0]) * args[2],
        "smoothstep" if n == 3 => {
            let t = ((args[2] - args[0]) / (args[1] - args[0])).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        }
        _ => return None,
    })
}

/// How often, or on what, a rule runs.
#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    /// A value crossing a threshold, on the rising edge. The value is a
    /// signal, a `let`, or arithmetic over the two, so a scene can react to
    /// a combination (`heat`) instead of one reading at a time.
    Value {
        value: Formula,
        condition: Option<(CmpOp, f64)>,
    },
    /// A period, measured in seconds of running time.
    Every { period_s: f64 },
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledAction {
    pub target: Target,
    pub channel: Channel,
    pub kind: ActionKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledRule {
    pub trigger: Trigger,
    pub actions: Vec<CompiledAction>,
}

/// A layer's colour: where it sits in the palette, and the colour that
/// position held when the scene was built. A layer that names no colour keeps a
/// fixed one, which is why the position is optional: only a sampled colour can
/// move when the palette follows a value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub pos: Option<f64>,
    pub rgba: Rgba,
}

impl Ink {
    pub fn fixed(rgba: Rgba) -> Self {
        Self { pos: None, rgba }
    }

    pub fn sampled(pos: f64, rgba: Rgba) -> Self {
        Self {
            pos: Some(pos),
            rgba,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    /// `let` bindings, already in the order they were written: a binding may
    /// only name an earlier one, so one pass evaluates the lot.
    pub lets: Vec<(String, Formula)>,
    pub rules: Vec<CompiledRule>,
    /// The live value the palette slides with, when the scene wrote
    /// `palette: […] follows <value>`.
    pub palette_follow: Option<Formula>,
}

impl Program {
    /// True when a rule steers `channel` on `target`. A layer that no rule names
    /// folds its channels to zero in the generated shader, so it cannot move at
    /// all, and a layer named by one rule does not hear the others.
    pub fn drives(&self, target: Target, channel: Channel) -> bool {
        self.rules
            .iter()
            .flat_map(|rule| rule.actions.iter())
            .any(|action| action.target == target && action.channel == channel)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct FamilyTable {
    pub count: u32,
    pub alias: String,
    pub radius_a: f64,
    pub radius_b: f64,
    pub sweep: Vec<f64>,
    pub reach: Vec<f64>,
    pub width: f64,
    pub dot: f64,
    pub colors: Vec<Rgba>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilamentTable {
    /// Level sets drawn across the field; more lines means tighter spacing.
    pub count: f64,
    /// Noise frequency, in screen heights.
    pub scale: f64,
    /// How far the domain warp bends the lines.
    pub warp: f64,
    /// Field velocity, screen heights per second.
    pub drift: f64,
    /// Half thickness of a line, in level-set units.
    pub width: f64,
    pub opacity: f64,
    pub color: Ink,
    /// Density of the specks scattered over the layer, 0 disables them.
    pub dust: f64,
}

impl Default for FilamentTable {
    fn default() -> Self {
        Self {
            count: 90.0,
            scale: 2.6,
            warp: 0.55,
            drift: 0.02,
            width: 0.02,
            opacity: 0.5,
            color: Ink::fixed(Rgba::new(0.5, 0.85, 0.75, 1.0)),
            dust: 0.35,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StarTable {
    /// Number of cells that may hold a star; the sky keeps about half of them.
    pub count: f64,
    /// Radius in pixels at the reference size.
    pub size: f64,
    pub brightness: f64,
    /// Depth of the blink, 0 freezes the sky.
    pub twinkle: f64,
    pub color: Ink,
}

impl Default for StarTable {
    fn default() -> Self {
        Self {
            count: 420.0,
            size: 1.4,
            brightness: 0.6,
            twinkle: 0.5,
            color: Ink::fixed(Rgba::new(0.88, 1.0, 0.96, 1.0)),
        }
    }
}

/// Expanding fronts on a liquid surface: drop sources that keep sending rings
/// outwards, fading as they travel and interfering where they meet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RippleTable {
    /// Drop sources, laid out on a jittered grid over the frame.
    pub sources: f64,
    /// Radius the front reaches over one drop cycle, screen heights.
    pub reach: f64,
    /// Rings between a source and the front edge.
    pub waves: f64,
    /// How fast the fronts fade with distance, per screen height.
    pub decay: f64,
    /// Half thickness of a front, in ring units.
    pub width: f64,
    pub opacity: f64,
    pub color: Ink,
    /// Light in the water itself, under the fronts.
    pub body: f64,
    /// How much the surface bends the fronts, so they wobble as they travel.
    pub refract: f64,
}

impl Default for RippleTable {
    fn default() -> Self {
        Self {
            sources: 6.0,
            reach: 1.30,
            waves: 9.0,
            decay: 1.2,
            width: 0.05,
            opacity: 0.50,
            color: Ink::fixed(Rgba::new(0.6, 0.9, 1.0, 1.0)),
            body: 0.20,
            refract: 0.35,
        }
    }
}

/// The bright web a moving water surface throws on the bottom: a warped lattice
/// where the bent surface focuses light into thin, rounded cells.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CausticTable {
    /// Density of the wave field across the frame.
    pub scale: f64,
    /// Speed of the surface, in lattice cells per second.
    pub speed: f64,
    /// Directional slide of the whole pattern.
    pub drift: f64,
    /// How hard the surface bends the light: the higher, the more the frames
    /// fold, and a fold is where a caustic curve appears.
    pub refract: f64,
    /// Thickness of a bright curve, in pixels of its own gradient.
    pub sharpness: f64,
    pub opacity: f64,
    pub color: Ink,
    /// Fill light between the bright lines, the pool floor.
    pub body: f64,
}

impl Default for CausticTable {
    fn default() -> Self {
        Self {
            scale: 6.0,
            speed: 0.30,
            drift: 0.05,
            refract: 0.85,
            sharpness: 2.0,
            opacity: 0.55,
            color: Ink::fixed(Rgba::new(0.55, 0.95, 0.95, 1.0)),
            body: 0.25,
        }
    }
}

/// A drifting volume: plumes and billows that keep their shape while they
/// travel, and veil whatever sits behind them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmokeTable {
    /// Noise frequency of the plume, in screen heights.
    pub scale: f64,
    /// How fast the volume travels.
    pub speed: f64,
    /// How far the flow curls the plume out of shape.
    pub billow: f64,
    /// Softness of the edge between smoke and air.
    pub softness: f64,
    /// How much of the frame the plume covers, 0..1.
    pub density: f64,
    pub opacity: f64,
    pub color: Ink,
    /// How strongly the volume veils what is behind it.
    pub body: f64,
}

impl Default for SmokeTable {
    fn default() -> Self {
        Self {
            scale: 1.8,
            speed: 0.08,
            billow: 0.9,
            softness: 0.28,
            density: 0.46,
            opacity: 0.55,
            color: Ink::fixed(Rgba::new(0.78, 0.86, 0.95, 1.0)),
            body: 0.55,
        }
    }
}

/// Jittered cells with their boundaries lit: frost, shards, cracked earth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrystalTable {
    /// Cells across the short side of the frame.
    pub scale: f64,
    /// How far the cell edges are pushed out of true.
    pub warp: f64,
    /// Half thickness of a lit edge, in cell units.
    pub edge: f64,
    /// Difference in brightness between neighbouring facets.
    pub facet: f64,
    pub opacity: f64,
    pub color: Ink,
    /// How much the facets fill, rather than only their edges.
    pub body: f64,
}

impl Default for CrystalTable {
    fn default() -> Self {
        Self {
            scale: 4.5,
            warp: 0.45,
            edge: 0.02,
            facet: 0.45,
            opacity: 0.6,
            color: Ink::fixed(Rgba::new(0.75, 0.9, 1.0, 1.0)),
            body: 0.35,
        }
    }
}

/// A sea seen in perspective: crests that tighten toward the horizon and a
/// path of light under the centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OceanTable {
    /// Where the sea meets the sky, in screen heights from the bottom.
    pub horizon: f64,
    /// Amplitude of the crests.
    pub swell: f64,
    /// Crests between the horizon and the viewer.
    pub chop: f64,
    /// Strength of the path of light.
    pub glitter: f64,
    /// How much distance washes the sea out.
    pub haze: f64,
    pub opacity: f64,
    pub color: Ink,
    /// Light in the water, deeper than the crests.
    pub body: f64,
}

impl Default for OceanTable {
    fn default() -> Self {
        Self {
            horizon: 0.62,
            swell: 0.16,
            chop: 9.0,
            glitter: 0.65,
            haze: 0.45,
            opacity: 0.9,
            color: Ink::fixed(Rgba::new(0.16, 0.34, 0.42, 1.0)),
            body: 0.35,
        }
    }
}

/// Curtains of light hanging from a wobbling line, brightest where they fold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AuroraTable {
    /// Ribbons in the sky, 1 to 5.
    pub ribbons: f64,
    /// How far down a ribbon reaches, in screen heights.
    pub fall: f64,
    /// Sideways frequency of the fold.
    pub scale: f64,
    /// How far the fold swings a ribbon up and down.
    pub sway: f64,
    /// Where the highest ribbon hangs, in screen heights from the top.
    pub top: f64,
    /// Gap between two ribbons.
    pub gap: f64,
    pub opacity: f64,
    pub color: Ink,
    /// Colour held low in the curtain, where the light is older.
    pub body: f64,
}

impl Default for AuroraTable {
    fn default() -> Self {
        Self {
            ribbons: 3.0,
            fall: 0.42,
            scale: 1.6,
            sway: 0.16,
            top: 0.10,
            gap: 0.12,
            opacity: 0.70,
            color: Ink::fixed(Rgba::new(0.42, 1.0, 0.72, 1.0)),
            body: 0.45,
        }
    }
}

/// The moon over the scene: a disc whose lit limb follows the phase, with the
/// air around it lit by the same glow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoonTable {
    /// Centre of the disc, in fractions of the frame.
    pub x: f64,
    pub y: f64,
    /// Radius, in fractions of the frame height.
    pub size: f64,
    /// 0 new, 0.5 half, 1 full: the width of the lit limb. Baked, unless
    /// `live_phase` says the disc follows the real moon.
    pub phase: f64,
    /// True when the scene wrote `phase: live`: the shader reads the daemon's
    /// moon phase instead of this number.
    pub live_phase: bool,
    /// True when the scene wrote `y: live`: the disc rises and sets.
    pub live_y: bool,
    /// Reach of the halo around the disc, 0 leaves the sky alone.
    pub halo: f64,
    pub opacity: f64,
    pub color: Ink,
}

impl Default for MoonTable {
    fn default() -> Self {
        Self {
            x: 0.24,
            y: 0.22,
            size: 0.055,
            phase: 0.5,
            live_phase: false,
            live_y: false,
            halo: 0.45,
            opacity: 0.95,
            color: Ink::fixed(Rgba::new(0.94, 0.96, 0.99, 1.0)),
        }
    }
}

/// Stems the daemon simulates: a bed of grass, reeds or kelp.
///
/// The shader draws what the solver hands it, one texel per node; these are the
/// numbers it needs to place the bed and to know how to shade it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrondTable {
    /// Stems across the frame, 1..32.
    pub count: u32,
    /// Nodes per stem, 2..16. The solver is given the same number.
    pub segments: u32,
    /// Width the bed occupies, in fractions of the frame.
    pub spread: f64,
    /// Height of a stem, in fractions of the frame height.
    pub height: f64,
    /// Half width at the root, in fractions of the frame height.
    pub width: f64,
    /// Width at the tip, as a share of the root's.
    pub taper: f64,
    /// Where the roots stand, in fractions of the frame from the bottom.
    pub anchor: f64,
    /// How much of the solved motion reaches the picture, 0 to keep the bed
    /// still.
    pub motion: f64,
    pub opacity: f64,
    pub color: Ink,
}

impl Default for FrondTable {
    fn default() -> Self {
        Self {
            count: 24,
            segments: 9,
            spread: 0.92,
            height: 0.46,
            width: 0.004,
            taper: 0.18,
            anchor: 0.04,
            motion: 1.0,
            opacity: 1.0,
            color: Ink::fixed(Rgba::new(0.36, 0.48, 0.30, 1.0)),
        }
    }
}

/// A water surface the daemon simulates: a height field the shader reads back as
/// a moving line, a shaded body and the glint on its crests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurfaceTable {
    /// Water line, in fractions of the frame from the bottom.
    pub level: f64,
    /// How deep the water shows below the line, in fractions of the frame.
    pub depth: f64,
    /// How much of the solved motion reaches the picture.
    pub motion: f64,
    /// Brightness of the line where the water meets the air.
    pub crest: f64,
    /// How much of the sky above is reflected in the water.
    pub reflection: f64,
    pub opacity: f64,
    pub color: Ink,
}

impl Default for SurfaceTable {
    fn default() -> Self {
        Self {
            level: 0.34,
            depth: 0.34,
            motion: 1.0,
            crest: 0.55,
            reflection: 0.45,
            opacity: 0.92,
            color: Ink::fixed(Rgba::new(0.05, 0.12, 0.20, 1.0)),
        }
    }
}

/// Fall in the air: rain or snow, from one parameter set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecipTable {
    /// Drops across the short side.
    pub count: f64,
    /// Speed of the fall, in cells per second.
    pub speed: f64,
    /// Sideways drift per unit of fall; 0 is straight down, 1 is 45 degrees.
    pub slant: f64,
    /// Half width of a drop, in cell units.
    pub width: f64,
    /// Length of the streak, in cell units; near zero gives round flakes.
    pub length: f64,
    pub opacity: f64,
    pub color: Ink,
    /// How much the drops glint, and how unevenly.
    pub body: f64,
}

impl Default for PrecipTable {
    fn default() -> Self {
        Self {
            count: 42.0,
            speed: 1.6,
            slant: 0.18,
            width: 0.035,
            length: 0.55,
            opacity: 0.5,
            color: Ink::fixed(Rgba::new(0.78, 0.88, 1.0, 1.0)),
            body: 0.35,
        }
    }
}

/// Layers of hills, each one paler than the one in front of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RidgeTable {
    /// How many ridges, 1 to 5.
    pub layers: f64,
    /// Height of the nearest ridge, in screen heights from the bottom.
    pub height: f64,
    /// How much higher each further ridge sits.
    pub spread: f64,
    /// Sideways frequency of the silhouette.
    pub scale: f64,
    /// How far the silhouette swings up and down.
    pub sway: f64,
    /// How fast the outline creeps; 0 pins it in place.
    pub drift: f64,
    pub opacity: f64,
    pub color: Ink,
    /// How far the far ridges fade into the sky.
    pub haze: f64,
}

impl Default for RidgeTable {
    fn default() -> Self {
        Self {
            layers: 3.0,
            height: 0.30,
            spread: 0.09,
            scale: 3.2,
            sway: 0.42,
            drift: 0.01,
            opacity: 0.85,
            color: Ink::fixed(Rgba::new(0.06, 0.09, 0.12, 1.0)),
            haze: 0.55,
        }
    }
}

/// A flash of lightning: a path down the sky that only exists while a rule
/// fires, with a glow that fades faster than the bolt itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoltTable {
    /// Flashes per second.
    pub rate: f64,
    /// How far the path wanders from its column.
    pub sway: f64,
    /// How often the path kinks.
    pub zigzag: f64,
    /// Half thickness of the core, in screen widths.
    pub width: f64,
    /// How fast the afterglow dies, per flash.
    pub decay: f64,
    pub opacity: f64,
    pub color: Ink,
    /// How much of the flash washes the whole sky.
    pub body: f64,
}

impl Default for BoltTable {
    fn default() -> Self {
        Self {
            rate: 0.35,
            sway: 0.10,
            zigzag: 14.0,
            width: 0.0045,
            decay: 5.0,
            opacity: 0.9,
            color: Ink::fixed(Rgba::new(0.86, 0.92, 1.0, 1.0)),
            body: 0.35,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CheckedScene {
    pub name: String,
    pub background: Rgba,
    pub palette: Vec<Rgba>,
    pub center: (f64, f64),
    /// Absent when the scene has no central motif, which the two luminous
    /// layers then carry alone.
    pub family: Option<FamilyTable>,
    pub filaments: Option<FilamentTable>,
    pub stars: Option<StarTable>,
    pub ripple: Option<RippleTable>,
    pub caustic: Option<CausticTable>,
    pub smoke: Option<SmokeTable>,
    pub crystal: Option<CrystalTable>,
    pub ocean: Option<OceanTable>,
    pub aurora: Option<AuroraTable>,
    pub moon: Option<MoonTable>,
    pub frond: Option<FrondTable>,
    pub surface: Option<SurfaceTable>,
    pub precip: Option<PrecipTable>,
    pub ridge: Option<RidgeTable>,
    pub bolt: Option<BoltTable>,
    /// Folds applied to the sampling coordinate, in the order the scene wrote
    /// them.
    pub modifiers: Vec<Modifier>,
    pub finish: Finish,
    pub program: Program,
}
