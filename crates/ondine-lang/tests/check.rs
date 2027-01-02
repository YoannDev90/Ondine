use ondine_lang::check;
use ondine_lang::parse;

const BASE: &str = r##"
scene "t" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
  strands 4 as s {
    radius: 0.06 + i * 0.004
    sweep: 1.0 + i * 0.1
    reach: 0.3 + i * 0.05
    width: 0.004
    color: palette[0.5]
    dot: 1
  }
}
"##;

fn scaffold(extra: &str) -> String {
    format!("{BASE}{extra}")
}

fn checked(extra: &str) -> Result<ondine_lang::ir::CheckedScene, String> {
    let src = format!("{BASE}{extra}");
    let scene = parse(&src).map_err(|e| e.to_string())?;
    check(&scene).map_err(|errors| {
        errors
            .iter()
            .map(|e| e.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    })
}

fn expect_error(extra: &str, needle: &str) {
    let err = checked(extra).expect_err("should be rejected");
    assert!(
        err.contains(needle),
        "expected message containing {needle:?}, got:\n{err}"
    );
}

#[test]
fn bakes_per_instance_series() {
    let scene = checked("").expect("valid scene");
    let family = scene.family.expect("the base scene has strands");
    assert_eq!(family.count, 4);
    assert!((family.radius_a - 0.06).abs() < 1e-12);
    assert!((family.radius_b - 0.004).abs() < 1e-12);
    assert_eq!(family.sweep.len(), 4);
    assert!(family.sweep[3] > family.sweep[0]);
    assert_eq!(family.reach.len(), 4);
    assert_eq!(family.colors.len(), 4);
    assert_eq!(family.alias, "s");
}

/// A scene is allowed to be the luminous layers alone, with no central motif.
#[test]
fn accepts_a_scene_without_strands() {
    let src = r##"
scene "layers" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
  filaments as f {
    count: 40
    scale: 1.5
    warp: 0.4
    drift: 0.02
    width: 0.01
    opacity: 0.2
    color: palette[0.5]
    dust: 0
  }
}
on cpu.load > 0.5 { f.pulse(0.2, over: 1s) }
"##;
    let scene = parse(src).expect("parses");
    let checked = check(&scene).expect("checks without strands");
    assert!(checked.family.is_none());
    assert!(checked.filaments.is_some());
}

#[test]
fn a_rule_naming_absent_strands_is_rejected() {
    let src = r##"
scene "layers" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
  filaments as f {
    count: 40
    scale: 1.5
    warp: 0.4
    drift: 0.02
    width: 0.01
    opacity: 0.2
    color: palette[0.5]
    dust: 0
  }
}
on cpu.load > 0.5 { s.pulse(0.2, over: 1s) }
"##;
    let scene = parse(src).expect("parses");
    let errors = check(&scene).expect_err("no strands layer to steer");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains('s'), "{text}");
}

#[test]
fn a_scene_with_no_layers_at_all_is_rejected() {
    let src = r##"
scene "empty" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
}
"##;
    let scene = parse(src).expect("parses");
    let errors = check(&scene).expect_err("nothing to draw");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("at least one layer"), "{text}");
}

#[test]
fn compiles_pulse_rule_to_spread_channel() {
    let scene = checked("\non cpu.load > 0.8 { s.pulse(0.15, over: 480ms, ease: out_cubic) }")
        .expect("valid scene");
    assert_eq!(scene.program.rules.len(), 1);
    let rule = &scene.program.rules[0];
    assert_eq!(rule.actions[0].channel, ondine_lang::ir::Channel::Energy);
    match &rule.actions[0].kind {
        ondine_lang::ir::ActionKind::Push { value, decay_s, .. } => {
            assert!(
                value.fixed().is_some_and(|v| (v - 0.15).abs() < 1e-12),
                "{value:?}"
            );
            assert!((decay_s - 0.48).abs() < 1e-12);
        }
        ref other => panic!("expected push, got {other:?}"),
    }
}

#[test]
fn tighten_targets_spread_channel() {
    let scene = checked("\non cpu.load > 0.8 { s.tighten(0.02, over: 2s) }").expect("valid");
    assert_eq!(
        scene.program.rules[0].actions[0].channel,
        ondine_lang::ir::Channel::Spread
    );
}

