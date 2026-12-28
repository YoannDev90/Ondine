use crate::ast::{CmpOp, Rgba};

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
}

impl SignalId {
    pub const ALL: [SignalId; 13] = [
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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ActionKind {
    Push {
        value: f64,
        decay_s: f64,
        ease: Ease,
    },
    Hold(f64),
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CompiledAction {
    pub channel: Channel,
    pub kind: ActionKind,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompiledRule {
    pub source: SignalId,
    pub condition: Option<(CmpOp, f64)>,
    pub actions: Vec<CompiledAction>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    pub rules: Vec<CompiledRule>,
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
    pub color: Rgba,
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
            color: Rgba::new(0.5, 0.85, 0.75, 1.0),
            dust: 0.35,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CheckedScene {
    pub name: String,
    pub background: Rgba,
    pub palette: Vec<Rgba>,
    pub center: (f64, f64),
    pub family: FamilyTable,
    pub filaments: Option<FilamentTable>,
    pub program: Program,
}
