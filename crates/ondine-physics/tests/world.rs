use ondine_physics::{Bed, Environment, Water, World};

const DT: f64 = 1.0 / 60.0;

fn shore() -> World {
    World::new(
        Some(Water::new(48, 32, 0.5, 0.5, 0.2)),
        Some(Bed::new(5, 6, 0.5, 0.25, 0.6, 0.5, 0.1)),
    )
}

#[test]
fn a_bed_feels_the_water_it_stands_in() {
    let bed = || Bed::new(5, 6, 0.0, 0.35, 0.6, 0.5, 0.1);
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
    assert!(
        wet < dry * 0.9,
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
