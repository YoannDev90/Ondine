use ondine_lang::ir::{ActionKind, Channel, Ease, Formula, Program, SignalId, Trigger, Value};

const TAU: f64 = std::f64::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalValues {
    values: [f64; SignalId::COUNT],
}

impl Default for SignalValues {
    fn default() -> Self {
        Self {
            values: [0.0; SignalId::COUNT],
        }
    }
}

impl SignalValues {
    pub fn set(&mut self, signal: SignalId, value: f64) {
        self.values[signal.index()] = value;
    }

    pub fn get(&self, signal: SignalId) -> f64 {
        self.values[signal.index()]
    }

    /// Every signal, in `SignalId::ALL` order.
    pub fn snapshot(&self) -> [f64; SignalId::COUNT] {
        self.values
    }
}

#[derive(Debug, Clone)]
struct Envelope {
    amplitude: f64,
    decay_s: f64,
    ease: Ease,
    started: Option<f64>,
    hold: Option<f64>,
    /// A value that is recomputed every tick instead of latched: `hold(wind)`
    /// is a mapping, not a snapshot of the wind at the moment it fired.
    live: Option<Formula>,
    /// True when the live value pins the channel instead of setting the height
    /// of a pulse.
    live_hold: bool,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            amplitude: 0.0,
            decay_s: 0.0,
            ease: Ease::Linear,
            started: None,
            hold: None,
            live: None,
            live_hold: false,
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
        self.live = None;
    }

    /// Re-evaluates a live value: the pulse height, or the pinned channel.
    fn track(&mut self, formula: Option<&Formula>, signals: &SignalValues, lets: &[(String, f64)]) {
        let Some(formula) = formula else {
            return;
        };
        let value = evaluate(formula, signals, lets);
        if self.live_hold {
            self.hold = Some(value);
        } else if self.started.is_some() {
            self.amplitude = value;
        }
    }
}

#[derive(Debug, Clone)]
pub struct Vm {
    program: Program,
    envelopes: [Envelope; 6],
    /// The trigger value each rule saw last tick, for the rising edge.
    previous: Vec<f64>,
    /// When each `every` rule runs next, aligned with `program.rules`.
    every_due: Vec<f64>,
    now: f64,
    phase: f64,
    spin_hz: f64,
    bpm: Option<f64>,
    last_beat_t: f64,
    /// Where the palette sits this tick, `0.5` when the scene does not follow.
    palette: f64,
}

impl Vm {
    pub fn new(program: Program) -> Self {
        let every_due = program
            .rules
            .iter()
            .map(|rule| match rule.trigger {
                Trigger::Every { .. } => 0.0,
                Trigger::Value { .. } => f64::INFINITY,
            })
            .collect();
        let previous = vec![0.0; program.rules.len()];
        Self {
            program,
            envelopes: std::array::from_fn(|_| Envelope::default()),
            previous,
            every_due,
            now: 0.0,
            phase: 0.0,
            spin_hz: 0.05,
            bpm: None,
            last_beat_t: 0.0,
            palette: 0.5,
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

    /// Where the palette sits: `0.5` is the ramp as written, and a scene that
    /// wrote `palette: […] follows <value>` slides it by the value it named.
    pub fn palette(&self) -> f64 {
        self.palette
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

        // `let` bindings are evaluated once per tick, in the order they were
        // written, so a binding may name an earlier one.
        let mut lets: Vec<(String, f64)> = Vec::with_capacity(self.program.lets.len());
        for (name, formula) in &self.program.lets {
            let value = evaluate(formula, signals, &lets);
            lets.push((name.clone(), value));
        }

        self.palette = match &self.program.palette_follow {
            Some(formula) => evaluate(formula, signals, &lets),
            None => 0.5,
        };

        for envelope in &mut self.envelopes {
            let live = envelope.live.clone();
            envelope.track(live.as_ref(), signals, &lets);
        }

        let mut watched = vec![0.0_f64; self.program.rules.len()];
        for (index, rule) in self.program.rules.iter().enumerate() {
            let triggered = match &rule.trigger {
                Trigger::Value { value, condition } => {
                    let now_value = evaluate(value, signals, &lets);
                    watched[index] = now_value;
                    let previous = self.previous[index];
                    match condition {
                        Some((op, threshold)) => match op {
                            ondine_lang::ast::CmpOp::Gt => {
                                now_value > *threshold && previous <= *threshold
                            }
                            ondine_lang::ast::CmpOp::Lt => {
                                now_value < *threshold && previous >= *threshold
                            }
                        },
                        None => now_value > 0.0 && previous <= 0.0,
                    }
                }
                Trigger::Every { period_s } => {
                    if now >= self.every_due[index] {
                        // Step by whole periods so a long stall does not queue
                        // up a burst of pulses when the machine wakes.
                        let mut due = self.every_due[index] + period_s;
                        while due <= now {
                            due += period_s;
                        }
                        self.every_due[index] = due;
                        true
                    } else {
                        false
                    }
                }
            };
            if !triggered {
                continue;
            }
            for action in &rule.actions {
                let envelope = &mut self.envelopes[action.channel.index()];
                match &action.kind {
                    ActionKind::Push {
                        value,
                        decay_s,
                        ease,
                    } => {
                        envelope.live = match value {
                            Value::Formula(formula) => Some(formula.clone()),
                            Value::Fixed(_) => None,
                        };
                        envelope.live_hold = false;
                        let height = evaluate_value(value, signals, &lets);
                        envelope.push(height, *decay_s, *ease, now);
                    }
                    ActionKind::Hold(value) => {
                        envelope.live = match value {
                            Value::Formula(formula) => Some(formula.clone()),
                            Value::Fixed(_) => None,
                        };
                        envelope.live_hold = true;
                        let pinned = evaluate_value(value, signals, &lets);
                        envelope.hold(pinned);
                    }
                    ActionKind::Release => envelope.release(),
                }
            }
        }

        for (index, rule) in self.program.rules.iter().enumerate() {
            if let Trigger::Value { .. } = rule.trigger {
                self.previous[index] = watched[index];
            }
        }
    }
}

fn evaluate_value(value: &Value, signals: &SignalValues, lets: &[(String, f64)]) -> f64 {
    match value {
        Value::Fixed(number) => *number,
        Value::Formula(formula) => evaluate(formula, signals, lets),
    }
}

fn evaluate(formula: &Formula, signals: &SignalValues, lets: &[(String, f64)]) -> f64 {
    match formula {
        Formula::Lit(number) => *number,
        Formula::Signal(signal) => signals.get(*signal),
        Formula::Let(name) => lets
            .iter()
            .find(|(bound, _)| bound == name)
            .map(|(_, value)| *value)
            .unwrap_or(0.0),
        Formula::Neg(inner) => -evaluate(inner, signals, lets),
        Formula::Binary(op, left, right) => {
            let left = evaluate(left, signals, lets);
            let right = evaluate(right, signals, lets);
            match op {
                ondine_lang::ast::Op::Add => left + right,
                ondine_lang::ast::Op::Sub => left - right,
                ondine_lang::ast::Op::Mul => left * right,
                ondine_lang::ast::Op::Div => left / right,
            }
        }
        Formula::Call(name, args) => {
            let values: Vec<f64> = args
                .iter()
                .map(|arg| evaluate(arg, signals, lets))
                .collect();
            ondine_lang::ir::call(name, &values).unwrap_or(0.0)
        }
    }
}
