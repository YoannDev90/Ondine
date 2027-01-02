# Ondine documentation

Ondine is a live wallpaper for KDE Plasma 6 that is **written, not recorded**. A
scene is a small text file: a list of natural phenomena — grass, water, rain,
hills, an aurora, the moon — plus a few rules that say how the machine's state
moves them. `ondine build` compiles that text into a fragment shader; a daemon
reads the machine and streams six channel values sixty times a second; the
wallpaper draws the result.

There is no video decoding anywhere in the project. A scene is computed on the
GPU from its parameters and from the channels, so it never loops, never
letterboxes, and reacts to anything that can be measured.

## Quick start

```sh
# Build the compiler and the daemon.
cargo build --release

# Check a scene, then render it offscreen to look at it.
./target/release/ondine check scenes/meadow.ond
./target/release/ondine preview scenes/meadow.ond --frames 60 --to mp4

# Install the wallpaper package, then pick Ondine in System Settings.
cd packaging && makepkg -si
```

The Plasma wallpaper follows whatever `ondine activate` published last:

```sh
./target/release/ondine activate scenes/marsh.ond
```

## Where to read next

| Document | What it answers |
| --- | --- |
| [language.md](language.md) | every key, layer, parameter and default a scene may use; rules, `let`, `every`; folds and finish; the preset catalogue |
| [signals.md](signals.md) | the 42 signals: range, source, how often they move, what they need to work, and recipes that use them |
| [running.md](running.md) | commands, configuration files, transports, the HTTP API, the Plasma package, troubleshooting |
| [architecture.md](architecture.md) | how a scene becomes pixels: compiler, codegen, the daemon, the two solved fields, the wire format |
| [gallery/README.md](gallery/README.md) | one render per preset scene, the reference artwork, and the notes behind both |

## The five words the rest of the docs use

| Word | Meaning |
| --- | --- |
| **scene** | one `.ond` file: a `scene { … }` block, optional `let` bindings, and rules |
| **layer** | one phenomenon inside the scene block: `strands`, `filaments`, `stars`, `ripple`, `caustic`, `smoke`, `crystal`, `ocean`, `aurora`, `moon`, `precip`, `ridge`, `bolt`, `frond`, `surface` |
| **signal** | one number the daemon reads from the machine, always `0..1` (`cpu.load`, `weather.rain`, `pointer.speed`, …) |
| **channel** | one of the six values a scene's rules steer: `energy`, `reach`, `phase`, `spread`, `tint`, `glow` |
| **field** | a texture the daemon *solves* rather than draws: the stems of `frond`, the water of `surface` |

## A complete scene

```ond
scene "pond" {
  background: #05080c
  palette: [ #04121a, #7fe3ff, #e9fbff ]
  center: (0.5, 0.62)

  stars as st {
    count: 260
    size: 1.2
    color: palette[2]
  }

  surface as w {
    level: 0.30
    depth: 0.36
    crest: 0.7
    color: palette[0]
  }

  ridge as g {
    layers: 3
    height: 0.22
    haze: 0.6
    color: palette[0]
  }

  moon as m {
    x: 0.72
    y: live
    phase: live
    halo: 0.5
    color: palette[2]
  }
}

let storm = weather.rain * 0.7 + weather.gust * 0.3

on storm > 0.35 { w.pulse(0.5, over: 4s, ease: out_cubic) }
on weather.rain > 0.6 { st.glow(0.15, over: 2s) }
on audio.bass > 0.55 { w.lean(0.2, over: 1s) }
every 40s { m.glow(0.1, over: 8s) }
```

That is the whole language: a scene block of layers, `let` bindings that combine
signals, and rules that fire on a threshold, on a clock, or on a value the scene
computed itself.
