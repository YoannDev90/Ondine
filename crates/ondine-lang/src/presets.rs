//! Ready-made scene pieces, and the recipes that combine them.
//!
//! A scene is three layers, a palette and a mood. Each of those is a preset: a
//! piece of `.ond` text with its parameters already chosen. `ondine presets`
//! lists them, `ondine combine` stitches any combination into a scene file, so a
//! desktop can be re-styled without writing code, and the shipped scenes are
//! recipes rendered by the same code (see the golden test).
//!
//! The alias each preset uses is fixed, because moods name their layers: `s` for
//! the bars, `f` for the lines, `st` for the sky.

/// Alias of the bars layer in every composed scene.
pub const BARS_ALIAS: &str = "s";
/// Alias of the lines layer in every composed scene.
pub const LINES_ALIAS: &str = "f";
/// Alias of the sky layer in every composed scene.
pub const SKY_ALIAS: &str = "st";

pub struct Bars {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Lines {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Sky {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Palette {
    pub name: &'static str,
    pub summary: &'static str,
    background: &'static str,
    colors: &'static str,
    center: &'static str,
}

/// What the machine does to the scene. Rules are grouped per layer so a scene
/// only gets the rules for the layers it actually has.
pub struct Mood {
    pub name: &'static str,
    pub summary: &'static str,
    bars: &'static str,
    lines: &'static str,
    sky: &'static str,
}

pub const BARS: &[Bars] = &[
    Bars {
        name: "cachy",
        summary: "a tight bundle of short arcs, the reference artwork",
        body: "strands 64 as s {
  radius: -0.36 + i * 0.0115
  sweep:  1.62 + noise(i) * 0.26
  reach:  0.16 + random(i) * 0.56
  width:  0.0030
  color:  palette[clamp(0.06 + i / 70, 0, 1)]
  dot:    1
}",
    },
    Bars {
        name: "swirl",
        summary: "the original spiral: long strokes, wide spread",
        body: "strands 60 as s {
  radius: -0.92 + i * 0.031
  sweep:  1.62 + noise(i) * 0.28
  reach:  0.18 + random(i) * 0.58
  width:  0.0032
  color:  palette[clamp(0.10 + i / 66, 0, 1)]
  dot:    1
}",
    },
    Bars {
        name: "rings",
        summary: "sparse concentric rings, almost a target",
        body: "strands 40 as s {
  radius: -0.86 + i * 0.043
  sweep:  2.10 + noise(i) * 0.40
  reach:  0.05 + random(i) * 0.12
  width:  0.0046
  color:  palette[clamp(0.04 + i / 44, 0, 1)]
}",
    },
    Bars {
        name: "blades",
        summary: "many thin blades, longer and faster than the bundle",
        body: "strands 84 as s {
  radius: -0.30 + i * 0.0085
  sweep:  1.30 + noise(i) * 0.20
  reach:  0.30 + random(i) * 0.55
  width:  0.0022
  color:  palette[clamp(0.10 + i / 92, 0, 1)]
  dot:    1
}",
    },
    Bars {
        name: "summit",
        summary: "a short crown of arcs high on the frame",
        body: "strands 36 as s {
  radius: 0.10 + i * 0.021
  sweep:  1.05 + noise(i) * 0.22
  reach:  0.20 + random(i) * 0.40
  width:  0.0034
  color:  palette[clamp(0.20 + i / 40, 0, 1)]
}",
    },
];

pub const LINES: &[Lines] = &[
    Lines {
        name: "topo",
        summary: "a few contour lines, they bend and crawl",
        body: "filaments as f {
  count: 30
  scale: 1.1
  warp: 0.45
  drift: 0.020
  width: 0.012
  opacity: 0.16
  color: palette[0.30]
  dust: 0
}",
    },
    Lines {
        name: "silk",
        summary: "many fine lines, nearly straight, drifting slowly",
        body: "filaments as f {
  count: 72
  scale: 2.4
  warp: 0.10
  drift: 0.050
  width: 0.007
  opacity: 0.20
  color: palette[0.40]
  dust: 0.20
}",
    },
    Lines {
        name: "rain",
        summary: "a dense curtain, falling fast",
        body: "filaments as f {
  count: 150
  scale: 3.2
  warp: 0.03
  drift: 0.120
  width: 0.005
  opacity: 0.13
  color: palette[0.55]
  dust: 0.35
}",
    },
    Lines {
        name: "vein",
        summary: "few, thick, heavily warped lines, like veins",
        body: "filaments as f {
  count: 16
  scale: 0.8
  warp: 0.70
  drift: 0.010
  width: 0.016
  opacity: 0.22
  color: palette[0.25]
  dust: 0
}",
    },
];

