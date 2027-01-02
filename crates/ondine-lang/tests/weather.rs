use ondine_lang::codegen::glsl::emit;
use ondine_lang::ir::SignalId;
use ondine_lang::{check, parse};

const SCENE: &str = r##"
scene "sky" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  aurora as v {
    ribbons: 3
    top: 0.20
    gap: 0.08
    fall: 0.40
    scale: 1.2
    sway: 0.15
    opacity: 0.8
    body: 0.3
    color: palette[0.5]
  }

  precip as p {
    count: 24
    speed: 0.4
    slant: 0.05
    width: 0.25
    length: 0.25
    opacity: 0.7
    body: 0.25
    color: palette[0]
  }

  ridge as g {
    layers: 3
    height: 0.35
    scale: 1.5
    drift: 0.02
    haze: 0.5
    color: palette[2]
  }

  bolt as b {
    rate: 0.15
    width: 0.004
    sway: 0.10
    zigzag: 6.0
    decay: 6.0
    opacity: 0.9
    body: 0.3
    color: palette[0.8]
  }
}
RULES
"##;

fn compile(rules: &str) -> String {
    let source = SCENE.replace("RULES", rules);
    emit(&check(&parse(&source).unwrap()).unwrap())
}

#[test]
fn lean_is_wind_and_reaches_the_layer_it_names() {
    let glsl = compile("on weather.wind > 0.4 { p.lean(0.6, over: 3s) }");
    // `reach` is the second channel, and only the shower hears it: a gust is
    // not a brightness.
    assert!(
        glsl.contains("vec4 p_react = vec4(0.0, 0.0, 0.0, ubuf.u_chan1);"),
        "{glsl}"
    );
    assert!(
        glsl.contains("vec4 a_react = vec4(0.0, 0.0, 0.0, 0.0);"),
        "the curtains keep still"
    );
}

#[test]
fn an_unknown_channel_is_offered_the_closest_one() {
    let source = SCENE.replace("RULES", "on weather.wind > 0.4 { p.blow(0.6) }");
    let errors = check(&parse(&source).unwrap()).unwrap_err();
    assert!(
        errors[0].message.contains("unknown channel 'blow'"),
        "{:?}",
        errors[0]
    );
    let help = errors[0].help.as_deref().unwrap_or_default();
    assert!(
        help.contains("glow"),
        "a channel close to it is offered: {help}"
    );
}

#[test]
fn a_shower_falls_with_the_clock() {
    let glsl = compile("");
    // uv.y counts down the screen, so the grid has to travel with the clock to
    // move down: flake that drift the other way and the snow falls upward.
    assert!(glsl.contains("uv.y * grid.y - t"), "{glsl}");
    assert!(!glsl.contains("uv.y * grid.y + t"), "{glsl}");
}

#[test]
fn a_shower_leans_into_its_fall() {
    let glsl = compile("");
    // Wind slants the streak, and the wind channel widens the slant.
    assert!(glsl.contains("PRE_SLANT + 1.8 * react.w"), "{glsl}");
    assert!(
        glsl.contains("vec2 q = vec2(d.x * wind_cs + d.y * wind_sn"),
        "{glsl}"
    );
}

#[test]
fn a_curtain_hangs_above_its_border() {
    let glsl = compile("");
    // The bright edge is the lower one, and the light fades upward from it.
    assert!(glsl.contains("float border = AUR_TOP"), "{glsl}");
    assert!(
        glsl.contains("float rise = max(up - border, 0.0);"),
        "{glsl}"
    );
    assert!(glsl.contains("step(border, up)"), "{glsl}");
}

#[test]
fn the_catalogue_holds_every_signal_once() {
    let names: Vec<&str> = SignalId::ALL.iter().map(|s| s.name()).collect();
    for (index, signal) in SignalId::ALL.iter().enumerate() {
        assert_eq!(
            signal.index(),
            index,
            "{} sits at the wrong index",
            signal.name()
        );
        assert_eq!(
            names.iter().filter(|name| **name == signal.name()).count(),
            1
        );
    }
    for name in [
        "weather.wind",
        "weather.cloud",
        "weather.temp",
        "weather.rain",
        "weather.soon",
    ] {
        assert!(names.contains(&name), "missing {name}");
    }
    for name in ["moon.phase", "moon.height", "sun.height"] {
        assert!(names.contains(&name), "missing {name}");
    }
}
