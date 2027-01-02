use ondine_lang::codegen::{codegen, Generated};
use ondine_lang::ir::CheckedScene;
use ondine_lang::{check, parse};

const FIXTURE: &str = r##"
scene "reference" {
  background: #0a0d12
  palette: [ #ffffff, #3ef0a0, #00c8a0, #00a0d0, #0a2a5a ]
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

on cpu.load > 0.8 { s.tighten(0.02, over: 2s) }
"##;

fn build() -> (CheckedScene, Generated) {
    let scene = check(&parse(FIXTURE).expect("fixture parses")).expect("fixture checks");
    let generated = codegen(&scene, "deadbeefdeadbeef");
    (scene, generated)
}

fn golden_path(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/golden")
        .join(name)
}

fn compare_or_update(name: &str, actual: &str) {
    let path = golden_path(name);
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        panic!(
            "missing golden file {} (run with UPDATE_GOLDEN=1)",
            path.display()
        )
    });
    assert_eq!(expected, actual, "golden mismatch for {name}");
}

#[test]
fn emits_uniform_block_with_qt_members() {
    let (_, generated) = build();
    assert!(generated
        .glsl
        .contains("layout(std140, binding = 0) uniform buf"));
    assert!(generated.glsl.contains("mat4 qt_Matrix;"));
    assert!(generated.glsl.contains("float qt_Opacity;"));
    assert!(generated.glsl.contains("float u_chan5;"));
}

#[test]
fn bakes_counts_and_centre() {
    let (_, generated) = build();
    assert!(generated.glsl.contains("const int COUNT = 72;"));
    assert!(generated
        .glsl
        .contains("const vec2 CENTER = vec2(0.620000, 0.500000);"));
}

#[test]
fn bakes_palette_lookup_without_arrays() {
    let (_, generated) = build();
    assert!(generated.glsl.contains("vec4 paletteAt(float t)"));
    assert!(generated
        .glsl
        .contains("vec4(1.000000, 1.000000, 1.000000, 1.000000)"));
    assert!(!generated.glsl.contains("const vec4 C["));
}

#[test]
fn bakes_per_index_lookups_without_arrays() {
    let (_, generated) = build();
    assert!(generated.glsl.contains("float sweepAt(int i)"));
    assert!(generated.glsl.contains("float reachAt(int i)"));
    assert!(
        !generated.glsl.contains("[COUNT] ="),
        "no dynamic array indexing"
    );
}

#[test]
fn qml_layer_declares_every_uniform() {
    let (_, generated) = build();
    assert!(generated.layer_qml.contains("property vector2d u_res"));
    assert!(generated.layer_qml.contains("property real u_time"));
    for index in 0..6 {
        assert!(
            generated
                .layer_qml
                .contains(&format!("property real u_chan{index}")),
            "missing u_chan{index}"
        );
    }
    assert!(generated
        .layer_qml
        .contains("fragmentShader: \"field.deadbeefdeadbeef.frag.qsb\""));
}

#[test]
fn manifest_json_shape() {
    let (_, generated) = build();
    let json = generated.manifest.generation(7).to_json();
    compare_or_update("strands72.manifest.json", &json);
}

#[test]
fn golden_glsl_matches() {
    let (_, generated) = build();
    compare_or_update("strands72.frag", &generated.glsl);
}

const FOLLOWING: &str = r##"
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #7fe3ff, #e9fbff ] follows mood
  center: (0.5, 0.5)
  stars as st { count: 60, color: palette[0.5] }
  surface as w { level: 0.30 }
}

let mood = 0.5 + time.day * 0.2
"##;

#[test]
fn a_following_palette_looks_its_colours_up_each_frame() {
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    let generated = codegen(&scene, "deadbeefdeadbeef");
    let glsl = &generated.glsl;
    assert!(glsl.contains("    float u_palette;"), "the block carries it");
    assert!(glsl.contains("float tri(float x)"));
    assert!(glsl.contains("    t = tri(t + ubuf.u_palette - 0.5);"));
    assert!(glsl.contains("const float STAR_POS = 0.500000;"));
    assert!(glsl.contains("vec4 STAR_COLOR;"));
    assert!(
        glsl.contains("    STAR_COLOR = paletteAt(STAR_POS);"),
        "the colour is looked up before anything draws"
    );
}

#[test]
fn a_layer_that_names_no_colour_keeps_a_constant() {
    // The surface layer of the fixture names no colour, so it has no position to
    // slide and stays a constant even when the palette follows.
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    let generated = codegen(&scene, "deadbeefdeadbeef");
    assert!(generated.glsl.contains("const vec4 SUR_COLOR = vec4("));
    assert!(!generated.glsl.contains("SUR_POS"));
}

#[test]
fn a_palette_that_does_not_follow_bakes_every_colour() {
    let still = FOLLOWING.replace(" follows mood", "");
    let scene = check(&parse(&still).expect("scene parses")).expect("scene checks");
    let generated = codegen(&scene, "deadbeefdeadbeef");
    assert!(!generated.glsl.contains("u_palette"));
    assert!(!generated.glsl.contains("_POS"));
    assert!(generated.glsl.contains("    t = clamp(t, 0.0, 1.0);"));
    assert!(generated.glsl.contains("const vec4 STAR_COLOR = vec4("));
    // The same scene, compiled without the key, keeps the shader it had.
    let (_, golden) = build();
    assert!(!golden.glsl.contains("_POS"));
}

#[test]
fn a_following_palette_declares_its_uniform_with_a_neutral_default() {
    let scene = check(&parse(FOLLOWING).expect("scene parses")).expect("scene checks");
    let generated = codegen(&scene, "deadbeefdeadbeef");
    assert!(
        generated
            .layer_qml
            .contains("property real u_palette: 0.5"),
        "zero would be a full slide, so the default is the middle:\n{}",
        generated.layer_qml
    );
    let (_, plain) = build();
    assert!(!plain.layer_qml.contains("u_palette"));
}
