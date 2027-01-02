use ondine_lang::codegen::glsl::emit;
use ondine_lang::{check, parse};

const BASE: &str = r##"
scene "fold" {
  FOLD
  background: #05070d
  palette: [ #eafff8, #28d69b, #16233d ]
  center: (0.5, 0.5)

  filaments as f {
    count: 20
    color: palette[0.5]
    dust: 0
  }
}

RULES
"##;

fn compile(fold: &str, extra: &str) -> String {
    let source = BASE.replace("FOLD", fold).replace("RULES", extra);
    let scene = parse(&source).expect("parses");
    let checked = check(&scene).expect("checks");
    emit(&checked)
}

#[test]
fn a_scene_without_a_fold_pays_for_nothing() {
    let glsl = compile("", "");
    assert!(!glsl.contains("fold_mirror"), "{glsl}");
    assert!(!glsl.contains("fold_tile"));
    assert!(!glsl.contains("fold_kaleidoscope"));
    assert!(!glsl.contains("fold_polar"));
}

#[test]
fn each_fold_reaches_the_shader() {
    for (fold, call, helper) in [
        (
            "mirror: x",
            "px = fold_mirror(px, vec2(1.0, 0.0));",
            "vec2 fold_mirror",
        ),
        (
            "mirror: y",
            "px = fold_mirror(px, vec2(0.0, 1.0));",
            "vec2 fold_mirror",
        ),
        (
            "mirror: xy",
            "px = fold_mirror(px, vec2(1.0, 1.0));",
            "vec2 fold_mirror",
        ),
        ("tile: 3", "px = fold_tile(px, 3.000000);", "vec2 fold_tile"),
        (
            "kaleidoscope: 8",
            "px = fold_kaleidoscope(px, 8.000000);",
            "vec2 fold_kaleidoscope",
        ),
        ("polar", "px = fold_polar(px);", "vec2 fold_polar"),
    ] {
        let glsl = compile(fold, "");
        assert!(glsl.contains(helper), "{fold} left no helper:\n{glsl}");
        assert!(glsl.contains(call), "{fold} is not applied:\n{glsl}");
    }
}

#[test]
fn the_folds_apply_in_the_order_they_are_written() {
    let glsl = compile("tile: 2\n  mirror: x", "");
    let tile = glsl.find("px = fold_tile(px, 2.000000);").expect("tile");
    let mirror = glsl
        .find("px = fold_mirror(px, vec2(1.0, 0.0));")
        .expect("mirror");
    assert!(
        tile < mirror,
        "the fold order is not the written order:\n{glsl}"
    );
}

/// The folds feed the layers one coordinate, so the picture repeats as a whole
/// instead of each layer drawing its own copy.
#[test]
fn every_layer_sees_the_folded_frame() {
    let glsl = compile("kaleidoscope: 6", "");
    let fold = glsl
        .find("px = fold_kaleidoscope(px, 6.000000);")
        .expect("fold");
    // The layers live in shade(), which is handed the coordinate main() folded.
    let shading = glsl.find("vec3 rgb = shade(px);").expect("shade call");
    assert!(fold < shading, "{glsl}");
    assert!(glsl.contains("vec3 shade(vec2 px)"), "{glsl}");
}

#[test]
fn a_fold_of_the_wrong_size_is_reported() {
    for (fold, expected) in [
        ("tile: 0", "tile must be between 1 and 8 repeats"),
        ("tile: 12", "tile must be between 1 and 8 repeats"),
        (
            "kaleidoscope: 1",
            "kaleidoscope takes between 2 and 24 wedges",
        ),
        (
            "kaleidoscope: 40",
            "kaleidoscope takes between 2 and 24 wedges",
        ),
    ] {
        let source = BASE.replace("FOLD", fold).replace("RULES", "");
        // A fold's size is checked where the number is written, so the caret
        // lands on it.
        let error = parse(&source).unwrap_err();
        assert!(error.message.contains(expected), "{fold}: {error}");
    }
}

#[test]
fn the_same_fold_twice_is_reported() {
    let source = BASE.replace("FOLD", "polar\n  polar").replace("RULES", "");
    let error = parse(&source).unwrap_err();
    assert!(
        error.message.contains("the polar fold is applied twice"),
        "{error}"
    );
    assert_eq!(error.line, 4, "the second one is the one to remove");
}

#[test]
fn an_axis_a_mirror_cannot_take_is_reported() {
    let source = BASE.replace("FOLD", "mirror: z").replace("RULES", "");
    let error = parse(&source).unwrap_err();
    assert!(
        error.message.contains("mirror takes x, y or xy"),
        "{}",
        error.message
    );
}

/// A fold alone is not a picture: the scene still needs something to draw.
#[test]
fn a_fold_does_not_replace_a_layer() {
    let source = r##"
scene "empty" {
  kaleidoscope: 6
  background: #05070d
  palette: [ #eafff8 ]
  center: (0.5, 0.5)
}
"##;
    let scene = parse(source).expect("parses");
    let error = check(&scene).unwrap_err();
    let text = format!("{:?}", error[0]);
    assert!(text.contains("a scene needs at least one layer"), "{text}");
}
