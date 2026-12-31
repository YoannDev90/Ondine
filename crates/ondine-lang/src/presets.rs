//! Ready-made scene pieces, and the recipes that combine them.
//!
//! A scene is a handful of layers, a palette and a mood. Each of those is a
//! preset: a piece of `.ond` text with its parameters already chosen. `ondine
//! presets` lists them, `ondine combine` stitches any combination into a scene
//! file, so a desktop can be re-styled without writing code, and the shipped
//! scenes are recipes rendered by the same code (see the golden test).
//!
//! The alias each preset uses is fixed, because moods name their layers: `s` for
//! the bars, `f` for the lines, `st` for the sky, `r` for the ripple and `c` for
//! the caustic.

/// Alias of the bars layer in every composed scene.
pub const BARS_ALIAS: &str = "s";
/// Alias of the lines layer in every composed scene.
pub const LINES_ALIAS: &str = "f";
/// Alias of the sky layer in every composed scene.
pub const SKY_ALIAS: &str = "st";
/// Alias of the ripple layer in every composed scene.
pub const RIPPLE_ALIAS: &str = "r";
/// Alias of the caustic layer in every composed scene.
pub const CAUSTIC_ALIAS: &str = "c";

/// Smoke, crystal and ocean answer to the same signals as the filaments.
pub const SMOKE_ALIAS: &str = "m";
pub const CRYSTAL_ALIAS: &str = "x";
pub const OCEAN_ALIAS: &str = "o";
/// The sky and weather pieces: aurora, precipitation, hills and lightning.
pub const AURORA_ALIAS: &str = "v";
pub const PRECIP_ALIAS: &str = "p";
pub const RIDGE_ALIAS: &str = "g";
pub const BOLT_ALIAS: &str = "b";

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

pub struct Ripples {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Caustics {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Smokes {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Crystals {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Oceans {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Moons {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Auroras {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Precips {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Ridges {
    pub name: &'static str,
    pub summary: &'static str,
    body: &'static str,
}

pub struct Bolts {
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
    Bars {
        name: "halo",
        summary: "a thin ring all the way round, the barest outline",
        body: "strands 96 as s {
  radius: -0.90 + i * 0.014
  sweep:  2.40 + noise(i) * 0.30
  reach:  0.02 + random(i) * 0.10
  width:  0.0018
  color:  palette[clamp(0.10 + i / 100, 0, 1)]
}",
    },
    Bars {
        name: "spokes",
        summary: "a burst of long bars leaving the centre, arcs barely begun",
        body: "strands 120 as s {
  radius: -0.42 + i * 0.0070
  sweep:  0.12 + noise(i) * 0.10
  reach:  0.35 + random(i) * 0.60
  width:  0.0020
  color:  palette[clamp(0.05 + i / 130, 0, 1)]
}",
    },
    Bars {
        name: "comet",
        summary: "few very long strokes, all sweeping the same way",
        body: "strands 20 as s {
  radius: -0.60 + i * 0.040
  sweep:  2.80 + noise(i) * 0.50
  reach:  0.50 + random(i) * 0.50
  width:  0.0024
  color:  palette[clamp(0.15 + i / 26, 0, 1)]
}",
    },
    Bars {
        name: "fan",
        summary: "nested arcs opening to one side, like a hand fan",
        body: "strands 28 as s {
  radius: -0.30 + i * 0.012
  sweep:  1.20 + noise(i) * 0.90
  reach:  0.15 + random(i) * 0.25
  width:  0.0030
  color:  palette[clamp(0.08 + i / 32, 0, 1)]
}",
    },
    Bars {
        name: "ladder",
        summary: "straight parallel bars, no arcs at all",
        body: "strands 34 as s {
  radius: -0.45 + i * 0.028
  sweep:  0.02 + noise(i) * 0.01
  reach:  0.35 + random(i) * 0.50
  width:  0.0026
  color:  palette[clamp(0.05 + i / 38, 0, 1)]
}",
    },
    Bars {
        name: "corona",
        summary: "a tight, dense ring hugging the centre",
        body: "strands 40 as s {
  radius: -0.10 + i * 0.005
  sweep:  2.60 + noise(i) * 0.30
  reach:  0.02 + random(i) * 0.06
  width:  0.0026
  color:  palette[clamp(0.15 + i / 44, 0, 1)]
  dot:    1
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
  width: 0.008
  opacity: 0.26
  color: palette[0.40]
  dust: 0.20
}",
    },
    Lines {
        name: "rain",
        summary: "a dense curtain, falling fast",
        body: "filaments as f {
  count: 70
  scale: 2.6
  warp: 0.03
  drift: 0.120
  width: 0.009
  opacity: 0.20
  color: palette[0.30]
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
    Lines {
        name: "contour",
        summary: "wide, soft bands, few and heavily bent",
        body: "filaments as f {
  count: 14
  scale: 0.8
  warp: 0.75
  drift: 0.012
  width: 0.020
  opacity: 0.15
  color: palette[0.35]
  dust: 0
}",
    },
    Lines {
        name: "grid",
        summary: "many nearly straight lines, a fine ruled sheet",
        body: "filaments as f {
  count: 140
  scale: 4.2
  warp: 0.02
  drift: 0.045
  width: 0.004
  opacity: 0.10
  color: palette[0.55]
  dust: 0.25
}",
    },
    Lines {
        name: "river",
        summary: "lines that wander fast, like water finding its way",
        body: "filaments as f {
  count: 36
  scale: 1.3
  warp: 0.95
  drift: 0.100
  width: 0.009
  opacity: 0.17
  color: palette[0.30]
  dust: 0.10
}",
    },
    Lines {
        name: "web",
        summary: "braided lines crossing each other, dust caught in them",
        body: "filaments as f {
  count: 64
  scale: 2.9
  warp: 0.62
  drift: 0.018
  width: 0.007
  opacity: 0.13
  color: palette[0.45]
  dust: 0.40
}",
    },
    Lines {
        name: "still",
        summary: "a handful of thick lines that never move",
        body: "filaments as f {
  count: 26
  scale: 1.0
  warp: 0.20
  drift: 0.0
  width: 0.016
  opacity: 0.28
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
    Sky {
        name: "ash",
        summary: "a fine grit of very small stars",
        body: "stars as st {
  count: 1800
  size: 0.55
  brightness: 0.30
  twinkle: 0.20
  color: palette[0.05]
}",
    },
    Sky {
        name: "beacon",
        summary: "a few big bright stars, hard to miss",
        body: "stars as st {
  count: 140
  size: 2.30
  brightness: 0.75
  twinkle: 0.65
  color: palette[0.00]
}",
    },
    Sky {
        name: "haze",
        summary: "so many faint stars they shimmer as a veil",
        body: "stars as st {
  count: 3200
  size: 0.45
  brightness: 0.32
  twinkle: 0.85
  color: palette[0.12]
}",
    },
    Sky {
        name: "embers",
        summary: "mid-sized stars that blink all the way out",
        body: "stars as st {
  count: 520
  size: 1.10
  brightness: 0.60
  twinkle: 1.00
  color: palette[0.02]
}",
    },
];

