use ondine_physics::{Environment, Surface, Water};

const DT: f64 = 1.0 / 60.0;

fn still() -> Water {
    Water::new(96, 64, 0.5, 0.5, 0.3)
}

fn run(water: &mut Water, env: Environment, seconds: f64) {
    for _ in 0..(seconds / DT) as usize {
        water.step(DT, &env);
    }
}

/// How far from the centre the crest of the ring is, in cells.
fn front(water: &Water) -> usize {
    let (nx, ny) = water.size();
    let row = ny / 2;
    let centre = nx / 2;
    (4..centre)
        .max_by(|a, b| {
            let a = water.at(centre - a, row).abs();
            let b = water.at(centre - b, row).abs();
            a.total_cmp(&b)
        })
        .unwrap_or(0)
}

#[test]
fn a_drop_sends_a_ring_outward() {
    let mut water = still();
    water.drop(0.5, 0.5, 0.05, 2.0);
    run(&mut water, Environment::calm(), 0.5);
    let early = front(&water);
    assert!(early > 0, "the drop should have moved something");
    run(&mut water, Environment::calm(), 0.5);
    let later = front(&water);
    assert!(
        later > early,
        "the ring went {early} cells in half a second, {later} after one"
    );
}

#[test]
fn the_ring_travels_at_the_speed_it_was_given() {
    // Half a width per second on a 96 cell grid: about 48 cells, and a cell or
    // two of slop for the width of the front itself.
    let mut water = still();
    water.drop(0.5, 0.5, 0.05, 1.5);
    run(&mut water, Environment::calm(), 1.0);
    let reached = front(&water) as f64;
    assert!(
        (35.0..60.0).contains(&reached),
        "the front reached {reached} cells in a second"
    );
}

#[test]
fn a_still_pool_stays_flat() {
    let mut water = still();
    run(&mut water, Environment::calm(), 2.0);
    assert!(
        water.roughness() < 1e-9,
        "roughness {:.2e}",
        water.roughness()
    );
}

#[test]
fn a_pool_settles_after_a_drop() {
    let mut water = still();
    water.drop(0.5, 0.5, 0.08, 2.5);
    run(&mut water, Environment::calm(), 0.2);
    let start = water.roughness();
    run(&mut water, Environment::calm(), 12.0);
    let end = water.roughness();
    assert!(start > 1e-4, "the drop should have counted: {start:.4}");
    assert!(
        end < start * 0.2,
        "still sloshing at {end:.4} after twelve seconds (was {start:.4})"
    );
}

#[test]
fn the_edges_do_not_ring_like_a_bathtub() {
    // A drop near a corner must not bounce back and forth forever: the rim is
    // damped so the frame edge behaves like open water.
    let mut water = still();
    water.drop(0.06, 0.06, 0.09, 1.6);
    run(&mut water, Environment::calm(), 8.0);
    let near_edge = water.at(1, 1).abs();
    assert!(
        near_edge < 0.004,
        "the corner is still moving: {near_edge:.4}"
    );
}

#[test]
fn rain_roughens_a_flat_pool() {
    let mut dry = still();
    let mut wet = still();
    run(&mut dry, Environment::calm(), 3.0);
    run(&mut wet, Environment::calm().rain(1.0), 3.0);
    assert!(dry.roughness() < 1e-9, "{:.2e}", dry.roughness());
    assert!(
        wet.roughness() > 5e-4,
        "the rain left the water flat: {:.4}",
        wet.roughness()
    );
}

#[test]
fn the_sea_is_the_same_at_any_rate() {
    // The wallpaper may draw at 30 Hz or 60 Hz, and the daemon may be told to
    // run slower on a laptop: the same sea has to come out either way.
    let reach = |dt: f64| {
        let mut water = still();
        water.drop(0.5, 0.5, 0.06, 1.8);
        for _ in 0..(0.8 / dt) as usize {
            water.step(dt, &Environment::calm());
        }
        front(&water)
    };
    let fast = reach(1.0 / 90.0);
    let slow = reach(1.0 / 30.0);
    assert!(
        fast.abs_diff(slow) <= 3,
        "{fast} cells at 90 Hz, {slow} at 30 Hz"
    );
}

