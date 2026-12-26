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
    RamUsed,
}

impl SignalId {
    pub const ALL: [SignalId; 2] = [SignalId::CpuLoad, SignalId::RamUsed];

    pub fn name(self) -> &'static str {
        match self {
            SignalId::CpuLoad => "cpu.load",
            SignalId::RamUsed => "ram.used",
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

#[derive(Debug, Clone, PartialEq)]
pub struct CheckedScene {
    pub name: String,
    pub background: Rgba,
    pub palette: Vec<Rgba>,
    pub center: (f64, f64),
    pub family: FamilyTable,
    pub program: Program,
}
