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

/// Where a piece of the source is, so a message can underline the word it is
/// about instead of pointing somewhere near it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: u32,
    pub col: u32,
    pub len: u32,
}

impl Span {
    pub fn new(line: u32, col: u32, len: u32) -> Self {
        Self {
            line,
            col,
            len: len.max(1),
        }
    }

    pub fn diag(self, message: impl Into<String>) -> crate::error::Diagnostic {
        crate::error::Diagnostic::span(self.line, self.col, self.len, message)
    }

    /// From this span's start to the end of `last`, when the two sit on the
    /// same line: the whole of `a + b` rather than its left half.
    pub fn to(self, last: Span) -> Span {
        if last.line == self.line {
            let end = last.col + last.len;
            Span::new(self.line, self.col, end.saturating_sub(self.col))
        } else {
            self
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    Number(f64),
    Index,
    Name(String),
    Call(String, Vec<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Neg(Box<Expr>),
    PaletteIndex(Box<Expr>),
}

/// An expression and where it was written.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// An expression built by the checker or a test, with no place in a file.
    pub fn bare(kind: ExprKind) -> Self {
        Self::new(kind, Span::new(1, 1, 1))
    }

    pub fn diag(&self, message: impl Into<String>) -> crate::error::Diagnostic {
        self.span.diag(message)
    }
}

/// One `name: value` inside a layer or a family body. The span covers the
/// name, which is what a mistyped parameter has to point at.
#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub name: String,
    pub value: Expr,
    pub span: Span,
}

impl Param {
    pub fn diag(&self, message: impl Into<String>) -> crate::error::Diagnostic {
        self.span.diag(message)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Family {
    pub count: u32,
    pub alias: String,
    pub params: Vec<Param>,
    pub line: u32,
    pub col: u32,
    /// How long the `strands` keyword is, so a message about the block can
    /// underline all of it.
    pub keyword_len: u32,
}

impl Family {
    pub fn param(&self, name: &str) -> Option<&Expr> {
        self.params
            .iter()
            .find(|p| p.name == name)
            .map(|p| &p.value)
    }

    /// Where the parameter is written, or the block's keyword when it is
    /// missing: the two places a message about it can point.
    pub fn param_span(&self, name: &str) -> Span {
        self.params
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.span)
            .unwrap_or_else(|| Span::new(self.line, self.col, self.keyword_len))
    }
}

/// A layer written as `<keyword> as <alias> { ... }`: the filaments, the stars,
/// the ripples and the caustics. Unlike a family there is no index, so every
/// parameter is constant.
#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub alias: String,
    pub params: Vec<Param>,
    pub line: u32,
    pub col: u32,
    /// How long the layer keyword is, so a message about the block can
    /// underline all of it.
    pub keyword_len: u32,
}

impl Layer {
    pub fn param(&self, name: &str) -> Option<&Expr> {
        self.params
            .iter()
            .find(|p| p.name == name)
            .map(|p| &p.value)
    }

    /// Where the parameter is written, or the block's keyword when it is
    /// missing: the two places a message about it can point.
    pub fn param_span(&self, name: &str) -> Span {
        self.params
            .iter()
            .find(|p| p.name == name)
            .map(|p| p.span)
            .unwrap_or_else(|| Span::new(self.line, self.col, self.keyword_len))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Action {
    pub target: String,
    /// Where the target is written: the word a misspelt alias points at.
    pub span: Span,
    pub name: String,
    pub args: Vec<(Option<String>, Expr)>,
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
    /// Where the name is written, after the `let` keyword.
    pub span: Span,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    /// The signal it watches, for `on`; `None` for `every`.
    pub source: Option<String>,
    /// Where that name is written, for when it is not a signal.
    pub source_span: Option<Span>,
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
    /// The `scene` keyword: where a scene missing a required key points.
    pub span: Span,
    /// `None` when the scene forgot it, which the checker reports so the other
    /// errors are reported with it rather than after it.
    pub background: Option<Rgba>,
    pub palette: Vec<Rgba>,
    /// The live value the palette slides with, from `palette: […] follows <value>`.
    pub palette_follow: Option<Expr>,
    pub center: Option<(f64, f64)>,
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
