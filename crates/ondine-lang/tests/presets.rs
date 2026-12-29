//! The preset library is data, so these tests are what keeps it honest: every
//! recipe must produce a scene the language accepts, and every shipped scene must
//! be exactly what its recipe produces.

use ondine_lang::presets::{self, Composition, BARS, LINES, MOODS, PALETTES, RECIPES, SKY};
use ondine_lang::{check, parse};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Scenes written by hand rather than composed from a recipe.
const HAND_WRITTEN: [&str; 1] = ["swirl"];

fn scenes_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scenes")
}

fn check_scene(name: &str, source: &str) {
    let scene = parse(source).unwrap_or_else(|error| panic!("{name} does not parse: {error}"));
    assert_eq!(scene.name, name, "{name}: scene name");
    check(&scene).unwrap_or_else(|errors| {
        let errors: Vec<String> = errors.iter().map(|error| error.to_string()).collect();
        panic!("{name} does not check: {}", errors.join("; "))
    });
}

#[test]
fn every_preset_has_a_unique_name() {
    for (kind, names) in [
        (
            "bars",
            BARS.iter().map(|preset| preset.name).collect::<Vec<_>>(),
        ),
        ("lines", LINES.iter().map(|preset| preset.name).collect()),
        ("sky", SKY.iter().map(|preset| preset.name).collect()),
        (
            "palette",
            PALETTES.iter().map(|preset| preset.name).collect(),
        ),
        ("mood", MOODS.iter().map(|preset| preset.name).collect()),
    ] {
        let unique: HashSet<&str> = names.iter().copied().collect();
        assert_eq!(unique.len(), names.len(), "duplicate name in {kind}");
        assert!(!names.is_empty(), "{kind} has no presets");
    }
    let recipes: HashSet<&str> = RECIPES.iter().map(|recipe| recipe.name).collect();
    assert_eq!(recipes.len(), RECIPES.len(), "duplicate scene name");
    for name in HAND_WRITTEN {
        assert!(!recipes.contains(name), "{name} is hand written");
    }
}

#[test]
fn every_preset_is_used_by_a_recipe() {
    for preset in BARS {
        assert!(
            RECIPES
                .iter()
                .any(|recipe| recipe.bars == Some(preset.name)),
            "bars preset {} is in no scene",
            preset.name
        );
    }
    for preset in LINES {
        assert!(
            RECIPES
                .iter()
                .any(|recipe| recipe.lines == Some(preset.name)),
            "lines preset {} is in no scene",
            preset.name
        );
    }
    for preset in SKY {
        assert!(
            RECIPES.iter().any(|recipe| recipe.sky == Some(preset.name)),
            "sky preset {} is in no scene",
            preset.name
        );
    }
    for preset in PALETTES {
        assert!(
            RECIPES.iter().any(|recipe| recipe.palette == preset.name),
            "palette preset {} is in no scene",
            preset.name
        );
    }
    for preset in MOODS {
        assert!(
            RECIPES.iter().any(|recipe| recipe.mood == preset.name),
            "mood preset {} is in no scene",
            preset.name
        );
    }
}

#[test]
fn every_recipe_composes_into_a_valid_scene() {
    for recipe in RECIPES {
        let source = presets::compose(&Composition::from(recipe))
            .unwrap_or_else(|error| panic!("{}: {error}", recipe.name));
        check_scene(recipe.name, &source);
        assert!(
            !recipe.summary.is_empty(),
            "{} needs a summary for the gallery",
            recipe.name
        );
    }
}

#[test]
fn the_shipped_scenes_are_what_the_recipes_produce() {
    for recipe in RECIPES {
        let path = scenes_dir().join(format!("{}.ond", recipe.name));
        let committed = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let composed = presets::compose(&Composition::from(recipe)).expect("composes");
        assert_eq!(
            committed,
            composed,
            "{} drifted from its recipe: run scripts/refresh-scenes.sh",
            path.display()
        );
    }
}

#[test]
fn the_scenes_directory_holds_nothing_unknown() {
    for entry in std::fs::read_dir(scenes_dir()).expect("scenes directory") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("ond") {
            continue;
        }
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("file name");
        assert!(
            presets::recipe(stem).is_some() || HAND_WRITTEN.contains(&stem),
            "{} is neither a recipe nor hand written",
            path.display()
        );
    }
}

#[test]
fn a_scene_without_stars_is_allowed_and_a_typo_is_explained() {
    let bare = Composition {
        name: "bare",
        bars: Some("cachy"),
        lines: None,
        sky: None,
        palette: "mint",
        mood: "calm",
    };
    let source = presets::compose(&bare).expect("composes");
    assert!(!source.contains("stars"), "the sky layer should be gone");
    assert!(
        !source.contains("filaments"),
        "the lines layer should be gone"
    );
    check_scene("bare", &source);

    let typo = Composition {
        lines: Some("topoo"),
        ..bare
    };
    let error = presets::compose(&typo).expect_err("unknown preset");
    assert!(error.contains("topoo"), "{error}");
    assert!(
        error.contains("topo"),
        "the error should list what exists: {error}"
    );
}

/// The central motif is optional: a composition of pure light is a scene too.
#[test]
fn a_scene_without_bars_is_composed_without_strands() {
    let light = Composition {
        name: "light",
        bars: None,
        lines: Some("silk"),
        sky: Some("spark"),
        palette: "ice",
        mood: "calm",
    };
    let source = presets::compose(&light).expect("composes");
    assert!(!source.contains("strands"), "no central motif: {source}");
    assert!(!source.contains("s."), "no rule may name absent strands");
    check_scene("light", &source);

    let empty = Composition {
        name: "empty",
        ..light
    };
    let empty = Composition {
        lines: None,
        sky: None,
        ..empty
    };
    let source = presets::compose(&empty).expect("composes to an empty scene");
    let scene = parse(&source).expect("parses");
    assert!(
        check(&scene).is_err(),
        "a scene with no layer at all must not check"
    );
}
