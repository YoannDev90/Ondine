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
