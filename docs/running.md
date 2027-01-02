# Running Ondine

## Build

```sh
cargo build --release          # target/release/ondine, target/release/ondined
./scripts/test-all.sh          # every suite: Rust, QML, package, renderers
```

The release build needs `qsb` (from `qt6-shader-tools`) to compile a scene,
and Qt 6 with `QtQuick` to draw one. `ondine doctor` tells you which of them is
missing and what to install.

CI runs the same script in an Arch container with the Qt and Kirigami the
package targets, so a green `scripts/test-all.sh` here and a green build there
mean the same thing. The tests that need Qt or Kirigami skip when they are
absent, and print the package that would provide them.

## The commands

| Command | What it does |
| --- | --- |
| `ondine check <scene> [--json]` | parse and check, print every diagnostic with a caret and a help line, build nothing; `--json` for tools |
| `ondine glsl <scene>` | print the fragment shader the scene compiles to |
| `ondine build <scene> [--out dir] [--generation n]` | compile into `shader.frag`, `scene.qsb` and `manifest.json` |
| `ondine activate <scene> [--name n] [--no-preview]` | build into the data dir and make it the current wallpaper |
| `ondine preview <scene> [--frames n] [--fps n] [--size WxH] [--to mp4]` | render offscreen to PNG frames, optionally an MP4 |
| `ondine scenes` | list the scenes installed for the wallpaper selector |
| `ondine presets` | list every ready-made piece |
| `ondine combine [--recipe r] [--bars b] [--lines l] …` | write a scene out of pieces |
| `ondine signals` | the live signal table |
| `ondine install-kwin` | install the KWin script that reports the window and the pointer |
| `ondine update` | pull, rebuild, reinstall, restart |
| `ondine doctor` | check that Plasma, the daemon and the scene all line up |

`ondine preview` is the fast loop: it renders with synthetic signals instead of
the machine, so a scene can be looked at in seconds without touching the
wallpaper. The signals sweep rather than sit still, and so does the position of
a palette that follows a value — it starts at `0.5`, the palette as written, and
moves from there, because the preview drives the shader instead of running the
rules. `--to mp4` needs `ffmpeg`.

## Files Ondine reads and writes

| Path | What it holds |
| --- | --- |
| `${XDG_CONFIG_HOME:-~/.config}/ondine/config.json` | the daemon's settings |
| `${XDG_CONFIG_HOME:-~/.config}/ondine/ambience.conf` | `latitude`, `longitude` for the sun and the moon |
| `${XDG_CACHE_HOME:-~/.cache}/ondine/weather.conf` | the weather cache written by `scripts/fetch-weather.sh` |
| `${XDG_DATA_HOME:-~/.local/share}/ondine/` | every activated scene: its shader, manifest and thumbnail |
| `${XDG_RUNTIME_DIR:-/tmp}/ondine.sock` | the frame socket the wallpaper connects to |

`ONDINE_DATA_DIR` overrides the data directory, which is what the tests use.

### `config.json`

```json
{
  "socket_path": "/run/user/1000/ondine.sock",
  "http_port": 7676,
  "rate_hz": 30.0,
  "spin_hz": 0.05,
  "scene_path": "/home/me/.local/share/ondine/meadow/scene.ond",
  "idle_rate_hz": 2.0,
  "audio": true
}
```

| Key | Default | Meaning |
| --- | --- | --- |
| `socket_path` | `$XDG_RUNTIME_DIR/ondine.sock` | where the daemon publishes frames |
| `http_port` | `7676` | the fallback HTTP port, bound on `127.0.0.1` only |
| `rate_hz` | `30` | frames per second while someone is watching, 1 to 90 |
| `spin_hz` | `0.05` | the physics step, in seconds |
| `scene_path` | none | the scene to evaluate; when it is absent the daemon runs whatever `ondine activate` published |
| `idle_rate_hz` | `2` | frames per second while the screen is locked or the user is away |
| `audio` | `true` | whether to read `cava` for the band and beat signals |

A missing or unparsable file falls back to the defaults, so the daemon always
starts.

## The daemon

```sh
ondined                                  # config file, or the activated scene
ondined --scene scenes/meadow.ond --rate 60
ondined --print                          # one JSON line per frame on stdout
```

`ondined` does four things: samples the signals, runs the scene's rules into six
channels, steps the physics for `frond`/`surface`, and publishes one frame per
tick on the socket and over HTTP. It watches the scene file and reloads it when
it changes on disk, so `ondine activate` is enough to switch wallpaper.

It runs as a user service:

```sh
systemctl --user enable --now ondined
journalctl --user -u ondined -f
```

The packaged unit is `packaging/ondined.service`.

## The transports

| Transport | What it carries | When it is used |
| --- | --- | --- |
| Unix socket | binary frames: six channels, the sky, and the two solved fields | whenever `socket_path` is reachable; this is the normal path |
| HTTP | the same values as JSON, plus the fields as PNG | when the socket is missing, or when a scene is previewed from a browser |

Both are local only: the socket lives in the runtime directory, and the HTTP
server binds `127.0.0.1`.

### The HTTP API

