# Ondine

[![CI](https://github.com/YoannDev90/Ondine/actions/workflows/ci.yml/badge.svg)](https://github.com/YoannDev90/Ondine/actions/workflows/ci.yml) [![docs](https://github.com/YoannDev90/Ondine/actions/workflows/pages.yml/badge.svg)](https://YoannDev90.github.io/Ondine/) [![licence](https://img.shields.io/github/license/YoannDev90/Ondine)](LICENSE)

A scriptable, reactive wallpaper engine for KDE Plasma 6. You describe a scene in a small
language, a daemon watches the machine, and the wallpaper moves with it. No video files: the
wallpaper is generated live by a shader, so it reacts to signals instead of looping.

```ond
scene "cachy" {
  background: #05070d
  palette: [ #eafff8, #9dffd4, #46e9b4, #16b9af, #1c5fa8, #101b30 ]
  center: (0.60, 0.50)

  filaments as f {                 // thin lines, level sets of a drifting field
    count: 30
    scale: 1.1
    warp: 0.45
    drift: 0.020
    width: 0.012
    opacity: 0.16
    color: palette[0.30]
    dust: 0
  }

  strands 64 as s {                // the central motif, and it is optional
    radius: -0.36 + i * 0.0115     // ring position, from -1 to 1
    sweep:  1.62 + noise(i) * 0.26 // how far each arc wraps
    reach:  0.16 + random(i) * 0.56 // length of the straight part
    width:  0.0030
    color:  palette[clamp(0.06 + i / 70, 0, 1)]
    dot:    1
  }
}

on cpu.load > 0.55 { f.pulse(0.45, over: 3s) }
on pointer.speed > 0.25 { f.pulse(0.35, over: 1.2s) }
```

A scene can also be the luminous layers alone: leave the `strands` family out, or pass
`--bars none` to `ondine combine`, and the wallpaper has no central motif at all. Two more layers
paint water rather than ink, `ripple` for drops spreading on a surface and `caustic` for the light
web under it:

```ond
caustic as c {                   // the pool floor: bright folds, no rings
  scale: 6
  refract: 0.85
  sharpness: 2
  color: palette[0.45]
  body: 0.3
}

ripple as r {                    // the surface: fronts crossing each other
  sources: 5
  reach: 1.35
  waves: 8
  refract: 0.4
  color: palette[0.2]
}

on cpu.load > 0.65 { r.pulse(0.7, over: 2s) }   // a stone hits the water
on net.rx   > 0.30 { c.pulse(0.4, over: 1.5s) } // and the light shifts
```

## Documentation

The same documents are published as a site at
[docs site](https://YoannDev90.github.io/Ondine/): same files, with navigation, a
table of contents and `ond` highlighting. They live in `docs/` and stay readable on GitHub;
`site/` only renders them.

| Document | What it covers |
| --- | --- |
| [docs/language.md](docs/language.md) | the whole language: every layer, parameter, default and range; folds, finish, `let`, rules, actions, easings; the preset catalogue |
| [docs/signals.md](docs/signals.md) | all 42 signals: scale, source, what each one needs to work, and thresholds that read well |
| [docs/running.md](docs/running.md) | commands, configuration files, transports, the HTTP API, the Plasma package, troubleshooting |
| [docs/architecture.md](docs/architecture.md) | how a scene becomes pixels: compiler, daemon, solver, wire format, host |
| [editors/README.md](editors/README.md) | syntax highlighting for `ond`: the tree-sitter grammar, the VS Code and Zed extensions, and what each word colours as |

The [wiki](https://github.com/YoannDev90/Ondine/wiki) covers what those documents do not: a map of
the repository and what a change in each crate drags along, and what to put in a bug report. It
points at the documents rather than copying them.

## Status

Phase 1: the pipeline works end to end on Linux — a scene compiles to GLSL and QSB, the daemon
streams channels over a Unix socket, and a Plasma 6 wallpaper package renders it offscreen and
on the desktop.

Forty-two signals are wired today, all normalised to `0..1` so one threshold vocabulary works
everywhere: the machine, the session, sound, the pointer, the sky and the weather.
`ondine signals` prints them, `ondine signals --watch` refreshes them, and
[docs/signals.md](docs/signals.md) documents every one with its scale, its source and what it
needs to work.

## Install on Arch and CachyOS

```sh
git clone https://github.com/YoannDev90/Ondine.git
cd Ondine/packaging && makepkg -si

systemctl --user enable --now ondined     # start the signal daemon
ondine scenes install                     # build the shipped scenes, with thumbnails
ondine install-kwin                       # then enable "Ondine focus" in KWin Scripts
```

`makepkg` packages the checkout it sits in, so commit first and re-run it after a change. The
package version follows the commit (`0.1.0.r12.g7b60cf7`), so a pull always produces a new build;
without that, `makepkg -si` finds the previous package file and reinstalls it. Force a rebuild with
`makepkg -f -si` if you ever need to. It builds `--locked` from `Cargo.lock` and needs the network
the first time for crates. Scenes land in `/usr/share/ondine/scenes`, so `ondine activate cachy`
works from anywhere.

Then: right click the desktop, *Configure Desktop and Wallpaper*, open the **Type** list and pick
**Ondine**.

If it is not in that list, run `ondine doctor` (or `kpackagetool6 --type Plasma/Wallpaper --list`)
and restart the shell, which reads the wallpaper list once per process:

```sh
systemctl --user restart plasma-plasmashell
kcmshell6 kcm_wallpaper                  # the same page, without the right click
kpackagetool6 --type Plasma/Wallpaper --install ./plasma/org.ondine.wallpaper
```

The last line installs the plugin for your user only, which is also the quickest way to tell a
packaging problem from a Plasma one — but it writes to
`~/.local/share/plasma/wallpapers/org.ondine.wallpaper`, and Plasma reads the first package it
finds, so that copy shadows `/usr/share` and keeps showing the page of the day it was installed.
Delete it once you are done debugging (`ondine doctor` says when one is in the way):

```sh
rm -rf ~/.local/share/plasma/wallpapers/org.ondine.wallpaper
kquitapp6 systemsettings && systemsettings &   # the page is loaded by System Settings
```

`ondine activate` writes to `${XDG_DATA_HOME:-~/.local/share}/ondine`:

```
ondine/
  scenes/cachy/build/     compiled artifacts and manifest.json
  scenes/cachy/scene.ond  the source, which ondined runs
  current -> scenes/cachy
```

The wallpaper reads `current/build/manifest.json` and `ondined` reads `current/scene.ond`, so
`ondine activate` switches scene in both without restarting anything: the wallpaper repaints on
the next generation and the daemon re-reads the rules within a second. A daemon started with no
`--scene` and no config runs whatever `activate` last published, which is what a fresh install
does.

## Updating

The package is built from the checkout, so an update is a pull and a rebuild, plus a few steps
that are easy to forget. One command does all of them:

```sh
ondine update                  # from anywhere, once the package is installed
./scripts/update.sh            # the same thing from inside the checkout
ondine update --dry-run        # print the steps instead of running them
```

It sets local edits aside (`makepkg` packages commits, not the working tree), pulls, runs
`makepkg -f -si`, restarts `ondined`, rebuilds the scenes with their thumbnails, reinstalls the
KWin script and restarts plasmashell. `-f` matters: without it `makepkg` reinstalls the package
file of the previous build whenever the version did not change, which is how an old binary
survives a pull.

`ondine update` looks for the clone at `$ONDINE_CHECKOUT`, `~/Ondine`, `~/ondine`,
`~/.local/share/ondine/checkout` and the working directory, and prints what it looked at when it
finds nothing.

Two things no script can do for you:

- **KWin keeps the script it loaded in memory.** After an update that touches `plasma/kwin`, open
  *System Settings → Window Management → KWin Scripts* and toggle **Ondine focus** off and on.
- A running plasmashell may still hold the previous wallpaper package. `ondine update` restarts
  it, but if the gallery looks stale, do it once by hand.

Afterwards, `ondine signals` should print 17 lines and `ondine scenes` the forty-two scenes, each
with its thumbnail.

## Build and test from source

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release                       # ondine, ondined
cmake -S . -B build-cpp && cmake --build build-cpp   # org.ondine.bridge QML module
./scripts/test-all.sh                       # every suite
```

CI runs that same script in an Arch container with the Qt and Kirigami the
package targets, after `cargo fmt --check` and `cargo clippy -- -D warnings`
([.github/workflows/ci.yml](.github/workflows/ci.yml)). A suite that needs `qsb`,
the QML module or Kirigami skips when they are absent and prints which package to
install, so a machine without them still tests everything else.

Requirements: Rust 1.80+, Qt 6.4+ with `qsb` (`qt6-shadertools`), CMake 3.21+, and Kirigami for
the config page (`qml6-module-org-kde-kirigami` on Debian, `kirigami` on Arch). When a
distribution does not ship the `qml` tool, the runner built from `tools/qmlrun` is used
instead (`QML=/path/to/qmlrun` overrides it). Without Kirigami the config page test reports
`CONFIG_FAIL the page did not load` and exits, so the suite never stalls on it. Optional:
`ffmpeg` to encode preview clips, `xvfb-run` to render previews without a display.

## Commands

| Command | What it does |
| --- | --- |
| `ondine build <scene> [--out DIR] [--generation N]` | compile one scene to GLSL and QSB, write `manifest.json` |
| `ondine activate <scene> [--name N] [--no-preview]` | build into the data dir and repoint `current` at it |
| `ondine presets [--kind K] [--json]` | list the ready-made pieces a scene can be built from |
| `ondine combine [--recipe R] [--bars B] [--lines L] [--sky S] [--ripple R2] [--caustic C] [--smoke S2] [--crystal C2] [--ocean O2] [--aurora A2] [--moon N] [--precip P2] [--ridge G2] [--bolt B2] [--palette P] [--mood M] [--name N] [--out FILE] [--activate]` | write a scene out of those pieces |
| `ondine scenes [install \| preview]` | list, install or re-render the scenes the wallpaper selector offers |
| `ondine signals [--watch] [--json] [--interval MS]` | print what the daemon feeds a scene |
| `ondine preview <scene> [--frames N] [--fps N] [--size WxH] [--out DIR] [--to mp4]` | render frames offscreen, optionally an MP4 |
| `ondine doctor` | check the wallpaper plugin, the QML module, the KWin script, the scene and the daemon |
| `ondine update [--dry-run] [--branch N]` | pull, rebuild and reinstall from the checkout |
| `ondined` | sample signals, run the rules, stream channels over `$XDG_RUNTIME_DIR/ondine.sock` |

## Presets, and a wallpaper you can see before choosing it

Hand-writing a scene is the point, but starting from one is nicer. Ninety pieces ship as
building blocks — ten bundles of bars, nine line fields, eight skies, five ripples, four caustics,
four smokes, four crystals, four oceans, four auroras, five moons, four precipitations, four ridges,
four bolts, eleven palettes and ten moods — and sixty-five scenes are already composed from them. Every piece
mixes with every other, and the layers are all optional, so the central motif can be left out
entirely, and a scene can be nothing but water, or nothing but frost.

```sh
ondine presets                    # every piece, by kind
ondine presets --kind sky         # just the skies
ondine combine --recipe nebula    # write that scene out and print where
ondine combine --recipe frost --lines rain --mood pulse --activate
```

| Scene | Bars | Lines | Sky | Ripple | Caustic | Smoke | Crystal | Ocean | Aurora | Precip | Ridge | Bolt | Palette | Mood | Looks like |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `cachy` | cachy | topo | dust | — | — | — | — | — | mint | live | the reference artwork: fixed bars, drifting lines, blinking stars |
| `caustic` | — | — | sparse | pond | shoal | — | — | — | ember | calm | light folding on the bottom of a hot spring, drops falling in |
| `nebula` | halo | vein | nebula | — | — | — | — | — | aurora | night | a thin ring in thick stars, green fading to violet |
| `emberfall` | blades | rain | spark | — | — | — | — | — | ember | pulse | long blades in the rain, sparks coming off them |
| `tide` | rings | topo | sparse | — | — | — | — | — | aurora | live | rings and contour lines, the calmest live scene |
| `frost` | summit | silk | dust | — | — | — | — | — | ice | calm | a crown of arcs over silk, almost still |
| `moss` | cachy | vein | sparse | — | — | — | — | — | mint | night | the reference bundle with veins instead of contour lines |
| `signal` | blades | rain | dust | — | — | — | — | — | aurora | pulse | blades and rain that react to everything |
| `dusk` | fan | silk | nebula | — | — | — | — | — | ember | night | a fan of arcs over ember colours, very quiet |
| `glacier` | summit | topo | spark | — | — | — | — | — | ice | live | arcs above contour lines, sparks overhead |
| `polaris` | summit | still | beacon | — | — | — | — | — | abyss | night | a still crown over deep water, a few stars you can name |
| `sakura` | — | silk | ash | — | — | — | — | — | sakura | calm | no motif at all: fine silk over ash-pink dust |
| `dunes` | ladder | topo | sparse | — | — | — | — | — | dune | calm | parallel bars like ridges, warm contour lines behind |
| `sunspot` | corona | river | spark | — | — | — | — | — | ember | storm | a tight corona in a river of light, the loudest scene |
| `graphite` | spokes | grid | ash | — | — | — | — | — | mono | work | a grey burst over a ruled sheet, only the machine moves it |
| `venom` | comet | web | embers | — | — | — | — | — | poison | pulse | acid comets crossing a web, embers blinking out |
| `orchid` | — | contour | haze | — | — | — | — | — | sakura | listener | wide soft bands and no motif, it answers to music |
| `midnight` | halo | vein | nebula | — | — | — | — | — | royal | night | a violet halo around the centre, gold in the stars |
| `desert` | fan | contour | dust | — | — | — | — | — | dune | idle | a fan opening on sand, contour lines crawling |
| `circuit` | ladder | grid | ash | — | — | — | — | — | abyss | focus | a ladder over a fine grid, it follows the pointer |
| `halcyon` | halo | silk | beacon | — | — | — | — | — | ice | calm | a thin ring over silk, big stars, nothing in a hurry |
| `solar` | corona | still | spark | — | — | — | — | — | ember | live | a corona with fixed lines, sparks coming off it |
| `monsoon` | — | rain | haze | — | — | — | — | — | ice | storm | rain and haze, no motif, everything reacts at once |
| `reef` | fan | river | embers | — | — | — | — | — | coral | listener | a fan under wandering lines, embers in coral light |
| `prism` | blades | grid | spark | — | — | — | — | — | royal | live | blades over a grid in violet and gold |
| `zen` | — | still | sparse | — | — | — | — | — | mono | idle | a few thick lines and a few stars, almost frozen |
| `bloom` | rings | contour | ash | — | — | — | — | — | sakura | calm | concentric rings with wide pink bands between them |
| `harbor` | ladder | rain | dust | — | — | — | — | — | abyss | work | a ladder in the rain, dust behind, tied to the machine |
| `furnace` | comet | rain | embers | — | — | — | — | — | ember | storm | comets through rain, embers blinking, nothing calm |
| `vellum` | — | silk | dust | — | — | — | — | — | dune | idle | silk on sand, no motif, the quietest of the lot |
| `strobe` | blades | web | spark | — | — | — | — | — | poison | pulse | blades in a web of acid green, sparks everywhere |
| `quiet` | summit | still | sparse | — | — | — | — | — | — | — | — | — | mono | idle | a short crown, thick fixed lines, very few stars |
| `barometer` | — | contour | sparse | — | — | — | — | — | veil | drizzle | hills | — | ice | sky | the sky as the machine finds it: sun, wind, cloud and rain |
| `front` | — | contour | sparse | — | — | — | — | — | solar | downpour | alpine | storm | abyss | sky | the storm the forecast promised, arriving before the rain does |
| `northern` | — | still | dust | — | — | — | — | — | veil | — | hills | — | aurora | night | green curtains over black hills, stars behind |
| `solarwind` | — | still | sparse | — | — | — | — | — | drift | — | alpine | — | royal | storm | a storm of curtains, high and fast, violet at the edges |
| `squall` | — | — | — | — | — | — | — | — | — | downpour | alpine | distant | abyss | storm | rain driven sideways over a range, one flash far off |
| `drizzle` | — | — | — | — | — | — | — | — | — | drizzle | hills | — | ice | calm | fine rain on a soft horizon, nothing else moves |
| `firstsnow` | — | — | — | — | — | — | — | — | — | snowfall | dunes | — | ice | night | round flakes over dunes, the light going blue |
| `thunderhead` | — | — | — | — | — | — | — | deep | — | downpour | — | storm | mono | storm | close lightning over open water, rain on top |
| `cinder` | — | — | — | — | — | haze | — | — | — | ash | cliff | — | mono | idle | grey flakes drifting across a cliff, no weather left |
| `gloaming` | — | — | sparse | — | — | — | — | — | quiet | — | dunes | — | ember | night | two quiet curtains and warm hills under the last light |
| `strike` | — | — | — | — | — | — | — | — | — | — | cliff | tick | poison | work | one thin strike for every pulse: the machine, drawn as lightning |
| `droplet` | — | — | sparse | pond | — | — | — | — | abyss | calm | small drops on still water, nothing else in the frame |
| `interference` | — | — | dust | crossing | — | — | — | — | royal | live | nine sets of fronts cutting through each other |
| `wellspring` | — | — | — | swell | mesh | — | — | — | aurora | storm | a coarse light web with one swell running through it |
| `tidepool` | — | — | dust | drizzle | pool | — | — | — | dune | night | steady drizzle over a shallow pool, dust in the water |
| `sonar` | — | — | sparse | ping | — | — | — | — | poison | focus | one source, clean rings, the pointer sends more |
| `mercury` | — | — | — | — | mesh | — | — | — | mono | work | slow liquid metal, coarse folds and no colour at all |
| `deluge` | — | rain | ash | drizzle | underice | — | — | — | ice | storm | falling rain over a pond under ice, everything at once |
| `wake` | — | — | — | swell | pool | — | — | — | sakura | calm | one long swell crossing a lit pool, warm and calm |
| `lagoon` | — | silk | beacon | pond | pool | — | — | — | mint | listener | silk drifting over a lit pool, drops keeping time with the sound |
| `vortex` | — | — | embers | crossing | shoal | — | — | — | coral | pulse | colliding fronts over a woven web, the loudest of the lot |
| `fathom` | — | — | dust | — | — | — | — | calm | abyss | calm | a calm sea under a dusting of stars |
| `open-sea` | — | — | ash | — | — | — | — | swell | ice | storm | long crests and a sky of falling ash |
| `sun-path` | — | — | beacon | — | — | — | — | glitter | coral | listener | choppy water under a path of light |
| `trench` | — | — | sparse | — | — | — | — | deep | abyss | night | open water and almost no light |
| `plume` | — | silk | — | — | — | plume | — | — | dune | work | a column of smoke folding over silk |
| `fog` | — | — | haze | — | — | haze | — | — | mono | idle | thin veils, everything softened |
| `smoulder` | corona | — | — | — | — | billow | — | — | ember | storm | thick clouds lit from below |
| `ashfall` | — | — | embers | — | — | ash | — | — | abyss | night | grain rising through the dark |
| `rime` | — | — | spark | — | — | — | frost | — | ice | calm | frost drawn on the glass |
| `shatter` | — | web | — | — | — | — | shard | — | aurora | pulse | wide facets, bright seams |
| `drought` | summit | — | — | — | — | — | crack | — | dune | focus | dry seams and no fill at all |
| `stained` | — | — | nebula | — | — | — | vitrail | — | royal | live | one colour per pane, lit from behind |

`ondine combine` writes the same `.ond` text you would write by hand, comments included: there is
no hidden layer, `ondine check` accepts the result, and editing it afterwards is expected.
`scripts/refresh-scenes.sh` regenerates `scenes/*.ond` from the recipes, and a test fails if a
shipped scene and its recipe ever disagree.

The wallpaper selector shows the same set as a gallery, so a scene can be judged by its picture
instead of its name:

```sh
ondine scenes install             # build the forty-two shipped scenes, thumbnails included
```

That writes `${XDG_DATA_HOME:-~/.local/share}/ondine/scenes/<name>`, each with a `preview.png`
rendered offscreen from the scene itself. *Configure Desktop and Wallpaper* then shows one tile
per scene, the one `ondined` evaluates marked with a check. Picking a tile changes the scene that
screen shows; `ondine activate <name>` makes the choice global, daemon included. Any scene you
activate afterwards gets a thumbnail too, and `ondine scenes preview <name>` re-renders one after
an edit.

Thumbnails are rendered by the Qt 6 `qml` runtime. Where Qt 5 is also installed — Arch and Debian
put both on `PATH` — the Qt 5 `qml` is skipped in favour of `qml6`, `/usr/lib/qt6/bin/qml` or the
bundled `qmlrun`, because Qt 5 rejects the versionless imports a scene needs. `ondine doctor`
prints which runtime it found, `$QML` picks one by hand, and a scene whose thumbnail cannot be
rendered still installs: the selector draws a name-only tile and the reason is printed once.

`ondine activate` takes a name or a path: a bare name is looked up in the sources this build knows
about, then in the installed scenes, so `ondine activate cachy` and
`ondine activate /usr/share/ondine/scenes/cachy.ond` both work. Only one scene runs at a time —
`current` is a single symlink — so to watch them all in turn:

```sh
ondine scenes | cut -d' ' -f1 | while read -r name; do
    ondine activate "$name" --no-preview
    sleep 8
done
```

## The language

A scene file is one `scene` block followed by rules.

Scene keys:

| Key | Meaning |
| --- | --- |
| `background` | colour behind everything, `#rrggbb` |
| `palette` | list of colours; scenes index it. `follows <value>` slides the whole ramp with a live value |
| `center` | `(x, y)` in 0..1, where the arcs bend |
| `strands <n> as <alias> { ... }` | a family of `n` strokes |
| `filaments as <alias> { ... }` | the thin flowing lines drawn behind the strokes |
| `stars as <alias> { ... }` | the small blinking dots of the ground |
| `ripple as <alias> { ... }` | drops spreading on a water surface |
| `caustic as <alias> { ... }` | the light web a moving surface throws on a pool floor |
| `smoke as <alias> { ... }` | a drifting volume that veils what is behind it |
| `crystal as <alias> { ... }` | jittered cells with their boundaries lit |
| `ocean as <alias> { ... }` | a sea in perspective, with a path of light |
| `aurora as <alias> { ... }` | curtains of light hanging from the top of the sky |
| `moon as <alias> { ... }` | a disc whose lit limb follows the phase |
| `precip as <alias> { ... }` | rain or snow: one set of parameters, either weather |
| `ridge as <alias> { ... }` | layers of hills, each one paler than the one in front |
| `bolt as <alias> { ... }` | lightning, alive only while a rule drives it |
| `mirror: x` / `tile: 2` / `polar` / `kaleidoscope: 6` | folds applied to the whole frame |
| `finish { ... }` | bloom, vignette, grain and colour split over the finished picture |

Family parameters (all are expressions over `i`, from `0` to `n-1`):

| Parameter | Meaning |
| --- | --- |
| `radius` | ring radius, `-1`..`1` of the short side |
| `sweep` | radians of arc past the horizontal seam, `0`..`2π` |
| `reach` | length of the straight part, `0`..`1` |
| `width` | stroke width, in units of the short side |
| `color` | a colour from the palette |
| `dot` | `1` draws a dot at the outer tip |

Expressions: numbers, `i`, `noise(i)`, `random(i)`, `palette[k]`, `clamp(x, lo, hi)`, and the
usual arithmetic.

Filaments draw the hair-thin lines that flow across the whole surface. They are the level sets of
a noise field that drifts with time, so the lines braid and creep instead of sliding as one sheet.
There is no index, so every parameter is constant:

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 90 | lines across the surface; more means tighter spacing |
| `scale` | 2.6 | noise frequency, in screen heights |
| `warp` | 0.55 | how far the noise pushes the lines, in screen heights |
| `drift` | 0.02 | field speed, in screen heights per second |
| `width` | 0.02 | half thickness of a line, as a share of the gap between two lines |
| `opacity` | 0.5 | ink strength |
| `color` | white | a colour from the palette |
| `dust` | 0.35 | density of the specks over the layer, `0` disables them |

Stars are the small dots of the ground. They hold their place and blink; nothing moves them.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 420 | cells of the sky; about half of them get a star |
| `size` | 1.4 | radius in pixels at 1080p |
| `brightness` | 0.6 | ink strength |
| `twinkle` | 0.5 | depth of the blink, `0` freezes the sky |
| `color` | white | a colour from the palette |

A ripple is water: every source sends out rings that spread, thin out and fade, and where two
fronts meet they add up instead of one hiding the other. `sources` is how many stones are in the
water, each in its own cell of the frame, each with its own phase.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `sources` | 6 | drops in the water, 1 to 12 |
| `reach` | 1.3 | how far one train of fronts travels, in screen heights |
| `waves` | 9 | fronts per train; the spacing is `reach / waves` |
| `decay` | 1.2 | how fast a front dies with distance |
| `width` | 0.05 | half thickness of a front, in the gap between two of them |
| `opacity` | 0.5 | ink strength |
| `color` | pale blue | a colour from the palette |
| `body` | 0.2 | colour soaked into the water under the fronts |
| `refract` | 0.35 | how far the rings wobble away from a circle |

A caustic is the other half of the same water: a wave field bent through the surface, and the
bright curves are where the bending folds the light onto itself. It draws no rings at all, only
the folds, which is why it does not look like the contour lines of `filaments`.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 6 | density of the wave field across the frame |
| `speed` | 0.3 | how fast the field moves |
| `drift` | 0.05 | sideways crawl of the whole field, in screen heights per second |
| `refract` | 0.85 | how hard the surface bends the light; more means more folds |
| `sharpness` | 2 | thickness of a bright curve, in pixels of its own gradient |
| `opacity` | 0.55 | ink strength on the curves |
| `color` | pale cyan | a colour from the palette |
| `body` | 0.25 | colour of the water column itself |

Both are luminous bodies rather than ink: they sit under the stars and over the lines, and a rule
that names them drops one stone in the water (`pulse`) or brightens the whole web (`glow`).

Three more families cover the shapes the catalogue had none of: a volume, a set of facets, and a
perspective.

| Layer | Shape |
| --- | --- |
| `smoke` | plumes that fold as they travel, lit on their rim |
| `crystal` | jittered cells whose borders are lit: frost, shards, dry seams |
| `ocean` | water in perspective, crests tightening toward the horizon |
| `aurora` | curtains of light: a bright lower border, rays rising and fading out above it |
| `moon` | a sphere lit from one side, with the air around it glowing |
| `precip` | thin streaks of rain or soft round flakes, each falling from its own cell |
| `ridge` | folded noise silhouettes, hazed by distance |
| `bolt` | a kinked path down the sky, with a glow that outlives it |
| `frond` | stems the daemon solves: grass, reeds, kelp, drawn node by node |
| `surface` | a water line the daemon solves, with a crest that travels |

Smoke is advected along a flow built from two noise fields, which is what makes it fold over itself
instead of sliding across the frame. The rim catches the light and the flat middle does not.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 1.8 | noise frequency of the plume, in screen heights |
| `speed` | 0.08 | how fast the volume travels |
| `billow` | 0.9 | how far the flow curls the plume out of shape |
| `softness` | 0.28 | width of the edge between smoke and air |
| `density` | 0.46 | how much of the frame the plume covers |
| `opacity` | 0.55 | ink strength |
| `color` | pale blue | a colour from the palette |
| `body` | 0.55 | how strongly the volume veils what is behind it |

Crystal lights the border between two cells, which is the line where the two nearest seeds of a
jittered grid are as far from the pixel as each other, and shades each facet by its own seed.
Raise `scale` for frost and lower it for shards; raise `body` to fill the panes.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `scale` | 4.5 | cells across the short side, 1 to 24 |
| `warp` | 0.45 | how far the cell edges are pushed out of true |
| `edge` | 0.02 | half thickness of a lit border, in cell units |
| `facet` | 0.45 | brightness difference between neighbouring facets |
| `opacity` | 0.6 | ink strength |
| `color` | pale cyan | a colour from the palette |
| `body` | 0.35 | how much the facets fill rather than only their borders |

Ocean squeezes its crests together by dividing by the distance from the horizon, and puts a path of
light under `center`. The crests are shaded by their slope, so a face turned to the light throws a
spark and a face turned away goes dark.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `horizon` | 0.62 | where the sea meets the sky, 0.05 to 0.95 |
| `swell` | 0.16 | amplitude of the crests |
| `chop` | 9 | crests between the horizon and the viewer |
| `glitter` | 0.65 | strength of the path of light |
| `haze` | 0.45 | how much distance washes the sea out |
| `opacity` | 0.9 | ink strength |
| `color` | dark teal | a colour from the palette; the sea wants the dark end |
| `body` | 0.35 | light held deeper than the crests |

Moon is the sky's own light. The lit part is the limb a sphere of that phase would show: at 0
nothing is lit, at 0.5 the terminator is a straight line, at 1 the whole disc is. Everything outside
the limb stays transparent, so a crescent sits in the sky with no box around it, and the halo is the
air the disc lights up.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `x`, `y` | 0.24, 0.22 | centre of the disc, in fractions of the frame |
| `size` | 0.055 | radius, in fractions of the frame height |
| `phase` | 0.5 | 0 new, 0.5 half, 1 full, or `live` for tonight's real phase |
| `y` | 0.22 | or `live` to follow the moon's real height, rising and setting |
| `halo` | 0.45 | reach of the glow around the disc; 0 leaves the sky alone |
| `opacity` | 0.95 | strength of the disc |
| `color` | near-white | a colour from the palette |

The disc is drawn before the lightning, the hills, the weather and the stars, so rain and mountains
fall in front of it and the stars keep their place in the sky.

`phase: live` and `y: live` are the two values a scene does not have to guess: the daemon measures
the moon (`moon.phase`, `moon.height`) and sends them beside the six channels, so the disc wears
tonight's phase and stands where the moon actually is. Every other value in a layer is baked into
the shader, which is why `live` is a word of its own rather than a signal you can write anywhere.
`gloaming` uses it, so that scene looks different every night of the month.

### Folds

A fold rewrites the sampling coordinate before any layer reads it, so the whole picture repeats as
one piece instead of each layer drawing its own copy. Folds stack in the order they are written.

```ond
mirror: both        // one axis, or both
tile: 3             // the frame repeated in a grid
polar               // wrapped around the centre
kaleidoscope: 6     // mirrored wedges
```

### The finish

The finish is the last pass over the assembled picture. Every term is off unless the scene asks for
it, and every term is between 0 and 1.

```ond
finish {
  bloom:      0.20   // light bleeding off the highlights
  vignette:   0.24   // the corners falling away
  grain:      0.03   // film grain, which keeps gradients from banding
  aberration: 0.15   // a colour split at the frame edges
}
```

`aberration` reads the frame three times with a slight offset, one channel each, so it costs twice
as much as the rest of the finish put together. Leave it out unless the picture is still.

Rules react to signals, and to values the scene computes itself:

```ond
on <signal|let> [> value | < value] { <layer>.<action>(...) }
every <duration> { <layer>.<action>(...) }
```

A `let` is a value the daemon recomputes every tick, so a threshold can be a combination no single
signal expresses. A rule fires on the rising edge only, and two rules may watch the same `let` with
different thresholds:

```ond
let load  = cpu.load * 0.5 + ram.used * 0.5
let heat  = load * 0.7 + cpu.temp * 0.3
let storm = weather.rain * 0.6 + weather.soon * 0.4

on heat  > 0.55 { s.pulse(0.35, over: 2s) }
on storm > 0.30 { w.pulse(0.5, over: 4s) }
every 45s       { st.glow(0.1, over: 6s) }
```

A layer only listens to the rules that name it, and that is what keeps a scene still where it
should be: leave `strands` out of every rule and the bars never move, no matter what the machine
does or how long the wallpaper runs. Name it once and the whole family wakes up. The channels are
shared inside a layer: `energy` speeds the drift of the filaments and deepens the blink of the
stars, `glow` brightens whichever layer is named, `tint` cools its colour.

| Action | Channel | Meaning |
| --- | --- | --- |
| `pulse(v, over: 600ms, ease: out_cubic)` | `energy` | a spike that decays over `over` |
| `tighten(v, over: 2s)` | `spread` | a pull that decays over `over` |
| `glow(v, over: 1s)` | `glow` | a brightness lift that decays over `over` |
| `tint(v, over: 30s)` | `tint` | a colour shift that decays over `over` |
| `lean(v, over: 2s)` | `reach` | a sideways push that decays over `over`: wind on a shower, a shear on a curtain |
| `hold(v)` | `energy` | pin the channel at `v` |
| `release()` | `energy` | drop the hold |

Channels available to scenes: `energy`, `reach`, `phase`, `spread`, `tint`, `glow`. Each rule
reaches only its own layer and channel: naming `st` in a `glow` rule leaves the strands and the
filaments at zero.

## Signals

Every value is `0..1`, and a rule fires when the value crosses its threshold.

| Signal | Meaning |
| --- | --- |
| `cpu.load` | busy fraction of the CPU, `/proc/stat` |
| `cpu.temp` | hottest hwmon sensor, 20 °C maps to 0 and 100 °C to 1 |
| `ram.used` | used memory, `/proc/meminfo` |
| `disk.used` | used space on `/`, `statvfs` |
| `net.rx` | receive rate, 12.5 MB/s maps to 1 |
| `net.tx` | transmit rate, same scale |
| `battery.level` | charge, `0` on a machine without a battery |
| `battery.charging` | `1` while charging or full, else `0` |
| `audio.volume` | default sink volume from `wpctl` (PipeWire) |
| `time.day` | fraction of the local day, `0.5` is noon |
| `gpu.load` | busiest GPU, `gpu_busy_percent` (AMD/Intel) or `nvidia-smi` |
| `media.playing` | `1` while an MPRIS player plays |
| `focus.changed` | `1` for one tick after the active window changed |
| `pointer.x` | cursor across the screen, `0` at the left edge, `1` at the right |
| `pointer.y` | cursor down the screen, `0` at the top |
| `pointer.speed` | cursor speed, two screen widths per second maps to `1`, decays in about 250 ms |
| `pointer.active` | `1` while the desktop itself has focus, so a window in front stops the pointer |
| `sun.height` | sine of the sun's elevation, `0` below the horizon, `1` straight overhead |
| `sun.azimuth` | where the sun stands on its arc: `0` in the east, `0.5` at the top, `1` in the west |
| `sun.phase` | `0` at night, `1` in full day, the twilight in between |
| `weather.wind` | wind speed, 100 km/h maps to `1` |
| `weather.cloud` | cloud cover |
| `weather.temp` | air temperature, −20 °C maps to `0` and 40 °C to `1` |
| `weather.rain` | precipitation rate, 10 mm/h maps to `1` |
| `weather.soon` | rain still to come in the next three hours, 10 mm maps to `1` |
| `moon.phase` | illuminated fraction of the moon: `0` new, `0.5` half, `1` full |
| `moon.height` | sine of the moon's elevation, `0` below the horizon, `1` overhead |
| `moon.azimuth` | where the moon stands on its arc, `0.5` at the top |
| `time.season` | position in the year, `0` at the December solstice |
| `weather.humidity` | relative humidity |
| `weather.pressure` | sea-level pressure, 970 hPa maps to `0` and 1040 hPa to `1` |
| `weather.gust` | gust speed, 100 km/h maps to `1` |
| `weather.snow` | snowfall, 5 cm/h maps to `1` |
| `weather.code` | WMO code divided by 100, so rain reads `0.6..0.7` and snow `0.7..0.8` |
| `idle.seconds` | time without input, 30 min maps to `1`, from the screensaver |
| `screen.locked` | `1` while the session is locked |
| `power.saving` | `1` while running on battery |
| `audio.level` | mean spectrum level from `cava` |
| `audio.bass` | lowest third of the spectrum, where the kick lives |
| `audio.mids` | middle third of the spectrum |
| `audio.highs` | top third of the spectrum |
| `audio.beat` | `1` on the frame a beat lands |

A source that cannot be read stays at `0`; `battery.charging` on a desktop never fires.

### The sky above the machine

The sun is computed from the clock and one file, so it needs no network and never goes stale.
Write where the desktop stands, and the three `sun.*` signals start moving:

```sh
mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/ondine"
printf 'latitude = 48.85\nlongitude = 2.35\n' > "${XDG_CONFIG_HOME:-$HOME/.config}/ondine/ambience.conf"
```

The weather needs a feed, and Ondine does not open sockets: `scripts/fetch-weather.sh` asks
[Open-Meteo](https://open-meteo.com) — no key, no account — and writes
`${XDG_CACHE_HOME:-$HOME/.cache}/ondine/weather.conf`. A systemd timer keeps it fresh; anything
older than two hours is ignored, so a forgotten timer costs the weather, not the wallpaper.

```sh
# ~/.config/systemd/user/ondine-weather.service and .timer
# [Service]  ExecStart=%h/path/to/ondine/scripts/fetch-weather.sh
# [Timer]    OnBootSec=1min   OnUnitActiveSec=30min
systemctl --user enable --now ondine-weather.timer
```

The feed carries both what the sky is doing and what it is about to do: the next three hours of
precipitation land in `weather.soon`, which is what lets a scene darken before the shower instead
of after it.

The moon is computed the same way as the sun — its own longitude, latitude and phase from the
clock and the same one file — so `moon.phase` needs no network either. The `sky` mood binds all
of that: `ondine combine --recipe barometer` is a scene whose light follows the sun and whose
rain answers to the actual weather, and `--recipe front` is the storm that wind leans and the
forecast promises.

### Settings

The wallpaper has a configuration page in System Settings, laid out like Plasma's own image
wallpaper page: **Daemon endpoint** and **Daemon socket** on top (both empty by default, which
means the standard paths), then a grid of every scene `ondine scenes install` built, with its
thumbnail, its name and the signals it reacts to. **Follow activation** is the first tile and
stands for an empty Scene, the scene `ondine activate` made current; the scene the daemon is
evaluating right now says **Active** under its name. Hovering a tile offers its preview picture
and its folder. The page also reports whether the daemon is running, which scene it evaluates and
the current energy, so a wallpaper that never moves says why.

Plasma loads the *installed* package, not this checkout: after changing the page, reinstall it
(`sudo pacman -S ondine`, or `scripts/update.sh`) and reopen the settings.

### Active window

`focus.changed` comes from KWin, not from the machine. The package installs a KWin
script:

```sh
ondine install-kwin          # copies plasma/kwin/ondine-focus into the KWin scripts dir
```

The script declares itself as a `KWin/Script` package, so Plasma lists it; if the list is empty,
the copy in `~/.local/share/kwin/scripts` predates that metadata and needs reinstalling.
Enable **Ondine focus** in System Settings → Window Management → KWin Scripts, then the
script calls `org.ondine.Signals.Focus(class, caption)` each time the focused window
changes and `ondined` turns that into a one-tick pulse. Captions stay in the daemon's
memory and are never written to disk.

### The pointer

The same script reports the cursor, because only the compositor knows where it is: it calls
`org.ondine.Signals.Pointer(x, y, active)` a few times a second while the desktop itself has
focus, with `x` and `y` in `0..1`. `ondined` turns the movement into `pointer.speed` and lets it
decay, so a flick is a spike and a resting cursor settles back to zero. A window in front stops
the reports and `pointer.active` drops to `0`, which is what makes "the wallpaper reacts to my
cursor, until I work" possible:

```ond
on pointer.speed > 0.25 { f.pulse(0.35, over: 1.2s) }
on pointer.active > 0.5 { st.glow(0.20, over: 1s) }
```

## How it works

```
scene.ond ──ondine build──▶ GLSL + qsb + manifest.json
                                    │
/proc, /sys ──ondined──▶ rules ──▶ channels ──▶ Unix socket frames (60/s)
                                    │
                        org.ondine.bridge (Qt QML module)
                                    │
              Host.qml ──▶ ShaderEffect (Plasma wallpaper or preview)
```

- `crates/ondine-lang` — lexer, parser, checker, GLSL and QML codegen.
- `crates/ondine-vm` — the rule engine that turns signals into channel values with decay.
- `crates/ondine-physics` — the layers that need a world: a bed of stems that feel the air next to
  them and tremble in its gusts, and a water surface that carries waves, rain and a current. The
  wind is a speed, so a stem lags a gust instead of following it; the water is a height field whose
  bending stiffness sends the fine ripples ahead of the swell. No clock, no randomness, no I/O: the
  caller passes the step and the weather, so a minute of storm can be replayed in a test. The model
  is a game engine's, not a simulator's.
- `crates/ondine-proto` — the wire format for frames: schema 3 is a magic and a schema number,
  the six channel values the rules produced, four sky values (moon phase, moon height, sun
  height, cloud) a layer can read without spending a channel or writing a rule, and the shape
  and texels of the two solved fields.
- `crates/ondine-signals` — samples `/proc`, `/sys`, `statvfs`, `wpctl` and the clock.
- `crates/ondined` — socket server that runs the rules and streams frames.
- `crates/ondine-cli` — `ondine build`, `activate`, `preview`.
- `qml/host/Host.qml` — the renderer host, shared by the wallpaper and the preview.
- `plasma/org.ondine.wallpaper` — the Plasma 6 wallpaper package.

## Tests

```sh
./scripts/test-all.sh
```

- Rust unit and integration tests, including renders that assert frames are not blank and that
  frames move (`crates/ondine-cli/tests/`).
- The QML bridge test (`scripts/test-plugin.sh`, `tests/plugin/`).
- The wallpaper package plus a host render under Xvfb (`tests/plasma/`).
- Scene geometry and palette checks (`tests/render/test_scene.py`, on a scene with no
  central motif).
- An installed prefix must be able to render (`tests/packaging/test_install.py`).

## Adding a signal

1. Add a variant to `SignalId` in `crates/ondine-lang/src/ir.rs`: its `index`, `name` and
   `describe`, plus the `ALL` array and `COUNT`.
2. Read it in `crates/ondine-signals/src/lib.rs`, as a pure function over the text it parses,
   and call it from `Sampler::poll`. Add a unit test with a synthetic sample.
3. Use it in a scene: `on battery.level < 0.2 { s.pulse(0.4, over: 3s) }`.

### Two layers that are solved rather than drawn

`frond` and `surface` are the first layers whose shape is not a formula of the pixel but the state
of a simulation one frame earlier. The daemon runs `crates/ondine-physics` — a bed of stems with
drag from the air next to them, and a water height field with waves, rain and a current — and hands
the result over as two small float textures: one texel per node, one texel per water cell. The
shader reads them, so the stems bend where they were bent and the water line sits where the water
is.

| Parameter | Default | Meaning |
| --- | --- | --- |
| `count` | 24 | stems across the frame, 1 to 32 |
| `segments` | 9 | nodes per stem, 2 to 16 |
| `spread` | 0.92 | how much of the width the bed fills |
| `height` | 0.46 | height of a stem, in frame heights |
| `width` | 0.004 | half width at the root |
| `taper` | 0.18 | width at the tip, as a share of the root's |
| `anchor` | 0.04 | where the roots stand, from the bottom |
| `motion` | 1 | how much of the solved motion reaches the picture |
| `opacity` | 1 | ink strength |
| `color` | olive | a colour from the palette |

| Parameter | Default | Meaning |
| --- | --- | --- |
| `level` | 0.34 | water line, from the bottom |
| `depth` | 0.34 | how deep the water shows below the line |
| `motion` | 1 | how much of the solved motion reaches the picture |
| `crest` | 0.55 | brightness of the thread where water meets air |
| `reflection` | 0.45 | how much of what is behind is given back |
| `opacity` | 0.92 | ink strength |
| `color` | deep teal | a colour from the palette |

`count` and `segments` are a contract with the solver: the daemon is told the same grid, so the
texture always matches what the shader loops over. The daemon builds a `World` from the activated
scene, steps it at the frame rate with the weather the desktop reports, and sends both fields as
eight bits per channel — the rest pose plus an offset for each node, the height for each water cell.
A byte stands for a known range (`ondine_proto::FROND_RANGE`, `WATER_RANGE`) that the shader
decodes, which is why the picture survives Qt's RGBA8 layers without rounding twice. Twenty scenes ship to show both of them —
`meadow`, `reedbank`, `kelp`, `wheatline`, `marsh`, `shorebreak`, `mereside`, `paddy`,
`springwater`, `dune`, `frostgrass`, `puddle`, `grove`, `tideflat`, `swamp`, `surge`, `savanna`,
`riverbend`, `nightgarden` and `driftwood` — and they are written by hand rather than composed from
a recipe, because a scene that simulates something has to agree with the solver on a grid and the
recipes only speak in palettes and moods.

## Limitations

- Linux only: the host uses a Unix socket and Plasma 6 APIs.
- One strand family per scene, plus optional filaments, stars, ripple, caustic, smoke, crystal,
  ocean, aurora, precipitation, ridge, bolt, frond and surface layers; no text layers yet, so a
  logo has to be baked into a scene that does not draw it.
- `frond` and `surface` travel on both transports: the socket carries the fields as texels, and
  HTTP serves them as PNG on `/fields/fronds.png` and `/fields/water.png`, so a scene that
  simulates something looks the same whichever way the host reaches the daemon.
- The sea is drawn as crests on a plane, not as a simulated surface: it reads as water at night and
  in long exposure, and less so at noon.

## Licence

MIT. The text is in [LICENSE](LICENSE): use it, change it, sell it, keep the copyright line.
Everything under `crates/`, `qml/`, `src/`, `plasma/`, `editors/` and `scripts/` is covered by it.
