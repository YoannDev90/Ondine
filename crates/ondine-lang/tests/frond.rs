use ondine_lang::check;
use ondine_lang::codegen::glsl::emit;
use ondine_lang::parse;

const SCENE: &str = r##"
scene "shore" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff, #1b3f6b ]
  center: (0.5, 0.42)

  surface as w {
    level:  0.30
    depth:  0.24
    crest:  0.50
    color:  palette[0]
  }

  frond as k {
    count:    18
    segments: 10
    height:   0.44
    width:    0.003
    anchor:   0.05
    color:    palette[1]
  }
}
RULES
"##;

fn compile(rules: &str) -> String {
    let source = SCENE.replace("RULES", rules);
    emit(&check(&parse(&source).unwrap()).unwrap())
}

#[test]
fn a_scene_that_simulates_declares_where_the_state_comes_from() {
    let glsl = compile("");
    for uniform in [
        "layout(binding = 1) uniform sampler2D u_fronds;",
        "layout(binding = 2) uniform sampler2D u_water;",
    ] {
        assert!(glsl.contains(uniform), "{uniform} missing: {glsl}");
    }
    // glslang refuses both of these: a sampler without a binding, and a loose
    // scalar outside the uniform block.
    assert!(!glsl.contains("\nuniform sampler2D"), "{glsl}");
    assert!(
        !glsl.contains("uniform float u_"),
        "a loose uniform: {glsl}"
    );
    assert!(glsl.contains("vec3 frond("), "{glsl}");
    assert!(glsl.contains("vec3 surface("), "{glsl}");
}

#[test]
fn a_scene_without_a_world_is_left_alone() {
    // Every other scene keeps the uniforms it has always had: the sampler only
    // appears where something is simulated, so nothing else changes.
    let plain = r##"
scene "plain" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff ]
  center: (0.5, 0.5)
  stars as s { count: 100 color: palette[0] }
}
"##;
    let glsl = emit(&check(&parse(plain).unwrap()).unwrap());
    assert!(!glsl.contains("u_fronds"), "{glsl}");
    assert!(!glsl.contains("u_water"), "{glsl}");
}

#[test]
fn the_bed_keeps_the_grid_the_solver_will_be_given() {
    let glsl = compile("");
    assert!(glsl.contains("const int FRN_COUNT = 18;"), "{glsl}");
    assert!(glsl.contains("const int FRN_SEGMENTS = 10;"), "{glsl}");
    assert!(
        glsl.contains("const float FRN_HEIGHT = 0.440000;"),
        "{glsl}"
    );
    assert!(glsl.contains("const float SUR_LEVEL = 0.300000;"), "{glsl}");
    assert!(glsl.contains("const float SUR_DEPTH = 0.240000;"), "{glsl}");
}

#[test]
fn defaults_stand_in_for_what_the_scene_left_out() {
    let bare = r##"
scene "bare" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff ]
  center: (0.5, 0.5)
  frond as k { height: 0.5 }
  surface as w { level: 0.2 }
}
"##;
    let glsl = emit(&check(&parse(bare).unwrap()).unwrap());
    assert!(glsl.contains("const int FRN_COUNT = 24;"), "{glsl}");
    assert!(glsl.contains("const int FRN_SEGMENTS = 9;"), "{glsl}");
    assert!(glsl.contains("const float SUR_CREST = 0.550000;"), "{glsl}");
}

#[test]
fn a_grid_too_fine_for_the_drawer_is_thinned_rather_than_refused() {
    let glsl = compile("").replace("const int FRN_COUNT = 18;", "");
    assert!(!glsl.is_empty());
    let wide = r##"
scene "wide" {
  background: #05070d
  palette: [ #f4fbff, #7cc7ff ]
  center: (0.5, 0.5)
  frond as k { count: 400 segments: 99 height: 0.4 }
}
"##;
    let glsl = emit(&check(&parse(wide).unwrap()).unwrap());
    assert!(glsl.contains("const int FRN_COUNT = 32;"), "{glsl}");
    assert!(glsl.contains("const int FRN_SEGMENTS = 16;"), "{glsl}");
}

#[test]
fn a_rule_can_lean_the_bed_and_does_not_wake_the_water() {
    let glsl = compile("on weather.wind > 0.5 { k.lean(0.5, over: 4s) }");
    assert!(glsl.contains("vec4 d_react = vec4("), "{glsl}");
    assert!(
        glsl.contains("vec4 w_react = vec4(0.0, 0.0, 0.0, 0.0)"),
        "the water should stay asleep: {glsl}"
    );
}

#[test]
fn a_typo_in_a_frond_parameter_is_explained() {
    let broken = r##"
scene "typo" {
  background: #05070d
  palette: [ #f4fbff ]
  center: (0.5, 0.5)
  frond as k { hieght: 0.4 }
}
"##;
    let errors = check(&parse(broken).unwrap()).unwrap_err();
    let text = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("hieght"), "{text}");
    let help = errors[0].help.as_deref().unwrap_or_default();
    assert!(
        help.contains("height"),
        "the help should offer the right name: {help}"
    );
}

#[test]
fn a_surface_needs_a_depth_to_show() {
    let flat = r##"
scene "flat" {
  background: #05070d
  palette: [ #f4fbff ]
  center: (0.5, 0.5)
  surface as w { level: 0.3 depth: 0.0 }
}
"##;
    let errors = check(&parse(flat).unwrap()).unwrap_err();
    let text = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join(" ");
    assert!(text.contains("depth"), "{text}");
}
