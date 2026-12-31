use crate::{scatter, Environment, Strand, Surface, Vec2};

/// A bed of stems standing side by side across the frame.
#[derive(Debug, Clone)]
pub struct Bed {
    strands: Vec<Strand>,
    segments: usize,
}

impl Bed {
    /// `count` stems rooted on a line at `anchor`, spread across `spread` of
    /// the width and centred. Heights vary by a quarter from one stem to the
    /// next, because a bed of identical stems reads as a fence.
    pub fn new(
        count: usize,
        segments: usize,
        anchor: f64,
        height: f64,
        spread: f64,
        stiffness: f64,
        damping: f64,
    ) -> Self {
        let count = count.max(1);
        let segments = segments.max(2);
        let strands = (0..count)
            .map(|index| {
                let along = if count == 1 {
                    0.5
                } else {
                    index as f64 / (count - 1) as f64
                };
                let x = 0.5 + (along - 0.5) * spread.clamp(0.0, 1.0);
                let tall = height * (0.86 + 0.28 * scatter(index as u64, 7));
                Strand::new(Vec2::new(x, anchor), segments, tall, stiffness, damping)
            })
            .collect();
        Self { strands, segments }
    }

    pub fn strands(&self) -> &[Strand] {
        &self.strands
    }

    pub fn count(&self) -> usize {
        self.strands.len()
    }

    pub fn segments(&self) -> usize {
        self.segments
    }

    /// How far the furthest tip leans across the frame.
    pub fn bend(&self) -> f64 {
        self.strands
            .iter()
            .fold(0.0f64, |most, strand| most.max(strand.bend().abs()))
    }

    pub fn step(&mut self, dt: f64, env: &Environment, surface: Option<&dyn Surface>) {
        for strand in &mut self.strands {
            strand.step(dt, env, surface);
        }
    }

    /// One row per stem, one RGBA per node: see [`Strand::encode`].
    pub fn encode(&self, out: &mut Vec<f32>) {
        for strand in &self.strands {
            strand.encode(out);
        }
    }

    pub fn is_finite(&self) -> bool {
        self.strands.iter().all(Strand::is_finite)
    }
}
