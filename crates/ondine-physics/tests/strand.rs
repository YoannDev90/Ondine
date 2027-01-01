use ondine_physics::{Bed, Environment, Strand, Surface, Vec2};

const DT: f64 = 1.0 / 60.0;

fn settle(strand: &mut Strand, env: Environment, seconds: f64) {
    let steps = (seconds / DT) as usize;
    for _ in 0..steps {
        strand.step(DT, &env, None);
    }
}

/// A stem set perfectly upright is an exact solution of its own equations, so a
/// still-air test that never nudges it proves nothing. This tips it over first.
fn nudge(strand: &mut Strand) {
    settle(strand, Environment::calm().wind(0.6), 0.25);
}

struct StillWater {
    level: f64,
}

impl Surface for StillWater {
    fn height_at(&self, _x: f64, _y: f64) -> f64 {
        self.level
    }
}

#[test]
fn a_stem_stands_up_in_still_air() {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    nudge(&mut strand);
    settle(&mut strand, Environment::calm(), 3.0);
    assert!(strand.bend().abs() < 0.03, "leaned {:.4}", strand.bend());
    let tip = strand.nodes()[9];
    assert!((tip.y - 0.55).abs() < 0.03, "tip at {:.4}", tip.y);
    assert!(strand.is_finite());
}

#[test]
fn the_wind_bends_the_tip_far_more_than_the_root() {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    settle(&mut strand, Environment::calm().wind(1.0), 2.0);
    let nodes = strand.nodes();
    let root_side = (nodes[1].x - 0.5).abs();
    let tip_side = (nodes[9].x - 0.5).abs();
    assert!(nodes[9].x > 0.5, "the wind blows towards +x");
    assert!(
        tip_side > root_side * 4.0,
        "{tip_side:.4} vs {root_side:.4}"
    );
    assert!(
        tip_side > 0.15,
        "the stem should really lean: {tip_side:.4}"
    );
    assert!(
        nodes[9].y < 0.52,
        "and lose height doing it: {:.3}",
        nodes[9].y
    );
}

#[test]
fn the_other_way_round_the_wind_blows_the_other_way() {
    let mut left = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    let mut right = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    settle(&mut left, Environment::calm().wind(-0.8).steady(), 2.0);
    settle(&mut right, Environment::calm().wind(0.8).steady(), 2.0);
    assert!(left.bend() < -0.05, "{:.4}", left.bend());
    assert!(right.bend() > 0.05, "{:.4}", right.bend());
    assert!(
        (left.bend() + right.bend()).abs() < 1e-6,
        "the wind is not lopsided: {:.6}",
        left.bend() + right.bend()
    );
}

#[test]
fn a_stem_springs_back_when_the_wind_dies() {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    settle(&mut strand, Environment::calm().wind(1.0), 1.5);
    let leaned = strand.bend();
    assert!(leaned.abs() > 0.15, "{leaned:.4}");
    settle(&mut strand, Environment::calm(), 3.0);
    assert!(
        strand.bend().abs() < 0.03,
        "still leaning {:.4} after the wind died (was {leaned:.4})",
        strand.bend()
    );
}

#[test]
fn a_stiff_stem_bends_less_than_a_soft_one() {
    let mut stiff = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 1.0, 0.1);
    let mut soft = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.3, 0.1);
    settle(&mut stiff, Environment::calm().wind(1.0), 2.0);
    settle(&mut soft, Environment::calm().wind(1.0), 2.0);
    assert!(
        stiff.bend() < soft.bend() * 0.75,
        "{:.3} vs {:.3}",
        stiff.bend(),
        soft.bend()
    );
}

#[test]
fn a_rope_lies_down_where_a_rod_stands() {
    let mut rope = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.0, 0.1);
    let mut rod = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 1.0, 0.1);
    nudge(&mut rope);
    nudge(&mut rod);
    settle(&mut rope, Environment::calm(), 3.0);
    settle(&mut rod, Environment::calm(), 3.0);
    assert!(
        rope.nodes()[9].y < 0.15,
        "the rope should hang: {:.3}",
        rope.nodes()[9].y
    );
    assert!(
        rod.nodes()[9].y > 0.50,
        "the rod should stand: {:.3}",
        rod.nodes()[9].y
    );
}