#[test]
fn rejects_non_affine_radius() {
    let src = BASE.replace("radius: 0.06 + i * 0.004", "radius: 0.06 + i * i * 0.001");
    let scene = parse(&src).unwrap();
    let errors = check(&scene).expect_err("non affine radius");
    assert!(errors
        .iter()
        .any(|e| e.message.contains("radius must be linear in i")));
}

#[test]
fn rejects_unknown_signal() {
    expect_error("\non magic.dust > 1 { s.pulse(0.1) }", "unknown signal");
}

#[test]
fn rejects_unknown_channel() {
    expect_error("\non cpu.load > 0.5 { s.wobble(1) }", "unknown channel");
}

#[test]
fn rejects_index_outside_family() {
    expect_error(
        "\non cpu.load > 0.5 { s.pulse(i) }",
        "only valid inside a family",
    );
}

#[test]
fn rejects_wrong_arity() {
    expect_error("\non cpu.load > 0.5 { s.pulse() }", "pulse expects");
}

#[test]
fn rejects_undeclared_layer_target() {
    expect_error("\non cpu.load > 0.5 { t.pulse(1) }", "unknown layer 't'");
}

#[test]
fn rejects_second_family_for_now() {
    let extra = r##"
  strands 2 as t {
    radius: 0.2
    sweep: 1.0
    reach: 0.2
    width: 0.004
    color: palette[0.5]
  }
"##;
    let src = BASE.replacen("}\n", &format!("}}{extra}"), 1);
    let scene = parse(&src).unwrap();
    let errors = check(&scene).expect_err("two families");
    assert!(errors
        .iter()
        .any(|e| e.message.contains("at most one strands family")));
}

#[test]
fn rejects_invalid_colour_at_parse_time() {
    let src = BASE.replace("background: #0a0d12", "background: #ff00");
    let err = parse(&src).expect_err("bad colour");
    assert!(err.message.contains("invalid colour"), "got: {err}");
}

#[test]
fn every_signal_can_drive_a_rule() {
    let rules: String = ondine_lang::ir::SignalId::ALL
        .iter()
        .map(|signal| format!("on {} > 0.5 {{ s.pulse(0.1) }}\n", signal.name()))
        .collect();
    let source = format!(
        r##"
scene "all" {{
  background: #000000
  palette: [ #ffffff ]
  center: (0.5, 0.5)
  strands 4 as s {{
    radius: -0.5 + i * 0.3
    sweep: 1.6
    reach: 0.3
    width: 0.004
    color: palette[0]
  }}
}}
{rules}"##
    );
    let scene = ondine_lang::parse(&source).expect("parses");
    let checked = ondine_lang::check(&scene).expect("every signal is known");
    assert_eq!(
        checked.program.rules.len(),
        ondine_lang::ir::SignalId::COUNT
    );
}

#[test]
fn a_let_turns_a_signal_into_a_live_value() {
    let scene =
        checked("\n  let gust = weather.wind * 1.5\n  on weather.wind > 0.2 { s.lean(gust) }")
            .expect("valid scene");
    assert_eq!(scene.program.lets.len(), 1);
    assert_eq!(scene.program.lets[0].0, "gust");
    match &scene.program.rules[0].actions[0].kind {
        ondine_lang::ir::ActionKind::Push { value, .. } => {
            assert!(
                value.fixed().is_none(),
                "a signal-backed value stays live: {value:?}"
            );
        }
        other => panic!("expected push, got {other:?}"),
    }
}

#[test]
fn a_constant_expression_stays_fixed() {
    let scene = checked("\n  on cpu.load > 0.5 { s.pulse(lerp(0.1, 0.3, 0.5)) }").expect("valid");
    match &scene.program.rules[0].actions[0].kind {
        ondine_lang::ir::ActionKind::Push { value, .. } => {
            assert!(
                value.fixed().is_some_and(|v| (v - 0.2).abs() < 1e-12),
                "{value:?}"
            );
        }
        other => panic!("expected push, got {other:?}"),
    }
}

#[test]
fn a_let_cannot_name_itself_or_a_later_one() {
    let errors = check(
        &parse(&scaffold(
            "\n  let a = b + 1\n  let b = 0.5\n  on cpu.load > 0.5 { s.pulse(a) }",
        ))
        .unwrap(),
    )
    .expect_err("forward reference");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("unknown name 'b'"), "{text}");
}

