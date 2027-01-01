use ondine_physics::{Bed, Environment, Strand, Vec2, Water, World};

const DT: f64 = 1.0 / 60.0;

fn shore() -> World {
    World::new(
        Some(Water::new(48, 32, 0.5, 0.5, 0.2)),
        Some(Bed::new(5, 6, 0.5, 0.25, 0.6, 0.5, 0.1)),
    )
}

#[test]
fn a_bed_feels_the_water_it_stands_in() {
    // Stems anchored below the water line and reaching out of it: the part that
    // is under water is buoyant, so the bed leans less than the same bed in air.
    let bed = || Bed::new(5, 6, 0.05, 0.40, 0.6, 0.45, 0.1);
    let lean = |world: &mut World| {
        for _ in 0..180 {
            world.step(DT, &Environment::calm().wind(0.7));
        }
        world.bed.as_ref().unwrap().bend().abs()
    };
    let mut dry = World::new(None, Some(bed()));
    let mut wet = World::new(Some(Water::new(48, 32, 0.55, 0.5, 0.2)), Some(bed()));
    let (dry, wet) = (lean(&mut dry), lean(&mut wet));
    assert!(dry > 0.03, "the dry bed should lean: {dry:.4}");
    // The effect is real but modest: the water is much denser than the air, so
    // it both holds the bed up and damps it, and the two partly cancel.
    assert!(
        wet < dry * 0.97,
        "the bed in water leaned {wet:.4}, in air {dry:.4}"
    );
}

#[test]
fn a_world_without_a_bed_or_water_costs_nothing() {
    let mut world = World::default();
    assert!(world.is_empty());
    world.step(DT, &Environment::calm().wind(1.0));
    assert!(world.is_finite());
}

#[test]
fn a_world_stays_finite_through_a_storm() {
    let mut world = shore();
    for step in 0..900 {
        let t = step as f64 * DT;
        let env = Environment::calm()
            .wind((t * 2.0).sin())
            .rain(0.8)
            .swell(0.7);
        world.step(DT, &env);
    }
    assert!(world.is_finite());
    assert!(world.water.as_ref().unwrap().roughness() < 0.5);
}

#[test]
fn a_current_carries_what_stands_in_it() {
    // The water's own motion, not the wind: a stem rooted in a current streams
    // downwind of it. A whole sea's swell is a slow thing (a few hundredths of a
    // frame per second), so this is tested against a current strong enough to
    // read — what matters is that the coupling exists and has the right sign.
    struct Current;

    impl ondine_physics::Surface for Current {
        fn height_at(&self, _x: f64, _y: f64) -> f64 {
            1.0
        }

        fn flow_at(&self, _x: f64, _y: f64) -> f64 {
            0.4
        }
    }

    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 8, 0.3, 0.5, 0.1);
    let mut against = Strand::new(Vec2::new(0.5, 0.0), 8, 0.3, 0.5, 0.1);
    for _ in 0..180 {
        strand.step(DT, &Environment::calm(), Some(&Current));
        against.step(DT, &Environment::calm(), None);
    }
    assert!(
        strand.bend() > 0.02,
        "the current should carry it: {:.4}",
        strand.bend()
    );
    assert!(
        against.bend().abs() < 0.02,
        "still air leaves it upright: {:.4}",
        against.bend()
    );
}