#[test]
fn the_same_wind_leans_the_same_at_any_rate() {
    // The daemon may run at 30 Hz on a laptop and 60 Hz on a desktop; the wind
    // must not look different between them.
    let lean = |dt: f64| {
        let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
        for _ in 0..(2.5 / dt) as usize {
            strand.step(dt, &Environment::calm().wind(1.0).steady(), None);
        }
        strand.bend()
    };
    let fast = lean(1.0 / 60.0);
    let slow = lean(1.0 / 30.0);
    assert!(
        (fast - slow).abs() < fast.abs() * 0.15,
        "{fast:.3} vs {slow:.3}"
    );
}

#[test]
fn water_holds_a_loaded_stem_more_upright_than_air_does() {
    // The same wind on the same stem: in air its own weight drags the bend
    // down, under water buoyancy pushes it back up. That is why kelp stands in
    // the current instead of lying flat.
    let lean = |surface: Option<&dyn Surface>| {
        let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.4, 0.1);
        for _ in 0..180 {
            strand.step(DT, &Environment::calm().wind(0.7), surface);
        }
        strand.bend().abs()
    };
    let water = StillWater { level: 0.55 };
    let dry = lean(None);
    let wet = lean(Some(&water));
    assert!(dry > 0.05, "the dry stem should lean: {dry:.4}");
    assert!(
        wet < dry * 0.9,
        "in water the stem leaned {wet:.4}, in air {dry:.4}"
    );
}

#[test]
fn a_shaken_stem_never_grows() {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 12, 0.5, 0.5, 0.05);
    let mut worst = 0.0f64;
    for step in 0..600 {
        // Wind that changes sign every half second, harder than any real gust.
        let wind = ((step as f64 * DT) * 9.0).sin();
        strand.step(DT, &Environment::calm().wind(wind), None);
        worst = worst.max(strand.nodes()[11].distance(Vec2::new(0.5, 0.0)));
    }
    assert!(strand.is_finite());
    assert!(worst < 1.2, "a stem of half the frame reached {worst:.3}");
}

#[test]
fn a_bed_is_deterministic() {
    let mut first = Bed::new(6, 8, 0.0, 0.5, 0.8, 0.6, 0.1);
    let mut second = Bed::new(6, 8, 0.0, 0.5, 0.8, 0.6, 0.1);
    for _ in 0..120 {
        first.step(DT, &Environment::calm().wind(0.7), None);
        second.step(DT, &Environment::calm().wind(0.7), None);
    }
    let mut a = Vec::new();
    let mut b = Vec::new();
    first.encode(&mut a);
    second.encode(&mut b);
    assert_eq!(a, b);
    assert_eq!(a.len(), 6 * 8 * 4);
}

#[test]
fn a_bed_spreads_across_the_width_it_was_given() {
    let bed = Bed::new(9, 6, 0.0, 0.4, 0.5, 0.6, 0.1);
    let roots: Vec<f64> = bed.strands().iter().map(|s| s.root().x).collect();
    assert!((roots[0] - 0.25).abs() < 1e-9, "{roots:?}");
    assert!((roots[8] - 0.75).abs() < 1e-9, "{roots:?}");
    // Neighbours stand at different heights, so the bed is not a fence.
    let heights: Vec<f64> = bed
        .strands()
        .iter()
        .map(|s| s.nodes()[5].y - s.root().y)
        .collect();
    assert!(heights.iter().any(|h| (h - heights[0]).abs() > 1e-3));
}

