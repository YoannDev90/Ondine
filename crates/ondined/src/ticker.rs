use ondine_lang::ir::{Program, SignalId};
use ondine_proto::Frame;
use ondine_vm::{SignalValues, Vm};

use crate::config::{MAX_RATE_HZ, MIN_RATE_HZ};

/// Turns signals and time into wire frames. Kept free of I/O so the daemon
/// loop can be exercised with a manual clock.
pub struct Ticker {
    vm: Vm,
    rate_hz: f64,
}

impl Ticker {
    pub fn new(program: Program) -> Self {
        Self {
            vm: Vm::new(program),
            rate_hz: 30.0,
        }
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
        ];
        Frame {
            time: now,
            values,
            extras,
        }
    }

    pub fn vm(&self) -> &Vm {
        &self.vm
    }
}
