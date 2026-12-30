use ondine_lang::ast::{CmpOp, Expr, Op, Rgba};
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
    assert_eq!(scene.background, Rgba::from_hex("#0a0d12").unwrap());
    assert_eq!(scene.palette.len(), 2);
    assert_eq!(scene.center, (0.62, 0.50));
    assert_eq!(scene.families.len(), 1);
    assert_eq!(scene.families[0].count, 72);
    assert_eq!(scene.families[0].alias, "s");

    match scene.families[0].param("radius").unwrap() {
        Expr::Binary(Op::Add, left, right) => {
            assert_eq!(**left, Expr::Number(0.060));
            match &**right {
                Expr::Binary(Op::Mul, lhs, rhs) => {
                    assert_eq!(**lhs, Expr::Index);
                    assert_eq!(**rhs, Expr::Number(0.004));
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
    assert_eq!(rule.actions[0].positional(), vec![&Expr::Number(0.02)]);
    assert_eq!(rule.actions[0].named("over"), Some(&Expr::Number(2.0)));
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