pub const RIPPLES: &[Ripples] = &[
    Ripples {
        name: "pond",
        summary: "a few slow drops, wide calm fronts",
        body: "ripple as r {
  sources:  4
  reach:    1.60
  waves:   12
  decay:    1.10
  width:    0.050
  opacity:  0.45
  color:    palette[0.18]
  body:     0.25
  refract:  0.30
}",
    },
    Ripples {
        name: "crossing",
        summary: "nine sources whose fronts cut through each other",
        body: "ripple as r {
  sources:  9
  reach:    1.20
  waves:    12
  decay:    1.60
  width:    0.030
  opacity:  0.42
  color:    palette[0.22]
  body:     0.12
  refract:  0.45
}",
    },
    Ripples {
        name: "drizzle",
        summary: "constant small drops, tight rings everywhere",
        body: "ripple as r {
  sources:  10
  reach:    0.70
  waves:    14
  decay:    2.20
  width:    0.050
  opacity:  0.35
  color:    palette[0.25]
  body:     0.10
  refract:  0.55
}",
    },
    Ripples {
        name: "swell",
        summary: "one heavy swell rolling out of the middle",
        body: "ripple as r {
  sources:  2
  reach:    2.00
  waves:    9
  decay:    0.55
  width:    0.070
  opacity:  0.55
  color:    palette[0.15]
  body:     0.30
  refract:  0.20
}",
    },
    Ripples {
        name: "ping",
        summary: "a single source, clean rings, nothing else",
        body: "ripple as r {
  sources:  1
  reach:    1.50
  waves:    18
  decay:    0.80
  width:    0.030
  opacity:  0.60
  color:    palette[0.10]
  body:     0.05
  refract:  0.25
}",
    },
];

