use ondine_lang::ir::{ActionKind, Channel, Ease, Program, SignalId};

const TAU: f64 = std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SignalValues {
    cpu_load: f64,
    ram_used: f64,
}

impl SignalValues {
    pub fn set(&mut self, signal: SignalId, value: f64) {
        match signal {
            SignalId::CpuLoad => self.cpu_load = value,
            SignalId::RamUsed => self.ram_used = value,
        }
    }

    pub fn get(&self, signal: SignalId) -> f64 {
        match signal {
            SignalId::CpuLoad => self.cpu_load,
            SignalId::RamUsed => self.ram_used,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Envelope {
    amplitude: f64,
    decay_s: f64,
    ease: Ease,
    started: Option<f64>,
    hold: Option<f64>,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            amplitude: 0.0,
            decay_s: 0.0,
            ease: Ease::Linear,
            started: None,
            hold: None,
        }
    }
}

impl Envelope {
    fn value(&self, now: f64) -> f64 {
        if let Some(held) = self.hold {
            return held;
        }
        match self.started {
            None => 0.0,
            Some(started) if self.decay_s <= 0.0 => {
                if now <= started {
                    self.amplitude
                } else {
                    0.0
                }
            }
            Some(started) => {
                let elapsed = (now - started).max(0.0);
                let remaining = 1.0 - (elapsed / self.decay_s).min(1.0);
                self.amplitude * self.ease.apply(remaining)
            }
        }
    }

    fn push(&mut self, amplitude: f64, decay_s: f64, ease: Ease, now: f64) {
        self.hold = None;
        self.amplitude = amplitude;
        self.decay_s = decay_s;
        self.ease = ease;
        self.started = Some(now);
    }

    fn hold(&mut self, value: f64) {
        self.hold = Some(value);
        self.started = None;
    }

    fn release(&mut self) {
        self.hold = None;
        self.started = None;
    }
}

#[derive(Debug, Clone)]
pub struct Vm {
    program: Program,
    envelopes: [Envelope; 6],
    previous: [f64; 2],
    now: f64,
    phase: f64,
    spin_hz: f64,
    bpm: Option<f64>,
    last_beat_t: f64,
}

impl Vm {
    pub fn new(program: Program) -> Self {
        Self {
            program,
            envelopes: [Envelope::default(); 6],
            previous: [0.0; 2],
            now: 0.0,
            phase: 0.0,
            spin_hz: 0.05,
            bpm: None,
            last_beat_t: 0.0,
        }
    }

    pub fn set_spin(&mut self, hz: f64) {
        self.spin_hz = hz;
    }

    /// Records a beat: the shader uses `last_beat_t` to sync without a round trip.
    pub fn beat(&mut self, bpm: Option<f64>, now: f64) {
        self.last_beat_t = now;
        if bpm.is_some() {
            self.bpm = bpm;
        }
    }

    pub fn bpm(&self) -> Option<f64> {
        self.bpm
    }

    pub fn last_beat_t(&self) -> f64 {
        self.last_beat_t
    }

    pub fn phase(&self) -> f64 {
        self.phase
    }

    pub fn now(&self) -> f64 {
        self.now
    }

    pub fn snapshot(&self) -> [f64; 6] {
        Channel::ORDER.map(|channel| self.envelopes[channel.index()].value(self.now))
    }

    pub fn step(&mut self, signals: &SignalValues, now: f64) {
        let dt = (now - self.now).max(0.0);
        self.now = now;
        self.phase = (self.phase + self.spin_hz * TAU * dt).rem_euclid(TAU);

        for rule in &self.program.rules {
            let value = signals.get(rule.source);
            let previous = self.previous[signal_index(rule.source)];
            let triggered = match rule.condition {
                Some((op, threshold)) => match op {
                    ondine_lang::ast::CmpOp::Gt => value > threshold && previous <= threshold,
                    ondine_lang::ast::CmpOp::Lt => value < threshold && previous >= threshold,
                },
                None => value > 0.0 && previous <= 0.0,
            };
            if !triggered {
                continue;
            }
            for action in &rule.actions {
                let envelope = &mut self.envelopes[action.channel.index()];
                match action.kind {
                    ActionKind::Push {
                        value,
                        decay_s,
                        ease,
                    } => envelope.push(value, decay_s, ease, now),
                    ActionKind::Hold(value) => envelope.hold(value),
                    ActionKind::Release => envelope.release(),
                }
            }
        }

        for signal in SignalId::ALL {
            self.previous[signal_index(signal)] = signals.get(signal);
        }
    }
}

fn signal_index(signal: SignalId) -> usize {
    match signal {
        SignalId::CpuLoad => 0,
        SignalId::RamUsed => 1,
    }
}
