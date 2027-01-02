# The Ondine language

A scene is one text file with the extension `.ond`. It holds one `scene { … }`
block, any number of `let` bindings, and any number of rules (`on` and `every`).
`ondine build` turns it into a fragment shader and a manifest; the daemon turns
its rules into six channel values; the host draws the result.

This document is the reference: every key, every layer, every parameter, every
default, and the rules for expressions. If a scene is rejected, the message
names the file, the line and the column, and says what it wanted.

- [1. The shape of a file](#1-the-shape-of-a-file)
- [2. Values and expressions](#2-values-and-expressions)
- [3. The scene block](#3-the-scene-block)
- [4. Layers](#4-layers)
- [5. Folds](#5-folds)
- [6. The finish](#6-the-finish)
- [7. `let`: values the scene computes](#7-let-values-the-scene-computes)
- [8. Rules](#8-rules)
- [9. Presets and `combine`](#9-presets-and-combine)
- [10. Errors and what they mean](#10-errors-and-what-they-mean)
- [11. Complete examples](#11-complete-examples)

## 1. The shape of a file

```ond
// a line comment; there are no block comments, and `#` starts a colour

scene "name" {          // exactly one scene block
  background: #05080c
  palette: [ #04121a, #7fe3ff, #e9fbff ]
  center: (0.5, 0.5)

  // layers, in any order
  stars as st { count: 260 }
  surface as w { level: 0.30 }
}

let heat = cpu.load * 0.6 + audio.bass * 0.4   // values, computed per tick

on heat > 0.55 { w.pulse(0.4, over: 2s) }      // rules, after the block
every 45s { st.glow(0.1, over: 6s) }
```

Facts worth knowing before writing a scene:

| Rule | Detail |
| --- | --- |
| one `scene` block | a file with two is rejected |
| the name | a string; it is what the wallpaper selector shows |
| order | the block first, then `let`/`on`/`every` in any order |
| `let` inside the block | also allowed, and it behaves the same as one after the block |
| whitespace | free-form; newlines do not end a statement |
| comments | `//` to the end of the line only |
| encoding | UTF-8; `//` comments may hold any text |

## 2. Values and expressions

There are two contexts, and they accept different things.

**Static expressions** are evaluated once, at build time, and baked into the
shader. Every layer parameter and every colour is one.

| You may write | Example | Notes |
| --- | --- | --- |
| a number | `0.42`, `3`, `-1` | |
| `i` | `i * 0.02` | only inside a `strands` family, `0` to `n-1` |
| `pi` | `pi * 0.5` | |
| `palette[t]` | `palette[0.5]` | a colour, see below; `t` is clamped to `0..1` |
| arithmetic | `0.06 + i * 0.004` | `+ - * /` and unary minus |
| `noise(x)` | `noise(i)` | deterministic pseudo-noise in `0..1` |
| `random(x)` | `random(i * 7)` | deterministic pseudo-random in `0..1` |
| `clamp(x, lo, hi)` | `clamp(0.1 + i * 0.01, 0, 1)` | |
| `lerp(a, b, t)` | `lerp(0.2, 0.8, 0.5)` | |
| `smoothstep(e0, e1, x)` | `smoothstep(0, 1, 0.3)` | |
| `vec2(a, b)` | `center: vec2(0.5, 0.5)` | only where a pair is expected |

`noise` and `random` are pure functions of their argument: the same scene always
compiles to the same shader, and two `i` values a whole number apart never agree
unless you ask them to.

**Colours** are always a position in the palette, never a literal. `palette[0]`
is the first colour, `palette[1]` the last, and anything between is mixed
linearly, so with a three-colour palette `palette[0.5]` is exactly the middle
one. A scene that writes `color: #ff0000` is rejected with
`colour must be written palette[0..1]`.

**Live expressions** are evaluated every tick by the daemon. They appear in
`let` bindings and in action arguments, and they may name signals and other
`let`s:

```ond
let load  = cpu.load * 0.5 + ram.used * 0.5
let heat  = load * 0.7 + cpu.temp * 0.3
let storm = weather.rain + weather.gust * 0.5
```

They accept the same arithmetic and the same functions (`clamp`, `lerp`,
`smoothstep`, `noise`, `random`), plus signal names. A `let` may only use `let`s
declared above it; a rule may use any `let` in the file.

## 3. The scene block

All three of these keys are required.

| Key | Meaning |
| --- | --- |
| `background` | the colour behind everything, `#rrggbb` |
| `palette` | a list of colours, `[ #aabbcc, #ddeeff, … ]`; every layer colour is a position in it |
| `center` | `(x, y)` in `0..1` from the top left; the point the arcs bend around and the oceans light |

`palette` may be followed by `follows <value>`, right after the closing bracket:
the whole ramp then slides with a live value instead of standing where it was
written. See §7.1. Without it the palette is fixed, which is what most scenes
want.

A scene needs **at least one layer**. A scene may have **at most one**
`strands` family; every other layer may appear at most once each, and any
combination of them is allowed.

## 4. Layers

Every layer is written `kind as alias { parameter: value … }`. The alias is
what rules name (`st.glow(0.2)`), so it is short by convention. Unknown
parameters are rejected with the list of the ones that exist, which is the
fastest way to look up a layer while writing.

The layers fall into two groups:

| Group | Layers | What a channel does to them |
| --- | --- | --- |
| ink | `strands`, `filaments`, `stars`, `ripple`, `caustic`, `smoke`, `crystal`, `ocean`, `aurora`, `precip`, `ridge`, `bolt` | drawn from parameters and time; channels speed, brighten, spread or tint them |
| solved | `frond`, `surface` | the daemon simulates them; the shader draws the simulation one frame old |

### 4.1 `strands` — the central motif

```ond
strands 64 as s {
  radius: 0.06 + i * 0.004
  sweep:  1.0 + i * 0.02
  reach:  0.30
  width:  0.0035
  color:  palette[0.6]
  dot:    1
}
```

The count is written after the keyword. Every parameter may use `i`.

| Parameter | Required | Meaning |
| --- | --- | --- |
| `radius` | yes | ring radius, `-1..1` of the short side. **Must be linear in `i`** (`a + i * b`), which is what lets the renderer place the strokes without a loop |
| `sweep` | yes | radians of arc past the horizontal seam, `0..2π`; may vary per `i` |
| `reach` | yes | length of the straight part, `0..1`; may vary per `i` |
| `width` | yes | stroke width, in units of the short side; constant |
| `color` | yes | a palette position, or one per `i` |
| `dot` | no, `1` | `1` draws a dot at the outer tip, `0` does not |
| `cap` | no | `cap: round` rounds the stroke ends |

### 4.2 `filaments` — the thin flowing lines

The level sets of a noise field that drifts with time, so the lines braid and
creep instead of sliding as one sheet.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 90 | lines across the surface; more means tighter spacing (at least 1) |
| `scale` | 2.6 | noise frequency, in screen heights (positive) |
| `warp` | 0.55 | how far the noise pushes the lines, in screen heights |
| `drift` | 0.02 | field speed, in screen heights per second |
| `width` | 0.02 | half thickness of a line, as a share of the gap between two |
| `opacity` | 0.5 | ink strength |
| `color` | pale mint | a palette position |
| `dust` | 0.35 | density of the specks over the layer; `0` disables them |

### 4.3 `stars` — the small blinking dots

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 420 | cells of the sky; about half of them get a star (at least 1) |
| `size` | 1.4 | radius in pixels at 1080p (positive) |
| `brightness` | 0.6 | ink strength |
| `twinkle` | 0.5 | depth of the blink; `0` freezes the sky |
| `color` | near white | a palette position |

### 4.4 `ripple` — drops on a liquid surface

Every source sends out rings that spread, thin out and fade, and where two
fronts meet they add up instead of one hiding the other.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `sources` | 6 | drops in the water, 1 to 12; each sits in its own cell, with its own phase |
| `reach` | 1.30 | how far one train of fronts travels, in screen heights |
| `waves` | 9 | fronts per train (at least 1); the spacing is `reach / waves` |
| `decay` | 1.2 | how fast a front dies with distance |
| `width` | 0.05 | half thickness of a front, in the gap between two of them |
| `opacity` | 0.50 | ink strength |
| `color` | pale blue | a palette position |
| `body` | 0.20 | colour soaked into the water under the fronts |
| `refract` | 0.35 | how far the rings wobble away from a circle |

### 4.5 `caustic` — the light web under a moving surface

The bright curves are where a wave field bends the light onto itself. It draws
no rings at all, only the folds.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 6 | density of the wave field across the frame (positive) |
| `speed` | 0.30 | how fast the field moves |
| `drift` | 0.05 | sideways crawl of the whole field, in screen heights per second |
| `refract` | 0.85 | how hard the surface bends the light; more means more folds |
| `sharpness` | 2 | thickness of a bright curve, in pixels of its own gradient (at least 1) |
| `opacity` | 0.55 | ink strength on the curves |
| `color` | pale cyan | a palette position |
| `body` | 0.25 | fill light between the bright lines, the pool floor |

### 4.6 `smoke` — a drifting volume

Advected along a flow built from two noise fields, which is what makes it fold
over itself instead of sliding across the frame. The rim catches the light and
the flat middle does not.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 1.8 | noise frequency of the plume, in screen heights (positive) |
| `speed` | 0.08 | how fast the volume travels |
| `billow` | 0.9 | how far the flow curls the plume out of shape |
| `softness` | 0.28 | width of the edge between smoke and air |
| `density` | 0.46 | how much of the frame the plume covers, `0..1` |
| `opacity` | 0.55 | ink strength |
| `color` | pale blue | a palette position |
| `body` | 0.55 | how strongly the volume veils what is behind it |

### 4.7 `crystal` — jittered cells with lit borders

Frost, shards, dry seams, stained glass. The lit border is the line where the two
nearest seeds of a jittered grid are as far from the pixel as each other, and
each facet is shaded by its own seed.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 4.5 | cells across the short side, 1 to 24 |
| `warp` | 0.45 | how far the cell edges are pushed out of true |
| `edge` | 0.02 | half thickness of a lit border, in cell units |
| `facet` | 0.45 | brightness difference between neighbouring facets |
| `opacity` | 0.6 | ink strength |
| `color` | pale cyan | a palette position |
| `body` | 0.35 | how much the facets fill rather than only their borders |

### 4.8 `ocean` — a sea in perspective

Crests are squeezed together by dividing by the distance from the horizon, and a
path of light sits under `center`. Faces turned to the light throw a spark;
faces turned away go dark.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `horizon` | 0.62 | where the sea meets the sky, `0.05..0.95` from the bottom |
| `swell` | 0.16 | amplitude of the crests |
| `chop` | 9 | crests between the horizon and the viewer (at least 1) |
| `glitter` | 0.65 | strength of the path of light |
| `haze` | 0.45 | how much distance washes the sea out |
| `opacity` | 0.9 | ink strength |
| `color` | dark teal | a palette position; the sea wants the dark end |
| `body` | 0.35 | light held deeper than the crests |

### 4.9 `aurora` — curtains of light

| Parameter | Default | Meaning |
| --- | --- | --- |
| `ribbons` | 3 | ribbons in the sky, 1 to 5 |
| `fall` | 0.42 | how far down a ribbon reaches, in screen heights (positive) |
| `scale` | 1.6 | sideways frequency of the fold |
| `sway` | 0.16 | how far the fold swings a ribbon up and down |
| `top` | 0.10 | where the highest ribbon hangs, in screen heights from the top |
| `gap` | 0.12 | gap between two ribbons |
| `opacity` | 0.70 | ink strength |
| `color` | green | a palette position |
| `body` | 0.45 | colour held low in the curtain, where the light is older |

### 4.10 `moon` — the disc and its halo

| Parameter | Default | Meaning |
| --- | --- | --- |
| `x` | 0.24 | centre across the frame |
| `y` | 0.22 | centre down the frame, or `live` to follow the real moon's height |
| `size` | 0.055 | radius, in fractions of the frame height (positive) |
| `phase` | 0.5 | `0` new, `0.5` half, `1` full, or `live` for tonight's real phase |
| `halo` | 0.45 | reach of the glow around the disc; `0` leaves the sky alone |
| `opacity` | 0.95 | strength of the disc |
| `color` | near white | a palette position |

`live` is the one word in the language that is not a number. It means "the
daemon measured this": `y: live` makes the disc rise and set, `phase: live`
makes it wear tonight's phase. Both come from `moon.phase` and `moon.height`,
which the daemon sends beside the six channels, so no channel is spent and no
rule is written. The moon is drawn before the bolt, the ridges, the weather and
the stars, so rain and mountains fall in front of it.

### 4.11 `precip` — rain or snow

One parameter set, either weather: short streaks for rain, round flakes for snow.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 42 | drops across the short side, 4 to 160 |
| `speed` | 1.6 | speed of the fall, in cells per second |
| `slant` | 0.18 | sideways drift per unit of fall; `0` straight down, `1` is 45° |
| `width` | 0.035 | half width of a drop, in cell units (positive) |
| `length` | 0.55 | length of the streak, in cell units; near `0` gives round flakes |
| `opacity` | 0.5 | ink strength |
| `color` | pale blue | a palette position |
| `body` | 0.35 | how much the drops glint, and how unevenly |

### 4.12 `ridge` — layers of hills

| Parameter | Default | Meaning |
| --- | --- | --- |
| `layers` | 3 | how many ridges, 1 to 5 |
| `height` | 0.30 | height of the nearest ridge, in screen heights from the bottom, `0.02..0.95` |
| `spread` | 0.09 | how much higher each further ridge sits |
| `scale` | 3.2 | sideways frequency of the silhouette |
| `sway` | 0.42 | how far the silhouette swings up and down |
| `drift` | 0.01 | how fast the outline creeps; `0` pins it in place |
| `opacity` | 0.85 | ink strength |
| `color` | near black | a palette position |
| `haze` | 0.55 | how far the far ridges fade into the sky |

### 4.13 `bolt` — lightning

The bolt only exists while something drives it: a rule on the layer, or the
layer's own `rate`. The glow outlives the path.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `rate` | 0.35 | flashes per second on its own (positive) |
| `sway` | 0.10 | how far the path wanders from its column |
| `zigzag` | 14 | how often the path kinks |
| `width` | 0.0045 | half thickness of the core, in screen widths |
| `decay` | 5.0 | how fast the afterglow dies, per flash (positive) |
| `opacity` | 0.9 | ink strength |
| `color` | pale blue white | a palette position |
| `body` | 0.35 | how much of the flash washes the whole sky |

### 4.14 `frond` — stems the daemon solves

A bed of grass, reeds or kelp. The daemon runs a solver with drag from the air
next to each stem and hands the shader one texel per node; this layer says where
the bed stands and how to shade it.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 24 | stems across the frame, 1 to 32 |
| `segments` | 9 | nodes per stem, 2 to 16 |
| `spread` | 0.92 | how much of the width the bed fills |
| `height` | 0.46 | height of a stem, in frame heights (positive) |
| `width` | 0.004 | half width at the root (positive) |
| `taper` | 0.18 | width at the tip, as a share of the root's |
| `anchor` | 0.04 | where the roots stand, in fractions of the frame from the bottom |
| `motion` | 1 | how much of the solved motion reaches the picture; `0` keeps the bed still |
| `opacity` | 1 | ink strength |
| `color` | olive | a palette position |

`count` and `segments` are a contract with the solver: the daemon is told the
same grid, so the texture always matches what the shader loops over.

### 4.15 `surface` — a water line the daemon solves

| Parameter | Default | Meaning |
| --- | --- | --- |
| `level` | 0.34 | water line, in fractions of the frame from the bottom |
| `depth` | 0.34 | how deep the water shows below the line (positive) |
| `motion` | 1 | how much of the solved motion reaches the picture |
| `crest` | 0.55 | brightness of the thread where water meets air |
| `reflection` | 0.45 | how much of what is behind is given back |
| `opacity` | 0.92 | ink strength |
| `color` | deep teal | a palette position |

A `surface` scene also gets waves from the weather the daemon reports: rain
strikes the water, and the wind drives a current. See
[signals.md](signals.md#the-two-solved-layers).

## 5. Folds

A fold rewrites the sampling coordinate before any layer reads it, so the whole
picture repeats as one piece instead of each layer drawing its own copy. Folds
stack in the order they are written.

```ond
mirror: both        // one axis, or both
tile: 3             // the frame repeated in a grid, 1 to 8
polar               // wrapped around the centre
kaleidoscope: 6     // mirrored wedges around the centre
```

## 6. The finish

The last pass over the assembled picture. Every term is off unless the scene
asks for it, and every term is `0..1`.

```ond
finish {
  bloom:      0.20   // light bleeding off the highlights
  vignette:   0.24   // the corners falling away
  grain:      0.03   // film grain, which keeps gradients from banding
  aberration: 0.15   // a colour split at the frame edges
  dither:     0.50   // ordered dither, which hides 8-bit banding in a dark sky
}
```

`aberration` reads the frame three times with a slight offset, one channel each,
so it costs twice as much as the rest of the finish put together. Leave it out
unless the picture is still. `dither` is the cheap one that fixes the sky: a dark
gradient on 8 bits bands without it.

## 7. `let`: values the scene computes

`let` binds a name to a value the daemon recomputes every tick. It is how a scene
combines signals instead of repeating them.

```ond
let load  = cpu.load * 0.5 + ram.used * 0.5
let heat  = load * 0.7 + cpu.temp * 0.3
let storm = weather.rain * 0.6 + weather.soon * 0.4
```

Rules:

| Rule | Detail |
| --- | --- |
| unique | a name may be bound once; rebinding is an error |
| no signal names | `let cpu.load = …` is rejected: a signal name is taken |
| ordering | a `let` may use the `let`s above it, and no others |
| anywhere | inside the scene block or after it, same meaning |
| usable in | action arguments (`pulse(heat)`) and rule thresholds (`on heat > 0.5`) |

Because a rule can watch a `let`, a scene can react to a *combination*: a
threshold on `heat` fires when the machine is busy **and** loud, which no single
signal can express.

### 7.1 A palette that follows a value

```ond
scene "harbour" {
  background: #05080c
  palette: [ #04121a, #2a6f8f, #7fe3ff, #e9fbff ] follows mood
  center: (0.5, 0.5)
  stars as st { count: 260 }
  surface as w { level: 0.30 }
}

let mood = time.day
```

The value is read as a **position in the ramp**, and `0.5` is the palette as
written. The whole ramp slides, so a harbour at noon and the same harbour at
midnight are one scene and one `let`.

| Rule | Detail |
| --- | --- |
| right after the list | `follows` belongs to the `palette` key, after its `]`; anywhere else it is not a key |
| once | a scene writes it at most once |
| any live expression | a signal (`follows cpu.load`), a `let` written after the block, arithmetic |
| every layer | the layers that sample between two stops and the ones with a single baked colour both move |
| no channel | it rides the frame as the fifth extra, so it costs none of the six |
| `0.5` is identity | a scene that follows `0.5` renders exactly as if it did not follow |

The slide is a triangle, not a wrap: `0` and `1` have moved the ramp half a turn
in either direction, and past that it comes back. A wrap would put the last
colour next to the first and show a seam whenever the author's ends differ. A
value outside `0..1` is harmless — it just keeps sliding.

`background` stays the hex the author wrote: it is not a position in the
palette, so it does not move.

## 8. Rules

```ond
on <name> [> value | < value] { <alias>.<action>(…) … }
on <let>  [> value | < value] { … }
every <duration> { … }
```

`<name>` is a signal or a `let`. A rule with no threshold fires when the value
goes above zero. A rule fires on the **rising edge** only: crossing the
threshold once is one event, and staying above it is not another. A `let`
threshold is tracked on its own, so two rules may watch the same `let` with
different thresholds.

`every` takes a duration (`500ms`, `2s`, `45s`, `1m`) and takes no threshold. A
long stall does not queue a burst of pulses: the period is stepped forward past
now.

Durations: `ms`, `s`, `m`, `h` (`500ms`, `2s`, `90s`, `2m`, `1h`). Everything else is a
plain number.

### Actions

An action steers one channel of one layer. The alias in front says which layer;
the action says which channel.

| Action | Channel | Meaning |
| --- | --- | --- |
| `pulse(v, over: 600ms, ease: out_cubic)` | `energy` | a spike that decays over `over` |
| `tighten(v, over: 2s)` | `spread` | a pull that decays over `over` |
| `glow(v, over: 1s)` | `glow` | a brightness lift that decays over `over` |
| `tint(v, over: 30s)` | `tint` | a colour shift that decays over `over` |
| `lean(v, over: 2s)` | `reach` | a sideways push: wind on a shower, a shear on a curtain |
| `hold(v)` | `energy` | pin the channel at `v` until released |
| `release()` | `energy` | drop the hold |

`v` may be a number or a live expression, so `pulse(cpu.load)` pulses by however
busy the machine is at that moment.

A layer only listens to the rules that name it. Leave a layer out of every rule
and it never moves, no matter what the machine does — that is what keeps a scene
still where it should be. Channels are shared *inside* a layer: `energy` speeds
the drift of the filaments and deepens the blink of the stars, `glow` brightens
whichever layer is named, `tint` cools its colour, `spread` pulls it apart,
`reach` leans it, `phase` rotates it.

### Easings

| Name | Shape |
| --- | --- |
| `linear` | no curve, the default for `pulse`, `glow`, `tint` |
| `in_quad`, `out_quad`, `in_out_quad` | quadratic |
| `in_cubic`, `out_cubic`, `in_out_cubic` | cubic, the usual choice for a decay |
| `in_sine`, `out_sine`, `in_out_sine` | gentle |
| `in_back`, `out_back` | overshoots before it settles |

`tighten` and `lean` default to `out_sine`, which is what makes them feel like a
push rather than a step.

## 9. Presets and `combine`

A preset is a ready-made piece of a scene: a set of parameters with a name. They
are listed by `ondine presets`, which is the authoritative list, and this section
is a copy of it.

`ondine combine` writes a whole scene out of pieces:

```sh
ondine combine --recipe barometer                 # start from a shipped scene
ondine combine --bars corona --lines silk --sky sparse --palette ice --mood work \
               --name frosty --activate           # or name every piece
```

`--mood` adds the rules: `live` makes the scene answer to the machine and the
pointer, `work` only to the machine, `focus` only to the pointer and the window,
`listener` only to sound, `sky` only to the sun and the weather, `calm` and
`idle` to the slow signals only, `storm` to everything at full strength.

### 9.1 Pieces

**bars** — the central motif

| Preset | Shape |
| --- | --- |
| `cachy` | a tight bundle of short arcs, the reference artwork |
| `rings` | sparse concentric rings, almost a target |
| `blades` | many thin blades, longer and faster than the bundle |
| `summit` | a short crown of arcs high on the frame |
| `halo` | a thin ring all the way round, the barest outline |
| `spokes` | a burst of long bars leaving the centre, arcs barely begun |
| `comet` | few very long strokes, all sweeping the same way |
| `fan` | nested arcs opening to one side, like a hand fan |
| `ladder` | straight parallel bars, no arcs at all |
| `corona` | a tight, dense ring hugging the centre |

**lines** — `filaments`

| Preset | Shape |
| --- | --- |
| `topo` | a few contour lines, they bend and crawl |
| `silk` | many fine lines, nearly straight, drifting slowly |
| `rain` | a dense curtain, falling fast |
| `vein` | few, thick, heavily warped lines, like veins |
| `contour` | wide, soft bands, few and heavily bent |
| `grid` | many nearly straight lines, a fine ruled sheet |
| `river` | lines that wander fast, like water finding its way |
| `web` | braided lines crossing each other, dust caught in them |
| `still` | a handful of thick lines that never move |

**sky** — `stars`

| Preset | Shape |
| --- | --- |
| `dust` | a wide field of small stars |
| `sparse` | few stars, each one larger and easier to see |
| `nebula` | a thick, faint field that shimmers as a whole |
| `spark` | bright sparks blinking out of step |
| `ash` | a fine grit of very small stars |
| `beacon` | a few big bright stars, hard to miss |
| `haze` | so many faint stars they shimmer as a veil |
| `embers` | mid-sized stars that blink all the way out |

**ripples** — `ripple`

| Preset | Shape |
| --- | --- |
| `pond` | a few slow drops, wide calm fronts |
| `crossing` | nine sources whose fronts cut through each other |
| `drizzle` | constant small drops, tight rings everywhere |
| `swell` | one heavy swell rolling out of the middle |
| `ping` | a single source, clean rings, nothing else |

**caustics** — `caustic`

| Preset | Shape |
| --- | --- |
| `pool` | wide soft web in shallow water |
| `shoal` | dense fine web, small folds everywhere |
| `mesh` | coarse folds with thick light in them |
| `underice` | slow and cold, the surface barely moving |

**smokes** — `smoke`

| Preset | Shape |
| --- | --- |
| `plume` | a slow column that folds over itself |
| `haze` | thin veils across the whole frame |
| `billow` | thick slow clouds, lit on the rim |
| `ash` | fast and grainy, rising |

**crystals** — `crystal`

| Preset | Shape |
| --- | --- |
| `frost` | fine cells, edges only |
| `shard` | wide warped facets, bright seams |
| `crack` | dry seams with almost no fill |
| `vitrail` | stained glass: one colour per pane |

**oceans** — `ocean`

| Preset | Shape |
| --- | --- |
| `calm` | a flat sea, far horizon |
| `swell` | long crests rolling in |
| `glitter` | short choppy water under a low sun |
| `deep` | open water, almost no light |

**auroras** — `aurora`

| Preset | Shape |
| --- | --- |
| `veil` | broad low curtains across the northern sky |
| `drift` | many thin ribbons, high and quick |
| `solar` | a storm: wide curtains, low, lit from inside |
| `quiet` | two ribbons and almost no light |

**moons** — `moon`

| Preset | Shape |
| --- | --- |
| `crescent` | a thin lit limb, high and to the left |
| `half` | a half moon, straight terminator, clear halo |
| `full` | the whole disc, washing the sky around it |
| `low` | a fat orange moon sitting on the horizon |
| `live` | the real moon: where it stands tonight, wearing tonight's phase |

**precips** — `precip`

| Preset | Shape |
| --- | --- |
| `drizzle` | fine rain, barely falling |
| `downpour` | heavy rain driven sideways |
| `snowfall` | slow round flakes |
| `ash` | grey flakes drifting sideways, like ash |

**ridges** — `ridge`

| Preset | Shape |
| --- | --- |
| `hills` | four soft ridges fading into the air |
| `alpine` | three sharp ranges, close and high |
| `dunes` | two low, wide, soft slopes |
| `cliff` | one dark mass in front, nothing behind |

**bolts** — `bolt`

| Preset | Shape |
| --- | --- |
| `distant` | a far storm, one flash at a time |
| `storm` | close lightning, branches wide |
| `summer` | warm sheet lightning behind the hills |
| `tick` | one thin strike per pulse: a signal made visible |

**palette** — the colours

| Preset | Colours |
| --- | --- |
| `mint` | deep blue night, mint ink |
| `aurora` | green fading into violet |
| `ember` | burnt orange over near black |
| `ice` | pale blue, cold and clean |
| `sakura` | pink and plum over near black |
| `dune` | warm sand and rust |
| `abyss` | deep water: cyan sinking into black |
| `poison` | acid green on almost black |
| `royal` | indigo and violet with a gold note |
| `mono` | graphite and white, no colour at all |
| `coral` | salmon and deep rose |

**mood** — the rules

| Preset | What it listens to |
| --- | --- |
| `live` | the machine and the pointer |
| `calm` | only the slow signals, nothing flickers |
| `night` | a quiet scene that only cools as the day ends |
| `pulse` | everything at once, the bars move with the CPU |
| `idle` | almost nothing moves, only the battery and the end of the day |
| `storm` | everything at full strength, no easing left |
| `sky` | the sun and the weather |
| `work` | cpu, memory, disk and gpu |
| `focus` | the pointer and the window |
| `listener` | kick, bass and treble, not the volume dial |

### 9.2 Whole scenes

`ondine combine --recipe <name>` starts from one of these:

| Recipe | Scene |
| --- | --- |
| `cachy` | the reference artwork: fixed bars, drifting lines, blinking stars |
| `caustic` | light folding on the bottom of a hot spring, drops falling in |
| `nebula` | a thin ring in thick stars, green fading to violet |
| `emberfall` | long blades in the rain, sparks coming off them |
| `tide` | rings and contour lines, the calmest live scene |
| `frost` | a crown of arcs over silk, almost still |
| `moss` | the reference bundle with veins instead of contour lines |
| `signal` | blades and rain that react to everything |
| `dusk` | a fan of arcs over ember colours, very quiet |
| `glacier` | arcs above contour lines, sparks overhead |
| `front` | the storm the forecast promised, arriving before the rain does |
| `barometer` | the sky as the machine finds it: sun, wind, cloud and rain |
| `northern` | green curtains over black hills, stars behind |
| `solarwind` | a storm of curtains, high and fast, violet at the edges |
| `monsoon` | rain driven sideways over a range, one flash far off |
| `drizzle` | fine rain on a soft horizon, nothing else moves |
| `firstsnow` | round flakes over dunes under a half moon, the light going blue |
| `thunderhead` | close lightning over open water, rain on top |
| `ashfall` | grey flakes drifting across a cliff, no weather left |
| `gloaming` | two quiet curtains, dune hills, and the real moon under the last light |
| `strike` | one thin strike for every pulse: the machine, drawn as lightning |
| `polaris` | a still crown over deep water, a few stars you can name |
| `sakura` | no motif at all: fine silk over ash-pink dust |
| `dunes` | parallel bars like ridges, warm contour lines behind |
| `sunspot` | a tight corona in a river of light, the loudest scene |
| `graphite` | a grey burst over a ruled sheet, only the machine moves it |
| `venom` | acid comets crossing a web, embers blinking out |
| `orchid` | wide soft bands and no motif, it answers to music |
| `midnight` | a violet halo around the centre, gold in the stars |
| `desert` | a fan opening on sand, contour lines crawling |
| `circuit` | a ladder over a fine grid, it follows the pointer |
| `halcyon` | a thin ring over silk, big stars, nothing in a hurry |
| `solar` | a corona with fixed lines, sparks coming off it |
| `squall` | rain and haze, no motif, everything reacts at once |
| `reef` | a fan under wandering lines, embers in coral light |
| `prism` | blades over a grid in violet and gold |
| `zen` | a few thick lines and a few stars, almost frozen |
| `bloom` | concentric rings with wide pink bands between them |
| `harbor` | a ladder in the rain, dust behind, tied to the machine |
| `furnace` | comets through rain, embers blinking, nothing calm |
| `vellum` | silk on sand, no motif, the quietest of the lot |
| `strobe` | blades in a web of acid green, sparks everywhere |
| `quiet` | a short crown, thick fixed lines, very few stars |
| `droplet` | small drops on still water, nothing else in the frame |
| `interference` | nine sets of fronts cutting through each other |
| `wellspring` | a coarse light web with one swell running through it |
| `tidepool` | steady drizzle over a shallow pool, dust in the water |
| `sonar` | one source, clean rings, the pointer sends more |

## 10. Errors and what they mean

Every message starts with `<file>:<line>:<col>: <what>`, so an editor or a CI
log has somewhere to jump. Under it comes the line itself, a caret on the word
the message is about, and a `help:` line saying what to write instead:

```text
broken.ond:7:5: unknown stars parameter 'brighness'
7 |     brighness: 0.8
  |     ^^^^^^^^^
  = help: did you mean 'brightness'?
broken.ond:12:4: unknown signal or let 'cpy.load'
12 | on cpy.load > 0.5 { st.puls(0.4) }
   |    ^^^^^^^^
   = help: did you mean 'cpu.load'?
broken.ond: 2 problems
```

`ondine check` reports every problem it can find in one run, not the first one,
and the last line counts them. A scene that does not parse is the exception:
the parser stops at the first broken line, because it cannot know what the rest
of the file meant.

`ondine check --json` prints the same diagnostics as a JSON array of
`{file, line, col, len, message, help}` objects, for a tool that would rather
not read prose.

| Message | Cause |
| --- | --- |
| `scene needs a background colour` | the block has no `background` |
| `scene needs a center` | the block has no `center` |
| `a scene needs at least one layer` | the block holds only keys |
| `a scene takes at most one strands family, found 2` | two `strands` blocks |
| `unknown filaments parameter 'x'` | a typo; the help offers the closest name |
| `family 's' is missing 'sweep'` | a required family parameter is absent |
| `radius must be linear in i for the analytic renderer` | `radius: 0.06 * i` or `i * i` |
| `colour must be written palette[0..1]` | a literal colour in a layer |
| `unknown signal or let 'x'` | a rule names something that does not exist; the help offers the closest signal or names the lets in scope |
| `unknown name 'x'` | a `let`, or a `palette … follows`, uses a name that is not a signal or an earlier `let` |
| `expected a value after 'follows'` | `follows` with nothing after it, or with a key, a layer or the `finish` block on the next line instead of a value |
| `the palette already follows a value` | a second `follows` on the same palette, or a second `palette` key that follows one |
| `unexpected 'follows' in the scene body` | `follows` anywhere but right after the palette's `]` |
| `'x' is a signal, so it cannot be a let name` | `let cpu.load = …` |
| `'x' is already bound` | a second `let` with the same name |
| `every 30s > 0.5` | a threshold on a clock: `every` takes no threshold |
| `unknown channel 'x'` | an action that is not `pulse`, `tighten`, `glow`, `tint`, `lean`, `hold` or `release` |
| `unknown layer 'x'` | an action names an alias the scene does not have |
| `unknown function 'x'` | a call in an expression that is not `noise`, `random`, `clamp`, `lerp`, `smoothstep` or `vec2` |
| `unknown easing 'x'` | `ease:` names an easing that does not exist |
| `a rule goes after the scene block, not inside it` | `on` or `every` written inside the `{ … }` |
| `finish bloom must be between 0 and 1` | a finish term out of range |
| `tile must be between 1 and 8 repeats` | a fold out of range |
| `this parameter must be constant (it varies with i)` | `i` in a parameter that cannot vary |
| `i is only valid inside a family` | `i` in a scene key or a rule |

## 11. Complete examples

### A still scene, no rules at all

```ond
scene "zen" {
  background: #07090c
  palette: [ #0d1117, #8fa6b8, #e8f1f8 ]
  center: (0.5, 0.5)

  strands 34 as s {
    radius: 0.05 + i * 0.003
    sweep: 0.7
    reach: 0.42
    width: 0.006
    color: palette[1]
  }

  filaments as f {
    count: 40
    width: 0.03
    drift: 0
    color: palette[0.6]
  }

  stars as st {
    count: 90
    twinkle: 0
    color: palette[2]
  }
}
```

### A scene that listens to the machine and the weather

```ond
scene "barometer" {
  background: #04070b
  palette: [ #04121a, #4f8fa8, #cfe9f5 ]
  center: (0.5, 0.58)

  ridge as g { layers: 4  height: 0.24  haze: 0.6  color: palette[0] }
  precip as p { count: 70  speed: 2.2  slant: 0.35  length: 0.7  color: palette[2] }
  stars as st { count: 180  color: palette[2] }
  moon as m { x: 0.78  y: live  phase: live  halo: 0.4  color: palette[2] }
}

let wet   = weather.rain * 0.7 + weather.soon * 0.3
let heavy = weather.gust * 0.6 + weather.wind * 0.4

on wet   > 0.30 { p.pulse(0.6, over: 5s, ease: out_cubic) }
on heavy > 0.45 { p.lean(0.25, over: 3s) }
on weather.cloud > 0.7 { st.glow(-0.2, over: 8s) }
on sun.height < 0.1 { g.tint(0.3, over: 30s) }
every 2m { m.glow(0.08, over: 10s) }
```

### A scene driven by the keyboard and the cursor

```ond
scene "circuit" {
  background: #05070a
  palette: [ #0a1014, #39d0a0, #eafff6 ]
  center: (0.5, 0.5)

  strands 34 as s {
    radius: 0.07
    sweep: 0
    reach: 0.55
    width: 0.003
    color: palette[1]
  }
  filaments as f { count: 70  width: 0.012  color: palette[0.4] }
  stars as st { count: 140  color: palette[2] }
}

on pointer.speed > 0.20 { f.pulse(0.35, over: 900ms) }
on pointer.active < 0.5 { st.glow(-0.3, over: 600ms) }
on focus.changed > 0.5 { s.tighten(0.2, over: 1s) }
```

Those three compile as written; `ondine check` is the fastest way to confirm a
scene of your own.

## 12. Editing a scene

The language has syntax highlighting for the editors that read tree-sitter
grammars or TextMate ones: VS Code, Zed, Neovim, Helix. Each layer, action,
easing, signal and colour is coloured as its own thing, so a scene reads at a
glance and a mistyped word does not look like a real one.

The grammar lives in `editors/`, is tested against the compiler, and is
regenerated whenever a layer or an action is added. `editors/README.md` says how
to install it, what each word colours as, and which four files to touch when the
language grows.