pub const CAUSTICS: &[Caustics] = &[
    Caustics {
        name: "pool",
        summary: "wide soft web in shallow water",
        body: "caustic as c {
  scale:     4.50
  speed:     0.25
  drift:     0.04
  refract:   0.75
  sharpness: 2.50
  opacity:   0.45
  color:     palette[0.40]
  body:      0.35
}",
    },
    Caustics {
        name: "shoal",
        summary: "dense fine web, small folds everywhere",
        body: "caustic as c {
  scale:     9.00
  speed:     0.35
  drift:     0.06
  refract:   0.95
  sharpness: 1.40
  opacity:   0.50
  color:     palette[0.45]
  body:      0.25
}",
    },
    Caustics {
        name: "mesh",
        summary: "coarse folds with thick light in them",
        body: "caustic as c {
  scale:     3.00
  speed:     0.20
  drift:     0.02
  refract:   1.25
  sharpness: 3.20
  opacity:   0.60
  color:     palette[0.50]
  body:      0.20
}",
    },
    Caustics {
        name: "underice",
        summary: "slow and cold, the surface barely moving",
        body: "caustic as c {
  scale:     6.00
  speed:     0.10
  drift:     0.01
  refract:   0.70
  sharpness: 2.00
  opacity:   0.35
  color:     palette[0.55]
  body:      0.45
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
    Palette {
        name: "sakura",
        summary: "pink and plum over near black",
        background: "#0d060a",
        colors: "[ #fff0f6, #ffb3d1, #ff6fa5, #c2306f, #5a1740, #1a0a14 ]",
        center: "(0.42, 0.46)",
    },
    Palette {
        name: "dune",
        summary: "warm sand and rust",
        background: "#0c0806",
        colors: "[ #fff6e6, #ffd9a0, #e0a860, #a86a3a, #4a2a1c, #140d09 ]",
        center: "(0.66, 0.54)",
    },
    Palette {
        name: "abyss",
        summary: "deep water: cyan sinking into black",
        background: "#02080b",
        colors: "[ #e6feff, #9ff2ff, #3fc8d8, #1a7f9c, #0f3f5a, #05131c ]",
        center: "(0.50, 0.52)",
    },
    Palette {
        name: "poison",
        summary: "acid green on almost black",
        background: "#060a04",
        colors: "[ #f4ffe0, #c6ff6b, #7fe03a, #3f9c1f, #1c4a12, #0a1405 ]",
        center: "(0.44, 0.50)",
    },
    Palette {
        name: "royal",
        summary: "indigo and violet with a gold note",
        background: "#07060f",
        colors: "[ #f6f0ff, #c8a8ff, #8a5cf0, #4a2fa8, #d8b45a, #120c22 ]",
        center: "(0.56, 0.50)",
    },
    Palette {
        name: "mono",
        summary: "graphite and white, no colour at all",
        background: "#0a0a0c",
        colors: "[ #ffffff, #d0d4d8, #9aa0a8, #666c74, #33383e, #14171a ]",
        center: "(0.50, 0.50)",
    },
    Palette {
        name: "coral",
        summary: "salmon and deep rose",
        background: "#0b0608",
        colors: "[ #fff0e8, #ffb08a, #ff6f61, #c73a52, #6a1f45, #180a12 ]",
        center: "(0.60, 0.52)",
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
    Mood {
        name: "idle",
        summary: "almost nothing moves, only the battery and the end of the day",
        bars: "",
        lines: "on battery.level < 0.15 { f.glow(0.15, over: 15s) }",
        sky: "on time.day > 0.90 { st.tint(0.20, over: 30s) }",
    },
    Mood {
        name: "storm",
        summary: "everything at full strength, no easing left",
        bars: "on cpu.load > 0.40 { s.tighten(0.08, over: 0.8s) }
on cpu.load > 0.75 { s.pulse(0.70, over: 0.3s) }
on ram.used > 0.85 { s.hold(0.50) }
on ram.used < 0.80 { s.release() }",
        lines: "on cpu.load > 0.35 { f.pulse(0.55, over: 0.6s) }
on net.rx > 0.10 { f.pulse(0.60, over: 0.4s) }
on net.tx > 0.10 { f.pulse(0.45, over: 0.4s) }
on gpu.load > 0.40 { f.pulse(0.50, over: 0.8s) }",
        sky: "on media.playing > 0.5 { st.pulse(0.50, over: 2s) }
on pointer.speed > 0.20 { st.pulse(0.35, over: 0.6s) }",
    },
    Mood {
        name: "sky",
        summary: "the sun and the weather: the scene is what the window shows",
        bars: "on sun.phase > 0.5 { s.glow(0.25, over: 6s) }
on sun.phase < 0.2 { s.glow(0.05, over: 10s) }",
        lines: "on sun.height > 0.4 { f.glow(0.30, over: 8s) }
on weather.cloud > 0.5 { f.glow(0.18, over: 10s) }
on weather.wind > 0.25 { f.lean(0.45, over: 6s) }
on weather.wind > 0.55 { f.lean(0.95, over: 4s) }
on weather.rain > 0.05 { f.pulse(0.55, over: 2s) }
on weather.soon > 0.05 { f.pulse(0.20, over: 8s) }
on weather.temp > 0.8 { f.glow(0.60, over: 6s) }
on weather.temp < 0.2 { f.glow(0.20, over: 6s) }",
        sky: "on sun.phase < 0.15 { st.glow(0.10, over: 12s) }
on sun.phase > 0.6 { st.glow(0.40, over: 8s) }
on moon.phase > 0.70 { st.glow(0.45, over: 10s) }
on moon.height > 0.30 { st.glow(0.30, over: 10s) }
on weather.cloud > 0.7 { st.glow(0.25, over: 10s) }",
    },
    Mood {
        name: "work",
        summary: "the machine only: cpu, memory, disk and gpu",
        bars: "on cpu.load > 0.70 { s.tighten(0.05, over: 2s) }",
        lines: "on cpu.load > 0.50 { f.pulse(0.30, over: 2s) }
on ram.used > 0.80 { f.glow(0.35, over: 3s) }
on disk.used > 0.85 { f.pulse(0.15, over: 5s) }
on gpu.load > 0.50 { f.pulse(0.25, over: 2s) }",
        sky: "on cpu.load > 0.70 { st.pulse(0.15, over: 4s) }",
    },
    Mood {
        name: "focus",
        summary: "the pointer and the window, nothing else",
        bars: "on pointer.speed > 0.25 { s.pulse(0.25, over: 1s) }",
        lines: "on pointer.speed > 0.20 { f.glow(0.30, over: 0.8s) }
on focus.changed > 0.5 { f.pulse(0.20, over: 1.5s) }",
        sky: "on pointer.active > 0.5 { st.glow(0.18, over: 1s) }
on focus.changed > 0.5 { st.pulse(0.25, over: 1.5s) }",
    },
    Mood {
        name: "listener",
        summary: "sound drives it: kick, bass and treble, not the volume dial",
        bars: "on audio.beat > 0.5 { s.pulse(audio.bass * 0.45, over: 0.45s, ease: out_cubic) }",
        lines: "on audio.beat > 0.5 { f.pulse(audio.bass * 0.60, over: 0.6s) }
on audio.mids > 0.30 { f.glow(0.25, over: 1.2s) }",
        sky: "on audio.highs > 0.25 { st.pulse(0.35, over: 0.4s) }
on audio.bass > 0.45 { st.glow(0.20, over: 1s) }",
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
    pub ripple: Option<&'static str>,
    pub caustic: Option<&'static str>,
    pub smoke: Option<&'static str>,
    pub crystal: Option<&'static str>,
    pub ocean: Option<&'static str>,
    pub aurora: Option<&'static str>,
    pub moon: Option<&'static str>,
    pub precip: Option<&'static str>,
    pub ridge: Option<&'static str>,
    pub bolt: Option<&'static str>,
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
        palette: "mint",
        mood: "live",
    },
    Recipe {
        name: "caustic",
        summary: "light folding on the bottom of a hot spring, drops falling in",
        bars: None,
        lines: None,
        sky: Some("sparse"),
        ripple: Some("pond"),
        caustic: Some("shoal"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "ember",
        mood: "calm",
    },
    Recipe {
        name: "nebula",
        summary: "a thin ring in thick stars, green fading to violet",
        bars: Some("halo"),
        lines: Some("vein"),
        sky: Some("nebula"),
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
        palette: "aurora",
        mood: "night",
    },
    Recipe {
        name: "emberfall",
        summary: "long blades in the rain, sparks coming off them",
        bars: Some("blades"),
        lines: Some("rain"),
        sky: Some("spark"),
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
        palette: "ember",
        mood: "pulse",
    },
    Recipe {
        name: "tide",
        summary: "rings and contour lines, the calmest live scene",
        bars: Some("rings"),
        lines: Some("topo"),
        sky: Some("sparse"),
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
        palette: "aurora",
        mood: "live",
    },
    Recipe {
        name: "frost",
        summary: "a crown of arcs over silk, almost still",
        bars: Some("summit"),
        lines: Some("silk"),
        sky: Some("dust"),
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
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "moss",
        summary: "the reference bundle with veins instead of contour lines",
        bars: Some("cachy"),
        lines: Some("vein"),
        sky: Some("sparse"),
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
        palette: "mint",
        mood: "night",
    },
    Recipe {
        name: "signal",
        summary: "blades and rain that react to everything",
        bars: Some("blades"),
        lines: Some("rain"),
        sky: Some("dust"),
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
        palette: "aurora",
        mood: "pulse",
    },
    Recipe {
        name: "dusk",
        summary: "a fan of arcs over ember colours, very quiet",
        bars: Some("fan"),
        lines: Some("silk"),
        sky: Some("nebula"),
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
        palette: "ember",
        mood: "night",
    },
    Recipe {
        name: "glacier",
        summary: "arcs above contour lines, sparks overhead",
        bars: Some("summit"),
        lines: Some("topo"),
        sky: Some("spark"),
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
        palette: "ice",
        mood: "live",
    },
    Recipe {
        name: "front",
        summary: "the storm the forecast promised, arriving before the rain does",
        bars: None,
        lines: Some("contour"),
        sky: Some("sparse"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: Some("solar"),
        moon: None,
        precip: Some("downpour"),
        ridge: Some("alpine"),
        bolt: Some("storm"),
        palette: "abyss",
        mood: "sky",
    },
    Recipe {
        name: "barometer",
        summary: "the sky as the machine finds it: sun, wind, cloud and rain",
        bars: None,
        lines: Some("contour"),
        sky: Some("sparse"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: Some("veil"),
        moon: None,
        precip: Some("drizzle"),
        ridge: Some("hills"),
        bolt: None,
        palette: "ice",
        mood: "sky",
    },
    Recipe {
        name: "northern",
        summary: "green curtains over black hills, stars behind",
        bars: None,
        lines: Some("still"),
        sky: Some("dust"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: Some("veil"),
        moon: None,
        precip: None,
        ridge: Some("hills"),
        bolt: None,
        palette: "aurora",
        mood: "night",
    },
    Recipe {
        name: "solarwind",
        summary: "a storm of curtains, high and fast, violet at the edges",
        bars: None,
        lines: Some("still"),
        sky: Some("sparse"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: Some("drift"),
        moon: None,
        precip: None,
        ridge: Some("alpine"),
        bolt: None,
        palette: "royal",
        mood: "storm",
    },
    Recipe {
        name: "monsoon",
        summary: "rain driven sideways over a range, one flash far off",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: Some("downpour"),
        ridge: Some("alpine"),
        bolt: Some("distant"),
        palette: "abyss",
        mood: "storm",
    },
    Recipe {
        name: "drizzle",
        summary: "fine rain on a soft horizon, nothing else moves",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: Some("drizzle"),
        ridge: Some("hills"),
        bolt: None,
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "firstsnow",
        summary: "round flakes over dunes under a half moon, the light going blue",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: Some("half"),
        precip: Some("snowfall"),
        ridge: Some("dunes"),
        bolt: None,
        palette: "ice",
        mood: "night",
    },
    Recipe {
        name: "thunderhead",
        summary: "close lightning over open water, rain on top",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: Some("deep"),
        aurora: None,
        moon: None,
        precip: Some("downpour"),
        ridge: None,
        bolt: Some("storm"),
        palette: "mono",
        mood: "storm",
    },
    Recipe {
        name: "ashfall",
        summary: "grey flakes drifting across a cliff, no weather left",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: Some("haze"),
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: Some("ash"),
        ridge: Some("cliff"),
        bolt: None,
        palette: "mono",
        mood: "idle",
    },
    Recipe {
        name: "gloaming",
        summary: "two quiet curtains, dune hills, and the real moon under the last light",
        bars: None,
        lines: None,
        sky: Some("sparse"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: Some("quiet"),
        moon: Some("live"),
        precip: None,
        ridge: Some("dunes"),
        bolt: None,
        palette: "ember",
        mood: "night",
    },
    Recipe {
        name: "strike",
        summary: "one thin strike for every pulse: the machine, drawn as lightning",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: Some("cliff"),
        bolt: Some("tick"),
        palette: "poison",
        mood: "work",
    },
    Recipe {
        name: "polaris",
        summary: "a still crown over deep water, a few stars you can name",
        bars: Some("summit"),
        lines: Some("still"),
        sky: Some("beacon"),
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
        palette: "abyss",
        mood: "night",
    },
    Recipe {
        name: "sakura",
        summary: "no motif at all: fine silk over ash-pink dust",
        bars: None,
        lines: Some("silk"),
        sky: Some("ash"),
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
        palette: "sakura",
        mood: "calm",
    },
    Recipe {
        name: "dunes",
        summary: "parallel bars like ridges, warm contour lines behind",
        bars: Some("ladder"),
        lines: Some("topo"),
        sky: Some("sparse"),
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
        palette: "dune",
        mood: "calm",
    },
    Recipe {
        name: "sunspot",
        summary: "a tight corona in a river of light, the loudest scene",
        bars: Some("corona"),
        lines: Some("river"),
        sky: Some("spark"),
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
        palette: "ember",
        mood: "storm",
    },
    Recipe {
        name: "graphite",
        summary: "a grey burst over a ruled sheet, only the machine moves it",
        bars: Some("spokes"),
        lines: Some("grid"),
        sky: Some("ash"),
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
        palette: "mono",
        mood: "work",
    },
    Recipe {
        name: "venom",
        summary: "acid comets crossing a web, embers blinking out",
        bars: Some("comet"),
        lines: Some("web"),
        sky: Some("embers"),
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
        palette: "poison",
        mood: "pulse",
    },
    Recipe {
        name: "orchid",
        summary: "wide soft bands and no motif, it answers to music",
        bars: None,
        lines: Some("contour"),
        sky: Some("haze"),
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
        palette: "sakura",
        mood: "listener",
    },
    Recipe {
        name: "midnight",
        summary: "a violet halo around the centre, gold in the stars",
        bars: Some("halo"),
        lines: Some("vein"),
        sky: Some("nebula"),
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
        palette: "royal",
        mood: "night",
    },
    Recipe {
        name: "desert",
        summary: "a fan opening on sand, contour lines crawling",
        bars: Some("fan"),
        lines: Some("contour"),
        sky: Some("dust"),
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
        palette: "dune",
        mood: "idle",
    },
    Recipe {
        name: "circuit",
        summary: "a ladder over a fine grid, it follows the pointer",
        bars: Some("ladder"),
        lines: Some("grid"),
        sky: Some("ash"),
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
        palette: "abyss",
        mood: "focus",
    },
    Recipe {
        name: "halcyon",
        summary: "a thin ring over silk, big stars, nothing in a hurry",
        bars: Some("halo"),
        lines: Some("silk"),
        sky: Some("beacon"),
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
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "solar",
        summary: "a corona with fixed lines, sparks coming off it",
        bars: Some("corona"),
        lines: Some("still"),
        sky: Some("spark"),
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
        palette: "ember",
        mood: "live",
    },
    Recipe {
        name: "squall",
        summary: "rain and haze, no motif, everything reacts at once",
        bars: None,
        lines: Some("rain"),
        sky: Some("haze"),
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
        palette: "ice",
        mood: "storm",
    },
    Recipe {
        name: "reef",
        summary: "a fan under wandering lines, embers in coral light",
        bars: Some("fan"),
        lines: Some("river"),
        sky: Some("embers"),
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
        palette: "coral",
        mood: "listener",
    },
    Recipe {
        name: "prism",
        summary: "blades over a grid in violet and gold",
        bars: Some("blades"),
        lines: Some("grid"),
        sky: Some("spark"),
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
        palette: "royal",
        mood: "live",
    },
    Recipe {
        name: "zen",
        summary: "a few thick lines and a few stars, almost frozen",
        bars: None,
        lines: Some("still"),
        sky: Some("sparse"),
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
        palette: "mono",
        mood: "idle",
    },
    Recipe {
        name: "bloom",
        summary: "concentric rings with wide pink bands between them",
        bars: Some("rings"),
        lines: Some("contour"),
        sky: Some("ash"),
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
        palette: "sakura",
        mood: "calm",
    },
    Recipe {
        name: "harbor",
        summary: "a ladder in the rain, dust behind, tied to the machine",
        bars: Some("ladder"),
        lines: Some("rain"),
        sky: Some("dust"),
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
        palette: "abyss",
        mood: "work",
    },
    Recipe {
        name: "furnace",
        summary: "comets through rain, embers blinking, nothing calm",
        bars: Some("comet"),
        lines: Some("rain"),
        sky: Some("embers"),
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
        palette: "ember",
        mood: "storm",
    },
    Recipe {
        name: "vellum",
        summary: "silk on sand, no motif, the quietest of the lot",
        bars: None,
        lines: Some("silk"),
        sky: Some("dust"),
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
        palette: "dune",
        mood: "idle",
    },
    Recipe {
        name: "strobe",
        summary: "blades in a web of acid green, sparks everywhere",
        bars: Some("blades"),
        lines: Some("web"),
        sky: Some("spark"),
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
        palette: "poison",
        mood: "pulse",
    },
    Recipe {
        name: "quiet",
        summary: "a short crown, thick fixed lines, very few stars",
        bars: Some("summit"),
        lines: Some("still"),
        sky: Some("sparse"),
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
        palette: "mono",
        mood: "idle",
    },
    Recipe {
        name: "droplet",
        summary: "small drops on still water, nothing else in the frame",
        bars: None,
        lines: None,
        sky: Some("sparse"),
        ripple: Some("pond"),
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "abyss",
        mood: "calm",
    },
    Recipe {
        name: "interference",
        summary: "nine sets of fronts cutting through each other",
        bars: None,
        lines: None,
        sky: Some("dust"),
        ripple: Some("crossing"),
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "royal",
        mood: "live",
    },
    Recipe {
        name: "wellspring",
        summary: "a coarse light web with one swell running through it",
        bars: None,
        lines: None,
        sky: None,
        ripple: Some("swell"),
        caustic: Some("mesh"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "aurora",
        mood: "storm",
    },
    Recipe {
        name: "tidepool",
        summary: "steady drizzle over a shallow pool, dust in the water",
        bars: None,
        lines: None,
        sky: Some("dust"),
        ripple: Some("drizzle"),
        caustic: Some("pool"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "dune",
        mood: "night",
    },
    Recipe {
        name: "sonar",
        summary: "one source, clean rings, the pointer sends more",
        bars: None,
        lines: None,
        sky: Some("sparse"),
        ripple: Some("ping"),
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "poison",
        mood: "focus",
    },
    Recipe {
        name: "mercury",
        summary: "slow liquid metal, coarse folds and no colour at all",
        bars: None,
        lines: None,
        sky: None,
        ripple: None,
        caustic: Some("mesh"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "mono",
        mood: "work",
    },
    Recipe {
        name: "deluge",
        summary: "falling rain over a pond under ice, everything at once",
        bars: None,
        lines: Some("rain"),
        sky: Some("ash"),
        ripple: Some("drizzle"),
        caustic: Some("underice"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "ice",
        mood: "storm",
    },
    Recipe {
        name: "wake",
        summary: "one long swell crossing a lit pool, warm and calm",
        bars: None,
        lines: None,
        sky: None,
        ripple: Some("swell"),
        caustic: Some("pool"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "sakura",
        mood: "calm",
    },
    Recipe {
        name: "lagoon",
        summary: "silk drifting over a lit pool, drops keeping time with the sound",
        bars: None,
        lines: Some("silk"),
        sky: Some("beacon"),
        ripple: Some("pond"),
        caustic: Some("pool"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "mint",
        mood: "listener",
    },
    Recipe {
        name: "vortex",
        summary: "colliding fronts over a woven web, the loudest of the lot",
        bars: None,
        lines: None,
        sky: Some("embers"),
        ripple: Some("crossing"),
        caustic: Some("shoal"),
        smoke: None,
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "coral",
        mood: "pulse",
    },
    Recipe {
        name: "fathom",
        summary: "a calm sea under a ringed sky",
        bars: None,
        lines: None,
        sky: Some("dust"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: Some("calm"),
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "abyss",
        mood: "calm",
    },
    Recipe {
        name: "open-sea",
        summary: "long crests and a hard sky",
        bars: None,
        lines: None,
        sky: Some("ash"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: Some("swell"),
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "ice",
        mood: "storm",
    },
    Recipe {
        name: "sun-path",
        summary: "choppy water under a path of light",
        bars: None,
        lines: None,
        sky: Some("beacon"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: Some("glitter"),
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "coral",
        mood: "listener",
    },
    Recipe {
        name: "trench",
        summary: "open water and almost no light",
        bars: None,
        lines: None,
        sky: Some("sparse"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: None,
        ocean: Some("deep"),
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "abyss",
        mood: "night",
    },
    Recipe {
        name: "plume",
        summary: "a column of smoke folding over itself",
        bars: None,
        lines: Some("silk"),
        sky: None,
        ripple: None,
        caustic: None,
        smoke: Some("plume"),
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "dune",
        mood: "work",
    },
    Recipe {
        name: "fog",
        summary: "thin veils, everything softened",
        bars: None,
        lines: None,
        sky: Some("haze"),
        ripple: None,
        caustic: None,
        smoke: Some("haze"),
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "mono",
        mood: "idle",
    },
    Recipe {
        name: "smoulder",
        summary: "thick clouds lit from below",
        bars: Some("corona"),
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: Some("billow"),
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "ember",
        mood: "storm",
    },
    Recipe {
        name: "cinder",
        summary: "grain rising through the dark",
        bars: None,
        lines: None,
        sky: Some("embers"),
        ripple: None,
        caustic: None,
        smoke: Some("ash"),
        crystal: None,
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "abyss",
        mood: "night",
    },
    Recipe {
        name: "rime",
        summary: "frost drawn on the glass",
        bars: None,
        lines: None,
        sky: Some("spark"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: Some("frost"),
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "ice",
        mood: "calm",
    },
    Recipe {
        name: "shatter",
        summary: "wide facets, bright seams",
        bars: None,
        lines: Some("web"),
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: Some("shard"),
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "aurora",
        mood: "pulse",
    },
    Recipe {
        name: "drought",
        summary: "dry seams and no fill at all",
        bars: Some("summit"),
        lines: None,
        sky: None,
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: Some("crack"),
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "dune",
        mood: "focus",
    },
    Recipe {
        name: "stained",
        summary: "one colour per pane",
        bars: None,
        lines: None,
        sky: Some("nebula"),
        ripple: None,
        caustic: None,
        smoke: None,
        crystal: Some("vitrail"),
        ocean: None,
        aurora: None,
        moon: None,
        precip: None,
        ridge: None,
        bolt: None,
        palette: "royal",
        mood: "live",
    },
];

/// smoke as m {}
pub const SMOKES: [Smokes; 4] = [
    Smokes {
        name: "plume",
        summary: "a slow column that folds over itself",
        body: "smoke as m {
  scale:    2.40
  speed:    0.10
  billow:   1.10
  softness: 0.22
  density:  0.54
  opacity:  0.45
  color:    palette[0.35]
  body:     0.50
}",
    },
    Smokes {
        name: "haze",
        summary: "thin veils across the whole frame",
        body: "smoke as m {
  scale:    1.10
  speed:    0.04
  billow:   0.60
  softness: 0.45
  density:  0.40
  opacity:  0.22
  color:    palette[0.55]
  body:     0.22
}",
    },
    Smokes {
        name: "billow",
        summary: "thick slow clouds, lit on the rim",
        body: "smoke as m {
  scale:    2.00
  speed:    0.06
  billow:   1.60
  softness: 0.30
  density:  0.50
  opacity:  0.60
  color:    palette[0.50]
  body:     0.70
}",
    },
    Smokes {
        name: "ash",
        summary: "fast and grainy, rising",
        body: "smoke as m {
  scale:    3.60
  speed:    0.24
  billow:   0.80
  softness: 0.16
  density:  0.58
  opacity:  0.30
  color:    palette[0.20]
  body:     0.42
}",
    },
];

/// crystal as x {}
pub const CRYSTALS: [Crystals; 4] = [
    Crystals {
        name: "frost",
        summary: "fine cells, edges only",
        body: "crystal as x {
  scale:   8.00
  warp:    0.35
  edge:    0.022
  facet:   0.40
  opacity: 0.70
  color:   palette[0.50]
  body:    0.22
}",
    },
    Crystals {
        name: "shard",
        summary: "wide warped facets, bright seams",
        body: "crystal as x {
  scale:   3.00
  warp:    0.85
  edge:    0.030
  facet:   0.60
  opacity: 0.72
  color:   palette[0.40]
  body:    0.45
}",
    },
    Crystals {
        name: "crack",
        summary: "dry seams with almost no fill",
        body: "crystal as x {
  scale:   6.00
  warp:    0.30
  edge:    0.018
  facet:   0.15
  opacity: 0.65
  color:   palette[0.78]
  body:    0.10
}",
    },
    Crystals {
        name: "vitrail",
        summary: "stained glass: one colour per pane",
        body: "crystal as x {
  scale:   4.00
  warp:    0.55
  edge:    0.025
  facet:   0.78
  opacity: 0.78
  color:   palette[0.60]
  body:    0.55
}",
    },
];

/// ocean as o {}
pub const OCEANS: [Oceans; 4] = [
    Oceans {
        name: "calm",
        summary: "a flat sea, far horizon",
        body: "ocean as o {
  horizon: 0.66
  swell:   0.10
  chop:    14
  glitter: 0.55
  haze:    0.45
  opacity: 0.90
  color:   palette[0.82]
  body:    0.30
}",
    },
    Oceans {
        name: "swell",
        summary: "long crests rolling in",
        body: "ocean as o {
  horizon: 0.58
  swell:   0.24
  chop:    22
  glitter: 0.70
  haze:    0.40
  opacity: 0.95
  color:   palette[0.78]
  body:    0.40
}",
    },
    Oceans {
        name: "glitter",
        summary: "short choppy water under a low sun",
        body: "ocean as o {
  horizon: 0.72
  swell:   0.16
  chop:    34
  glitter: 1.00
  haze:    0.55
  opacity: 0.85
  color:   palette[0.90]
  body:    0.25
}",
    },
    Oceans {
        name: "deep",
        summary: "open water, almost no light",
        body: "ocean as o {
  horizon: 0.48
  swell:   0.14
  chop:    18
  glitter: 0.25
  haze:    0.30
  opacity: 1.00
  color:   palette[0.95]
  body:    0.55
}",
    },
];

pub const MOONS: [Moons; 5] = [
    Moons {
        name: "crescent",
        summary: "a thin lit limb, high and to the left",
        body: "moon as n {
  x:       0.20
  y:       0.18
  size:    0.048
  phase:   0.28
  halo:    0.55
  opacity: 0.95
  color:   palette[0.02]
}",
    },
    Moons {
        name: "half",
        summary: "a half moon, straight terminator, clear halo",
        body: "moon as n {
  x:       0.24
  y:       0.20
  size:    0.055
  phase:   0.50
  halo:    0.45
  opacity: 0.95
  color:   palette[0.02]
}",
    },
    Moons {
        name: "full",
        summary: "the whole disc, washing the sky around it",
        body: "moon as n {
  x:       0.78
  y:       0.16
  size:    0.045
  phase:   0.98
  halo:    0.85
  opacity: 1.0
  color:   palette[0.00]
}",
    },
    Moons {
        name: "low",
        summary: "a fat orange moon sitting on the horizon",
        body: "moon as n {
  x:       0.62
  y:       0.66
  size:    0.085
  phase:   0.86
  halo:    0.70
  opacity: 0.92
  color:   palette[0.20]
}",
    },
    Moons {
        name: "live",
        summary: "the real moon: where it stands tonight, wearing tonight's phase",
        body: "moon as n {
  x:       0.62
  y:       live
  size:    0.068
  phase:   live
  halo:    0.65
  opacity: 0.95
  color:   palette[0.02]
}",
    },
];

pub const AURORAS: [Auroras; 4] = [
    Auroras {
        name: "veil",
        summary: "broad low curtains across the northern sky",
        body: "aurora as v {
  ribbons: 3
  top:     0.10
  gap:     0.08
  fall:    0.50
  scale:   1.6
  sway:    0.12
  opacity: 0.70
  color:   palette[0.35]
  body:    0.45
}",
    },
    Auroras {
        name: "drift",
        summary: "many thin ribbons, high and quick",
        body: "aurora as v {
  ribbons: 5
  top:     0.06
  gap:     0.15
  fall:    0.26
  scale:   2.8
  sway:    0.20
  opacity: 0.55
  color:   palette[0.25]
  body:    0.30
}",
    },
    Auroras {
        name: "solar",
        summary: "a storm: wide curtains, low, lit from inside",
        body: "aurora as v {
  ribbons: 4
  top:     0.16
  gap:     0.12
  fall:    0.62
  scale:   1.2
  sway:    0.16
  opacity: 0.85
  color:   palette[0.55]
  body:    0.60
}",
    },
    Auroras {
        name: "quiet",
        summary: "two ribbons and almost no light",
        body: "aurora as v {
  ribbons: 2
  top:     0.08
  gap:     0.20
  fall:    0.34
  scale:   2.0
  sway:    0.09
  opacity: 0.42
  color:   palette[0.40]
  body:    0.22
}",
    },
];

