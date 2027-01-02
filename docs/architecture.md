# How Ondine works

Ondine has three parts that never meet at the same time: a **compiler** that
turns a scene into a shader, a **daemon** that turns the machine into six
numbers, and a **host** that draws the one with the other. This document follows
one scene through all three.

```
scene.ond ──ondine build──▶ shader.frag ──qsb──▶ scene.qsb ─┐
                    └─────▶ manifest.json ──────────────────┤
                                                            ▼
/proc, /sys, cava, KWin, clock ──ondined──▶ rules ──▶ 6 channels ──▶ frames
                                              │                        │
                                              └─ physics ─▶ 2 fields ───┤
                                                                       ▼
                                            Host.qml ──▶ ShaderEffect ──▶ screen
```

## 1. The compiler

`crates/ondine-lang` is a plain pipeline, one crate, five stages:

| Stage | File | What it produces |
| --- | --- | --- |
| lexer | `lexer.rs` | tokens, with `#rrggbb` colours and `600ms` durations folded in |
| parser | `parser.rs` | `ast::Scene`: the block, the `let`s, the rules |
| checker | `check.rs` | `ir::CheckedScene`: every parameter evaluated, every rule compiled |
| codegen | `codegen/` | GLSL for the scene, plus the manifest |
| presets | `presets.rs` | the ready-made pieces `combine` uses |

The checker is where the language is defined: it evaluates every static
expression, validates every range, resolves every `palette[t]` into an actual
colour, and compiles every rule into an `ir::Trigger` and an `ir::ActionKind`.
Nothing about a scene's *look* survives into the daemon: by the time the shader
exists, the layers are numbers.

That is the central design rule. **A scene is a shader plus a small program.**
The shader has no branches on signals; it has uniforms. The program has no
geometry; it has thresholds.

### The uniforms

The shader has one uniform block, shared by every scene, so the host never has
to know what a scene looks like:

| Uniform | Kind | Who writes it |
| --- | --- | --- |
| `u_res` | `vec2` | the host, the frame size in pixels |
| `u_time` | `float` | the host, seconds since the scene started |
| `u_chan0` … `u_chan5` | `float` | the daemon, one per channel, in `channel_order` |
| `u_moon_phase`, `u_moon_height` | `float` | the daemon, the sky the shader reads |
| `u_palette` | `float` | the daemon, where the palette sits; declared only by a scene whose palette follows a value |
| `u_fronds`, `u_water` | `sampler2D` | the daemon, the two solved fields; declared only by a scene that has them |

A layer that reads none of them draws the same picture forever, which is how a
scene stays still without a single rule.

The manifest (`manifest.json`) records the schema, the generation, a hash of the
source, the background, the palette, the order of the six channels and the QML
and shader file of each layer, so the host can load a scene without parsing
GLSL. The shape of the two fields travels in the frames instead, because it is
the solver that decides it.

## 2. The daemon

`crates/ondined` runs a loop:

```text
poll signals ─▶ run rules ─▶ step physics ─▶ publish frame
     ▲                                            │
     └────────────── sleep to the rate ───────────┘
```

| Step | Crate | Detail |
| --- | --- | --- |
| poll | `ondine-signals` | every source is a pure function over the text it reads, so tests feed synthetic samples |
| rules | `ondine-vm` | each rule keeps the previous value of what it watches, so it fires on the rising edge only |
| physics | `ondine-physics` | a bed of stems and a water surface, stepped at `spin_hz` |
| publish | `ondine-proto` | one binary frame per tick, on the socket and to `/state` |

### Rules and channels

A rule is `(trigger, actions)`. The trigger keeps the value it saw last tick; a
`Trigger::Value` fires when `value` crosses the threshold upwards, and a
`Trigger::Every` fires when its period elapses. Because a rule can watch a
`let`, and a `let` is an arbitrary expression over signals, a threshold can be a
combination: `on cpu.load * 0.5 + audio.bass * 0.5 > 0.6`.

An action pushes an **envelope** into one channel of one layer:

```text
value(t) = amplitude × ease(1 − elapsed / over)      until `over` elapses
value(t) = held                                      after `hold(v)`
```

The easing is applied to the *remaining* fraction, which is why `out_cubic`
gives a fast drop and a long tail: it is the shape a spike should have. A new
pulse replaces the old one rather than adding to it, so a busy machine cannot
pile a channel up to infinity.

