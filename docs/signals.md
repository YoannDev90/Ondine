# Signals

A signal is one number the daemon reads from the machine and hands to a scene's
rules. Every signal is `0..1`, so a threshold is always a threshold: `0.5` is
"half of what this signal can mean", whatever it measures.

`ondine signals` prints the live table — the current value, the scale and where
it comes from — and is the fastest way to see why a rule is not firing.

```sh
ondine signals
cpu.load            0.060   0..1 busy fraction, /proc/stat
weather.rain        0.000   0..1 precipitation, weather cache
audio.bass          0.000   0..1 lowest third of the spectrum, cava
```

## How signals reach a scene

| Step | Detail |
| --- | --- |
| read | every published frame, i.e. 30 times a second by default |
| normalise | to `0..1`; a reading that cannot be taken is `0`, never stale |
| rules | a rule fires when its signal crosses its threshold upwards (rising edge) |
| `let` | a `let` may combine signals, and a rule may watch the `let` |
| slow down | a locked screen or ten idle minutes drop the daemon to 2 frames a second, and the signals with it |

A source that cannot be read stays at `0`. That is deliberate: a desktop without
a battery never fires `battery.charging`, and a scene written for a laptop still
runs on a tower.

## The machine

Always available, no setup.

| Signal | Range | Source |
| --- | --- | --- |
| `cpu.load` | `0..1` busy fraction | `/proc/stat`, since the last frame |
| `cpu.temp` | 20 °C → `0`, 100 °C → `1` | the hottest `hwmon` sensor |
| `ram.used` | `0..1` used | `/proc/meminfo` |
| `disk.used` | `0..1` used on `/` | `statvfs` |
| `net.rx` | 12.5 MB/s → `1` | `/proc/net/dev` |
| `net.tx` | 12.5 MB/s → `1` | `/proc/net/dev` |
| `gpu.load` | `0..1` busy | `gpu_busy_percent` (AMD/Intel) or `nvidia-smi` |
| `battery.level` | `0..1` charge | `power_supply`; `0` on a machine without a battery |
| `battery.charging` | `1` while charging or full | `power_supply` |
| `power.saving` | `1` while running on battery | `power_supply` |
| `time.day` | `0..1` of the local day | the clock; `0.5` is noon |
| `time.season` | `0..1` of the year | the clock; `0` at the December solstice |

`net.rx` and `net.tx` are rates, not totals, so a download is a spike and a
quiet line is zero. `cpu.load` is measured between two frames, which is why it
moves smoothly instead of stepping.

## Sound