pub const PRECIPS: [Precips; 4] = [
    Precips {
        name: "drizzle",
        summary: "fine rain, barely falling",
        body: "precip as p {
  count:  70
  speed:  1.10
  slant:  0.12
  width:  0.028
  length: 0.40
  opacity: 0.38
  body:   0.25
  color:  palette[0.05]
}",
    },
    Precips {
        name: "downpour",
        summary: "heavy rain driven sideways",
        body: "precip as p {
  count:  120
  speed:  2.60
  slant:  0.30
  width:  0.026
  length: 0.85
  opacity: 0.52
  body:   0.50
  color:  palette[0.02]
}",
    },
    Precips {
        name: "snowfall",
        summary: "slow round flakes",
        body: "precip as p {
  count:  30
  speed:  0.30
  slant:  0.06
  width:  0.30
  length: 0.26
  opacity: 0.70
  body:   0.20
  color:  palette[0]
}",
    },
    Precips {
        name: "ash",
        summary: "grey flakes drifting sideways, like ash",
        body: "precip as p {
  count:  22
  speed:  0.16
  slant:  -0.14
  width:  0.22
  length: 0.20
  opacity: 0.40
  body:   0.60
  color:  palette[0.45]
}",
    },
];

pub const RIDGES: [Ridges; 4] = [
    Ridges {
        name: "hills",
        summary: "four soft ridges fading into the air",
        body: "ridge as g {
  layers: 4
  height: 0.22
  spread: 0.10
  scale:  2.6
  sway:   0.30
  haze:   0.70
  opacity: 0.90
  color:  palette[0.95]
}",
    },
    Ridges {
        name: "alpine",
        summary: "three sharp ranges, close and high",
        body: "ridge as g {
  layers: 3
  height: 0.34
  spread: 0.16
  scale:  4.2
  sway:   0.55
  haze:   0.35
  opacity: 0.95
  color:  palette[0.95]
}",
    },
    Ridges {
        name: "dunes",
        summary: "two low, wide, soft slopes",
        body: "ridge as g {
  layers: 2
  height: 0.18
  spread: 0.06
  scale:  1.5
  sway:   0.22
  haze:   0.25
  opacity: 0.85
  color:  palette[0.90]
}",
    },
    Ridges {
        name: "cliff",
        summary: "one dark mass in front, nothing behind",
        body: "ridge as g {
  layers: 1
  height: 0.42
  scale:  6.0
  sway:   0.35
  haze:   0.0
  opacity: 1.00
  color:  palette[0.98]
}",
    },
];

