//! What a refusal looks like: where it points, what it offers, and how many of
//! them one run reports.

use ondine_lang::{check, parse};

const BASE: &str = r##"scene "t" {
  background: #0a0d12
  palette: [ #ffffff, #00c8a0 ]
  center: (0.5, 0.5)
  stars as st {
    count: 40
    size: 0.02
    brightness: 0.6
    twinkle: 0.3
  }
}
"##;

fn errors(extra: &str) -> Vec<ondine_lang::LangDiagnostic> {
    let source = format!("{BASE}{extra}");
    let scene = parse(&source).expect("parses");
    check(&scene).expect_err("should be refused")
}

#[test]
fn one_run_reports_every_problem() {
    let errors =
        errors("on cpy.load > 0.5 { nope.pulse(0.2) }\non cpu.load > 0.5 { st.puls(0.2) }\n");
    let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(errors.len(), 3, "{messages:?}");
    assert!(
        messages.contains(&"unknown signal or let 'cpy.load'"),
        "{messages:?}"
    );
    assert!(messages.contains(&"unknown layer 'nope'"), "{messages:?}");
    assert!(messages.contains(&"unknown channel 'puls'"), "{messages:?}");
}

#[test]
fn a_typo_in_a_parameter_points_at_the_name() {
    let source = BASE.replace("brightness", "brighness");
    let scene = parse(&source).expect("parses");
    let errors = check(&scene).expect_err("a typo is refused");
    let error = &errors[0];
    assert_eq!(error.message, "unknown stars parameter 'brighness'");
    assert_eq!(error.line, 8, "the caret is on the line the typo is on");
    assert_eq!(error.col, 5);
    assert_eq!(error.len, 9, "the caret covers the whole name");
    assert_eq!(error.help.as_deref(), Some("did you mean 'brightness'?"));
}

#[test]
fn a_signal_typo_is_offered_the_signal() {
    let errors = errors("on cpu.laod > 0.5 { st.pulse(0.2) }\n");
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].help.as_deref(), Some("did you mean 'cpu.load'?"));
}

#[test]
fn the_missing_keys_are_reported_together() {
    let scene = parse("scene \"bare\" {\n}\n").expect("parses");
    let errors = check(&scene).expect_err("an empty block is refused");
    let messages: Vec<&str> = errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(
        messages,
        vec![
            "scene needs a background colour",
            "scene needs a palette",
            "scene needs a center",
            "a scene needs at least one layer",
        ]
    );
    assert!(errors
        .iter()
        .all(|e| e.line == 1 && e.col == 1 && e.len == 5));
}

#[test]
fn a_rule_inside_the_block_says_where_it_belongs() {
    let source = "scene \"t\" {\n  background: #0a0d12\n  palette: [ #ffffff ]\n  center: (0.5, 0.5)\n  stars as st { count: 4 }\n  on cpu.load > 0.5 { st.pulse(0.2) }\n}\n";
    let error = parse(source).expect_err("a rule belongs after the block");
    assert_eq!(
        error.message,
        "a rule goes after the scene block, not inside it"
    );
    assert_eq!(error.line, 6);
    assert!(error.help.is_some());
}

#[test]
fn a_span_covers_the_whole_expression_it_complains_about() {
    let source = BASE.replace("twinkle: 0.3", "twinkle: wat * 2");
    let scene = parse(&source).expect("parses");
    let errors = check(&scene).expect_err("an unknown name is refused");
    assert_eq!(errors[0].message, "unknown name 'wat'");
    assert_eq!(errors[0].len, 3, "the caret covers 'wat', not the product");
}

#[test]
fn a_render_shows_the_line_under_the_message() {
    let errors = errors("on cpu.laod > 0.5 { st.pulse(0.2) }\n");
    let source = format!("{BASE}on cpu.laod > 0.5 {{ st.pulse(0.2) }}\n");
    let rendered = errors[0].render(&source);
    let lines: Vec<&str> = rendered.lines().collect();
    assert_eq!(lines[0], "12:4: unknown signal or let 'cpu.laod'");
    assert_eq!(lines[1], "12 | on cpu.laod > 0.5 { st.pulse(0.2) }");
    assert_eq!(lines[2], "   |    ^^^^^^^^");
    assert_eq!(lines[3], "   = help: did you mean 'cpu.load'?");
}
