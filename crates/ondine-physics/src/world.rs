use crate::{Bed, Environment, Water};

/// What a scene simulates, in one place.
///
/// A scene may want only stems, only water, or both; the world holds whichever
/// were declared and steps them in the order that lets a bed feel the surface
/// it stands in.
#[derive(Debug, Clone, Default)]
pub struct World {
    pub water: Option<Water>,
    pub bed: Option<Bed>,
}

impl World {
    pub fn new(water: Option<Water>, bed: Option<Bed>) -> Self {
        Self { water, bed }
    }

    pub fn is_empty(&self) -> bool {
        self.water.is_none() && self.bed.is_none()
    }

    pub fn step(&mut self, dt: f64, env: &Environment) {
        if let Some(water) = &mut self.water {
            water.step(dt, env);
        }
        if let Some(bed) = &mut self.bed {
            let surface = self
                .water
                .as_ref()
                .map(|water| water as &dyn crate::Surface);
            bed.step(dt, env, surface);
        }
    }

    pub fn is_finite(&self) -> bool {
        self.water
            .as_ref()
            .map(|water| water.heights().iter().all(|h| h.is_finite()))
            .unwrap_or(true)
            && self.bed.as_ref().map(Bed::is_finite).unwrap_or(true)
    }
}