#[test]
fn a_let_cannot_take_a_signal_name() {
    let errors = check(
        &parse(&scaffold(
            "\n  let cpu.load = 0.5\n  on cpu.load > 0.5 { s.pulse(0.2) }",
        ))
        .unwrap(),
    )
    .expect_err("shadowing a signal");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("cannot be a let name"), "{text}");
}

#[test]
fn every_compiles_to_a_period() {
    let scene = checked("\n  every 30s { s.pulse(0.2, over: 2s) }").expect("valid scene");
    assert_eq!(
        scene.program.rules[0].trigger,
        ondine_lang::ir::Trigger::Every { period_s: 30.0 }
    );
}

#[test]
fn every_refuses_a_threshold() {
    let errors = check(&parse(&scaffold("\n  every 30s > 0.5 { s.pulse(0.2) }")).unwrap())
        .expect_err("threshold on a clock");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("takes no threshold"), "{text}");
}

#[test]
fn a_let_may_drive_a_rule_threshold() {
    let scene = checked(
        "\n  let heat = cpu.load * 0.5 + audio.bass * 0.5\n  on heat > 0.4 { s.pulse(0.3, over: 2s) }",
    )
    .expect("a let is a valid trigger");
    assert_eq!(scene.program.lets.len(), 1);
    assert_eq!(scene.program.rules.len(), 1);
}

#[test]
fn a_let_trigger_compiles_to_the_binding() {
    let scene = checked("\n  let heat = cpu.load * 0.5\n  on heat > 0.4 { s.pulse(0.3) }")
        .expect("valid scene");
    assert_eq!(
        scene.program.rules[0].trigger,
        ondine_lang::ir::Trigger::Value {
            value: ondine_lang::ir::Formula::Let("heat".to_string()),
            condition: Some((ondine_lang::ast::CmpOp::Gt, 0.4)),
        }
    );
}

#[test]
fn unknown_name_in_a_threshold_names_the_lets() {
    let errors = check(
        &parse(&scaffold(
            "\n  let heat = cpu.load * 0.5\n  on warmth > 0.4 { s.pulse(0.2) }",
        ))
        .unwrap(),
    )
    .expect_err("no such value");
    let text: String = errors
        .iter()
        .map(|e| e.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.contains("unknown signal or let 'warmth'"), "{text}");
    let help = errors[0].help.as_deref().unwrap_or_default();
    assert!(
        help.contains("heat"),
        "the help should name the let: {help}"
    );
}

#[test]
fn every_accepts_minutes_and_hours() {
    let scene = checked("\n  every 2m { s.pulse(0.2) }\n  every 1h { s.glow(0.1) }")
        .expect("minutes and hours are durations");
    assert_eq!(
        scene.program.rules[0].trigger,
        ondine_lang::ir::Trigger::Every { period_s: 120.0 }
    );
    assert_eq!(
        scene.program.rules[1].trigger,
        ondine_lang::ir::Trigger::Every { period_s: 3600.0 }
    );
}

const FOLLOWING: &str = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff, #e9fbff ] follows mood
  center: (0.5, 0.5)
  stars as st { count: 60, color: palette[0.5] }
}

let mood = 0.5 + time.day * 0.2
"##;

#[test]
fn a_following_palette_reaches_the_program() {
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    let formula = scene
        .program
        .palette_follow
        .as_ref()
        .expect("the program carries the formula");
    assert!(
        format!("{formula:?}").contains("Let(\"mood\")"),
        "the palette follows the let: {formula:?}"
    );
}

#[test]
fn a_palette_may_follow_a_let_written_below_it() {
    // The let comes after the block, which is where a scene usually puts it, and
    // the palette still sees it — the same rule the thresholds follow.
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    assert!(scene.program.palette_follow.is_some());
}

#[test]
fn a_palette_cannot_follow_a_name_that_does_not_exist() {
    let source = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows nope
  center: (0.5, 0.5)
  stars as st { count: 60 }
}
"##;
    let errors = check(&parse(source).expect("scene parses")).expect_err("nope is not a name");
    assert!(
        errors.iter().any(|error| error.message.contains("nope")),
        "the error should name the missing binding: {errors:?}"
    );
}

#[test]
fn a_layer_colour_remembers_where_it_sits() {
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    let stars = scene.stars.expect("stars layer");
    assert_eq!(stars.color.pos, Some(0.5));
}
