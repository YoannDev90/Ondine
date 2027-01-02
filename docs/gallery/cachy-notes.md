# Cachy: the bold bars, the moving lines and the stars

`scenes/cachy.ond` rebuilds the CachyOS wallpaper in three layers:

- `strands 64 as s` — the bold bars that bend into concentric arcs, the same geometry as
  `scenes/cachy.ond`. No rule names `s` in `mint`, so the bundle never moves: the shader folds the channels
  to zero and even the clock cannot reach it.
- `filaments as f` — the hair-thin lines over the dark ground. This is the layer that travels: the
  lines are the level sets of a noise field that drifts with time, so they braid and creep instead
  of sliding as one sheet.
- `stars as st` — the small dots of the ground. They keep their place and blink, a little harder
  while something plays.

The logo of the reference artwork is deliberately absent: Ondine cannot draw text yet, and the
scene is nicer without a stale wordmark.

`docs/gallery/cachy-render.png` is `ondine preview --frames 1 --size 1920x1080`.

## The knobs, in the order worth turning

| Parameter | What it changes | Where it shows |
| --- | --- | --- |
| `filaments.count` | lines across the height | 30 reads as long sweeps; 110 as fine paper |
| `filaments.warp` | how much the noise pushes the lines | below 0.08 the lines look ruled, above 0.6 they fold |
| `filaments.scale` | how many bends across the screen | 1.1 is one wide wave |
| `filaments.drift` | speed of the flow | 0.02 is a slow crawl; the `energy` channel multiplies it |
| `filaments.width` | line thickness | `0.012` is about two pixels at 1080p |
| `stars.count` | cells of the sky | 900 at 1080p is a light dusting |
| `stars.twinkle` | depth of the blink | 0 freezes the sky |
| `strands.width` | bar thickness | `0.0030` reads as a hairline at 1080p |

`color: palette[0.30]` picks the teal from the palette for the filaments; `tint` multiplies it
towards black, so a rule that raises `tint` cools the whole layer.

## Why the field is a ramp plus noise

The first attempt used the level sets of a pure noise field and the lines closed into small
topographic loops all over the screen. A mostly vertical ramp makes the level sets run across the
surface, and the noise only bends them. That is the look of the reference artwork.

## Two shader traps this scene found

- `sin(dot(p, ...))` as a hash loses its low bits in fp32 over a large argument and lays flat
  bands across the frame. The stars showed it first; the generator now uses Hoskins' hash.
- `fwidth(best)` on the bar distance field explodes where a bar hands over to its arc, and an
  unclamped width paints a whole scanline at half coverage. The width is capped at two pixels and
  pixels that found no bar are dropped.
