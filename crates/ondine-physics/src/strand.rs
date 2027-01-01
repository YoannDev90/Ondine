use crate::{Environment, Surface, Vec2};

/// Frame heights per second squared. A stem of half the frame falls over in
/// about eight tenths of a second, which is what grass and kelp look like.
const GRAVITY: f64 = 1.6;

/// Upward acceleration at full submersion, in the same units as gravity.
const BUOYANCY: f64 = 6.0;

/// A node deeper than this counts as fully submerged, so a bed that is half
/// under water does not climb out of it.
const SUBMERGED_ENOUGH: f64 = 0.03;

/// Wind speed at `wind: 1.0`, in frame widths per second.
const WIND_SPEED: f64 = 2.6;

/// Drag per unit of `|v|·v`, in the same units as gravity. Large, because drag
/// is an acceleration and the wind speed it is computed from is small.
const DRAG: f64 = 7.0;

/// Drag of the water on a submerged node, per unit of `|v|·v`.
///
/// Water is some eight hundred times denser than air, and a wetted blade is
/// blunt on both sides, so the same law with a far larger coefficient is what
/// makes a current bend a stem while the same speed of air would not.
const SWIM: f64 = 84.0;

/// How hard a joint resists bending, per unit of `stiffness`, in radians of
/// turn per radian it is off by per second squared.
const BEND_STIFFNESS: f64 = 11.0;

/// The length a stem of `stiffness: 1` is tuned for. A cantilever's sway goes
/// with the square of its length, so a stem twice as long sways four times as
/// slowly.
const REFERENCE_LENGTH: f64 = 0.55;

/// Velocity kept per second at `damping: 1.0`: `exp(-this · damping · dt)`.
const DAMPING_RATE: f64 = 6.0;

const ITERATIONS: usize = 8;

/// One stem: a chain of nodes, the first of them pinned to the anchor.
#[derive(Debug, Clone)]
pub struct Strand {
    nodes: Vec<Vec2>,
    previous: Vec<Vec2>,
    rest: Vec2,
    segment: f64,
    length: f64,
    stiffness: f64,
    damping: f64,
    speed: Vec<f64>,
}

impl Strand {
    /// A stem standing straight up from `root`, `length` frame heights tall,
    /// cut into `segments` equal parts.
    ///
    /// `stiffness` is 0 for a rope and 1 for a rod; `damping` is how quickly it
    /// sheds its motion, 0 (never) to 1 (at once).
    pub fn new(root: Vec2, segments: usize, length: f64, stiffness: f64, damping: f64) -> Self {
        let segments = segments.max(2);
        let length = length.max(1e-4);
        let segment = length / (segments - 1) as f64;
        let nodes: Vec<Vec2> = (0..segments)
            .map(|index| Vec2::new(root.x, root.y + index as f64 * segment))
            .collect();
        Self {
            previous: nodes.clone(),
            nodes,
            rest: root,
            segment,
            length,
            stiffness: stiffness.clamp(0.0, 1.0),
            damping: damping.clamp(0.0, 1.0),
            speed: vec![0.0; segments],
        }
    }

    pub fn root(&self) -> Vec2 {
        self.rest
    }

    pub fn nodes(&self) -> &[Vec2] {
        &self.nodes
    }

    pub fn segments(&self) -> usize {
        self.nodes.len()
    }

    pub fn length(&self) -> f64 {
        self.length
    }

    /// How far the tip has moved from where it would stand in still air,
    /// measured across the frame: the number that says how hard the wind is
    /// blowing on this stem.
    pub fn bend(&self) -> f64 {
        self.nodes[self.nodes.len() - 1].x - self.rest.x
    }

    pub fn step(&mut self, dt: f64, env: &Environment, surface: Option<&dyn Surface>) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        let count = self.nodes.len();
        let last = (count - 1) as f64;
        let thin = (REFERENCE_LENGTH / self.length).powi(4).clamp(0.02, 25.0);
        let pull_back = (BEND_STIFFNESS * self.stiffness * thin * dt * dt).clamp(0.0, 0.5);
        let keep = (-DAMPING_RATE * self.damping * dt).exp();

        let mut accel = vec![Vec2::default(); count];
        for index in 1..count {
            let node = self.nodes[index];
            let lean = index as f64 / last;
            let velocity = (node - self.previous[index]) / dt;

            // Wind is a speed, not a force. The stem feels the air next to it,
            // so it lags a gust instead of following it, and stops being pushed
            // once it moves along with the air.
            let wander = 1.0 + env.turbulence * (crate::gust(node.x, node.y, env.time) - 1.0);
            let air = env.wind * WIND_SPEED * (0.35 + 0.65 * lean.sqrt()) * wander;
            let rel = Vec2::new(air - velocity.x, -velocity.y);

            // Drag acts across the stem, never along it: a blade of grass is
            // streamlined lengthwise and blunt sideways. This is what makes a
            // stem come back through its rest position instead of sliding back.
            let below = self.nodes[index] - self.nodes[index - 1];
            let span = below.distance(Vec2::default()).max(1e-9);
            let normal = Vec2::new(-below.y / span, below.x / span);
            let across = rel.x * normal.x + rel.y * normal.y;
            let pull = across * across.abs() * DRAG;
            accel[index].x += normal.x * pull;
            accel[index].y += normal.y * pull;

            accel[index].y -= GRAVITY;

            if let Some(surface) = surface {
                let under = surface.height_at(node.x, node.y) - node.y;
                if under > 0.0 {
                    let how_much = (under / SUBMERGED_ENOUGH).min(1.0);
                    accel[index].y += BUOYANCY * how_much;
                    // The water carries what stands in it, so a stem streams
                    // with the swell instead of hanging in it.
                    let carried = surface.flow_at(node.x, node.y) - velocity.x;
                    accel[index].x += carried * carried.abs() * SWIM;
                }
            }
        }

