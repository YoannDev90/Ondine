use crate::{Environment, Surface, Vec2};

/// Frame heights per second squared. A stem of half the frame falls over in
/// about eight tenths of a second, which is what grass and kelp look like.
const GRAVITY: f64 = 1.6;

/// Upward acceleration at full submersion, in the same units as gravity.
const BUOYANCY: f64 = 6.0;

/// A node deeper than this counts as fully submerged, so a bed that is half
/// under water does not climb out of it.
const SUBMERGED_ENOUGH: f64 = 0.03;

/// How hard the wind pushes the tip at full strength.
const WIND_GAIN: f64 = 14.0;

/// How hard a joint resists bending, in radians of turn per radian it is off
/// by, per second squared, per unit of `stiffness`.
///
/// The turn is applied as `share · dt²` so it scales with one step's worth of
/// force: a stem then leans the same distance in the same wind at 30 Hz and at
/// 60 Hz, instead of twice as far at the slower rate.
const BEND_STIFFNESS: f64 = 11.0;

const ITERATIONS: usize = 8;

/// One stem: a chain of nodes, the first of them pinned to the anchor.
#[derive(Debug, Clone)]
pub struct Strand {
    nodes: Vec<Vec2>,
    previous: Vec<Vec2>,
    rest: Vec2,
    segment: f64,
    stiffness: f64,
    damping: f64,
    speed: Vec<f64>,
}

impl Strand {
    /// A stem standing straight up from `root`, `length` frame heights tall,
    /// cut into `segments` equal parts.
    ///
    /// `stiffness` is 0 for a rope and 1 for a rod; `damping` is the share of
    /// the velocity thrown away each step, 0 to 1.
    pub fn new(root: Vec2, segments: usize, length: f64, stiffness: f64, damping: f64) -> Self {
        let segments = segments.max(2);
        let segment = length.max(1e-4) / (segments - 1) as f64;
        let nodes: Vec<Vec2> = (0..segments)
            .map(|index| Vec2::new(root.x, root.y + index as f64 * segment))
            .collect();
        Self {
            previous: nodes.clone(),
            nodes,
            rest: root,
            segment,
            stiffness: stiffness.clamp(0.0, 1.0),
            damping: damping.clamp(0.0, 0.9),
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
        let pull_back = (BEND_STIFFNESS * self.stiffness * dt * dt).clamp(0.0, 0.5);
        let mut accel = vec![Vec2::default(); count];
        let last = (count - 1) as f64;

        for index in 1..count {
            let node = self.nodes[index];
            let lean = index as f64 / last;
            accel[index].x += env.wind * WIND_GAIN * lean.sqrt();
            accel[index].y -= GRAVITY;

            if let Some(surface) = surface {
                let under = surface.height_at(node.x, node.y) - node.y;
                if under > 0.0 {
                    let how_much = (under / SUBMERGED_ENOUGH).min(1.0);
                    accel[index].y += BUOYANCY * how_much;
                    accel[index].x += surface.flow_at(node.x, node.y);
                }
            }
        }

        let keep = 1.0 - self.damping;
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
        let turn = -off * share;
        let pivot = self.nodes[joint];
        self.rotate_about(pivot, joint + 1, turn);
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
