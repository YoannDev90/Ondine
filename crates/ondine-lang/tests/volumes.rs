use ondine_lang::codegen::glsl::emit;
use ondine_lang::{check, parse};

const BASE: &str = r##"
scene "volume" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

LAYER

FINISH
}

RULES
"##;

fn compile(layer: &str, finish: &str, rules: &str) -> String {
    let source = BASE
        .replace("LAYER", layer)
        .replace("FINISH", finish)
        .replace("RULES", rules);
    let scene = parse(&source).expect("parses");
    let checked = check(&scene).expect("checks");
    emit(&checked)
}

fn error(layer: &str) -> String {
    let source = BASE
        .replace("LAYER", layer)
        .replace("FINISH", "")
        .replace("RULES", "");
    match parse(&source) {
        Err(diagnostic) => diagnostic.to_string(),
        Ok(scene) => match check(&scene) {
            Err(diagnostics) => diagnostics
                .iter()
                .map(|d| d.to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            Ok(_) => panic!("expected a diagnostic"),
        },
    }
}

const SMOKE: &str = r#"
  smoke as m {
    scale: 2.4
    speed: 0.10
    billow: 1.10
    softness: 0.22
    density: 0.54
    opacity: 0.45
    color: palette[0.35]
    body: 0.50
  }
"#;

const CRYSTAL: &str = r#"
  crystal as x {
    scale: 6
    warp: 0.30
    edge: 0.018
    facet: 0.15
    opacity: 0.65
    color: palette[0.25]
    body: 0.10
  }
"#;

const OCEAN: &str = r#"
  ocean as o {
    horizon: 0.62
    swell: 0.16
    chop: 14
    glitter: 0.55
    haze: 0.45
    opacity: 0.90
    color: palette[0.82]
    body: 0.30
  }
"#;

#[test]
fn each_layer_brings_its_own_function_and_constants() {
    for (layer, call, constant) in [
        (SMOKE, "smoke(bg", "SMO_SCALE"),
        (CRYSTAL, "crystal(bg", "CRY_SCALE"),
        (OCEAN, "ocean(bg", "OCE_HORIZON"),
    ] {
        let glsl = compile(layer, "", "");
        assert!(glsl.contains(call), "{glsl}");
        assert!(glsl.contains(constant), "{glsl}");
    }
}

#[test]
fn a_parameter_left_out_keeps_its_default() {
    let glsl = compile("  smoke as m { scale: 3.0 }\n", "", "");
    assert!(glsl.contains("const float SMO_SCALE = 3.000000;"), "{glsl}");
    assert!(
        glsl.contains("const float SMO_BILLOW = 0.900000;"),
        "{glsl}"
    );
}

#[test]
fn a_misspelt_parameter_is_a_message() {
    let message = error("  smoke as m { bilow: 1.0 }\n");
    assert!(
        message.contains("unknown smoke parameter 'bilow'"),
        "{message}"
    );
}

#[test]
fn a_negative_amount_is_refused() {
    let message = error("  ocean as o { swell: -0.2 }\n");
    assert!(
        message.contains("ocean 'swell' cannot be negative"),
        "{message}"
    );
}

#[test]
fn sizes_with_a_natural_range_are_checked() {
    assert!(error("  crystal as x { scale: 0.5 }\n").contains("crystal scale"));
    assert!(error("  crystal as x { scale: 40 }\n").contains("crystal scale"));
    assert!(error("  ocean as o { horizon: 1.4 }\n").contains("ocean horizon"));
    assert!(error("  ocean as o { chop: 0 }\n").contains("ocean chop"));
    assert!(error("  smoke as m { scale: 0 }\n").contains("smoke scale"));
}

#[test]
fn one_of_each_layer_is_enough() {
    let message = error("  smoke as a { scale: 2 }\n  smoke as b { scale: 2 }\n");
    assert!(message.contains("only one smoke layer"), "{message}");
}

#[test]
fn a_rule_reaches_the_new_layers_and_only_them() {
    let glsl = compile(SMOKE, "", "on cpu.load > 0.5 { m.pulse(0.8, over: 1s) }");
    // The smoke reads its own channel, and the scene has no other layer to
    // hand that channel to.
    assert!(glsl.contains("vec4 m_react = vec4(ubuf.u_chan0"), "{glsl}");
}

#[test]
fn a_layer_no_rule_names_cannot_move() {
    let glsl = compile(SMOKE, "", "");
    assert!(
        glsl.contains("vec4 m_react = vec4(0.0, 0.0, 0.0, 0.0)"),
        "{glsl}"
    );
}

#[test]
fn the_picture_is_a_function_so_the_finish_can_read_it_twice() {
    let glsl = compile(SMOKE, "", "");
    assert!(glsl.contains("vec3 shade(vec2 px) {"), "{glsl}");
    assert!(glsl.contains("void main() {"), "{glsl}");
    assert!(glsl.contains("vec3 rgb = shade(px);"), "{glsl}");
}

#[test]
fn a_scene_without_a_finish_pays_for_nothing() {
    let glsl = compile(SMOKE, "", "");
    assert!(!glsl.contains("shift"), "{glsl}");
    assert!(!glsl.contains("smoothstep(0.45, 1.0, lum)"), "{glsl}");
}

#[test]
fn each_finish_term_reaches_the_shader() {
    for (block, marker) in [
        ("  finish { bloom: 0.4 }\n", "smoothstep(0.45, 1.0, lum)"),
        ("  finish { vignette: 0.3 }\n", "dot(vd, vd)"),
        ("  finish { grain: 0.05 }\n", "fract(ubuf.u_time)"),
        ("  finish { aberration: 0.6 }\n", "shade(px + split).r"),
    ] {
        let glsl = compile(SMOKE, block, "");
        assert!(glsl.contains(marker), "{block} -> {glsl}");
    }
}

#[test]
fn the_split_only_costs_what_it_asks_for() {
    let plain = compile(SMOKE, "  finish { bloom: 0.2 }\n", "");
    assert_eq!(plain.matches("shade(px").count(), 1, "{plain}");
    let split = compile(SMOKE, "  finish { aberration: 0.4 }\n", "");
    assert_eq!(split.matches("shade(px").count(), 3, "{split}");
}

#[test]
fn a_finish_amount_outside_zero_to_one_is_refused() {
    let source = BASE
        .replace("LAYER", SMOKE)
        .replace("FINISH", "  finish { bloom: 1.5 }\n")
        .replace("RULES", "");
    // The amount is refused where it is written, so the caret is on the number.
    let error = parse(&source).expect_err("a finish amount is a dose, not a scale");
    assert!(
        error
            .message
            .contains("finish bloom must be between 0 and 1"),
        "{error}"
    );
    assert_eq!(error.line, 20, "the caret is on the amount, not the block");
}

#[test]
fn a_misspelt_finish_term_is_a_message() {
    let source = BASE
        .replace("LAYER", SMOKE)
        .replace("FINISH", "  finish { glar: 0.2 }\n")
        .replace("RULES", "");
    let message = parse(&source).expect_err("fails").to_string();
    assert!(message.contains("unknown finish term 'glar'"), "{message}");
}

#[test]
fn dither_is_a_finish_term_and_reaches_the_shader() {
    let source = BASE
        .replace("LAYER", SMOKE)
        .replace("FINISH", "  finish { dither: 0.5 }\n")
        .replace("RULES", "");
    let scene = check(&parse(&source).expect("parses")).expect("checks");
    assert!((scene.finish.dither - 0.5).abs() < 1e-9);
    let glsl = ondine_lang::codegen::glsl::emit(&scene);
    assert!(glsl.contains("BAYER4"), "the matrix is declared");
    assert!(
        glsl.contains("float bayer = BAYER4[cell.y][cell.x];"),
        "and sampled"
    );
}

#[test]
fn a_scene_without_dither_pays_nothing_for_it() {
    let source = BASE
        .replace("LAYER", SMOKE)
        .replace("FINISH", "")
        .replace("RULES", "");
    let scene = check(&parse(&source).expect("parses")).expect("checks");
    let glsl = ondine_lang::codegen::glsl::emit(&scene);
    assert!(!glsl.contains("BAYER4"), "no matrix, no dither");
}
