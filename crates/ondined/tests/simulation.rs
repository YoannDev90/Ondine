use ondine_lang::ir::SignalId;
use ondine_lang::{check, parse};
use ondine_vm::SignalValues;
use ondined::ticker::Ticker;

fn signals(wind: f64) -> SignalValues {
    let mut values = SignalValues::default();
    values.set(SignalId::WeatherWind, wind);
    values
}

fn ticker(scene: &str) -> Ticker {
    let source = format!(
        r##"
scene "test" {{
  background: #05070d
  palette: [ #f4fbff, #7cc7ff ]
  center: (0.5, 0.5)
{scene}
}}
"##
    );
    let checked = check(&parse(&source).unwrap()).unwrap();
    let mut ticker = Ticker::new(checked.program.clone());
    ticker.set_scene(&checked);
    ticker
}

const BOTH: &str = r##"
  frond as k { count: 12 segments: 8 height: 0.4 }
  surface as w { level: 0.3 depth: 0.25 }
"##;

#[test]
fn a_scene_that_simulates_sends_the_grid_the_shader_loops_over() {
    let mut ticker = ticker(BOTH);
    let frame = ticker.tick(&signals(0.8), 0.0);

    let fronds = frame.fronds.expect("a bed");
    // One row per stem, one texel per node: the shader indexes (node, stem).
    assert_eq!(fronds.width, 8, "nodes");
    assert_eq!(fronds.height, 12, "stems");
    assert_eq!(fronds.rgba.len(), 8 * 12 * 4);

    let water = frame.water.expect("a surface");
    assert_eq!(water.cells(), water.width as usize * water.height as usize);
    assert_eq!(water.rgba.len(), water.cells() * 4);
    assert!(
        water.width > 32 && water.height > 16,
        "a grid worth solving"
    );
}

#[test]
fn the_wire_carries_a_moving_picture_and_not_a_rest_pose() {
    let mut ticker = ticker(BOTH);
    let first = ticker.tick(&signals(0.9), 0.0).fronds.expect("a bed");
    for step in 1..40 {
        ticker.tick(&signals(0.9), step as f64 / 30.0);
    }
    let later = ticker
        .tick(&signals(0.9), 40.0 / 30.0)
        .fronds
        .expect("a bed");
    assert_ne!(
        first.rgba, later.rgba,
        "the wind should have bent something"
    );
    // Offset bytes pin at 1 or 255 rather than wrapping: a byte of zero would
    // mean a node had travelled further than the wire can say.
    for texel in later.rgba.chunks_exact(4) {
        assert!(texel[0] != 0 && texel[1] != 0, "offset wrapped: {texel:?}");
    }
}

#[test]
fn only_what_the_scene_declares_is_sent() {
    let mut stems = ticker(r#"  frond as k { count: 6 segments: 5 height: 0.3 }"#);
    let frame = stems.tick(&signals(0.4), 0.0);
    assert!(frame.fronds.is_some());
    assert!(frame.water.is_none(), "no surface was declared");

    let mut still = ticker(r#"  stars as s { count: 40 }"#);
    let frame = still.tick(&signals(0.4), 0.0);
    assert!(frame.fronds.is_none());
    assert!(frame.water.is_none());
    assert_eq!(frame.wire_len(), ondine_proto::BASE_LEN);
}

#[test]
fn a_new_scene_starts_a_new_world() {
    let mut ticker = ticker(BOTH);
    ticker.tick(&signals(0.9), 0.0);
    let quiet = check(
        &parse(
            r##"
scene "quiet" {
  background: #05070d
  palette: [ #f4fbff ]
  center: (0.5, 0.5)
  stars as s { count: 40 }
}
"##,
        )
        .unwrap(),
    )
    .unwrap();
    ticker.set_scene(&quiet);
    let frame = ticker.tick(&signals(0.9), 1.0);
    assert!(frame.fronds.is_none(), "the old bed must not linger");
    assert!(frame.water.is_none());
}