pub const BOLTS: [Bolts; 4] = [
    Bolts {
        name: "distant",
        summary: "a far storm, one flash at a time",
        body: "bolt as b {
  rate:    0.18
  sway:    0.08
  zigzag:  10
  width:   0.0035
  decay:   4.0
  opacity: 0.80
  body:    0.25
  color:   palette[0]
}",
    },
    Bolts {
        name: "storm",
        summary: "close lightning, branches wide",
        body: "bolt as b {
  rate:    0.45
  sway:    0.18
  zigzag:  16
  width:   0.0060
  decay:   6.0
  opacity: 1.00
  body:    0.45
  color:   palette[0]
}",
    },
    Bolts {
        name: "summer",
        summary: "warm sheet lightning behind the hills",
        body: "bolt as b {
  rate:    0.25
  sway:    0.22
  zigzag:  8
  width:   0.0050
  decay:   3.2
  opacity: 0.70
  body:    0.60
  color:   palette[0.30]
}",
    },
    Bolts {
        name: "tick",
        summary: "one thin strike per pulse: a signal made visible",
        body: "bolt as b {
  rate:    1.20
  sway:    0.05
  zigzag:  22
  width:   0.0040
  decay:   9.0
  opacity: 1.00
  body:    0.30
  color:   palette[0]
}",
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