The six channels are independent: `energy` on the stars does not touch `energy`
on the filaments. A layer with no rule never moves, and that is the whole
stillness mechanism.

### The two solved layers

`frond` and `surface` are the layers whose shape is not a formula of the pixel.
The daemon builds a `World` from the activated scene, steps it, and hands the
result over as two small textures:

| Field | Texel | Meaning |
| --- | --- | --- |
| `fronds` | one per node, `count × segments` | the rest pose plus an offset for that node |
| `water` | one per cell | the height of the water there |

A byte stands for a known range (`FROND_RANGE` is 0.25 frame heights,
`WATER_RANGE` is 0.05), so a stem moves in steps under two pixels at 1080p. The
solver is pure — no clock, no randomness, no I/O; the caller passes the step and
the weather — so a minute of storm can be replayed in a test.

`count` and `segments` are a contract: the shader loops over the grid the scene
declared, and the daemon is told the same numbers, so the texture always matches.

## 3. The wire

A frame is little-endian:

| Part | Size | Contents |
| --- | --- | --- |
| header | 16 B | magic `ONDI`, schema, channel count, monotonic time as `f64` |
| values | 44 B | six channels and five extras, one `f32` each |
| shape | 8 B | four `u16`: nodes, stems, columns, rows |
| fields | variable | the two fields, RGBA8, row-major; empty for most scenes |

The five extras are what a scene can take live without spending a channel: the
sky (moon phase, moon height, sun height, cloud) and where the palette sits,
`0.5` when the scene's palette does not follow anything.

Over the socket every connected client is sent each frame as-is, back to back:
the frame carries its own sizes, so a reader takes one header, reads the count
it announces and stops. Over HTTP the same values are JSON on `/state`, and the
fields are served as PNG on `/fields/fronds.png` and `/fields/water.png`, which
is what lets a scene preview in a browser or fall back when the socket is not
there.

## 4. The host

`qml/host/Host.qml` is shared by the wallpaper and the preview, so both draw
exactly the same picture.

| Job | How |
| --- | --- |
| read frames | a socket reader when `socketPath` answers, an HTTP poller otherwise |
| decode | `Frame` in the bridge plugin turns bytes into the six channels, the sky (moon phase, moon height, sun height, cloud) and the palette position |
| decode fields | each field becomes an `Image` (the bridge's `image://` provider) or an HTTP URL with a revision |
| draw | one `ShaderEffect`, with the channels, the sky and the fields bound as uniforms |
| report | `status` says `socket`, `http` or `none`, which is what the settings page shows |

The field images are cache-busted by revision (`image://ondine/fronds?r=3083`, or
`/fields/fronds.png?r=3083`), so a new field is a new URL and Qt reloads it. The
host only assigns `u_fronds`/`u_water`/`u_palette` to a scene that declares them,
so a scene without a simulation, or without a following palette, logs nothing.

## 5. Why it is built this way

- **No video, no loop.** A scene is computed, so it never repeats, never
  letterboxes, and costs the same at any resolution.
- **Static by default.** Everything a scene does not put in a rule is baked. A
  wallpaper that reacts to nothing costs one shader.
- **Signals are normalised.** Every value is `0..1`, so a threshold means the
  same thing on every machine, and a scene can be written once.
- **The solver is separate.** Physics runs in Rust, once per tick, not in the
  shader per pixel, so it can be tested, replayed and reasoned about.
- **The wire is small.** Six floats and the sky for most scenes: 64 bytes a
  frame, which is nothing even at 60 Hz.

## 6. Tests

| Suite | What it pins |
| --- | --- |
| `cargo test --workspace` | lexer, parser, checker, codegen, VM, physics, protocol, HTTP |
| `scripts/test-plugin.sh` | the QML bridge: frames in, uniforms out |
| `tests/plasma/run.sh` | the wallpaper package plus a host render under Xvfb |
| `tests/render/run.sh` | frames are not blank, and frames move |
| `tests/render/test_scene.py` | geometry and palette of a scene with no central motif |
| `tests/packaging/test_install.py` | an installed prefix can render |

The render tests are the ones that catch a shader that compiles and draws
nothing, which is the failure mode a compiler cannot see.
