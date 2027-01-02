# Ondine

[![CI](https://github.com/YoannDev90/Ondine/actions/workflows/ci.yml/badge.svg)](https://github.com/YoannDev90/Ondine/actions/workflows/ci.yml) [![docs](https://github.com/YoannDev90/Ondine/actions/workflows/pages.yml/badge.svg)](https://YoannDev90.github.io/Ondine/) [![licence](https://img.shields.io/github/license/YoannDev90/Ondine)](LICENSE) ![Rust](https://img.shields.io/badge/Rust-1.80%2B-dea584) ![Qt](https://img.shields.io/badge/Qt-6.4%2B-41cd52) ![Plasma](https://img.shields.io/badge/KDE%20Plasma-6-1d99f3)

**A live wallpaper for KDE Plasma 6 that is drawn, not played.** You describe a scene in a small
language, `ondine` compiles it into a shader, and `ondined` watches the machine — the CPU, the
weather, the pointer, the music — and moves the picture with it. There is no video file and no
looping clip: every frame is computed at your resolution, and the wallpaper reacts to what the
machine is actually doing.

<p>
<img src="docs/gallery/cachy-render.png" width="720" alt="the cachy preset: a half-disc of mint arcs, blue lines ending in dots, contour lines behind">
</p>

One frame of the `cachy` preset, rendered by Ondine itself. Fifty-four more presets are in the
[gallery](docs/gallery/README.md).

```ond
scene "harbour" {
  background: #05070d
  palette: [ #eafff8, #9dffd4, #46e9b4, #16b9af, #1c5fa8, #101b30 ]
  center: (0.60, 0.50)

  filaments as f {                 // drifting contour lines
    count: 30
    scale: 1.1
    warp: 0.45
    width: 0.012
    opacity: 0.16
    color: palette[0.30]
  }

  strands 64 as s {                // the central motif, and it is optional
    radius: -0.36 + i * 0.0115     // ring position, from -1 to 1
    sweep:  1.62 + noise(i) * 0.26 // how far each arc wraps
    reach:  0.16 + random(i) * 0.56
    width:  0.0030
    color:  palette[clamp(0.06 + i / 70, 0, 1)]
    dot:    1
  }
}

on cpu.load > 0.55 { f.pulse(0.45, over: 3s) }        // the lines breathe with the machine
on pointer.speed > 0.25 { f.pulse(0.35, over: 1.2s) } // and shiver when you move the mouse
```

## Why it is not a video wallpaper

- **Computed, not decoded.** A scene becomes one fragment shader, so it costs the same at 1080p and
  at 4K, never letterboxes, never repeats a 10-second loop, and pauses when nothing happens.
- **Reactive to 42 signals.** Everything from `cpu.load` and `audio.beat` to `weather.soon`,
  `moon.phase` and `pointer.speed`, all normalised to `0..1`, so one threshold vocabulary works
  everywhere and a scene written once behaves the same on every machine.
- **A language, not a config file.** Layers, palettes, `let` bindings and rules with easings — a
  scene is a small program that says what should move and when.
- **Still by default.** Anything not driven by a rule is baked into the shader. A wallpaper that
  reacts to nothing is one draw call.
- **Physics where physics belongs.** Two layers (`frond`, `surface`) are solved in Rust, once per
  tick — a bed of stems that feels the air and a water height field — and handed to the shader as
  two small textures. Pure functions: a minute of storm replays in a test.

## The pipeline

```mermaid
flowchart LR
    scene["scene.ond"] -->|ondine build| shader["shader.frag + scene.qsb"]
    scene -->|ondine build| manifest["manifest.json"]

    subgraph daemon["ondined, one tick at a time"]
        sources["/proc, /sys, cava, KWin, clock, weather"]
        signals["ondine-signals<br/>42 values, 0..1"]
        rules["ondine-vm<br/>triggers, envelopes"]
        physics["ondine-physics<br/>frond + surface"]
        frame["one frame<br/>6 channels, sky, 2 fields"]
        sources --> signals
        signals --> rules
        signals --> physics
        rules --> frame
        physics --> frame
    end

    frame -->|unix socket or HTTP| bridge["org.ondine.bridge<br/>Qt QML module"]
    shader --> host
    manifest --> host
    bridge --> host["Host.qml"]
    host --> effect["ShaderEffect"]
    effect --> screen["the desktop"]
```

`ondine` compiles, `ondined` samples and runs the rules, the wallpaper package draws. The three
never share a process, and the host never learns what a scene looks like: it binds six floats and
two optional textures.

## Install on Arch and CachyOS

```sh
git clone https://github.com/YoannDev90/Ondine.git
cd Ondine/packaging && makepkg -si

systemctl --user enable --now ondined     # the signal daemon
ondine scenes install                     # build the shipped scenes, with thumbnails
ondine install-kwin                       # then enable "Ondine focus" in KWin Scripts
```

Then right click the desktop, *Configure Desktop and Wallpaper*, and pick **Ondine** in the
**Type** list. If it is missing, `ondine doctor` says which piece is not installed; Plasma reads
the wallpaper list once per process, so restart the shell after installing it.

`makepkg` packages the checkout it sits in, so commit before building and rebuild after a change.
Updating is one command:

```sh
ondine update                  # pull, rebuild, reinstall, restart the daemon and the shell
ondine update --dry-run        # print the steps instead
```

## Quick start

```sh
ondine presets                        # the building blocks, by kind
ondine combine --recipe nebula        # write a scene from pieces, and print where
ondine combine --recipe frost --lines rain --mood pulse --activate
ondine activate cachy                 # or switch to a shipped scene
ondine preview cachy --to mp4         # render it offscreen before you commit to it
```

`ondine activate` writes to `${XDG_DATA_HOME:-~/.local/share}/ondine`, builds the scene there and
repoints `current` at it. The wallpaper repaints on the next generation and `ondined` re-reads the
rules within a second: switching scenes restarts nothing.

## What ships

Eighty building blocks — ten bundles of bars, nine line fields, eight skies, five ripples, four
caustics, four smokes, four crystals, four oceans, four auroras, five moons, four precipitations,
four ridges, four bolts and eleven palettes — plus ten moods that decide what the scene listens to
(`pulse`, `sky`, `storm`, `listener`, `focus`…). Every piece mixes with every other, and every
layer is optional, so a scene can be all water, or all frost, or nothing but a ring of arcs.

Eighty-five scenes are in `scenes/`, including twenty written by hand around the two solved layers
(`meadow`, `kelp`, `shorebreak`, `puddle`, `nightgarden`, `driftwood`…), because a scene that
simulates something has to agree with the solver on a grid, and the recipes only speak in palettes
and moods.

## The language

A scene block declares the fixed part — background, palette, centre — and the layers; `let` binds
an expression over signals; rules fire on a threshold, on a clock, or on a value the scene computed
itself.

```ond
scene "quiet" {
  background: #05070d
  palette: [ #eafff8, #9dffd4, #46e9b4, #16b9af, #1c5fa8, #101b30 ]
  center: (0.5, 0.45)

  filaments as f {
    count: 24
    scale: 1.4
    warp: 0.3
    width: 0.010
    opacity: 0.14
    color: palette[0.45]
  }
}

let storm = weather.rain * 0.7 + weather.gust * 0.3

on storm > 0.35 { f.pulse(0.5, over: 4s, ease: out_cubic) }
on audio.bass > 0.55 { f.lean(0.2, over: 1s) }
every 40s { f.glow(0.1, over: 8s) }
```

Actions push an envelope into one channel of one layer — `pulse`, `tighten`, `glow`, `tint`,
`lean`, `hold`, `release` — with an easing and a duration, so a spike has a shape and a busy
machine cannot pile a channel up. [docs/language.md](docs/language.md) has every key, parameter,
default and range, the preset catalogue, folds (`mirror`, `tile`, `kaleidoscope`, `polar`) and the
finish block.

## Signals

Forty-two values, all `0..1`, printed by `ondine signals` and documented one by one in
[docs/signals.md](docs/signals.md).

| Family | Examples |
| --- | --- |
| the machine | `cpu.load`, `cpu.temp`, `ram.used`, `disk.used`, `gpu.load`, `net.rx` |
| the session | `battery.level`, `power.saving`, `idle.seconds`, `screen.locked`, `media.playing`, `focus.changed` |
| sound | `audio.volume`, `audio.level`, `audio.bass`, `audio.mids`, `audio.highs`, `audio.beat` (from `cava`) |
| the pointer | `pointer.x`, `pointer.y`, `pointer.speed`, `pointer.active` |
| the sky | `sun.height`, `sun.azimuth`, `sun.phase`, `moon.phase`, `moon.height`, `time.day`, `time.season` |
| the weather | `weather.wind`, `weather.gust`, `weather.cloud`, `weather.rain`, `weather.snow`, `weather.soon`, `weather.temp`, … |

The sun comes from the clock and one file, so it needs no network:

```sh
printf 'latitude = 48.85\nlongitude = 2.35\n' > "${XDG_CONFIG_HOME:-$HOME/.config}/ondine/ambience.conf"
```

The weather needs a feed, and Ondine opens no sockets of its own: `scripts/fetch-weather.sh` asks
[Open-Meteo](https://open-meteo.com) — no key, no account — and writes a cache file that a systemd
timer keeps fresh. A source that cannot be read stays at `0`, so a desktop without a battery simply
never fires `battery.charging`.

## Commands

| Command | What it does |
| --- | --- |
| `ondine build <scene> [--out DIR] [--generation N]` | compile one scene to GLSL and QSB, write `manifest.json` |
| `ondine activate <scene> [--name N] [--no-preview]` | build into the data dir and repoint `current` at it |
| `ondine presets [--kind K] [--json]` | list the ready-made pieces a scene can be built from |
| `ondine combine [--recipe R] [--bars B] [--lines L] [--sky S] [--palette P] [--mood M] …` | write a scene out of those pieces |
| `ondine scenes [install \| preview]` | list, install or re-render the scenes the wallpaper selector offers |
| `ondine signals [--watch] [--json] [--interval MS]` | print what the daemon feeds a scene |
| `ondine preview <scene> [--frames N] [--fps N] [--size WxH] [--to mp4]` | render frames offscreen |
| `ondine doctor` | check the plugin, the QML module, the KWin script, the scene and the daemon |
| `ondine update [--dry-run] [--branch N]` | pull, rebuild and reinstall from the checkout |
| `ondined` | sample signals, run the rules, stream channels over `$XDG_RUNTIME_DIR/ondine.sock` |

## Inside the repository

| Path | What lives there |
| --- | --- |
| `crates/ondine-lang` | lexer, parser, checker, GLSL and QML codegen, presets and recipes |
| `crates/ondine-vm` | the rule engine: triggers, envelopes, easings, the six channels |
| `crates/ondine-physics` | the two solved layers: a bed of stems and a water surface |
| `crates/ondine-proto` | the frame format on the socket and the HTTP state endpoint |
| `crates/ondine-signals` | the 42 samplers over `/proc`, `/sys`, `statvfs`, `cava`, `wpctl`, KWin and the clock |
| `crates/ondine-cli`, `crates/ondined` | the two binaries: compiler and daemon |
| `qml/host/Host.qml` | the renderer shared by the wallpaper and the preview |
| `plasma/org.ondine.wallpaper` | the Plasma 6 wallpaper package and its settings page |
| `editors/` | tree-sitter grammar, VS Code and Zed extensions for `ond` |
| `scenes/`, `site/`, `scripts/`, `tests/` | the shipped scenes, the docs site, the helper scripts and the extra suites |

## Build and test from source

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release                                # ondine, ondined
cmake -S . -B build-cpp && cmake --build build-cpp   # org.ondine.bridge QML module
./scripts/test-all.sh                                # every suite
```

Requirements: Rust 1.80+, Qt 6.4+ with `qsb` (`qt6-shadertools`), CMake 3.21+, and Kirigami for the
settings page (`qml6-module-org-kde-kirigami` on Debian, `kirigami` on Arch). Optional: `ffmpeg` for
preview clips, `xvfb-run` to render without a display. A suite whose tools are missing skips and
prints the package to install, so a bare machine still runs the rest. CI runs the same script in an
Arch container after `cargo fmt --check` and `cargo clippy -- -D warnings`
([.github/workflows/ci.yml](.github/workflows/ci.yml)).

## Documentation

| Document | What it answers |
| --- | --- |
| [docs/language.md](docs/language.md) | every key, layer, parameter and default a scene may use; rules, `let`, `every`; folds and finish; the preset catalogue |
| [docs/signals.md](docs/signals.md) | the 42 signals: range, source, how often they move, what they need, and recipes that use them |
| [docs/running.md](docs/running.md) | commands, configuration files, transports, the HTTP API, the Plasma package, troubleshooting |
| [docs/architecture.md](docs/architecture.md) | how a scene becomes pixels: compiler, codegen, the daemon, the two solved fields, the wire format |
| [editors/README.md](editors/README.md) | syntax highlighting for `ond` in VS Code and Zed |
| [docs/gallery/](docs/gallery/README.md) | one render per preset scene, and the notes behind the reference artwork |

The same files are published at [YoannDev90.github.io/Ondine](https://YoannDev90.github.io/Ondine/)
with navigation and highlighting; `site/` only renders them. The
[wiki](https://github.com/YoannDev90/Ondine/wiki) covers a map of the repository and what to put in
a bug report.

## Status and limits

Phase 1 works end to end on Linux: a scene compiles to GLSL and QSB, the daemon streams channels
over a Unix socket (or over HTTP, for a browser or a fallback), and the Plasma 6 package draws it
offscreen and on the desktop.

- Linux only: the host uses a Unix socket and Plasma 6 APIs.
- No text layers yet, so a logo has to be baked into a scene that draws it.
- `frond` and `surface` are the only simulated layers; the sea is drawn as crests on a plane, which
  reads as water at night and less so at noon.
- One strand family per scene, alongside the optional filaments, stars, ripple, caustic, smoke,
  crystal, ocean, aurora, precipitation, ridge, bolt, frond and surface layers.

## Licence

MIT. The text is in [LICENSE](LICENSE): use it, change it, sell it, keep the copyright line.
