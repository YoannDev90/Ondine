use ondine_lang::{check, parse};

const SCENE: &str = r##"
scene "thin" {
  background: #0d1420
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  filaments as f {
    count: 90
    scale: 3.4
    warp: 0.22
    drift: 0.05
    width: 0.012
    opacity: 0.32
    color: palette[0.5]
    dust: 0.3
  }

  strands 4 as s {
    radius: -0.05 + i * 0.03
    sweep:  1.6
    reach:  0.2
    width:  0.003
    color:  palette[0.5]
  }
}
"##;

fn emit(source: &str) -> String {
    let scene = check(&parse(source).expect("parses")).expect("checks");
    ondine_lang::codegen::codegen(&scene, "abc").glsl
}

#[test]
fn bakes_the_filament_layer_constants() {
    let glsl = emit(SCENE);
    for constant in [
        "const float FIL_COUNT = 90.000000;",
        "const float FIL_SCALE = 3.400000;",
        "const float FIL_WARP = 0.220000;",
        "const float FIL_DRIFT = 0.050000;",
        "const float FIL_WIDTH = 0.012000;",
        "const float FIL_OPACITY = 0.320000;",
        "const float FIL_DUST = 0.300000;",
    ] {
        assert!(glsl.contains(constant), "missing {constant}");
    }
}

#[test]
fn draws_the_layer_behind_the_strands() {
    let glsl = emit(SCENE);
    assert!(glsl.contains("vec3 filaments(vec3 bg, vec2 px, float unit, vec3 react)"));
    assert!(glsl.contains("vec3 canvas = filaments(bg, px, unit, f_react);"));
    assert!(glsl.contains("vec3 rgb = mix(canvas, ink, cover);"));
    assert!(glsl.contains("float fbm(vec2 p)"));
}

#[test]
fn the_layer_is_optional() {
    let glsl = emit(&SCENE.replace(
        r#"
  filaments as f {
    count: 90
    scale: 3.4
    warp: 0.22
    drift: 0.05
    width: 0.012
    opacity: 0.32
    color: palette[0.5]
    dust: 0.3
  }
"#,
        "",
    ));
    assert!(!glsl.contains("FIL_COUNT"), "no layer, no constants");
    assert!(glsl.contains("vec3 canvas = bg;"));
}

#[test]
fn parameters_must_not_depend_on_i() {
    let source = SCENE.replace("count: 90", "count: 90 + i");
    let errors = check(&parse(&source).expect("parses")).expect_err("i is rejected");
    assert!(
        errors
            .iter()
            .any(|e| e.to_string().contains("must be constant")),
        "{errors:?}"
    );
}

#[test]
fn unknown_parameters_are_reported() {
    let source = SCENE.replace("dust: 0.3", "sparkle: 0.3");
    let errors = check(&parse(&source).expect("parses")).expect_err("sparkle is unknown");
    assert!(
        errors.iter().any(|e| e.to_string().contains("sparkle")),
        "{errors:?}"
    );
}

#[test]
fn negative_thickness_is_rejected() {
    let source = SCENE.replace("width: 0.012", "width: -0.012");
    let errors = check(&parse(&source).expect("parses")).expect_err("negative width");
    assert!(!errors.is_empty());
}
