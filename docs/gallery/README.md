# Gallery

Every picture here comes out of Ondine itself, not out of a paint program:
`ondine preview --frames 1 --size 1920x1080` on a scene, and nothing else. They
are the quickest way to see what the language draws before you install anything.

- [`cachy-render.png`](cachy-render.png) — the single render of the `cachy` preset, the
  reference artwork the whole engine was built around; [what it is](cachy-notes.md).
- [`presets/`](presets/) — one frame of each of the 54 preset scenes `ondine combine` can
  write, at 480x270: bars, line fields, skies, water, smoke, crystals, oceans, auroras, moons,
  precipitation, ridges and bolts.
- [What the two water layers needed](water-notes.md) before the rings stopped reading as a
  target.

<p>
<img src="presets/ashfall.png" width="160" alt="ashfall"> <img src="presets/bloom.png" width="160" alt="bloom"> <img src="presets/cachy.png" width="160" alt="cachy"> <img src="presets/caustic.png" width="160" alt="caustic"> <img src="presets/circuit.png" width="160" alt="circuit"> <img src="presets/deluge.png" width="160" alt="deluge"> <img src="presets/desert.png" width="160" alt="desert"> <img src="presets/droplet.png" width="160" alt="droplet">
</p>
<p>
<img src="presets/drought.png" width="160" alt="drought"> <img src="presets/dunes.png" width="160" alt="dunes"> <img src="presets/dusk.png" width="160" alt="dusk"> <img src="presets/emberfall.png" width="160" alt="emberfall"> <img src="presets/fathom.png" width="160" alt="fathom"> <img src="presets/fog.png" width="160" alt="fog"> <img src="presets/frost.png" width="160" alt="frost"> <img src="presets/furnace.png" width="160" alt="furnace">
</p>
<p>
<img src="presets/glacier.png" width="160" alt="glacier"> <img src="presets/graphite.png" width="160" alt="graphite"> <img src="presets/halcyon.png" width="160" alt="halcyon"> <img src="presets/harbor.png" width="160" alt="harbor"> <img src="presets/interference.png" width="160" alt="interference"> <img src="presets/lagoon.png" width="160" alt="lagoon"> <img src="presets/mercury.png" width="160" alt="mercury"> <img src="presets/midnight.png" width="160" alt="midnight">
</p>
<p>
<img src="presets/monsoon.png" width="160" alt="monsoon"> <img src="presets/moss.png" width="160" alt="moss"> <img src="presets/nebula.png" width="160" alt="nebula"> <img src="presets/open-sea.png" width="160" alt="open-sea"> <img src="presets/orchid.png" width="160" alt="orchid"> <img src="presets/plume.png" width="160" alt="plume"> <img src="presets/polaris.png" width="160" alt="polaris"> <img src="presets/prism.png" width="160" alt="prism">
</p>
<p>
<img src="presets/quiet.png" width="160" alt="quiet"> <img src="presets/reef.png" width="160" alt="reef"> <img src="presets/rime.png" width="160" alt="rime"> <img src="presets/sakura.png" width="160" alt="sakura"> <img src="presets/shatter.png" width="160" alt="shatter"> <img src="presets/signal.png" width="160" alt="signal"> <img src="presets/smoulder.png" width="160" alt="smoulder"> <img src="presets/solar.png" width="160" alt="solar">
</p>
<p>
<img src="presets/sonar.png" width="160" alt="sonar"> <img src="presets/stained.png" width="160" alt="stained"> <img src="presets/strobe.png" width="160" alt="strobe"> <img src="presets/sun-path.png" width="160" alt="sun-path"> <img src="presets/sunspot.png" width="160" alt="sunspot"> <img src="presets/tide.png" width="160" alt="tide"> <img src="presets/tidepool.png" width="160" alt="tidepool"> <img src="presets/trench.png" width="160" alt="trench">
</p>
<p>
<img src="presets/vellum.png" width="160" alt="vellum"> <img src="presets/venom.png" width="160" alt="venom"> <img src="presets/vortex.png" width="160" alt="vortex"> <img src="presets/wake.png" width="160" alt="wake"> <img src="presets/wellspring.png" width="160" alt="wellspring"> <img src="presets/zen.png" width="160" alt="zen">
</p>

Two ways to refresh these: `./scripts/refresh-gallery.sh` builds the CLI, renders every shipped
scene into a throwaway data directory and copies the thumbnails here; or run
`ondine preview <scene> --frames 1 --out DIR` on the one scene you changed.