pub const SKY: &[Sky] = &[
    Sky {
        name: "dust",
        summary: "a wide field of small stars",
        body: "stars as st {
  count: 900
  size: 0.90
  brightness: 0.50
  twinkle: 0.45
  color: palette[0.05]
}",
    },
    Sky {
        name: "sparse",
        summary: "few stars, each one larger and easier to see",
        body: "stars as st {
  count: 300
  size: 1.30
  brightness: 0.55
  twinkle: 0.35
  color: palette[0.02]
}",
    },
    Sky {
        name: "nebula",
        summary: "a thick, faint field that shimmers as a whole",
        body: "stars as st {
  count: 2400
  size: 0.70
  brightness: 0.34
  twinkle: 0.60
  color: palette[0.10]
}",
    },
    Sky {
        name: "spark",
        summary: "bright sparks blinking out of step",
        body: "stars as st {
  count: 700
  size: 1.70
  brightness: 0.62
  twinkle: 0.90
  color: palette[0.00]
}",
    },
];

pub const PALETTES: &[Palette] = &[
    Palette {
        name: "mint",
        summary: "deep blue night, mint ink",
        background: "#05070d",
        colors: "[ #eafff8, #9dffd4, #46e9b4, #16b9af, #1c5fa8, #101b30 ]",
        center: "(0.60, 0.50)",
    },
    Palette {
        name: "aurora",
        summary: "green fading into violet",
        background: "#060a12",
        colors: "[ #e9fff7, #7dffd0, #35d6a8, #4f7bff, #6b3fa0, #0b1526 ]",
        center: "(0.55, 0.48)",
    },
    Palette {
        name: "ember",
        summary: "burnt orange over near black",
        background: "#0d0606",
        colors: "[ #fff3e0, #ffc07a, #ff8a4c, #e0492f, #7a1f2b, #1a0b0d ]",
        center: "(0.62, 0.55)",
    },
    Palette {
        name: "ice",
        summary: "pale blue, cold and clean",
        background: "#04080f",
        colors: "[ #f4fbff, #bfe9ff, #7cc7ff, #3d8bd8, #1b3f6b, #08111d ]",
        center: "(0.58, 0.50)",
    },
];

pub const MOODS: &[Mood] = &[
    Mood {
        name: "live",
        summary: "the lines answer to the machine and to the pointer",
        bars: "",
        lines: "on cpu.load > 0.55 { f.pulse(0.45, over: 3s) }
on cpu.temp > 0.70 { f.pulse(0.25, over: 4s) }
on net.rx > 0.30 { f.pulse(0.30, over: 1.5s) }
on net.tx > 0.30 { f.pulse(0.25, over: 1.5s) }
on gpu.load > 0.60 { f.pulse(0.40, over: 2s) }
on pointer.speed > 0.25 { f.pulse(0.35, over: 1.2s) }
on audio.volume > 0.60 { f.glow(0.35, over: 1s) }
on time.day > 0.85 { f.tint(0.30, over: 30s) }",
        sky: "on media.playing > 0.5 { st.pulse(0.30, over: 6s) }
on focus.changed > 0.5 { st.pulse(0.20, over: 2s) }
on pointer.active > 0.5 { st.glow(0.20, over: 1s) }",
    },
    Mood {
        name: "calm",
        summary: "only the slow signals, nothing flickers",
        bars: "",
        lines: "on cpu.load > 0.80 { f.pulse(0.20, over: 6s) }
on time.day > 0.85 { f.tint(0.25, over: 30s) }
on battery.level < 0.20 { f.glow(0.20, over: 10s) }",
        sky: "on time.day > 0.85 { st.tint(0.25, over: 30s) }",
    },
    Mood {
        name: "night",
        summary: "a quiet scene that only cools as the day ends",
        bars: "",
        lines: "on time.day > 0.80 { f.tint(0.35, over: 30s) }
on cpu.temp > 0.75 { f.glow(0.15, over: 8s) }",
        sky: "on time.day > 0.80 { st.tint(0.30, over: 30s) }
on media.playing > 0.5 { st.pulse(0.20, over: 8s) }",
    },
    Mood {
        name: "pulse",
        summary: "everything at once, the bars move with the CPU",
        bars: "on cpu.load > 0.70 { s.tighten(0.05, over: 2s) }
on cpu.load > 0.90 { s.pulse(0.60, over: 0.4s) }",
        lines: "on cpu.load > 0.55 { f.pulse(0.50, over: 2s) }
on net.rx > 0.25 { f.pulse(0.35, over: 1s) }
on net.tx > 0.25 { f.pulse(0.30, over: 1s) }
on gpu.load > 0.50 { f.pulse(0.45, over: 1.5s) }
on pointer.speed > 0.20 { f.pulse(0.40, over: 1s) }
on ram.used > 0.85 { f.hold(0.40) }
on ram.used < 0.80 { f.release() }",
        sky: "on media.playing > 0.5 { st.pulse(0.40, over: 4s) }
on focus.changed > 0.5 { st.pulse(0.30, over: 1s) }
on pointer.active > 0.5 { st.glow(0.25, over: 2s) }",
    },
];

