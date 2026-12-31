use ondine_lang::check;
use ondine_lang::codegen::glsl::emit;
use ondine_lang::parse;

const SCENE: &str = r##"
scene "night" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff, #1b3f6b ]
  center: (0.5, 0.42)

  stars as s {
    count: 300
    size: 1.2
    brightness: 0.5
    twinkle: 0.4
    color: palette[0]
  }

  moon as n {
    x: 0.72
    y: 0.18
    size: 0.06
    phase: 0.35
    halo: 0.6
    opacity: 0.95
    color: palette[0]
  }
}
RULES
"##;

fn compile(rules: &str) -> String {
    let source = SCENE.replace("RULES", rules);
    emit(&check(&parse(&source).unwrap()).unwrap())
}

#[test]
fn the_moon_keeps_the_position_and_phase_it_was_given() {
    let glsl = compile("");
    assert!(glsl.contains("const float MOO_X = 0.720000;"), "{glsl}");
    assert!(glsl.contains("const float MOO_Y = 0.180000;"), "{glsl}");
    assert!(glsl.contains("const float MOO_SIZE = 0.060000;"), "{glsl}");
    assert!(glsl.contains("const float MOO_PHASE = 0.350000;"), "{glsl}");
    assert!(glsl.contains("const float MOO_HALO = 0.600000;"), "{glsl}");
    // The helper is only carried by scenes that have a moon.
    assert!(glsl.contains("vec3 moon(vec3 bg"), "{glsl}");
    assert!(glsl.contains("moon(bg, px, unit, n_react)"), "{glsl}");
}

#[test]
fn a_scene_without_a_moon_carries_no_moon_code() {
    let source = SCENE.split("  moon as n {").next().unwrap().to_string() + "}\n";
    let glsl = emit(&check(&parse(&source).unwrap()).unwrap());
    assert!(!glsl.contains("vec3 moon("), "{glsl}");
    assert!(!glsl.contains("MOO_PHASE"), "{glsl}");
}

#[test]
fn the_lit_limb_narrows_as_the_phase_falls() {
    let glsl = compile("");
    // 0 is new and 1 is full, so the terminator stands at +1 for a new moon and
    // sweeps back to -1 as the disc fills.
    assert!(glsl.contains("float k = 1.0 - 2.0 * phase;"), "{glsl}");
    assert!(glsl.contains("float edge = k * sqrt("), "{glsl}");
    assert!(glsl.contains("float lit = smoothstep("), "{glsl}");
}

#[test]
fn the_halo_is_air_lit_by_the_disc() {
    let glsl = compile("");
    assert!(
        glsl.contains("exp(-max(dist - radius, 0.0) / max(radius * 1.4, 1e-4))"),
        "{glsl}"
    );
}

#[test]
fn a_rule_for_the_moon_reaches_only_the_moon() {
    let glsl = compile("on moon.height > 0.6 { n.glow(0.4) }");
    assert!(glsl.contains("vec4 n_react = vec4(0.0, ubuf.u_chan5, 0.0, 0.0);"));
    assert!(glsl.contains("vec4 s_react = vec4(0.0, 0.0, 0.0, 0.0);"));
}

#[test]
fn a_phase_outside_its_range_is_refused() {
    let source = SCENE
        .replace("RULES", "")
        .replace("    phase: 0.35", "    phase: 1.4");
    let error = check(&parse(&source).unwrap()).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("moon phase"), "{text}");
}

#[test]
fn an_unknown_moon_parameter_is_refused() {
    let source = SCENE
        .replace("RULES", "")
        .replace("    halo: 0.6", "    glow: 0.6");
    let error = check(&parse(&source).unwrap()).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("unknown moon parameter 'glow'"), "{text}");
}

#[test]
fn a_scene_made_only_of_a_moon_is_enough() {
    let source = r##"
scene "lone" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff, #1b3f6b ]
  center: (0.5, 0.42)

  moon as n {
    size: 0.08
  }
}
"##;
    let scene = check(&parse(source).unwrap()).unwrap();
    assert!(scene.moon.is_some());
    assert!(scene.stars.is_none());
}

fn compile_with(replace_from: &str, replace_to: &str) -> String {
    let source = SCENE.replace("RULES", "").replace(replace_from, replace_to);
    emit(&check(&parse(&source).unwrap()).unwrap())
}

#[test]
fn a_live_phase_reads_the_daemon_instead_of_a_number() {
    let glsl = compile_with("    phase: 0.35", "    phase: live");
    assert!(glsl.contains("const float MOO_LIVE_PHASE = 1;"), "{glsl}");
    assert!(
        glsl.contains("float phase = MOO_LIVE_PHASE > 0.5 ? ubuf.u_moon_phase : MOO_PHASE;"),
        "{glsl}"
    );
}

#[test]
fn a_baked_phase_keeps_its_number() {
    let glsl = compile("");
    assert!(glsl.contains("const float MOO_LIVE_PHASE = 0;"), "{glsl}");
    assert!(glsl.contains("const float MOO_LIVE_Y = 0;"), "{glsl}");
}

#[test]
fn a_live_y_rides_the_real_moon_height() {
    let glsl = compile_with("    y: 0.18", "    y: live");
    assert!(glsl.contains("const float MOO_LIVE_Y = 1;"), "{glsl}");
    assert!(
        glsl.contains("float y = MOO_LIVE_Y > 0.5 ? 0.92 - 0.80 * ubuf.u_moon_height : MOO_Y;"),
        "{glsl}"
    );
}

#[test]
fn only_phase_and_y_can_be_live() {
    let source = SCENE
        .replace("RULES", "")
        .replace("    halo: 0.6", "    halo: live");
    let error = check(&parse(&source).unwrap()).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("moon 'halo' cannot be live"), "{text}");
}
