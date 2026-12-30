//! `ondine presets` and `ondine combine`: what the engine ships, and how to
//! rearrange it without writing a scene by hand.

use crate::activate::{activate, data_dir, Activation};
use ondine_lang::presets::{
    self, Composition, AURORAS, BARS, BOLTS, CAUSTICS, CRYSTALS, LINES, MOODS, MOONS, OCEANS,
    PALETTES, PRECIPS, RECIPES, RIDGES, RIPPLES, SKY, SMOKES,
};
use std::path::{Path, PathBuf};

/// What a scene made only of defaults is called, and what it is made of.
pub const DEFAULT_NAME: &str = "composed";
pub const DEFAULT_BARS: &str = "cachy";
pub const DEFAULT_LINES: &str = "topo";
pub const DEFAULT_SKY: &str = "dust";
pub const DEFAULT_PALETTE: &str = "mint";
pub const DEFAULT_MOOD: &str = "live";

pub struct PresetRow {
    pub kind: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
}

/// Every preset, in the order the selector shows them.
pub fn catalogue() -> Vec<PresetRow> {
    let mut rows = Vec::new();
    rows.extend(BARS.iter().map(|preset| PresetRow {
        kind: "bars",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(LINES.iter().map(|preset| PresetRow {
        kind: "lines",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(SKY.iter().map(|preset| PresetRow {
        kind: "sky",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(RIPPLES.iter().map(|preset| PresetRow {
        kind: "ripples",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(CAUSTICS.iter().map(|preset| PresetRow {
        kind: "caustics",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(SMOKES.iter().map(|preset| PresetRow {
        kind: "smokes",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(CRYSTALS.iter().map(|preset| PresetRow {
        kind: "crystals",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(OCEANS.iter().map(|preset| PresetRow {
        kind: "oceans",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(AURORAS.iter().map(|preset| PresetRow {
        kind: "auroras",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(MOONS.iter().map(|preset| PresetRow {
        kind: "moons",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(PRECIPS.iter().map(|preset| PresetRow {
        kind: "precips",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(RIDGES.iter().map(|preset| PresetRow {
        kind: "ridges",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(BOLTS.iter().map(|preset| PresetRow {
        kind: "bolts",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(PALETTES.iter().map(|preset| PresetRow {
        kind: "palette",
        name: preset.name,
        summary: preset.summary,
    }));
    rows.extend(MOODS.iter().map(|preset| PresetRow {
        kind: "mood",
        name: preset.name,
        summary: preset.summary,
    }));
    rows
}

pub fn recipes() -> Vec<PresetRow> {
    RECIPES
        .iter()
        .map(|recipe| PresetRow {
            kind: "scene",
            name: recipe.name,
            summary: recipe.summary,
        })
        .collect()
}

/// The table `ondine presets` prints.
pub fn catalogue_table() -> String {
    let mut out = String::new();
    let mut current = "";
    for row in catalogue() {
        if row.kind != current {
            if !current.is_empty() {
                out.push('\n');
            }
            current = row.kind;
            out.push_str(&format!("{current}\n"));
        }
        out.push_str(&format!("  {:<11} {}\n", row.name, row.summary));
    }
    out.push_str("\nscenes  (ondine combine --recipe <name>)\n");
    for row in recipes() {
        out.push_str(&format!("  {:<11} {}\n", row.name, row.summary));
    }
    out
}

pub fn catalogue_json() -> String {
    let rows: Vec<String> = catalogue()
        .into_iter()
        .chain(recipes())
        .map(|row| {
            format!(
                "{{\"kind\":\"{}\",\"name\":\"{}\",\"summary\":\"{}\"}}",
                row.kind,
                row.name,
                row.summary.replace('"', "\\\"")
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

#[derive(Default)]
pub struct CombineOptions {
    /// Start from a shipped scene instead of the defaults.
    pub recipe: Option<String>,
    /// `none` removes the central motif, which is how a scene of pure light is
    /// made.
    pub bars: Option<String>,
    pub lines: Option<String>,
    /// `none` removes the layer, which is how a scene without stars is made.
    pub sky: Option<String>,
    /// `none` removes the layer, which is how a scene without water is made.
    pub ripple: Option<String>,
    pub caustic: Option<String>,
    /// Smoke, crystal and ocean: the layers that do not need a central motif.
    pub smoke: Option<String>,
    pub crystal: Option<String>,
    pub ocean: Option<String>,
    /// Sky and weather: moon, aurora, precipitation, hills and lightning.
    pub aurora: Option<String>,
    pub moon: Option<String>,
    pub precip: Option<String>,
    pub ridge: Option<String>,
    pub bolt: Option<String>,
    pub palette: Option<String>,
    pub mood: Option<String>,
    pub name: Option<String>,
    pub out: Option<PathBuf>,
    pub activate: bool,
}

pub struct Combined {
    pub name: String,
    pub source: String,
    pub path: PathBuf,
    pub activation: Option<Activation>,
}

/// Where a composed scene lands when `--out` is not given: a directory of its
/// own, so regenerating it never overwrites a scene the user edited.
pub fn default_path(name: &str) -> Result<PathBuf, String> {
    let root = data_dir().map_err(|error| error.to_string())?;
    Ok(root.join("composed").join(format!("{name}.ond")))
}

pub fn combine(options: &CombineOptions) -> Result<Combined, String> {
    let base = match &options.recipe {
        Some(name) => presets::recipe(name)
            .ok_or_else(|| {
                let known: Vec<&str> = RECIPES.iter().map(|recipe| recipe.name).collect();
                format!("unknown scene '{name}' (known: {})", known.join(", "))
            })
            .map(Composition::from)?,
        None => Composition {
            name: DEFAULT_NAME,
            bars: Some(DEFAULT_BARS),
            lines: Some(DEFAULT_LINES),
            sky: Some(DEFAULT_SKY),
            ripple: None,
            caustic: None,
            smoke: None,
            crystal: None,
            ocean: None,
            aurora: None,
            moon: None,
            precip: None,
            ridge: None,
            bolt: None,
            palette: DEFAULT_PALETTE,
            mood: DEFAULT_MOOD,
        },
    };

    let name = options
        .name
        .clone()
        .unwrap_or_else(|| base.name.to_string());
    let sky = match options.sky.as_deref() {
        Some("none") => None,
        Some(other) => Some(other),
        None => base.sky,
    };
    let bars = match options.bars.as_deref() {
        Some("none") => None,
        Some(other) => Some(other),
        None => base.bars,
    };
    let composition = Composition {
        name: &name,
        bars,
        lines: match options.lines.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.lines,
        },
        sky,
        ripple: match options.ripple.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.ripple,
        },
        caustic: match options.caustic.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.caustic,
        },
        smoke: match options.smoke.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.smoke,
        },
        aurora: match options.aurora.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.aurora,
        },
        moon: match options.moon.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.moon,
        },
        precip: match options.precip.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.precip,
        },
        ridge: match options.ridge.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.ridge,
        },
        bolt: match options.bolt.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.bolt,
        },
        crystal: match options.crystal.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.crystal,
        },
        ocean: match options.ocean.as_deref() {
            Some("none") => None,
            Some(other) => Some(other),
            None => base.ocean,
        },
        palette: options.palette.as_deref().unwrap_or(base.palette),
        mood: options.mood.as_deref().unwrap_or(base.mood),
    };
    let source = presets::compose(&composition)?;

    let path = match &options.out {
        Some(path) => path.clone(),
        None => default_path(&name)?,
    };
    write_scene(&path, &source)?;

    let activation = if options.activate {
        Some(activate(&path, Some(&name)).map_err(|error| error.to_string())?)
    } else {
        None
    };

    Ok(Combined {
        name,
        source,
        path,
        activation,
    })
}

pub fn write_scene(path: &Path, source: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("{}: {error}", parent.display()))?;
        }
    }
    std::fs::write(path, source).map_err(|error| format!("{}: {error}", path.display()))
}
