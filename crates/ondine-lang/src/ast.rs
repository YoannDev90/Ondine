#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_hex(text: &str) -> Option<Self> {
        let h = text.strip_prefix('#')?;
        let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
        match h.len() {
            6 => Some(Self::new(
                byte(0)? as f32 / 255.0,
                byte(2)? as f32 / 255.0,
                byte(4)? as f32 / 255.0,
                1.0,
            )),
            8 => Some(Self::new(
                byte(0)? as f32 / 255.0,
                byte(2)? as f32 / 255.0,
                byte(4)? as f32 / 255.0,
                byte(6)? as f32 / 255.0,
            )),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmpOp {
    Gt,
    Lt,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Number(f64),
    Index,
    Name(String),
    Call(String, Vec<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    PaletteIndex(Box<Expr>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Family {
    pub count: u32,
    pub alias: String,
    pub params: Vec<(String, Expr)>,
    pub line: u32,
    pub col: u32,
}

impl Family {
    pub fn param(&self, name: &str) -> Option<&Expr> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, e)| e)
    }
}

/// A layer written as `<keyword> as <alias> { ... }`: the filaments, the stars,
/// the ripples and the caustics. Unlike a family there is no index, so every
/// parameter is constant.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub alias: String,
    pub params: Vec<(String, Expr)>,
    pub line: u32,
    pub col: u32,
}

impl Layer {
    pub fn param(&self, name: &str) -> Option<&Expr> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, e)| e)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub target: String,
    pub name: String,
    pub args: Vec<(Option<String>, Expr)>,
    pub line: u32,
    pub col: u32,
}

impl Action {
    pub fn positional(&self) -> Vec<&Expr> {
        self.args
            .iter()
            .filter(|(n, _)| n.is_none())
            .map(|(_, e)| e)
            .collect()
    }

    pub fn named(&self, name: &str) -> Option<&Expr> {
        self.args
            .iter()
            .find(|(n, _)| n.as_deref() == Some(name))
            .map(|(_, e)| e)
    }
}

/// A `let` binding at the top of a scene: a name a rule may use in place of a
/// literal, either as a constant or as a formula the daemon resolves each tick.
#[derive(Debug, Clone, PartialEq)]
pub struct Let {
    pub name: String,
    pub value: Expr,
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// The signal it watches, for `on`; `None` for `every`.
    pub source: Option<String>,
    /// The period in seconds, for `every`.
    pub every: Option<f64>,
    pub condition: Option<(CmpOp, f64)>,
    pub actions: Vec<Action>,
    pub line: u32,
    pub col: u32,
}

/// A fold applied to the sampling coordinate before any layer reads it: the
/// whole picture repeats, mirrors or wraps around the centre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Modifier {
    /// Reflect the frame into halves, on either axis.
    Mirror { x: bool, y: bool },
    /// Repeat the scene `n` times across the frame.
    Tile(f64),
    /// Fold the frame into `n` wedges around the centre.
    Kaleidoscope(f64),
    /// Read the frame as (angle, radius) instead of (x, y).
    Polar,
}

/// The pass over the finished picture: light bleeding off the highlights, a
/// vignette, film grain, and a slight colour split at the edges.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finish {
    pub bloom: f64,
    pub vignette: f64,
    pub grain: f64,
    pub aberration: f64,
    /// Ordered dither, which hides the banding of a dark sky on an 8-bit
    /// output. `0.5` is the usual dose.
    pub dither: f64,
}

impl Default for Finish {
    fn default() -> Self {
        Self {
            bloom: 0.0,
            vignette: 0.0,
            grain: 0.0,
            aberration: 0.0,
            dither: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    pub name: String,
    pub background: Rgba,
    pub palette: Vec<Rgba>,
    /// The live value the palette slides with, from `palette: […] follows <value>`.
    pub palette_follow: Option<Expr>,
    pub center: (f64, f64),
    pub families: Vec<Family>,
    pub filaments: Option<Layer>,
    pub stars: Option<Layer>,
    pub ripple: Option<Layer>,
    pub caustic: Option<Layer>,
    pub smoke: Option<Layer>,
    pub crystal: Option<Layer>,
    pub ocean: Option<Layer>,
    pub aurora: Option<Layer>,
    pub moon: Option<Layer>,
    pub precip: Option<Layer>,
    pub ridge: Option<Layer>,
    pub bolt: Option<Layer>,
    /// Stems the daemon simulates: grass, reeds, kelp.
    pub frond: Option<Layer>,
    /// A water surface the daemon simulates.
    pub surface: Option<Layer>,
    pub lets: Vec<Let>,
    pub modifiers: Vec<Modifier>,
    pub finish: Option<Finish>,
    pub rules: Vec<Rule>,
}
