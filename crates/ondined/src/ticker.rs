use ondine_lang::ir::{CheckedScene, Program, SignalId};
use ondine_physics::{Bed, Environment, Water, World};
use ondine_proto::{quantise, Field, Frame, FROND_RANGE, WATER_RANGE};
use ondine_vm::{SignalValues, Vm};

use crate::config::{MAX_RATE_HZ, MIN_RATE_HZ};

/// Turns signals and time into wire frames. Kept free of I/O so the daemon
/// loop can be exercised with a manual clock.
/// Water is solved on a grid that is square on a 16:9 screen and small enough
/// to step on one core at the frame rate. The shader normalises, so this number
/// is only fidelity.
const WATER_COLS: usize = 96;
const WATER_ROWS: usize = 54;

pub struct Ticker {
    vm: Vm,
    rate_hz: f64,
    simulation: Option<Simulation>,
}

/// What a scene simulates, and the shapes the shader will loop over. A scene
/// with neither layer keeps `None` and pays nothing.
struct Simulation {
    world: World,
    fronds: bool,
    water: bool,
}

impl Ticker {
    pub fn new(program: Program) -> Self {
        Self {
            vm: Vm::new(program),
            rate_hz: 30.0,
            simulation: None,
        }
    }

    /// Builds the world the scene asks for, and drops the one it no longer
    /// asks for: activating another scene restarts the weather, which is the
    /// behaviour a wallpaper wants.
    pub fn set_scene(&mut self, scene: &CheckedScene) {
        let bed = scene.frond.as_ref().map(|table| {
            Bed::new(
                table.count as usize,
                table.segments as usize,
                table.anchor,
                table.height,
                table.spread,
                0.55,
                0.90,
            )
        });
        let water = scene.surface.as_ref().map(|table| {
            Water::new(WATER_COLS, WATER_ROWS, table.level, 0.60, 0.55).shallow(table.depth)
        });
        self.simulation = if bed.is_none() && water.is_none() {
            None
        } else {
            Some(Simulation {
                fronds: bed.is_some(),
                water: water.is_some(),
                world: World::new(water, bed),
            })
        };
    }

    pub fn set_rate_hz(&mut self, rate_hz: f64) {
        self.rate_hz = rate_hz.clamp(MIN_RATE_HZ, MAX_RATE_HZ);
    }

    pub fn rate_hz(&self) -> f64 {
        self.rate_hz
    }

    /// Replaces the program, e.g. after the activated scene changed.
    pub fn set_program(&mut self, program: Program) {
        self.vm = Vm::new(program);
    }

    pub fn set_spin_hz(&mut self, spin_hz: f64) {
        self.vm.set_spin(spin_hz);
    }

    pub fn interval_seconds(&self) -> f64 {
        1.0 / self.rate_hz
    }

    pub fn tick(&mut self, signals: &SignalValues, now: f64) -> Frame {
        self.vm.step(signals, now);
        let snapshot = self.vm.snapshot();
        let mut values = [0.0f32; 6];
        for (target, source) in values.iter_mut().zip(snapshot.iter()) {
            *target = *source as f32;
        }
        values[ondine_lang::ir::Channel::Phase.index()] = self.vm.phase() as f32;
        // The sky the scene did not have to ask for: a moon layer can follow
        // the real phase and height without a rule and without a channel.
        let extras = [
            signals.get(SignalId::MoonPhase) as f32,
            signals.get(SignalId::MoonHeight) as f32,
            signals.get(SignalId::SunHeight) as f32,
            signals.get(SignalId::WeatherCloud) as f32,
            self.vm.palette() as f32,
        ];
        let interval = self.interval_seconds();
        let (fronds, water) = match &mut self.simulation {
            Some(simulation) => simulation.step(signals, interval, now),
            None => (None, None),
        };
        Frame {
            time: now,
            values,
            extras,
            fronds,
            water,
        }
    }

    pub fn vm(&self) -> &Vm {
        &self.vm
    }
}

impl Simulation {
    /// Steps the world and hands back the texels the shader reads. The climate
    /// is the one the desktop reports: no scene has to ask for it.
    fn step(
        &mut self,
        signals: &SignalValues,
        interval: f64,
        now: f64,
    ) -> (Option<Field>, Option<Field>) {
        // A stalled daemon must not hand the solver a step it cannot take: the
        // splash of a two second gap is worse than a frame of slow motion.
        let dt = interval.clamp(1.0 / 240.0, 1.0 / 20.0);
        let wind = signals.get(SignalId::WeatherWind).clamp(0.0, 1.0);
        let gust = signals.get(SignalId::WeatherGust).clamp(0.0, 1.0);
        let rain = signals.get(SignalId::WeatherRain).clamp(0.0, 1.0);
        let env = Environment::calm()
            .wind(wind * (0.85 + 0.30 * gust))
            .rain(rain)
            .swell(wind)
            .turbulent(0.55)
            .at(now);
        self.world.step(dt, &env);
        let fronds = self
            .world
            .bed
            .as_ref()
            .filter(|_| self.fronds)
            .map(frond_field);
        let water = self
            .world
            .water
            .as_ref()
            .filter(|_| self.water)
            .map(water_field);
        (fronds, water)
    }
}

/// One texel per node, one row per stem. The byte ranges are the wire's
/// (`ondine_proto::FROND_RANGE`): the shader decodes with the same numbers.
fn frond_field(bed: &Bed) -> Field {
    let mut floats = Vec::with_capacity(bed.count() * bed.segments() * 4);
    bed.encode(&mut floats);
    let mut rgba = Vec::with_capacity(floats.len());
    for texel in floats.chunks_exact(4) {
        rgba.push(quantise(texel[0] as f64, FROND_RANGE));
        rgba.push(quantise(texel[1] as f64, FROND_RANGE));
        rgba.push((texel[2].clamp(0.0, 1.0) * 255.0).round() as u8);
        rgba.push(255);
    }
    Field::new(bed.segments() as u16, bed.count() as u16, rgba)
}

fn water_field(water: &Water) -> Field {
    let (nx, ny) = water.size();
    let mut floats = Vec::with_capacity(nx * ny * 4);
    water.encode(&mut floats);
    let mut rgba = Vec::with_capacity(floats.len());
    for texel in floats.chunks_exact(4) {
        rgba.push(quantise(texel[0] as f64, WATER_RANGE));
        rgba.push(quantise(texel[1] as f64, WATER_RANGE));
        rgba.push(0);
        rgba.push(255);
    }
    Field::new(nx as u16, ny as u16, rgba)
}