pub fn ripples(name: &str) -> Option<&'static Ripples> {
    RIPPLES.iter().find(|preset| preset.name == name)
}

pub fn caustics(name: &str) -> Option<&'static Caustics> {
    CAUSTICS.iter().find(|preset| preset.name == name)
}

pub fn smokes(name: &str) -> Option<&'static Smokes> {
    SMOKES.iter().find(|preset| preset.name == name)
}

pub fn crystals(name: &str) -> Option<&'static Crystals> {
    CRYSTALS.iter().find(|preset| preset.name == name)
}

pub fn oceans(name: &str) -> Option<&'static Oceans> {
    OCEANS.iter().find(|preset| preset.name == name)
}

pub fn moons(name: &str) -> Option<&'static Moons> {
    MOONS.iter().find(|preset| preset.name == name)
}

pub fn auroras(name: &str) -> Option<&'static Auroras> {
    AURORAS.iter().find(|preset| preset.name == name)
}

pub fn precips(name: &str) -> Option<&'static Precips> {
    PRECIPS.iter().find(|preset| preset.name == name)
}

pub fn ridges(name: &str) -> Option<&'static Ridges> {
    RIDGES.iter().find(|preset| preset.name == name)
}

pub fn bolts(name: &str) -> Option<&'static Bolts> {
    BOLTS.iter().find(|preset| preset.name == name)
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
    pub ripple: Option<&'a str>,
    pub caustic: Option<&'a str>,
    pub smoke: Option<&'a str>,
    pub crystal: Option<&'a str>,
    pub ocean: Option<&'a str>,
    pub aurora: Option<&'a str>,
    pub moon: Option<&'a str>,
    pub precip: Option<&'a str>,
    pub ridge: Option<&'a str>,
    pub bolt: Option<&'a str>,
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
            ripple: recipe.ripple,
            caustic: recipe.caustic,
            smoke: recipe.smoke,
            crystal: recipe.crystal,
            ocean: recipe.ocean,
            aurora: recipe.aurora,
            moon: recipe.moon,
            precip: recipe.precip,
            ridge: recipe.ridge,
            bolt: recipe.bolt,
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
    let ripple = match composition.ripple {
        Some(name) => Some(
            ripples(name)
                .ok_or_else(|| unknown("ripples", name, RIPPLES.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let caustic = match composition.caustic {
        Some(name) => Some(
            caustics(name)
                .ok_or_else(|| unknown("caustics", name, CAUSTICS.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let smoke = match composition.smoke {
        Some(name) => Some(
            smokes(name).ok_or_else(|| unknown("smokes", name, SMOKES.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let crystal = match composition.crystal {
        Some(name) => Some(
            crystals(name)
                .ok_or_else(|| unknown("crystals", name, CRYSTALS.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let ocean = match composition.ocean {
        Some(name) => Some(
            oceans(name).ok_or_else(|| unknown("oceans", name, OCEANS.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let aurora = match composition.aurora {
        Some(name) => Some(
            auroras(name)
                .ok_or_else(|| unknown("auroras", name, AURORAS.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let moon = match composition.moon {
        Some(name) => {
            Some(moons(name).ok_or_else(|| unknown("moons", name, MOONS.iter().map(|p| p.name)))?)
        }
        None => None,
    };
    let precip = match composition.precip {
        Some(name) => Some(
            precips(name)
                .ok_or_else(|| unknown("precips", name, PRECIPS.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let ridge = match composition.ridge {
        Some(name) => Some(
            ridges(name).ok_or_else(|| unknown("ridges", name, RIDGES.iter().map(|p| p.name)))?,
        ),
        None => None,
    };
    let bolt = match composition.bolt {
        Some(name) => {
            Some(bolts(name).ok_or_else(|| unknown("bolts", name, BOLTS.iter().map(|p| p.name)))?)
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

    if let Some(moon) = moon {
        out.push_str(&format!("\n  // {}\n", moon.summary));
        out.push_str(&indent(moon.body));
    }
    if let Some(aurora) = aurora {
        out.push_str(&format!("\n  // {}\n", aurora.summary));
        out.push_str(&indent(aurora.body));
    }
    if let Some(bolt) = bolt {
        out.push_str(&format!("\n  // {}\n", bolt.summary));
        out.push_str(&indent(bolt.body));
    }
    if let Some(ridge) = ridge {
        out.push_str(&format!("\n  // {}\n", ridge.summary));
        out.push_str(&indent(ridge.body));
    }
    if let Some(precip) = precip {
        out.push_str(&format!("\n  // {}\n", precip.summary));
        out.push_str(&indent(precip.body));
    }
    if let Some(ocean) = ocean {
        out.push_str(&format!("\n  // {}\n", ocean.summary));
        out.push_str(&indent(ocean.body));
    }
    if let Some(lines) = lines {
        out.push_str(&format!("\n  // {}\n", lines.summary));
        out.push_str(&indent(lines.body));
    }
    if let Some(caustic) = caustic {
        out.push_str(&format!("\n  // {}\n", caustic.summary));
        out.push_str(&indent(caustic.body));
    }
    if let Some(ripple) = ripple {
        out.push_str(&format!("\n  // {}\n", ripple.summary));
        out.push_str(&indent(ripple.body));
    }
    if let Some(smoke) = smoke {
        out.push_str(&format!("\n  // {}\n", smoke.summary));
        out.push_str(&indent(smoke.body));
    }
    if let Some(crystal) = crystal {
        out.push_str(&format!("\n  // {}\n", crystal.summary));
        out.push_str(&indent(crystal.body));
    }
    if let Some(sky) = sky {
        out.push_str(&format!("\n  // {}\n", sky.summary));
        out.push_str(&indent(sky.body));
    }
    if let Some(bars) = bars {
        out.push_str(&format!("\n  // {}\n", bars.summary));
        out.push_str(&indent(bars.body));
    }
    // A stand-in for the glare of a real screen: the highlights bleed a little,
    // the corners fall away, and a trace of grain keeps the gradients from
    // banding on an 8-bit panel.
    out.push_str("\n  finish {\n");
    out.push_str("    bloom:    0.20\n");
    out.push_str("    vignette: 0.24\n");
    out.push_str("    grain:    0.03\n");
    out.push_str("  }\n");
    out.push_str("}\n");

    out.push_str(&format!("\n// {}: {}\n", mood.name, mood.summary));
    // A rule may only name a layer the scene has, so each group follows its
    // layer. The luminous layers all answer to the same signals, so the mood is
    // written once for the filaments and pointed at the others by alias.
    let groups = [
        (bars.is_some(), mood.bars.to_string()),
        (lines.is_some(), mood.lines.to_string()),
        (ripple.is_some(), retarget(mood.lines, RIPPLE_ALIAS)),
        (caustic.is_some(), retarget(mood.lines, CAUSTIC_ALIAS)),
        (ocean.is_some(), retarget(mood.lines, OCEAN_ALIAS)),
        (smoke.is_some(), retarget(mood.lines, SMOKE_ALIAS)),
        (crystal.is_some(), retarget(mood.lines, CRYSTAL_ALIAS)),
        (aurora.is_some(), retarget(mood.lines, AURORA_ALIAS)),
        (precip.is_some(), retarget(mood.lines, PRECIP_ALIAS)),
        (ridge.is_some(), retarget(mood.lines, RIDGE_ALIAS)),
        (bolt.is_some(), retarget(mood.lines, BOLT_ALIAS)),
        (sky.is_some(), mood.sky.to_string()),
    ];
    for (present, rules) in groups {
        if !present || rules.trim().is_empty() {
            continue;
        }
        out.push('\n');
        out.push_str(&rules);
        out.push('\n');
    }
    Ok(out)
}

/// The mood's filament rules aimed at another luminous layer.
fn retarget(rules: &str, alias: &str) -> String {
    rules.trim().replace("f.", &format!("{alias}."))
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
