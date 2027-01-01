use crate::{scatter, Environment, Surface};

/// How many drops a second fall at `rain: 1.0` over the whole surface.
const DROPS_PER_SECOND: f64 = 26.0;

/// How far one drop lifts the water under it, in frame heights.
const DROP_LIFT: f64 = 0.03;

/// Radius of one drop, in cells.
const DROP_RADIUS: f64 = 2.2;

/// Cells of the rim that quietly eat a wave, so the edges of the frame do not
/// ring like the walls of a bathtub.
const RIM: usize = 2;
const RIM_LOSS: f64 = 0.965;

/// How far the wave may travel across a cell in one substep. A little under the
/// quarter of a cell that a two-dimensional explicit scheme can take, because a
/// short wave also crosses its own width.
const TRAVEL: f64 = 0.35;

/// A water surface: a height field solved as a damped wave equation.
///
/// Waves travel at `speed` frame widths a second, and everything that lives on
/// the water — strands, whatever the shader draws on it — is carried by the
/// horizontal flow the height field implies, `u = (c/H)·h` the way a shallow
/// water wave carries a particle in phase with its crest.
#[derive(Debug, Clone)]
pub struct Water {
    nx: usize,
    ny: usize,
    level: f64,
    depth: f64,
    height: Vec<f64>,
    velocity: Vec<f64>,
    /// Wave speed in cells per second.
    cells: f64,
    damping: f64,
    /// Bending stiffness of the surface, which is what makes the shortest
    /// ripples outrun the long swell, as capillary waves do.
    capillary: f64,
    drift: f64,
    swell_phase: f64,
    rain_credit: f64,
    dropped: u64,
}

impl Water {
    /// `speed` is in frame widths per second, so the same number means the same
    /// sea whatever the grid resolution is.
    pub fn new(nx: usize, ny: usize, level: f64, speed: f64, damping: f64) -> Self {
        let nx = nx.clamp(8, 256);
        let ny = ny.clamp(8, 256);
        Self {
            nx,
            ny,
            level,
            depth: 0.3,
            height: vec![0.0; nx * ny],
            velocity: vec![0.0; nx * ny],
            cells: speed.max(0.0) * nx as f64,
            damping: damping.clamp(0.0, 4.0),
            capillary: 0.08,
            drift: 0.0,
            swell_phase: 0.0,
            rain_credit: 0.0,
            dropped: 0,
        }
    }

    /// How deep the water is under the surface, in frame heights. The flow a
    /// crest carries goes as the inverse of this: shallow water moves fast.
    pub fn shallow(mut self, depth: f64) -> Self {
        self.depth = depth.clamp(0.02, 1.0);
        self
    }

    /// How much the shortest ripples outrun the swell, 0 to switch it off.
    pub fn capillary(mut self, capillary: f64) -> Self {
        self.capillary = capillary.clamp(0.0, 0.2);
        self
    }

    pub fn size(&self) -> (usize, usize) {
        (self.nx, self.ny)
    }

    pub fn level(&self) -> f64 {
        self.level
    }

    pub fn heights(&self) -> &[f64] {
        &self.height
    }

    pub fn at(&self, x: usize, y: usize) -> f64 {
        self.height[y.min(self.ny - 1) * self.nx + x.min(self.nx - 1)]
    }

    /// The largest displacement anywhere, which is the number that says how
    /// rough the water is.
    pub fn roughness(&self) -> f64 {
        self.height.iter().fold(0.0f64, |most, h| most.max(h.abs()))
    }

    pub fn step(&mut self, dt: f64, env: &Environment) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        // An explicit scheme only stays put while the wave cannot cross more
        // than a fraction of a cell in one step, so the step is split instead of
        // the speed being capped: the sea keeps the speed it was given.
        let travel = self.cells * dt;
        let sub_steps = (travel / TRAVEL).ceil().max(1.0) as usize;
        let dt = dt / sub_steps as f64;

