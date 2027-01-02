use ondine_lang::ast::{CmpOp, ExprKind, Op, Rgba};
use ondine_lang::parse;

const MINIMAL: &str = r##"
scene "swirl" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.62, 0.50)

  strands 72 as s {
    radius: 0.060 + i * 0.004
    sweep:  1.40 + noise(i) * 0.30
    reach:  0.20 + random(i) * 0.55
    width:  0.0035
    color:  palette[clamp(0.15 + i / 72, 0, 1)]
    dot:    1
    cap:    round
  }
}
"##;

#[test]
fn parses_minimal_scene() {
    let scene = parse(MINIMAL).expect("scene should parse");
    assert_eq!(scene.name, "swirl");
    assert_eq!(scene.background, Some(Rgba::from_hex("#0a0d12").unwrap()));
    assert_eq!(scene.palette.len(), 2);
    assert_eq!(scene.center, Some((0.62, 0.50)));
    assert_eq!(scene.families.len(), 1);
    assert_eq!(scene.families[0].count, 72);
    assert_eq!(scene.families[0].alias, "s");

    match &scene.families[0].param("radius").unwrap().kind {
        ExprKind::Binary(Op::Add, left, right) => {
            assert_eq!(left.kind, ExprKind::Number(0.060));
            match &right.kind {
                ExprKind::Binary(Op::Mul, lhs, rhs) => {
                    assert_eq!(lhs.kind, ExprKind::Index);
                    assert_eq!(rhs.kind, ExprKind::Number(0.004));
                }
                other => panic!("unexpected right side: {other:?}"),
            }
        }
        other => panic!("unexpected radius expression: {other:?}"),
    }
}

#[test]
fn parses_rule_with_threshold() {
    let src = format!("{MINIMAL}\non cpu.load > 0.8 {{ s.tighten(0.02, over: 2s) }}\n");
    let scene = parse(&src).expect("scene with rule should parse");
    assert_eq!(scene.rules.len(), 1);
    let rule = &scene.rules[0];
    assert_eq!(rule.source.as_deref(), Some("cpu.load"));
    assert_eq!(rule.condition, Some((CmpOp::Gt, 0.8)));
    assert_eq!(rule.actions.len(), 1);
    assert_eq!(rule.actions[0].target, "s");
    assert_eq!(rule.actions[0].name, "tighten");
    assert_eq!(rule.actions[0].positional()[0].kind, ExprKind::Number(0.02));
    assert_eq!(
        rule.actions[0].named("over").unwrap().kind,
        ExprKind::Number(2.0)
    );
}

#[test]
fn reports_unterminated_string_with_position() {
    let err = parse("scene \"swirl {\n").expect_err("should fail");
    assert!(err.message.contains("unterminated"), "got: {}", err);
    assert_eq!(err.line, 1);
}

#[test]
fn rejects_text_block_for_now() {
    let src = format!("{MINIMAL}\ntext clock {{ content: \"x\" }}\n");
    let err = parse(&src).expect_err("text layers are Phase 3");
    assert!(err.message.contains("not supported"), "got: {}", err);
}

const FOLLOWING: &str = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff, #e9fbff ] follows heat
  center: (0.5, 0.5)
  stars as st { count: 40 }
}

let heat = cpu.load * 0.6
"##;

#[test]
fn a_palette_may_follow_a_live_value() {
    let scene = parse(FOLLOWING).expect("a following palette should parse");
    assert_eq!(
        scene.palette_follow.as_ref().map(|expr| &expr.kind),
        Some(&ExprKind::Name("heat".to_string()))
    );
    assert_eq!(scene.palette.len(), 3);
}

#[test]
fn a_palette_may_follow_a_signal_directly() {
    let scene = parse(
        r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows time.day
  center: (0.5, 0.5)
  stars as st { count: 40 }
}
"##,
    )
    .expect("a palette may follow a signal");
    assert_eq!(
        scene.palette_follow.as_ref().map(|expr| &expr.kind),
        Some(&ExprKind::Name("time.day".to_string()))
    );
}

#[test]
fn a_palette_without_follows_has_none() {
    let scene = parse(MINIMAL).expect("scene should parse");
    assert_eq!(scene.palette_follow, None);
}

#[test]
fn follows_needs_a_value() {
    // A bare name is a valid expression, so `follows` followed by a key looks
    // like `follows <name>`; only the end of the block is unambiguously empty.
    let source = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows
}
"##;
    let error = parse(source).expect_err("follows with no value is refused");
    assert!(
        error.message.contains("follows"),
        "the error should name follows: {}",
        error.message
    );
}

#[test]
fn follows_does_not_swallow_the_key_below_it() {
    // `center` parses as a bare name, so without a guard the key would become
    // the expression and the failure would surface at the end of the block.
    let source = r##"scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows
  center: (0.5, 0.5)
  stars as st { count: 40 }
}
"##;
    let error = parse(source).expect_err("follows with no value is refused");
    assert_eq!(error.line, 3, "the error points at the keyword to fix");
    assert_eq!(error.col, 33);
    assert!(
        error.message.contains("expected a value after 'follows'"),
        "the error should say what is missing: {}",
        error.message
    );
}

#[test]
fn follows_does_not_swallow_a_layer_below_it() {
    // A layer is a bare name followed by `as`, which the `:` guard alone would
    // not catch: `stars` would become the value and `as` the next key.
    let source = r##"scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows
  stars as st { count: 40 }
  center: (0.5, 0.5)
}
"##;
    let error = parse(source).expect_err("follows with no value is refused");
    assert_eq!((error.line, error.col), (3, 33));
    assert!(
        error.message.contains("expected a value after 'follows'"),
        "the error should say what is missing: {}",
        error.message
    );
}

#[test]
fn follows_does_not_swallow_a_family_below_it() {
    let source = r##"scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows
  strands 12 as s { radius: 1 }
  center: (0.5, 0.5)
}
"##;
    let error = parse(source).expect_err("follows with no value is refused");
    assert_eq!((error.line, error.col), (3, 33));
}

#[test]
fn follows_does_not_swallow_the_finish_block_below_it() {
    let source = r##"scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows
  finish { glow: 0.2 }
  center: (0.5, 0.5)
  stars as st { count: 40 }
}
"##;
    let error = parse(source).expect_err("follows with no value is refused");
    assert_eq!((error.line, error.col), (3, 33));
}

#[test]
fn follows_only_belongs_to_the_palette() {
    let source = r##"
scene "harbour" {
  background: #05080c follows heat
  palette: [ #04121a, #7fe3ff ]
  center: (0.5, 0.5)
  stars as st { count: 40 }
}
"##;
    let error = parse(source).expect_err("follows after the background is refused");
    assert!(
        error.message.contains("follows"),
        "the error should name follows: {}",
        error.message
    );
}

#[test]
fn a_second_follows_is_refused() {
    let source = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff ] follows heat follows mood
  center: (0.5, 0.5)
  stars as st { count: 40 }
}
"##;
    let error = parse(source).expect_err("two follows are refused");
    assert_eq!(
        error.message, "the palette already follows a value",
        "the error should say why the second one is refused"
    );
}