        for index in 1..count {
            let node = self.nodes[index];
            let was = self.previous[index];
            let step = Vec2::new(
                (node.x - was.x) * keep + accel[index].x * dt * dt,
                (node.y - was.y) * keep + accel[index].y * dt * dt,
            );
            self.previous[index] = node;
            self.nodes[index] = Vec2::new(node.x + step.x, node.y + step.y);
            self.speed[index] = step.distance(Vec2::default()) / dt;
        }
        self.speed[0] = 0.0;

        for _ in 0..ITERATIONS {
            for index in 0..count - 1 {
                self.separate(index, index + 1, self.segment);
            }
            if pull_back > 0.0 {
                // Each joint is told to line up with the segment below it, by
                // turning the rest of the stem about that joint. Turning keeps
                // every segment its length, so a stiff stem cannot be pulled
                // apart by its own stiffness.
                for index in 1..count - 1 {
                    self.line_up(index, pull_back);
                }
                self.stand_up(pull_back);
            }
            self.nodes[0] = self.rest;
        }
    }

    /// Turns the nodes above `joint` about it until that joint is straight,
    /// by `share` of the angle it is off by.
    fn line_up(&mut self, joint: usize, share: f64) {
        let below = self.nodes[joint] - self.nodes[joint - 1];
        let above = self.nodes[joint + 1] - self.nodes[joint];
        let off = wrap(above.y.atan2(above.x) - below.y.atan2(below.x));
        if off == 0.0 {
            return;
        }
        let pivot = self.nodes[joint];
        self.rotate_about(pivot, joint + 1, -off * share);
    }

    /// Turns the whole stem about its root until the first segment stands up
    /// again, by `share` of the angle it is off by. This is the clamp: without
    /// it a bent stem stays bent, because a straight chain at any angle is a
    /// solution of its own equations.
    fn stand_up(&mut self, share: f64) {
        let first = self.nodes[1] - self.nodes[0];
        let off = wrap(first.y.atan2(first.x) - std::f64::consts::FRAC_PI_2);
        if off == 0.0 {
            return;
        }
        let pivot = self.nodes[0];
        self.rotate_about(pivot, 1, -off * share);
    }

    fn rotate_about(&mut self, pivot: Vec2, from: usize, turn: f64) {
        let (sin, cos) = turn.sin_cos();
        for node in self.nodes.iter_mut().skip(from) {
            let dx = node.x - pivot.x;
            let dy = node.y - pivot.y;
            node.x = pivot.x + dx * cos - dy * sin;
            node.y = pivot.y + dx * sin + dy * cos;
        }
    }

    /// Pushes two nodes apart (or pulls them together) until they sit exactly
    /// `rest` apart, moving the pinned root not at all.
    fn separate(&mut self, a: usize, b: usize, rest: f64) {
        let pa = self.nodes[a];
        let pb = self.nodes[b];
        let span = pa.distance(pb);
        if span <= 1e-12 {
            return;
        }
        let push = (span - rest) / span;
        let (share_a, share_b) = match (a == 0, b == 0) {
            (true, _) => (0.0, 1.0),
            (_, true) => (1.0, 0.0),
            _ => (0.5, 0.5),
        };
        self.nodes[a] = Vec2::new(
            pa.x + (pb.x - pa.x) * push * share_a,
            pa.y + (pb.y - pa.y) * push * share_a,
        );
        self.nodes[b] = Vec2::new(
            pb.x - (pb.x - pa.x) * push * share_b,
            pb.y - (pb.y - pa.y) * push * share_b,
        );
    }

    /// One RGBA per node: the offset from the rest pose across and up, how fast
    /// the node is moving, and a spare channel the shader can use for width.
    pub fn encode(&self, out: &mut Vec<f32>) {
        for (index, node) in self.nodes.iter().enumerate() {
            out.push((node.x - self.rest.x) as f32);
            out.push((node.y - (self.rest.y + index as f64 * self.segment)) as f32);
            out.push(self.speed[index] as f32);
            out.push(1.0);
        }
    }

    pub fn is_finite(&self) -> bool {
        self.nodes
            .iter()
            .all(|node| node.x.is_finite() && node.y.is_finite())
    }
}

/// An angle brought back into -pi..pi, so a turn never takes the long way
/// round because the joint happened to be pointing left.
fn wrap(angle: f64) -> f64 {
    let turn = std::f64::consts::TAU;
    (angle + std::f64::consts::PI).rem_euclid(turn) - std::f64::consts::PI
}