| Route | Answer |
| --- | --- |
| `GET /health` | `ok`, once the daemon is up |
| `GET /state` | JSON: time, rate, scene, bpm, the six channels, the sky, the field shapes |
| `GET /fields/fronds.png` | the stem field, RGBA8, one texel per node; `404` when the scene has no `frond` layer |
| `GET /fields/water.png` | the water field, RGBA8, one texel per cell; `404` when the scene has no `surface` layer |

Every answer carries `Cache-Control: no-store`, and the routes ignore any query
string, so `?r=<revision>` is a cache-buster the host may add freely.

```sh
curl -s http://127.0.0.1:7676/state | python3 -m json.tool
curl -s -o /tmp/fronds.png http://127.0.0.1:7676/fields/fronds.png
```

## The wallpaper

The package installs `plasma/org.ondine.wallpaper` as a Plasma 6 wallpaper
plugin. After installing:

```sh
systemctl --user enable --now ondined    # the signal daemon
ondine scenes install                    # the shipped scenes, with thumbnails
ondine install-kwin                      # then enable "Ondine focus" in KWin Scripts
```

Right click the desktop → **Configure Desktop and Wallpaper** → **Ondine**.

The configuration page is laid out like Plasma's own image wallpaper page:

| Control | Meaning |
| --- | --- |
| **Daemon endpoint** | the socket to read, empty for the standard path |
| **Daemon socket** | an alternative HTTP endpoint, empty for `127.0.0.1:7676` |
| **Follow activation** | the first tile: draw whatever `ondine activate` made current |
| scene grid | every scene `ondine scenes install` built, with its thumbnail and the signals it reacts to |

The page also reports whether the daemon runs, which scene it evaluates and the
current energy, so a wallpaper that never moves says why.

The wallpaper reads the *installed* package, not a checkout: after changing the
QML, reinstall it (`sudo pacman -S ondine`, or `scripts/update.sh`) and reopen
the settings.

## Packaging

```sh
cd packaging && makepkg -si
```

`packaging/PKGBUILD` builds the release binaries, installs the wallpaper
package, the KWin script, the systemd unit and the shipped scenes, and prints
the three per-user commands to run. `packaging/ondine.install` prints them again
after an upgrade, because the scenes and thumbnails have to be rebuilt.

## Troubleshooting

Start with `ondine doctor`. It checks five things and says how to fix each:

| Check | Failing means |
| --- | --- |
| `wallpaper` | the Plasma package is not installed: `cd packaging && makepkg -si` |
| `qml module` | the bridge plugin is missing: build with CMake, or reinstall the package |
| `renderer` | no Qt 6 `qml` runner: install `qt6-declarative` |
| `scene` | nothing activated yet: `ondine activate scenes/meadow.ond` |
| `daemon` | the socket refuses: `systemctl --user enable --now ondined` |

Then, by symptom:

| Symptom | Cause and fix |
| --- | --- |
| the wallpaper is black | no scene activated, or the daemon is not running; `ondine doctor` says which |
| the wallpaper is still | the scene has no rules: check `ondine glsl <scene> \| head` for a channel that is never read |
| the bars move but nothing reacts | `ondined --print` shows the channels; if they are all zero, no signal crosses a threshold — `ondine signals` shows the live values |
| rain never falls | the weather cache is missing or older than two hours: run `scripts/fetch-weather.sh` and check the timer |
| the sun never rises | `ambience.conf` is missing: write `latitude` and `longitude` |
| the stems do not move | the scene has a `frond` layer but the daemon is not running, so the field is absent and the layer draws its rest pose |
| the pointer does nothing | the KWin script is not enabled: `ondine install-kwin`, then Window Management → KWin Scripts |
| the audio bands are flat | `cava` is not installed, or nothing is playing |
| a scene compiles but looks wrong | `ondine preview <scene> --to mp4` renders it offscreen; compare with the same scene under Plasma |

## Extending Ondine

### A new scene

Write a `.ond` file, `ondine check` it, `ondine preview` it, then
`ondine activate` it. See [language.md](language.md).

### A new signal

1. Add a variant to `SignalId` in `crates/ondine-lang/src/ir.rs`: its `index`,
   `name` and `describe`, plus the `ALL` array and `COUNT`.
2. Read it in `crates/ondine-signals/src/lib.rs` as a pure function over the text
   it parses, and call it from `Sampler::poll`. Add a unit test with a synthetic
   sample.
3. Use it: `on battery.level < 0.2 { s.pulse(0.4, over: 3s) }`.

### A new layer

A layer needs five pieces: the AST in `crates/ondine-lang/src/ast.rs`, the table
in `ir.rs`, the checker and its parameter list in `check.rs`, the GLSL in
`crates/ondine-lang/src/codegen/`, and a preset or two in `presets.rs`. If it
should react to a channel, name it in `Target` and read the channel in the
shader. If it needs a simulation, it belongs with `frond` and `surface` instead:
the solver lives in `crates/ondine-physics`, and the result travels as a field.

### A new preset

Add it to the matching family in `crates/ondine-lang/src/presets.rs`. It appears
in `ondine presets` and in `ondine combine` at once; no other file changes.
