use ondine_lang::codegen::glsl::emit;
use ondine_lang::{check, parse};

const BASE: &str = r##"
scene "water" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  caustic as c {
    scale: 6
    speed: 0.3
    drift: 0.05
    refract: 0.85
    sharpness: 2
    opacity: 0.45
    color: palette[0.4]
    body: 0.25
  }

  ripple as r {
    sources: 5
    reach: 1.3
    waves: 9
    decay: 1.2
    width: 0.05
    opacity: 0.5
    color: palette[0.2]
    body: 0.2
    refract: 0.35
  }

  filaments as f {
    count: 30
    scale: 1.1
    warp: 0.45
    drift: 0.02
    width: 0.012
    opacity: 0.16
    color: palette[0.5]
    dust: 0
  }
}

RULES
"##;

fn compile(extra: &str) -> String {
    let source = BASE.replace("RULES", extra);
    let scene = parse(&source).expect("parses");
    let checked = check(&scene).expect("checks");
    emit(&checked)
}

#[test]
fn constants_reach_the_shader() {
    let glsl = compile("");
    for constant in [
        "const float CAU_SCALE = 6.000000;",
        "const float CAU_SPEED = 0.300000;",
        "const float CAU_DRIFT = 0.050000;",
        "const float CAU_REFRACT = 0.850000;",
        "const float CAU_SHARP = 2.000000;",
        "const float CAU_OPACITY = 0.450000;",
        "const float CAU_BODY = 0.250000;",
        "const float RIP_SOURCES = 5.000000;",
        "const float RIP_REACH = 1.300000;",
        "const float RIP_WAVES = 9.000000;",
        "const float RIP_DECAY = 1.200000;",
        "const float RIP_WIDTH = 0.050000;",
        "const float RIP_OPACITY = 0.500000;",
        "const float RIP_BODY = 0.200000;",
        "const float RIP_REFRACT = 0.350000;",
    ] {
        assert!(glsl.contains(constant), "missing {constant}\n{glsl}");
    }
    assert!(glsl.contains("vec3 caustic(vec3 bg, vec2 px, float unit, vec4 react)"));
    assert!(glsl.contains("vec3 ripple(vec3 bg, vec2 px, float unit, vec4 react)"));
}

/// The caustic is the bottom of the pool, so it goes under everything; the
/// fronts of the ripple pass over the lines and under the stars.
#[test]
fn the_layers_are_assembled_in_order() {
    let glsl = compile("");
    assert!(
        glsl.contains(
            "ripple(filaments(caustic(bg, px, unit, c_react), px, unit, f_react), \
             px, unit, r_react)"
        ),
        "{glsl}"
    );
}

#[test]
fn the_layers_are_optional() {
    for layer in ["caustic", "ripple"] {
        let start = BASE.find(&format!("  {layer} as")).expect("layer block");
        let end = BASE[start..]
            .find("\n\n")
            .map(|offset| start + offset + 2)
            .expect("end of block");
        let source = BASE.replace("RULES", "");
        let stripped = format!("{}{}", &source[..start], &source[end..]);
        let scene = parse(&stripped).expect("parses");
        let glsl = emit(&check(&scene).expect("checks"));
        let constant = if layer == "caustic" {
            "CAU_SCALE"
        } else {
            "RIP_WAVES"
        };
        assert!(
            !glsl.contains(constant),
            "{layer} left a constant behind:\n{glsl}"
        );
    }
}

#[test]
fn defaults_are_used_for_omitted_parameters() {
    let source = BASE.replace("RULES", "").replace(
        "    speed: 0.3\n    drift: 0.05\n    sharpness: 2\n    body: 0.25\n",
        "",
    );
    let scene = parse(&source).unwrap();
    let checked = check(&scene).unwrap();
    let caustic = checked.caustic.unwrap();
    assert_eq!(caustic.speed, 0.30);
    assert_eq!(caustic.drift, 0.05);
    assert_eq!(caustic.sharpness, 2.0);
    assert_eq!(caustic.body, 0.25);

    let source = BASE
        .replace("RULES", "")
        .replace("    decay: 1.2\n    width: 0.05\n", "");
    let scene = parse(&source).unwrap();
    let ripple = check(&scene).unwrap().ripple.unwrap();
    assert_eq!(ripple.decay, 1.2);
    assert_eq!(ripple.width, 0.05);
    assert_eq!(ripple.sources, 5.0);
}

#[test]
fn unknown_parameters_are_reported() {
    for (layer, known, typo) in [
        (
            "ripple",
            "unknown ripple parameter 'drop'",
            "    sources: 5\n",
        ),
        (
            "caustic",
            "unknown caustic parameter 'glow'",
            "    scale: 6\n",
        ),
    ] {
        let name = if typo.contains("sources") {
            "drop"
        } else {
            "glow"
        };
        let source = BASE
            .replace("RULES", "")
            .replace(typo, &format!("    {name}: 1\n"));
        let scene = parse(&source).unwrap();
        let error = check(&scene).unwrap_err();
        let text = format!("{:?}", error[0]);
        assert!(text.contains(known), "{layer}: {text}");
    }
}

#[test]
fn negative_values_are_reported() {
    for (replacement, expected) in [
        ("    reach: 1.3", "ripple 'reach' cannot be negative"),
        ("    decay: 1.2", "ripple 'decay' cannot be negative"),
        ("    sharpness: 2", "caustic 'sharpness' cannot be negative"),
    ] {
        let field = replacement.split(':').next().unwrap().trim();
        let source = BASE
            .replace("RULES", "")
            .replace(replacement, &format!("    {field}: -1"));
        let scene = parse(&source).unwrap();
        let error = check(&scene).unwrap_err();
        let text = format!("{:?}", error[0]);
        assert!(text.contains(expected), "{text}");
    }
}

/// The shader loops over the sources at a fixed bound, so the checker holds the
/// scene inside it.
#[test]
fn the_sources_are_held_to_the_shader_loop() {
    let source = BASE
        .replace("RULES", "")
        .replace("    sources: 5", "    sources: 40");
    let scene = parse(&source).unwrap();
    let error = check(&scene).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(
        text.contains("ripple sources must be between 1 and 12"),
        "{text}"
    );
}

#[test]
fn a_caustic_needs_at_least_one_curve() {
    let source = BASE
        .replace("RULES", "")
        .replace("    scale: 6", "    scale: 0");
    let scene = parse(&source).unwrap();
    let error = check(&scene).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("caustic scale must be positive"), "{text}");
}

#[test]
fn each_layer_only_hears_its_own_rules() {
    let glsl = compile("on cpu.load > 0.8 { r.pulse(0.4) }");
    assert!(
        glsl.contains("vec4 r_react = vec4(ubuf.u_chan0, 0.0, 0.0, 0.0);"),
        "{glsl}"
    );
    assert!(
        glsl.contains("vec4 c_react = vec4(0.0, 0.0, 0.0, 0.0);"),
        "the caustic must not hear the drop:\n{glsl}"
    );
    assert!(glsl.contains("vec4 f_react = vec4(0.0, 0.0, 0.0, 0.0);"));
}

#[test]
fn a_scene_of_water_needs_no_other_layer() {
    let source = r##"
scene "pool" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  caustic as c {
    scale: 6
    color: palette[0.4]
  }
}
"##;
    let scene = parse(source).expect("parses");
    let checked = check(&scene).expect("a caustic alone is a scene");
    assert!(checked.caustic.is_some());
    assert!(checked.ripple.is_none());
    assert!(checked.filaments.is_none());
}
