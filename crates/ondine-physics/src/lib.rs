//! The layers that need a world.
//!
//! A curtain of light can be computed from the clock alone; a stem that bends
//! and springs back, or water that remembers a drop, cannot. This crate holds
//! the two solvers those layers need: a chain of nodes in the wind, and a
//! height field for a water surface.
//!
//! Nothing here reads a clock, a file or a random source. The caller passes
//! `dt` and an [`Environment`], so a test can replay a minute of weather in a
//! loop and get the same bytes every time.

mod bed;
mod strand;
mod water;
mod world;

pub use bed::Bed;
pub use strand::Strand;
pub use water::Water;
pub use world::World;

/// A point in the frame: `x` across, `y` up from the anchor line.
///
/// The shader counts `y` down from the top of the screen; the solvers keep it
/// pointing up, because gravity has to be a sign and not a special case.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: Self) -> f64 {
        let dx = other.x - self.x;
        let dy = other.y - self.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl std::ops::Sub for Vec2 {
    type Output = Vec2;

    fn sub(self, other: Self) -> Self::Output {
        Vec2::new(self.x - other.x, self.y - other.y)
    }
}

impl std::ops::Mul<f64> for Vec2 {
    type Output = Vec2;

    fn mul(self, by: f64) -> Self::Output {
        Vec2::new(self.x * by, self.y * by)
    }
}

impl std::ops::Div<f64> for Vec2 {
    type Output = Vec2;

    fn div(self, by: f64) -> Self::Output {
        Vec2::new(self.x / by, self.y / by)
    }
}

/// What the world is being asked to do this step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Environment {
    /// Wind in -1..1: positive pushes towards +x, negative towards -x.
    pub wind: f64,
    /// How hard it rains, 0..1. The water turns this into drops.
    pub rain: f64,
    /// How hard the water is worked from the upwind edge, 0..1.
    pub swell: f64,
    /// How much the wind wanders, 0 for a steady blow and 1 for a real one.
    pub turbulence: f64,
    /// Seconds since the world started. Only the turbulence reads it, and it
    /// reads it instead of a clock so a replay is a replay.
    pub time: f64,
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            wind: 0.0,
            rain: 0.0,
            swell: 0.0,
            turbulence: 1.0,
            time: 0.0,
        }
    }
}

impl Environment {
    pub fn calm() -> Self {
        Self::default()
    }

    pub fn wind(mut self, wind: f64) -> Self {
        self.wind = wind.clamp(-1.0, 1.0);
        self
    }

    pub fn rain(mut self, rain: f64) -> Self {
        self.rain = rain.clamp(0.0, 1.0);
        self
    }

    pub fn swell(mut self, swell: f64) -> Self {
        self.swell = swell.clamp(0.0, 1.0);
        self
    }

    pub fn at(mut self, time: f64) -> Self {
        self.time = time;
        self
    }

    pub fn turbulent(mut self, turbulence: f64) -> Self {
        self.turbulence = turbulence.clamp(0.0, 1.0);
        self
    }

    /// A wind that blows at exactly the strength it was given: what a test wants
    /// when it asks whether the model is lopsided.
    pub fn steady(mut self) -> Self {
        self.turbulence = 0.0;
        self
    }
}

/// The water a strand can hang in.
pub trait Surface {
    /// Height of the water at that point, in the strand's own units: a node is
    /// under water when its `y` is below this.
    fn height_at(&self, x: f64, y: f64) -> f64;

    /// Horizontal flow of the water there, for drag.
    fn flow_at(&self, _x: f64, _y: f64) -> f64 {
        0.0
    }
}

/// How much the wind is blowing at one point and moment, relative to the scene's
/// `wind`: about 0.75 on a lull and 1.35 in a gust.
///
/// A steady wind over a bed of stems bends them all at once, which reads as a
/// fence rather than a field. Two travelling waves a few frame widths long are
/// enough for the bed to show gusts running through it, and because they are
/// sums of sines with fixed phases the whole thing stays a pure function of
/// where and when.
pub fn gust(x: f64, y: f64, t: f64) -> f64 {
    let rolling = (x * 5.3 + t * 0.70).sin() * (y * 3.1 - t * 0.21).cos();
    let chop = (x * 11.7 - t * 1.30 + 0.7).sin() * (y * 7.3 + t * 0.55).cos();
    let flicker = (x * 23.0 + t * 2.60 + 1.9).sin();
    0.75 + 0.25 * rolling + 0.15 * chop + 0.10 * flicker
}

/// Deterministic noise in 0..1 for a small integer key pair.
///
/// Used where a solver wants scatter (where a drop lands, how tall one stem is
/// next to its neighbour) without a random source the caller has to thread
/// through every call.
pub fn scatter(a: u64, b: u64) -> f64 {
    let mut x = a.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ b.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^= x >> 31;
    (x >> 11) as f64 / (1u64 << 53) as f64
}
