# The water layers

`ripple` and `caustic` were added to break the catalogue out of one visual language: forty-seven
pieces of thin lines on black, all built from arcs, contour fields and a star sky. Water needed
three things those layers cannot do — a closed front that spreads outward, light that folds onto
itself, and a body of colour between the lines.

## What the shapes are

A **ripple** is a train of fronts. Each source has its own cell of the frame, its own phase and its
own speed; `phase = (r - clock * reach + bend) * waves` is cut into lines by
`abs(fract(phase + 0.5) - 0.5)`, so the fronts are level sets of the radius. Fronts from different
sources are summed, not maxed, which is what makes the crossing patterns read as interference
rather than as overlapping decals.

A **caustic** is the fold of a wave field. Seven plane waves build `h(q, t)`; the shader takes the
determinant of its Hessian, `det = (1 + a)(1 + b) - c²`, and paints the zero set. Where the surface
compresses the light the frame folds, and a fold is exactly what a caustic curve is. This is why it
does not look like `filaments`: a contour layer draws *one* field's level sets, while a caustic
draws where *the map from surface to floor stops being invertible*, which gives closed loops,
cusps and knots instead of parallel curves.

## Four things that went wrong, and the fix

- **The rings read as a target, not as water.** A perfect circle is a bullseye. The radius is
  bent by angle only, `bend = refract * wobble(a) * r`, so a front stays a closed curve and never
  folds back over itself into a blob.
- **The wobble cut the frame into straight bands.** It was first built from value noise sampled
  on a circle of the angle. A noise cell border shifts the front by a whole ring along a straight
  seam, and the seam is visible at 1080p. Two harmonics of the angle have no lattice at all.
- **An antialiasing width taken from the phase smeared a ray out of every source.** `phase`
  contains an `atan`, and `fwidth` of an `atan` is infinite across its branch cut. The width comes
  from `fwidth(r)` instead, which is bounded everywhere.
- **The body of colour read as milk.** Adding the layer colour over the frame veils it. The body
  is `mix(bg, ink * 0.55, ...)` — colour *in* the water, never light added to it — so the frame
  goes deep instead of grey.

## Tuning notes

- `refract` on a caustic is the focus strength, not a warp: below about 0.5 the field never folds
  and the layer is empty; around 0.85 the folds knit into a web.
- `sharpness` is in pixels of the fold's own gradient (`smoothstep` over `fwidth(det)`), so the
  curves keep their weight at any resolution. Two is a good default; one is hairline, four is ink.
- A `pulse` on a ripple drops exactly one stone: a single front leaving the centre, then fading.
  An early version drew a moving train of rings, and the preview harness — which drives `energy`
  to 0.5 — filled every scene with concentric rings that belonged to no source.
- The water scenes in `scenes/` carry no central motif. A `corona` or a `fan` next to a ripple
  field turns into a vinyl record.