/// One of the scenes the engine ships: a name to combine, a summary for the
/// gallery, and the presets it is made of.
pub struct Recipe {
    pub name: &'static str,
    pub summary: &'static str,
    /// Absent for a scene with no central motif: the luminous layers then carry
    /// the picture on their own.
    pub bars: Option<&'static str>,
    pub lines: Option<&'static str>,
    pub sky: Option<&'static str>,
    pub palette: &'static str,
    pub mood: &'static str,
}

pub const RECIPES: &[Recipe] = &[
    Recipe {
        name: "cachy",
        summary: "the reference artwork: fixed bars, drifting lines, blinking stars",
        bars: Some("cachy"),
        lines: Some("topo"),
        sky: Some("dust"),
        palette: "mint",
        mood: "live",
    },
    Recipe {
        name: "caustic",
        summary: "rings under fine silk, cold light",
        bars: Some("rings"),
        lines: Some("silk"),
        sky: Some("sparse"),
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "nebula",
        summary: "the wide spiral, thick with faint stars",
        bars: Some("swirl"),
        lines: Some("vein"),
        sky: Some("nebula"),
        palette: "aurora",
        mood: "night",
    },
    Recipe {
        name: "emberfall",
        summary: "long blades in the rain, sparks coming off them",
        bars: Some("blades"),
        lines: Some("rain"),
        sky: Some("spark"),
        palette: "ember",
        mood: "pulse",
    },
    Recipe {
        name: "tide",
        summary: "rings and contour lines, the calmest live scene",
        bars: Some("rings"),
        lines: Some("topo"),
        sky: Some("sparse"),
        palette: "aurora",
        mood: "live",
    },
    Recipe {
        name: "frost",
        summary: "a crown of arcs over silk, almost still",
        bars: Some("summit"),
        lines: Some("silk"),
        sky: Some("dust"),
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "moss",
        summary: "the reference bundle with veins instead of contour lines",
        bars: Some("cachy"),
        lines: Some("vein"),
        sky: Some("sparse"),
        palette: "mint",
        mood: "night",
    },
    Recipe {
        name: "signal",
        summary: "blades and rain that react to everything",
        bars: Some("blades"),
        lines: Some("rain"),
        sky: Some("dust"),
        palette: "aurora",
        mood: "pulse",
    },
    Recipe {
        name: "dusk",
        summary: "the spiral over ember colours, very quiet",
        bars: Some("swirl"),
        lines: Some("silk"),
        sky: Some("nebula"),
        palette: "ember",
        mood: "night",
    },
    Recipe {
        name: "glacier",
        summary: "arcs above contour lines, sparks overhead",
        bars: Some("summit"),
        lines: Some("topo"),
        sky: Some("spark"),
        palette: "ice",
        mood: "live",
    },
];

pub fn bars(name: &str) -> Option<&'static Bars> {
    BARS.iter().find(|preset| preset.name == name)
}