/// How far the tip moves over the last two seconds of a steady blow.
fn swing(wind: f64, turbulence: f64) -> f64 {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
    for _ in 0..240 {
        strand.step(
            DT,
            &Environment::calm().wind(wind).turbulent(turbulence),
            None,
        );
    }
    let mut low = f64::MAX;
    let mut high = f64::MIN;
    for step in 240..480 {
        let env = Environment::calm()
            .wind(wind)
            .turbulent(turbulence)
            .at(step as f64 * DT);
        strand.step(DT, &env, None);
        low = low.min(strand.bend());
        high = high.max(strand.bend());
    }
    high - low
}

#[test]
fn a_stem_trembles_in_a_wandering_wind_and_not_in_a_steady_one() {
    // Drag alone settles; it is the gusts that keep a stem moving. This is the
    // honest statement of where the flutter comes from.
    let fluttering = swing(0.8, 1.0);
    let laminar = swing(0.8, 0.0);
    assert!(
        laminar < 0.01,
        "a steady wind should leave the stem still: {laminar:.4}"
    );
    assert!(
        fluttering > 0.02,
        "a gusty wind should move it: {fluttering:.4}"
    );
}

#[test]
fn the_air_next_to_two_stems_is_not_the_same_air() {
    // A bed used to bend like a fence, all of it at once.
    let mut bed = Bed::new(7, 8, 0.0, 0.5, 0.8, 0.6, 0.1);
    for step in 0..180 {
        let env = Environment::calm().wind(0.8).at(step as f64 * DT);
        bed.step(DT, &env, None);
    }
    let leans: Vec<f64> = bed.strands().iter().map(|s| s.bend()).collect();
    let (low, high) = leans
        .iter()
        .fold((f64::MAX, f64::MIN), |(low, high), lean| {
            (low.min(*lean), high.max(*lean))
        });
    assert!(high - low > 0.02, "the bed bent as one: {leans:?}");
}

/// Time between two passes through upright, after a pluck.
fn sway(length: f64) -> f64 {
    let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, length, 1.0, 0.02);
    for _ in 0..30 {
        strand.step(DT, &Environment::calm().wind(0.4), None);
    }
    let mut passes = Vec::new();
    let mut before = strand.bend();
    for step in 30..900 {
        strand.step(DT, &Environment::calm(), None);
        let now = strand.bend();
        if before > 0.0 && now <= 0.0 {
            passes.push(step as f64 * DT);
        }
        before = now;
    }
    assert!(passes.len() >= 2, "the stem stopped swinging too early");
    (passes[passes.len() - 1] - passes[0]) / (passes.len() - 1) as f64 * 2.0
}

#[test]
fn a_longer_stem_sways_slower() {
    // A cantilever sways with the square of its length. This chain comes out
    // closer to the length to the power of one and a third: the shape of the law
    // is right, its coefficient is not. A beam model would be needed for that,
    // and this is honest about it rather than fitted to look right.
    let short = sway(0.22);
    let long = sway(0.44);
    assert!(
        long > short * 1.8,
        "twice the length swayed only {:.2} times slower",
        long / short
    );
    assert!(
        long < short * 6.0,
        "twice the length swayed {:.2} times slower",
        long / short
    );
}

#[test]
fn a_stem_settles_at_the_same_speed_at_any_rate() {
    let settle = |dt: f64| {
        let mut strand = Strand::new(Vec2::new(0.5, 0.0), 10, 0.55, 0.65, 0.1);
        for _ in 0..(1.2 / dt) as usize {
            strand.step(dt, &Environment::calm().wind(1.0), None);
        }
        let peak = strand.bend().abs();
        let mut waited = 0.0;
        while waited < 5.0 {
            strand.step(dt, &Environment::calm(), None);
            waited += dt;
            if strand.bend().abs() < peak * 0.1 {
                return waited;
            }
        }
        waited
    };
    let fast = settle(1.0 / 60.0);
    let slow = settle(1.0 / 30.0);
    assert!(
        (fast - slow).abs() < fast * 0.15,
        "{fast:.3}s at 60 Hz, {slow:.3}s at 30 Hz"
    );
}