Optional: needs [`cava`](https://github.com/karlstav/cava) on `PATH`. Without it
every band stays at `0` and `audio.volume` still works.

| Signal | Range | Meaning |
| --- | --- | --- |
| `audio.volume` | `0..1` | the default sink's volume, from `wpctl` (PipeWire) |
| `audio.level` | `0..1` | mean of the whole spectrum |
| `audio.bass` | `0..1` | mean of the lowest third: kick drum and bass line |
| `audio.mids` | `0..1` | mean of the middle third: voices, guitars |
| `audio.highs` | `0..1` | mean of the top third: cymbals, hiss |
| `audio.beat` | `1` on one frame | a beat landed |

The daemon runs one small `cava` child process in raw pipe mode, reads 32 bars
and reduces them to the three bands. A reading older than 1.5 s means `cava`
stopped, and the bands go quiet rather than freeze on the last chord.

`audio.volume` says where the slider sits and does not move with the music;
the bands do. A scene that should breathe with the music listens to `audio.bass`
and `audio.beat`, and one that should only react when something is playing
listens to `media.playing`.

## The session

| Signal | Range | Meaning |
| --- | --- | --- |
| `idle.seconds` | 30 min → `1` | time without input, from the screensaver over D-Bus |
| `screen.locked` | `1` while locked | `logind` or the screensaver |
| `media.playing` | `1` while a player plays | MPRIS |
| `focus.changed` | `1` for one frame | the active window changed |

`idle.seconds` is the signal to use for "the user walked away": at `0.33` they
have been still for ten minutes, which is also where the daemon starts running
slow.

## The pointer and the window

Both come from KWin, not from the machine, because only the compositor knows
where the cursor is and which window is in front. Install the script once:

```sh
ondine install-kwin
```

then enable **Ondine focus** in System Settings → Window Management → KWin
Scripts.

| Signal | Range | Meaning |
| --- | --- | --- |
| `pointer.x` | `0..1` | cursor across the desktop, `0` at the left edge |
| `pointer.y` | `0..1` | cursor down the desktop, `0` at the top |
| `pointer.speed` | 2 screen widths per second → `1` | cursor speed, decaying in about 250 ms |
| `pointer.active` | `1` while the desktop has focus | a window in front stops the reports |
| `focus.changed` | `1` for one frame | a different window took focus |

`pointer.active` is what makes "the wallpaper reacts to my cursor, until I
work" possible: it is `1` only while the desktop itself is focused.

```ond
on pointer.speed > 0.25 { f.pulse(0.35, over: 1.2s) }
on pointer.active > 0.5 { st.glow(0.20, over: 1s) }
on focus.changed > 0.5 { s.tighten(0.15, over: 800ms) }
```

## The sky

The sun, the moon and the season are computed from the clock and one file, so
they need no network and never go stale. Write where the desktop stands:

```sh
mkdir -p "${XDG_CONFIG_HOME:-$HOME/.config}/ondine"
printf 'latitude = 48.85\nlongitude = 2.35\n' \
  > "${XDG_CONFIG_HOME:-$HOME/.config}/ondine/ambience.conf"
```

| Signal | Range | Meaning |
| --- | --- | --- |
| `sun.height` | `0..1` | sine of the sun's elevation; `0` below the horizon |
| `sun.azimuth` | `0..1` | where the sun stands on its arc: `0` east, `0.5` at the top, `1` west |
| `sun.phase` | `0..1` | `0` at night, `1` in full day, twilight in between |
| `moon.phase` | `0..1` | illuminated fraction: `0` new, `0.5` half, `1` full |
| `moon.height` | `0..1` | sine of the moon's elevation; `0` below the horizon |
| `moon.azimuth` | `0..1` | where the moon stands on its arc |
| `time.season` | `0..1` | position in the year, `0` at the December solstice |

Without `ambience.conf` these stay at `0`, which reads as "the sun never rises",
so a scene that follows the sky looks like a permanent night. The low-precision
solar position is good to a fraction of a degree, which is all a wallpaper
needs.

## The weather

The weather needs a feed, and Ondine does not open sockets itself:
`scripts/fetch-weather.sh` asks [Open-Meteo](https://open-meteo.com) — no key,
no account — and writes `${XDG_CACHE_HOME:-$HOME/.cache}/ondine/weather.conf`.
A systemd timer keeps it fresh; anything older than two hours is ignored, so a
forgotten timer costs the weather, not the wallpaper.

```sh
# ~/.config/systemd/user/ondine-weather.service   ExecStart=%h/path/to/scripts/fetch-weather.sh
# ~/.config/systemd/user/ondine-weather.timer     OnBootSec=1min  OnUnitActiveSec=30min
systemctl --user enable --now ondine-weather.timer
```

| Signal | Range | Meaning |
| --- | --- | --- |
| `weather.wind` | 100 km/h → `1` | wind speed |
| `weather.gust` | 100 km/h → `1` | gust speed |
| `weather.cloud` | `0..1` | cloud cover |
| `weather.temp` | −20 °C → `0`, 40 °C → `1` | air temperature |
| `weather.rain` | 10 mm/h → `1` | precipitation now |
| `weather.soon` | 10 mm in 3 h → `1` | precipitation still to come |
| `weather.snow` | 5 cm/h → `1` | snowfall |
| `weather.humidity` | `0..1` | relative humidity |
| `weather.pressure` | 970 hPa → `0`, 1040 hPa → `1` | sea-level pressure |
| `weather.code` | WMO code / 100 | `0.6..0.7` reads as rain, `0.7..0.8` as snow |

`weather.soon` is the one that makes a scene look clever: it darkens before the
shower instead of after it.

```ond
let wet = weather.rain * 0.7 + weather.soon * 0.3
on wet > 0.30 { p.pulse(0.6, over: 5s) }
on weather.pressure < 0.35 { g.tint(0.25, over: 1m) }
```

## The two solved layers

`frond` and `surface` are not drawn from their parameters alone: the daemon
simulates them and hands the shader the result one frame old. The weather is
what drives that simulation, so these two layers react to signals **without a
rule**:

| Layer | What the machine does to it |
| --- | --- |
| `frond` | the wind bends the stems; a gust reaches the near stems before the far ones |
| `surface` | rain strikes the water, the wind drives a current, the level answers the swell |

`motion: 0` on either layer freezes the picture and keeps the simulation
running, which is useful when comparing two scenes.

## Recipes

Thresholds that read well, by what the signal means.

| Signal | Quiet | Busy | Recipe |
| --- | --- | --- | --- |
| `cpu.load` | `0.15` | `0.55` | `on cpu.load > 0.55 { s.pulse(0.3, over: 1.5s) }` |
| `ram.used` | `0.45` | `0.80` | `on ram.used > 0.80 { s.tighten(0.2, over: 4s) }` |
| `gpu.load` | `0.20` | `0.70` | `on gpu.load > 0.7 { f.pulse(0.25, over: 2s) }` |
| `net.rx` | `0.05` | `0.30` | `on net.rx > 0.3 { st.glow(0.2, over: 1s) }` |
| `battery.level` | `0.20` | — | `on battery.level < 0.2 { s.tint(0.3, over: 5s) }` |
| `battery.charging` | — | `1` | `on battery.charging > 0.5 { s.glow(0.15, over: 2s) }` |
| `audio.bass` | `0.20` | `0.55` | `on audio.bass > 0.55 { c.glow(0.3, over: 400ms) }` |
| `audio.beat` | — | `1` | `on audio.beat > 0.5 { r.pulse(0.2, over: 600ms) }` |
| `idle.seconds` | `0.1` | `0.5` | `on idle.seconds > 0.5 { st.glow(-0.4, over: 20s) }` |
| `screen.locked` | — | `1` | `on screen.locked > 0.5 { s.release() }` |
| `time.day` | night | noon | `on time.day > 0.5 { m.glow(0.1, over: 30s) }` |
| `sun.phase` | night | day | `on sun.phase > 0.6 { g.tint(-0.2, over: 1m) }` |
| `weather.rain` | dry | wet | `on weather.rain > 0.3 { p.pulse(0.6, over: 5s) }` |
| `weather.soon` | dry | wet | `on weather.soon > 0.4 { p.glow(0.2, over: 3m) }` |
| `pointer.speed` | still | fast | `on pointer.speed > 0.25 { f.pulse(0.35, over: 900ms) }` |
| `focus.changed` | — | `1` | `on focus.changed > 0.5 { s.tighten(0.2, over: 1s) }` |

A rule that names no threshold fires on "above zero", which is what a one-frame
pulse (`focus.changed`, `audio.beat`) wants.

## Debugging a rule that never fires

1. `ondine signals` — is the value where you expect it? A source that cannot be
   read is `0`, and a `0` never crosses a positive threshold.
2. `ondine doctor` — is the daemon running, is a scene activated, is the module
   installed?
3. `ondined --print` — the six channel values as JSON, once per frame. A pulse
   that fires shows up as a spike in `energy`.
4. `curl -s http://127.0.0.1:7676/state` — the same values plus the sky, the
   position of a following palette and the field shapes, which is what the
   wallpaper itself reads.
5. Check the edge: a rule fires when the value *crosses* the threshold. A
   threshold of `0.0` on a signal that is always `0` never fires, and a
   threshold above the signal's range never fires either.