        for _ in 0..sub_steps {
            self.advance(dt, env.swell);
        }
        self.swell_phase += dt * 1.1;
        self.drift = env.swell * 0.06;
        self.rain(dt * sub_steps as f64, env.rain);
    }

    fn advance(&mut self, dt: f64, swell: f64) {
        let (nx, ny) = (self.nx, self.ny);
        let wave = self.cells * self.cells;
        let bend = self.capillary * wave;
        let loss = (1.0 - self.damping * dt).clamp(0.0, 1.0);

        // The curvature first, then the curvature of the curvature: a surface
        // with bending stiffness resists being folded, and a folded surface is
        // a short wave. That is what sends the fine rings ahead of the swell.
        let mut curve = vec![0.0; nx * ny];
        for y in 0..ny {
            for x in 0..nx {
                let index = y * nx + x;
                let left = self.height[y * nx + x.saturating_sub(1)];
                let right = self.height[y * nx + (x + 1).min(nx - 1)];
                let down = self.height[y.saturating_sub(1) * nx + x];
                let up = self.height[(y + 1).min(ny - 1) * nx + x];
                curve[index] = left + right + down + up - 4.0 * self.height[index];
            }
        }

        for y in 0..ny {
            for x in 0..nx {
                let index = y * nx + x;
                let left = curve[y * nx + x.saturating_sub(1)];
                let right = curve[y * nx + (x + 1).min(nx - 1)];
                let down = curve[y.saturating_sub(1) * nx + x];
                let up = curve[(y + 1).min(ny - 1) * nx + x];
                let folded = left + right + down + up - 4.0 * curve[index];
                let push = wave * curve[index] - bend * folded;
                self.velocity[index] = (self.velocity[index] + push * dt) * loss;
            }
        }

        // Heights move only once every velocity is in: a height written while
        // its neighbours were still being read makes the scheme grow instead of
        // travelling.
        for index in 0..nx * ny {
            self.height[index] += self.velocity[index] * dt;
        }

        for y in 0..ny {
            for x in 0..nx {
                let near_edge = x < RIM || y < RIM || x + RIM >= nx || y + RIM >= ny;
                if near_edge {
                    let index = y * nx + x;
                    self.height[index] *= RIM_LOSS;
                    self.velocity[index] *= RIM_LOSS;
                }
            }
        }

        if swell > 0.0 {
            // Work the upwind edge with a slow, uneven push: a sea that only
            // moves when something falls in it looks like a bathtub.
            for y in 0..ny {
                let phase = y as f64 * 0.31 + self.swell_phase;
                self.velocity[y * nx + RIM] += swell * 0.06 * (phase.sin() * 0.5 + 1.0);
            }
        }
    }

    fn rain(&mut self, dt: f64, rain: f64) {
        if rain <= 0.0 {
            return;
        }
        self.rain_credit += rain * DROPS_PER_SECOND * dt;
        while self.rain_credit >= 1.0 {
            self.rain_credit -= 1.0;
            self.dropped += 1;
            let x = scatter(self.dropped, 1);
            let y = scatter(self.dropped, 2);
            let strength = 0.6 + 0.4 * scatter(self.dropped, 3);
            self.drop(x, y, DROP_LIFT * strength, DROP_RADIUS);
        }
    }

    /// Writes a displacement straight into a cell, for tests and for a scene
    /// that wants to start with something already moving.
    pub fn set(&mut self, x: usize, y: usize, height: f64) {
        let index = y.min(self.ny - 1) * self.nx + x.min(self.nx - 1);
        self.height[index] = height;
    }

    /// One drop at `(x, y)`, both 0..1 across the surface.
    pub fn drop(&mut self, x: f64, y: f64, lift: f64, radius: f64) {
        let cx = x.clamp(0.0, 1.0) * (self.nx - 1) as f64;
        let cy = y.clamp(0.0, 1.0) * (self.ny - 1) as f64;
        let reach = radius.max(0.5);
        let span = (reach * 3.0).ceil() as isize;
        for oy in -span..=span {
            for ox in -span..=span {
                let px = cx.round() as isize + ox;
                let py = cy.round() as isize + oy;
                if px < 0 || py < 0 || px >= self.nx as isize || py >= self.ny as isize {
                    continue;
                }
                let dx = px as f64 - cx;
                let dy = py as f64 - cy;
                let falloff = (-(dx * dx + dy * dy) / (reach * reach)).exp();
                let index = py as usize * self.nx + px as usize;
                // Pushing velocity rather than height is what makes a ring
                // travel outward instead of leaving a dent.
                self.velocity[index] += lift * falloff;
            }
        }
    }

    /// One RGBA per cell: the displacement, the velocity, and two spare
    /// channels for the shader.
    pub fn encode(&self, out: &mut Vec<f32>) {
        let source = self
            .height
            .iter()
            .zip(self.velocity.iter())
            .map(|(h, v)| (*h, *v));
        for (h, v) in source {
            out.push(h as f32);
            out.push(v as f32);
            out.push(0.0);
            out.push(1.0);
        }
    }
}

impl Surface for Water {
    fn height_at(&self, x: f64, y: f64) -> f64 {
        self.level + self.sample(x, y)
    }

    fn flow_at(&self, x: f64, y: f64) -> f64 {
        let carried = self.cells / self.nx as f64 * self.sample(x, y) / self.depth;
        carried + self.drift
    }
}

impl Water {
    /// The displacement at a point, smoothed between cells.
    fn sample(&self, x: f64, y: f64) -> f64 {
        let fx = (x.clamp(0.0, 1.0) * (self.nx - 1) as f64).clamp(0.0, (self.nx - 1) as f64);
        let fy = (y.clamp(0.0, 1.0) * (self.ny - 1) as f64).clamp(0.0, (self.ny - 1) as f64);
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.nx - 1);
        let y1 = (y0 + 1).min(self.ny - 1);
        let tx = fx - x0 as f64;
        let ty = fy - y0 as f64;
        let top = self.at(x0, y0) * (1.0 - tx) + self.at(x1, y0) * tx;
        let bottom = self.at(x0, y1) * (1.0 - tx) + self.at(x1, y1) * tx;
        top * (1.0 - ty) + bottom * ty
    }
}
