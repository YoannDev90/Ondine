use ondine_lang::codegen::glsl::emit;
use ondine_lang::{check, parse};

const BASE: &str = r##"
scene "sky" {
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  stars as st {
    count: 900
    size: 0.9
    brightness: 0.5
    twinkle: 0.45
    color: palette[0]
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

  strands 8 as s {
    radius: -0.3 + i * 0.05
    sweep:  1.6
    reach:  0.4
    width:  0.004
    color:  palette[0.5]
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
    assert!(
        glsl.contains("const float STAR_COUNT = 900.000000;"),
        "{glsl}"
    );
    assert!(glsl.contains("const float STAR_SIZE = 0.900000;"));
    assert!(glsl.contains("const float STAR_BRIGHT = 0.500000;"));
    assert!(glsl.contains("const float STAR_TWINKLE = 0.450000;"));
    assert!(glsl.contains("vec3 stars(vec3 bg, vec2 px, float unit, vec4 react)"));
    assert!(glsl.contains("stars(filaments(bg, px, unit, f_react), px, unit, s_react)"));
}

#[test]
fn the_layer_is_optional() {
    let source = BASE.replace("RULES", "").replace(
        r#"  stars as st {
    count: 900
    size: 0.9
    brightness: 0.5
    twinkle: 0.45
    color: palette[0]
  }

"#,
        "",
    );
    let scene = parse(&source).unwrap();
    let checked = check(&scene).unwrap();
    assert!(checked.stars.is_none());
    let glsl = emit(&checked);
    assert!(!glsl.contains("STAR_COUNT"));
    assert!(!glsl.contains("stars("));
}

#[test]
fn defaults_are_used_for_omitted_parameters() {
    let source = BASE.replace("RULES", "").replace(
        "    size: 0.9\n    brightness: 0.5\n    twinkle: 0.45\n",
        "",
    );
    let scene = parse(&source).unwrap();
    let stars = check(&scene).unwrap().stars.unwrap();
    assert_eq!(stars.count, 900.0);
    assert_eq!(stars.size, 1.4);
    assert_eq!(stars.brightness, 0.6);
    assert_eq!(stars.twinkle, 0.5);
}

#[test]
fn unknown_parameters_are_reported() {
    let source = BASE
        .replace("RULES", "")
        .replace("    size: 0.9", "    sparkle: 1.0");
    let scene = parse(&source).unwrap();
    let error = check(&scene).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("unknown stars parameter 'sparkle'"), "{text}");
}

#[test]
fn negative_values_are_reported() {
    let source = BASE
        .replace("RULES", "")
        .replace("    count: 900", "    count: -4");
    let scene = parse(&source).unwrap();
    assert!(check(&scene).is_err());
}

#[test]
fn a_scene_without_a_rule_for_the_strands_keeps_them_still() {
    let glsl = compile("on media.playing > 0.5 { st.pulse(0.3) }");
    for index in 0..6 {
        assert!(
            glsl.contains(&format!("    float e{index} = 0.0;")),
            "channel {index} must be folded to zero:\n{glsl}"
        );
    }
    // The stars still hear the rule, the strands do not.
    assert!(glsl.contains("vec4 s_react = vec4(ubuf.u_chan0, 0.0, 0.0, 0.0);"));
    assert!(glsl.contains("    float e0 = 0.0;"));
}

#[test]
fn a_rule_naming_the_strands_wakes_only_the_channel_it_raises() {
    let glsl = compile("on cpu.load > 0.8 { s.tighten(0.05) }");
    assert!(glsl.contains("    float e3 = ubuf.u_chan3;"));
    assert!(glsl.contains("    float e0 = 0.0;"));
}

#[test]
fn each_layer_only_hears_its_own_rules() {
    let glsl = compile("on cpu.load > 0.8 { f.pulse(0.4) }");
    assert!(glsl.contains("vec4 f_react = vec4(ubuf.u_chan0, 0.0, 0.0, 0.0);"));
    assert!(glsl.contains("vec4 s_react = vec4(0.0, 0.0, 0.0, 0.0);"));
    assert!(glsl.contains("    float e0 = 0.0;"));
}

#[test]
fn glow_and_tint_reach_the_layers_that_name_them() {
    let glsl =
        compile("on audio.volume > 0.6 { st.glow(0.4) }\non time.day > 0.8 { f.tint(0.35) }");
    assert!(glsl.contains("vec4 s_react = vec4(0.0, ubuf.u_chan5, 0.0, 0.0);"));
    assert!(glsl.contains("vec4 f_react = vec4(0.0, 0.0, ubuf.u_chan4, 0.0);"));
    // No rule names the strands, so glow and tint never reach them.
    assert!(glsl.contains("    float e4 = 0.0;"));
    assert!(glsl.contains("    float e5 = 0.0;"));
}

#[test]
fn an_unknown_layer_lists_the_known_ones() {
    let source = BASE.replace("RULES", "on cpu.load > 0.8 { logo.pulse(0.4) }");
    let scene = parse(&source).unwrap();
    let error = check(&scene).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("unknown layer 'logo'"), "{text}");
    assert!(text.contains("s, f, st"), "{text}");
}