#[test]
fn a_swell_keeps_the_water_moving() {
    let mut water = still();
    run(&mut water, Environment::calm().swell(1.0), 2.0);
    assert!(water.roughness() > 1e-3, "{:.2e}", water.roughness());
}

#[test]
fn the_surface_a_strand_feels_is_the_water_it_was_given() {
    let mut water = still();
    assert!((water.height_at(0.5, 0.5) - 0.5).abs() < 1e-9);
    water.drop(0.5, 0.5, 0.05, 2.0);
    run(&mut water, Environment::calm(), 0.2);
    assert!(
        (water.height_at(0.5, 0.5) - 0.5).abs() > 1e-4,
        "a drop at a point must be felt at that point"
    );
}

#[test]
fn the_same_weather_gives_the_same_bytes() {
    let encode = || {
        let mut water = still();
        water.drop(0.3, 0.6, 0.05, 2.0);
        run(&mut water, Environment::calm().rain(0.6).swell(0.4), 3.0);
        let mut bytes = Vec::new();
        water.encode(&mut bytes);
        bytes
    };
    let first = encode();
    assert_eq!(first, encode());
    let (nx, ny) = still().size();
    assert_eq!(first.len(), nx * ny * 4);
    assert!(first.iter().all(|value| value.is_finite()));
}

#[test]
fn a_crest_carries_the_water_and_what_stands_in_it_along() {
    // Shallow water moves a particle in phase with the crest: u = (c/H)·h. That
    // is what makes kelp stream instead of hanging in the swell.
    let mut water = still();
    assert!(
        water.flow_at(0.5, 0.5).abs() < 1e-9,
        "still water does not flow"
    );
    water.drop(0.5, 0.5, 0.06, 2.0);
    run(&mut water, Environment::calm(), 0.25);
    let flows: Vec<f64> = (0..12)
        .map(|step| water.flow_at(0.30 + step as f64 * 0.04, 0.5))
        .collect();
    let strongest = flows.iter().fold(0.0f64, |most, flow| most.max(flow.abs()));
    assert!(
        strongest > 1e-4,
        "a moving surface should carry something: {flows:?}"
    );
    // and it changes sign from one side of a crest to the other
    let below = flows.iter().filter(|flow| **flow < 0.0).count();
    let above = flows.iter().filter(|flow| **flow > 0.0).count();
    assert!(
        below > 0 && above > 0,
        "the flow should follow the swell: {flows:?}"
    );
}

#[test]
fn a_swell_carries_the_surface_downwind() {
    let mut water = still();
    run(&mut water, Environment::calm().swell(1.0), 1.0);
    assert!(
        water.flow_at(0.5, 0.5) > 1e-3,
        "{:.5}",
        water.flow_at(0.5, 0.5)
    );
}

#[test]
fn the_shortest_ripples_run_ahead_of_the_long_ones() {
    // Bending stiffness on the surface: capillary waves travel faster than
    // gravity waves of the same length, which is why a ring has a fine leading
    // edge. Without it every wavelength goes at the same speed.
    let wobble = |capillary: f64| {
        let mut water = Water::new(32, 32, 0.5, 0.5, 0.0).capillary(capillary);
        // A fold two cells wide: the shortest wave the grid can hold.
        for y in 0..32 {
            for x in 0..32 {
                let up = if x % 2 == 0 { 0.01 } else { -0.01 };
                water.set(x, y, up);
            }
        }
        let mut passes = Vec::new();
        let mut before = water.at(8, 16);
        for step in 0..1200 {
            water.step(DT, &Environment::calm());
            let now = water.at(8, 16);
            if before > 0.0 && now <= 0.0 {
                passes.push(step as f64 * DT);
            }
            before = now;
        }
        assert!(passes.len() >= 4, "the fold died out early");
        (passes[passes.len() - 1] - passes[0]) / (passes.len() - 1) as f64 * 2.0
    };
    let gravity_only = wobble(0.0);
    let with_bend = wobble(0.1);
    assert!(
        with_bend < gravity_only * 0.9,
        "the folded surface took {with_bend:.4}s, the flat one {gravity_only:.4}s"
    );
}