pub fn lines(name: &str) -> Option<&'static Lines> {
    LINES.iter().find(|preset| preset.name == name)
}

pub fn sky(name: &str) -> Option<&'static Sky> {
    SKY.iter().find(|preset| preset.name == name)
}

pub fn palette(name: &str) -> Option<&'static Palette> {
    PALETTES.iter().find(|preset| preset.name == name)
}

pub fn mood(name: &str) -> Option<&'static Mood> {
    MOODS.iter().find(|preset| preset.name == name)
}

pub fn recipe(name: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.name == name)
}

/// What a scene is made of. Every layer is optional, but a composition with no
/// layer at all is rejected by the checker: there has to be something to draw.
#[derive(Default)]
pub struct Composition<'a> {
    pub name: &'a str,
    pub bars: Option<&'a str>,
    pub lines: Option<&'a str>,
    pub sky: Option<&'a str>,
    pub palette: &'a str,
    pub mood: &'a str,
}

impl<'a> From<&'a Recipe> for Composition<'a> {
    fn from(recipe: &'a Recipe) -> Self {
        Self {
            name: recipe.name,
            bars: recipe.bars,
            lines: recipe.lines,
            sky: recipe.sky,
            palette: recipe.palette,
            mood: recipe.mood,
        }
    }
}

/// The scene source for a composition. Unknown names are an error with the list
/// of what exists, so a typo costs one message and no guessing.
pub fn compose(composition: &Composition) -> Result<String, String> {
    let bars = match composition.bars {
        Some(name) => {
            Some(bars(name).ok_or_else(|| unknown("bars", name, BARS.iter().map(|p| p.name)))?)
        }
        None => None,
    };
    let lines = match composition.lines {
        Some(name) => {
            Some(lines(name).ok_or_else(|| unknown("lines", name, LINES.iter().map(|p| p.name)))?)
        }
        None => None,
    };
    let sky = match composition.sky {
        Some(name) => {
            Some(sky(name).ok_or_else(|| unknown("sky", name, SKY.iter().map(|p| p.name)))?)
        }
        None => None,
    };
    let palette = palette(composition.palette).ok_or_else(|| {
        unknown(
            "palette",
            composition.palette,
            PALETTES.iter().map(|p| p.name),
        )
    })?;
    let mood = mood(composition.mood)
        .ok_or_else(|| unknown("mood", composition.mood, MOODS.iter().map(|p| p.name)))?;

    let mut out = String::new();
    out.push_str(&format!("scene \"{}\" {{\n", composition.name));
    out.push_str(&format!("  background: {}\n", palette.background));
    out.push_str(&format!("  palette: {}\n", palette.colors));
    out.push_str(&format!("  center: {}\n", palette.center));

    if let Some(lines) = lines {
        out.push_str(&format!("\n  // {}\n", lines.summary));
        out.push_str(&indent(lines.body));
    }
    if let Some(sky) = sky {
        out.push_str(&format!("\n  // {}\n", sky.summary));
        out.push_str(&indent(sky.body));
    }
    if let Some(bars) = bars {
        out.push_str(&format!("\n  // {}\n", bars.summary));
        out.push_str(&indent(bars.body));
    }
    out.push_str("}\n");

    out.push_str(&format!("\n// {}: {}\n", mood.name, mood.summary));
    // A rule may only name a layer the scene has, so each group follows its layer.
    let groups = [
        (bars.is_some(), &mood.bars),
        (lines.is_some(), &mood.lines),
        (sky.is_some(), &mood.sky),
    ];
    for (present, rules) in groups {
        if !present || rules.trim().is_empty() {
            continue;
        }
        out.push('\n');
        out.push_str(rules);
        out.push('\n');
    }
    Ok(out)
}

fn indent(body: &str) -> String {
    body.lines()
        .map(|line| {
            if line.is_empty() {
                "\n".to_string()
            } else {
                format!("  {line}\n")
            }
        })
        .collect()
}

fn unknown<'a>(kind: &str, name: &str, known: impl Iterator<Item = &'a str>) -> String {
    let known: Vec<&str> = known.collect();
    format!(
        "unknown {kind} preset '{name}' (known: {})",
        known.join(", ")
    )
}
