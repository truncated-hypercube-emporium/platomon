# platomon 1.4

A terminal system monitor: one path-traced polyhedron per metric, rendered in monochrome ASCII on
concentric rings. Each solid's scale and spin follow its metric; the frame rate (5–150 fps) follows
total activity.

Keys: `s` toggles the stats bar, `l` the legend, `w` the wireframe overlay, `t` the tags, `F1` the debug panel over the left half of the picture (the command line, version and build features, frame rate against its target, render, compose and write times with their peaks, the quality governor's level and load, the renderer in use, CPU or GPU, and the scene and look options); `q` / `Esc` / `Ctrl-C` quit.

## Launch parameters

```
platomon [OPTIONS]
```

| Option | Syntax | Default |
|---|---|---|
| **General** | | |
| `--config` | `PATH` | `<config dir>/platomon/config.toml` if present |
| `--list` | `solids\|metrics\|aspects\|sensors\|patterns\|gradients` | prints IDs (sensors: this machine's disks/adapters; gradients: colour swatches) and exits |
| `--print-config` | flag | print effective config as TOML |
| `--snapshot` | `COLSxROWS` | render one frame to stdout, no terminal needed |
| `--snapshot-time` | seconds of animation to simulate first | 0.3 |
| `--perf-log` | `PATH`: one CSV line per second (fps, quality, render/write/wait ms, KB per frame, grid) | off |
| `--stats` | flag | stats bar visible at start |
| **Metrics & solids** | | |
| `--show` | `METRIC[,METRIC…]`, max 16 | `cpu,ram,disk,net,gpu` |
| `--solid` | `METRIC=SOLID`, repeatable | built-in mapping |
| `--ring` | `METRIC=N`, repeatable (0 = innermost ring or shell) | automatic |
| `--bind` | `SHAPE\|SIZE\|SPIN\|COLOUR\|COMPLEXITY[\|CURVATURE]`, repeatable, max 12: one solid with its own inputs, replacing `--show` (see *Per-solid inputs*) | off |
| `--delta-period` | seconds a `delta:` input measures the change over, 1–600 | `10` |
| `--curvature` | -10..10: the curvature of every solid that sets none of its own (-10 dished faces, hyperboloid-like; 0 flat; 10 spherical) | `0` |
| `--truncation` | 0..1: the truncation of every solid that sets none of its own (0 none; 1 every corner cut down to its edges' midpoints) | `0` |
| `--split-cpu` | one solid per logical core for each solid the whole CPU drives (32 solids at most) | off |
| `--layout` | `rings` (on the ground), `sphere` (concentric spherical shells), `line` (one evenly spaced row), `stack` (one above another in the centre), `orbit` (one solid in the centre, the others orbiting it) `solar` (a solar system: a sun, planets and moons; see *Solar layout*) or `bounce` (every solid hopping back and forth on an arc; see *Bounce layout*) | `rings` |
| `--ordering` | which solid takes which place: `listed` (metric order), `simple` (simplest first), `complex` (most complex first) or `random` | `listed` |
| `--spacing` | neighbour spacing as a multiple of the standard, 0.25–4 (orbits: 10% × this of their radius apart) | `1` |
| `--distance-scale` | each solid's size times 1 + N × (nearest neighbour's distance ÷ standard spacing − 1), −2–2; 0 = off | `0` |
| `--solar-sun` | solar layout: a glowing sun light inside the busiest solid; every solid orbits the empty centre | off |
| `--orbit-center` | orbit layout: the solid in the centre, `cpu`, `ram`, `net`, `disk`, `size` (largest now) or `spin` (fastest now) | `cpu` |
| `--orbit-velocity` | orbit layout: angular speed of the innermost orbit, radians/s, 0.05–2 | `0.35` |
| `--orbit-inclination` | orbit layout: tilt of the orbits, degrees, 0–90 | `15` |
| `--orbit-eccentricity` | orbit layout: 0 = circles, up to 0.8 = long ellipses | `0.15` |
| `--orbit-variation` | orbit layout: how much each orbit's spacing, speed, tilt, shape and direction differ, 0–1 | `0.3` |
| `--solar-planet-inner` | solar layout: the innermost planet's size, as a share of the sun's, 0.1–1 | `0.85` |
| `--solar-planet-outer` | solar layout: the outermost planet's size, as a share of the sun's, 0.1–1 | `0.45` |
| `--solar-moon` | solar layout: a moon's size, as a share of its planet's, 0.1–1 | `0.6` |
| `--bounce-mode` | bounce layout: the paths `centre` (through the middle), `offset` (beside it, at right angles to the centre) or `both` (alternately); or straight up and down in place, `wave` (one after another round the circle) or `together` | `centre` |
| `--bounce-height` | bounce layout: how high a hop rises above where it lands, world units, 0.5–12 | `4` |
| `--bounce-period` | bounce layout: seconds per hop, 0.5–8 | `2.5` |
| `--bounce-offset` | bounce layout: an offset path's distance from the centre, as a share of the circle's radius, 0.1–0.9 | `0.5` |
| `--bounce-response` | bounce layout: how much a solid's load sets its hops' height, 0–1 (0 = all full height) | `0.5` |
| **Rendering** | | |
| `--spp` | `N` (1–64) | 2 |
| `--bounces` | `N` (0–8) | 2 |
| `--fps-min` / `--fps-max` | `FPS` | 5 / 150 |
| `--fps-invert` | flag: idle runs at `--fps-max`, full load at `--fps-min` | off |
| `--ramp` | `STR`, darkest first (any length ≥ 2) | `" .,:;-~=+*ox#%&@"` (16 levels) |
| `--char-aspect` | cell width ÷ height | 0.5 |
| `--gpu` | flag: **Space heater**, render on the GPU through Vulkan 1.1 (builds with `--features gpu`); every floor pattern (PCs without Vulkan render on the CPU); `--snapshot` says on stderr which device rendered it and how long it took | off |
| **Display ratio** | | |
| `--aspect` | `fill`, preset or `W:H` | `fill` |
| `--aspect-mode` | `letterbox\|crop` | `letterbox` |
| **Camera** | | |
| `--camera` | `static\|orbit\|focus\|tilt\|resonance\|pendulum\|figure8\|swoop\|ellipse` (focus: glide toward the busiest solid; tilt: orbit while rising 20–80° and back; resonance: orbit with three 20° waves per turn; the last four are looping tracks, see *Looping camera tracks*) | `static` |
| `--camera-fov` | the camera's vertical field of view, degrees, 10–120 (the horizontal widens with it) | 30 |
| `--dyn-lights` | 0..10 small coloured lights moving among the solids (see *Dynamic lights*) | `0` |
| `--light-motion` | `random`, `orbit`, `pogo`, `trailing` or `leading`: how the dynamic lights move | `random` |
| `--light-colors` | the dynamic lights' colours: `rainbow` or another gradient preset, `white`, or `match` (the solids' gradient) | `rainbow` |
| `--light-style` | `gradient`, `circle` or `invisible`: how the dynamic lights themselves look | `circle` |
| `--light-intensity` | the dynamic lights' brightness, `1` to `15` times the standard | `1` |
| `--no-floor-clearance` | flag: solids rest just above the floor instead of floating so their largest halo clears it | off |
| `--far-ground` | flag: extended floor, drawn 8x further out toward the horizon; past the normal distance it is shaded in closed form (averaged pattern, exact light, no sampling), about +0–0.4 ms per frame | off |
| `--tag-fixed-length` | flag (beside, below and trailing tags): tag leader lines keep one length, following each solid as it grows and shrinks, and only lengthen to keep a tag off another solid | off |
| `--tag-place` | where tags go: `circle` (round the picture's centre, nearest each solid), `beside`, `corner` (stacked in the corners), `below` or `trailing` (behind moving solids) | `circle` |
| `--auto-distance` | flag: dynamic camera, following the solids' average position and moving in and out so every solid stays in frame (all cameras but focus) | off |
| `--focus-zoom` | `0..1`: 0 = only turn toward the busiest solid, 1 = close-up | 0.6 |
| `--focus-tau` | glide time constant, seconds | 1.5 |
| `--explode-radius` | how far exploding solids' faces fly at full size, as a share of the solid's diameter, 0–2 | 0.75 |
| `--orbit-period` | seconds per revolution | 60 |
| `--orbit-dir` | `random\|cw\|ccw` (seen from above) | `random` |
| `--orbit-radius` | world units | fit to layout |
| `--orbit-height` | world units | fit to layout |
| `--orbit-bob` | vertical drift amplitude, 0 = level | 0.3 |
| `--seed` | `U64`, makes `random` repeatable | random |
| **Background** | | |
| `--bg-lum` | `0..10`: 5 = original, **0 = no background surface** | 5 |
| `--bg-pattern` | `solid\|checker\|diamond\|brick\|triangles\|hex\|radial\|quasicrystal\|rain\|ocean\|fractal\|carpet\|clouds\|polka\|voronoi` (`julia`, the old name of `fractal`, still works) | `solid` |
| `--bg-contrast` | `0..1`, tile tone spread around `--bg-lum` | 0.5 |
| `--bg-scale` | tile size, world units (a full-size solid is 2 across) | 1.0 |
| `--bg-scroll` | `DX:DY` world units/s across the floor (the x, y plane; z is up, +y away from the camera's starting view), e.g. `0.5:0` or `-0.2:0.3` | `0:0` |
| `--bg-sway` | radius of a circular back-and-forth translation; 0 = off | 0 |
| `--bg-sway-period` | seconds per sway cycle | 10 |
| `--bg-rotate` | `off\|cw\|ccw`, about the camera's focal point (seen from above) | `off` |
| `--bg-rotate-period` | seconds per revolution | 60 |
| `--bg-waves` | quasicrystal: plane waves, 3..24 (its rotational symmetry) | 7 |
| `--bg-wave-speed` | flow of the moving patterns: the quasicrystal's wave phase speed, radians/s (0 = still, negative = reverse); rain, ocean, the fractal's Julia set and clouds move in proportion (0.6 = their natural pace) | 0.6 |
| `--bg-drops` | rain: raindrops rippling at once, 1..48 | 12 |
| `--bg-ripple`, `--bg-drop-life` | rain: distance between ripples (tiles); seconds a drop's rings last | 0.9, 4.5 |
| `--bg-wind`, `--bg-chop` | ocean: wind direction (degrees); crest sharpness (0 = plain sine waves) | 30, 0.6 |
| `--bg-fractal` | fractal: `julia\|mandelbrot\|burningship\|newton\|sierpinski` | `julia` |
| `--bg-zoom`, `--bg-zoom-rate` | fractal: zoom into it forever; how fast, doublings of magnification a minute (0.5–60) | off, 6 |
| `--bg-cycle` | colour cycling of any pattern but solid: cycles a minute through the palette (negative: backwards; up to 60) | 0 (off) |
| `--bg-sound` | how the pattern's colours follow the sound (the Windows screensaver only): `off\|pulse\|beat\|pitch` | `off` |
| `--bg-julia-shape`, `--bg-julia-iter` | fractal: radius of the circle the Julia set's constant drifts round; iterations at the top (edge detail; the zoom adds 5 a doubling) | 0.7885, 28 |
| `--bg-carpet-levels` | carpet: sizes of square cut out | 5 |
| `--bg-tri-colors` | triangles: how many tones (colours of the palette) the triangles take, 2–8; triangles sharing an edge never match | 2 |
| `--bg-cell-edge` | voronoi: width of the dark edges between cells, tiles 0–0.3 (0 = none) | 0.06 |
| `--bg-cell-cycle` | voronoi: how fast each cell's colour drifts through the palette, 0–4 (0 = fixed colours) | 1 |
| `--bg-octaves`, `--bg-roughness` | clouds: noise octaves; each finer octave's strength | 5, 0.5 |
| `--bg-sectors` | radial: sectors round the focal point | 12 |
| `--bg-dot-size`, `--bg-dot-spacing` | polka: each dot's size across and the distance between neighbouring dots, tiles | 0.5, 1 |
| `--bg-dot-variability` | polka: how much dot sizes and places vary, 0..1 (sizes from none to twice `--bg-dot-size`, each dot moved off its lattice point by up to half the spacing) | 0 |
| `--bg-invert-half` | polka: swap light and dark on one side of a line through the centre (the line turns with the floor, but doesn't scroll or sway) | off |
| **Overlays** | | |
| `--legend` | flag: corner panel with a wireframe of each solid and its metric | off |
| `--legend-size` | `1..5` font size: 1–2 terminal text, 3–5 block letters (1–3 cells per font pixel); icons grow with it | 2 |
| `--legend-opacity` | `0..1` panel background: 0 = see-through, 1 = solid | 0.85 |
| `--legend-pos` | `tl\|tr\|bl\|br` (or `top-left`, …) | `tl` |
| `--wireframe` | flag: each solid's visible edges drawn in inverted luminosity | off |
| `--tags` | flag: each solid's metric travels with it, with a short leader line | off |
| `--tag-color` | `theme`, `complement`, `white` or `#RRGGBB` (with a gradient; always lifted to stay readable) | `complement` |
| `--tag-blocks` | flag: tag text in three-row block letters, for small fonts | off |
| **Colour** | | |
| `--color` | `off`, a preset (`--list gradients`) or 2+ hex stops, e.g. `"#000:#f80:#fff"` | `off` |
| `--color-by` | `lum` (brightness → gradient), `load` (each solid by its metric) or `spin` (each solid by its spin speed and direction) | `lum` |
| `--colors` | palette size: `16`, `32`, `64` or `128` colours per gradient | `16` |
| `--bg-color` | background colouring, independent of the solids: `auto`, `off`, `match` (the solids' gradient by brightness) or a gradient of its own | `auto` |
| `--color-reverse` | flag: run the gradient backwards | off |

Any `--legend-*` option turns the legend on. `--color-by` or `--color-reverse` without `--color`
picks a default gradient: `inferno` for `lum`, `traffic` for `load`.

The orbit circles the centroid of all solids and advances with wall-clock time, so its speed doesn't
depend on fps.

### Focus camera

`--camera focus` starts from the static overview and glides toward whichever solid's metric is
busiest, looking straight at it. It moves along the line from that solid back to the overview
position: `--focus-zoom 0` stays at overview distance and only turns, `1` comes in to a close-up
(5 units from the solid's centre). Movement is exponentially smoothed with `--focus-tau` seconds.
To stop the camera darting between near-equal metrics, a new solid must lead the current one by 5
percentage points for a full second before the camera switches.

### Tilt camera

`--camera tilt` orbits like `orbit` (one turn per `--orbit-period`, direction from `--orbit-dir`)
and at the same time lifts along a vertical arc over the orbit point, from 20° to 80° elevation
above the look-at point (never straight down at the floor), at the overview distance throughout.
The rise takes one orbital period, easing in and out; at each end it holds for half a period while
the orbit carries on, then travels back. It starts on its way up at the overview's elevation.

### Dynamic lights

`--dyn-lights N` (0–10) adds
N small coloured lights that move among the solids, beside the scene's one big light. They light
whatever the camera sees first, with soft shadows from their small spheres, and a camera ray that
meets one sees its glow. Their colour tints what they light: each cell's colour (from the colour
gradient, or the plain ink in monochrome) moves toward the lights' mixed colour by the share of its
light they gave, at the same brightness, so the glyph or pixel still follows its luminance. Light
from them doesn't bounce on (that would cost one more shadow ray per light per bounce); each light
costs about one more shadow ray per sample.

- `--light-motion`: `random` wanders each light smoothly over and
  among the solids; `orbit` circles each round a solid of its own, on its own tilted orbit; `pogo`
  hops each from spot to spot in high arcs, touching down just above the floor; `trailing` keeps
  each behind a solid of its own along its way and `leading` ahead of it, swaying a little (a solid
  that stands still counts as heading round the centre, anticlockwise). Every solid gets a light
  before any gets a second.
- `--light-colors`: the lights' colours, spread
  evenly along a gradient (`rainbow`, the default, gives each its own hue; any preset from `--list
  gradients`), `white`, or `match` (the solids' gradient). Each is used at full brightness.
- `--light-style`: how the lights themselves look; what they light is
  the same. `gradient` draws a soft radial glow over whatever is behind the light, at full
  radiance in a core a fifth of the light's size, falling with the 4th power of the distance
  outside and fading out at 2 light radii (further when brighter: x16 would reach twice as far);
  `circle` (the default) a solid disc;
  `invisible` nothing, only their light and shadows. The solar layout's sun is always a disc.
- A solid with a light inside it doesn't block that light: it lights what is outside, and shows
  through the solid's surface. Other solids cast shadows as ever.
- `--light-intensity` (x1–x15): the lights' radiance as a multiple of
  the standard one. Light falls off with the square of distance, so x4 lights a surface twice as
  far away as brightly.
- Light reactivity (the Windows screensaver only; it listens to what the sound
  halo does): loudness sets the lights' brightness, from 15% of the light intensity in silence
  to all of it when loud, and pitch their colour: the sound's place on the spectrum (the
  tilt-corrected bands' centre of mass, smoothed over a third of a second and held through
  silence) picks a hue from red (bass) through yellow, green, cyan and blue to violet (treble),
  each light a slightly different shade. Off, they keep their colours and intensity as set.

Both renderers draw them, in characters and in discrete pixels.

### Floating solids and the extended floor

Solids float above the floor at a fixed height (rings) or with the whole sphere lifted, so that
even the largest sound halo (1.8x a solid's radius, the ±60% swing) stays clear of it; the camera
aims correspondingly higher. This is the *minimum floor distance* (on by default; `--no-floor-clearance`,
`floor_clearance=off` or the setting in the Appearance group turn it off): off, the solids rest just
above the floor at any size (they never touch it, but a large halo can dip into it). `--far-ground` draws the floor 8x further out, filling the band of sky
that wide layouts and low camera angles otherwise show at the horizon. Out there the pattern has
already faded to its mean tone and no solid's shadow reaches, so instead of sampling the light,
tracing shadow rays and bouncing, each far floor point gets the light's direct contribution in
closed form plus the averaged sky term: about 0–0.4 ms per frame at 640×240 cells.

**Seen from far above.** The floor's reach (`max_dist` in the config file;
50 by default, 8x with the extended floor) is a radius round the scene's centre measured across the floor, not a distance along each
ray, so a camera high above the floor (a large orbit height, the dynamic camera distance backing
out) sees the same floor as one near it; before, a camera more than 50 away lost the floor and then
the solids too. Solids are found however far away the camera is. The floor's outer 15% fades into
the background, so its edge is soft rather than a ragged circle. Patterns fade to their mean tone
by how much floor each character cell covers: the cell's angle (from the field of view and the
rendering resolution, so finer text keeps finer tiles) times the distance, stretched at grazing
angles, which removes the moiré and flicker where tiles shrink below a cell toward the horizon or
seen from high up.
### Dynamic camera distance

`--auto-distance` keeps every solid in frame. The
camera looks at the solids' average position, gliding after it as they move (1 s), and moves in and
out along its line to that point. Each frame it finds the closest distance (0.35x to 6x the camera's
own) at which every solid's bounding sphere, at its current size (an exploding solid's as far as its
faces fly), fits inside the view with 10% to spare, and backs out at once when a solid would leave
the frame but comes back in gently (1.5 s). It works with every camera but focus, which keeps its own
close-ups.

### Resonance camera

`--camera resonance` orbits on a third-order (3:1) disc resonance: while it circles once, its
elevation rises and falls sinusoidally three times over a 20° range centred on the overview's
elevation, and its distance breathes ±8% in step, so the closed path is a three-lobed rosette that
repeats every orbit.

### Looping camera tracks

Four more cameras follow closed tracks that repeat seamlessly once per `--orbit-period`, always
looking at the solids and staying between 20° and 80° above them:

- `pendulum`: swings 70° to either side of the front and back, easing at each end.
- `figure8`: a figure eight in front of the solids, 50° to either side and 12° up and
  down, twice up and down per swing.
- `swoop`: orbits while swooping, 20° lower and 25% closer on one side, as much higher and
  further back on the other.
- `ellipse`: orbits on an ellipse, 30% closer past two sides and 30% further past the
  other two.

### Line and stack layouts, ordering and spacing

`--layout line` puts the solids in one evenly spaced row along the ground, floating at the same
height as the rings; `--layout stack` sets them one above another in the centre, the lowest lifted
so its largest halo clears the floor, with the camera backed off to frame the column. `--ordering`
decides which solid takes which place: `listed` keeps the metric order, `simple` puts the simplest
solid (fewest edges, faces breaking ties) first and the most complex last, `complex` the reverse,
and `random` shuffles them (the same for a given seed). The first place is the inner ring's front,
the inner shell, the line's left end or the stack's bottom. `--spacing` scales the distance between
neighbours (and between rings and shells).

`--distance-scale N` (−2 to 2, default 0 = off) sizes each solid by the room around it: its size is
multiplied by 1 + N × (d ÷ the standard spacing − 1), where d is the distance to its nearest
neighbour, clamped to 0.2×–2.5×. A solid exactly the standard spacing from its neighbour keeps its
size; with a positive N, solids with more room grow and crowded ones shrink, and a negative N does
the reverse. It works in every layout (wider `--spacing` gives it more to work with); in the orbit
layout the distances change as the solids move, so their sizes change smoothly with them. Floating
heights and camera framing allow for the largest size it can give.

### Solar layout

`--layout solar` builds a solar system. The largest solid sits in
the centre as the sun. The larger half of the others orbit it as planets, the largest innermost,
on circular orbits that widen outward and slow as their radius to the power 1.5 (Kepler's third
law). The smaller half circle the planets as moons, about 2.4 times quicker, the largest moons
round the largest planets. The bodies get progressively smaller outward: the sun is full size, the
planets go evenly from 85% of it (the innermost) down to 45% (the outermost), and each moon is 60% of its
planet's size, 15% less again for each moon ring further out (never under 15% of the sun). The three
shares are set by `--solar-planet-inner`, `--solar-planet-outer`, `--solar-moon`, 0.1 to 1 each; an outer size above the
inner one makes the planets grow outward), and the rings are spaced for them. A solid
that changes role glides to its new size. Roles follow the solids' sizes (their size inputs): a solid that has
outgrown another by a clear margin for 1.5 s swaps roles with it and glides to its new place on a
critically damped spring, so nothing jumps. Each moon's ring clears its planet and the ring inside
it, and a planet never meets the sun, another planet or its own moons while the roles hold (the
rings are spaced for each body at three quarters of its role's size, so the moons of neighbouring planets can
pass close, as crossing orbits do in the orbit layout). The orbit settings apply: `--orbit-velocity` (the innermost planet's speed),
`--orbit-inclination` (moons tilt half as much again) and `--orbit-variation` (each orbit's own
tilt, speed and starting point; above 0.5 every third planet goes the other way). Eccentricity
doesn't apply (the orbits are circles), nor does distance scaling (the rings are spaced for every
solid at full size).

`--solar-sun` puts a glowing sun light inside the busiest
solid (it glides over when another becomes the busiest), and every solid then orbits the empty
centre as a planet or a moon. The sun shines through its own solid's surface, lights what the
camera sees with soft shadows and tints it its warm colour, as the dynamic lights do (see *Dynamic
lights*). It swells and brightens with the system's mean activity, and the scene's own light dims
to half so the sun leads.

### Bounce layout

`--layout bounce` sets every solid hopping back and forth
across the floor on a parabolic arc: it lands at one end of its path, leaves again at once and lands
at the other end, and so on. Seen from above, each path is a straight chord of a circle round the
centre of the floor, and the paths are spread evenly round it. `--bounce-mode`
says where they run:

- `centre`: every path is a diameter, so every arc tops out right above the
  middle of the floor.
- `offset`: every path is moved to the side of the centre by
  `--bounce-offset` (a share of the circle's radius), still at right angles to the
  line from the centre, so every arc faces the middle.
- `both`: alternately one and the other.
- `wave`: no path at all; every solid bounces straight up and down over its own
  spot round the circle (spaced a solid's width apart; one alone sits in the middle), one after
  another so a wave runs round the circle.
- `together`: the same, all hopping at once.

Every hop takes the same time, `--bounce-period` seconds, so the
solids keep their places in the rhythm. Their timing is worked out when the layout is made so that
no two ever come within a solid's width of each other seen from above, wherever their paths cross
(the solids through the centre cross it one after another). The circle is widened until that
holds, so many solids through the centre need a wider floor than the same number offset.
`--bounce-height` is how high a hop rises above where the
solid lands. `--bounce-response` lets each solid's load set its
hops' height: at 0 every hop is the full height; at 1 an idle solid's hops rise only a fifth of it
and a busy one's the full height. Each hop takes its height as it leaves the floor, so a solid never
jumps in mid-air, and since the timing keeps the solids apart seen from above, any heights are
safe. The solids land with their largest halo clear of the floor (as the rings float), and
distance scaling doesn't apply. A random look keeps the path but rolls its own height, period and
offset unless those are set.

### Orbit layout

`--layout orbit` puts one solid, the reference, in the centre and the others on orbits around it,
each orbit 10% of its radius larger than the one inside it (`--spacing` stretches that: 2 = 20%,
0.5 = 5%). `--orbit-center` picks
the reference: `cpu`, `ram`, `net` or `disk` (that metric's solid; a network adapter or disk device
when the main one isn't shown) holds the centre for the whole run; `size` gives it to whichever
solid is largest at the moment and `spin` to whichever spins fastest. A solid that has led by a
clear margin for 1.5 s takes over: it glides in to the centre and the old reference glides back out
onto its orbit on a critically damped spring (about two seconds, no overshoot), so nothing jumps.

The orbits are Kepler ellipses, and solids move along them by Kepler's equation: they speed up as
they swing in close to the centre and slow down far out, smoothly. `--orbit-velocity` is the
innermost orbit's angular speed in radians per second (default 0.35, about 18 s per turn); outer
orbits are slower, as the square root of their size. `--orbit-inclination` tilts the orbits from
the floor (degrees, 0 = flat, 90 = upright), and `--orbit-eccentricity` stretches them from circles
(0) to long ellipses (0.8); every orbit's closest point stays a full solid spacing clear of the
centre. `--orbit-variation` (0..1) spreads the other settings: at 0 every orbit lies in one plane
with one shape, and toward 1 each orbit gets its own size step, speed (±60%), tilt (±30°),
eccentricity (±0.3), orientation and starting point (the same for a given seed). The centre is
raised so the lowest point of any orbit keeps the largest halo clear of the floor, and the camera
backs off further the steeper the orbits tilt. Orbits may cross, so two solids can briefly pass
through each other.

### Sphere layout

`--layout sphere` places the solids on concentric spherical shells instead of rings on the ground.
`--ring` (and automatic placement, 8 per shell) picks the shell; each shell spreads its solids
evenly (a Fibonacci lattice) and is sized so neighbours keep the same spacing as on the rings. The
whole cluster floats just above the ground plane, so the background, its patterns and contact
shadows still work; the camera frames it from further back. Solids grow and shrink about fixed
centres rather than resting on the ground.

### Colour

Colour is off by default (pure monochrome). `--color GRADIENT` samples a gradient into a fixed
palette of `--colors` 16 (default), 32, 64 or 128 colours, and every coloured cell takes one of
them. The solids' colour comes from one of these sources:

- `--color-by lum`: the cell's brightness, so dark cells take the first stop and bright cells the
  last. With 16 colours and the 16-glyph ramp that is one colour per glyph; larger palettes add
  steps between glyph levels.
- `--color-by load`: each solid takes the colour at its metric's load (idle = first stop, full =
  last stop), shaded by brightness. Legend icons take their solid's colour.
- `--color-by spin`: each solid by its spin as seen from the camera. The middle of the gradient is
  still (or spinning edge-on), toward the last stop is faster counter-clockwise, toward the first
  stop faster clockwise; shaded by brightness.

For the shaded sources the palette is positions along the gradient × brightness shades: 16 colours
are 8 positions × 2 shades, larger palettes have 4 shades (8, 16 or 32 positions).

`--bg-color` maps the background (floor and sky) on its own, always by brightness: `auto` (default)
colours it with the solids' gradient when they are coloured by brightness and leaves it uncoloured
otherwise, `off` leaves it uncoloured, `match` uses the solids' gradient whatever colours the
solids, and a preset or hex stops give it a gradient of its own (in its own palette of the same
size). With `--color off` and a background gradient only the background is coloured. Legend text
keeps the terminal's default colour.

| Gradient | Colours |
|---|---|
| `inferno` | black, purple, red, orange, pale yellow |
| `viridis` | purple, blue, teal, green, yellow |
| `plasma` | indigo, magenta, orange, yellow |
| `fire` | black, deep red, orange, gold, white |
| `ice` | navy, blue, cyan, white |
| `ocean` | deep blue to aqua |
| `sunset` | violet, magenta, coral, gold |
| `matrix` | phosphor green |
| `amber` | amber monochrome monitor |
| `grey` | neutral grey ramp |
| `traffic` | green, yellow, red (made for `--color-by load`) |
| `rainbow` | red through violet |

Custom gradients take two or more hex stops (`#rgb` or `#rrggbb`, `#` optional), evenly spaced,
separated by `:`, `,`, `;`, `/` or spaces. Colour escapes add to the bytes written per frame,
so very large grids on slow consoles may lose some fps. (24-bit colour and `--color-depth` were
removed in 1.4: a `color_depth` key in an older config file is ignored.) The tone curve that turns
radiance into brightness is read from a table (within 2e-6 of the exact curve), and each cell's
glyph and colour are picked in one pass.

### Luminosity levels

Each pixel's radiance is tone-mapped (Reinhard, then gamma 2.2) to a luminance from 0 to 1. The
ramp splits that range into equal buckets, one per glyph. The default ramp has 16:

| # | Glyph | Luminance | # | Glyph | Luminance |
|---:|:---:|---|---:|:---:|---|
| 0 | ` ` | 0.0000 – 0.0625 | 8 | `+` | 0.5000 – 0.5625 |
| 1 | `.` | 0.0625 – 0.1250 | 9 | `*` | 0.5625 – 0.6250 |
| 2 | `,` | 0.1250 – 0.1875 | 10 | `o` | 0.6250 – 0.6875 |
| 3 | `:` | 0.1875 – 0.2500 | 11 | `x` | 0.6875 – 0.7500 |
| 4 | `;` | 0.2500 – 0.3125 | 12 | `#` | 0.7500 – 0.8125 |
| 5 | `-` | 0.3125 – 0.3750 | 13 | `%` | 0.8125 – 0.8750 |
| 6 | `~` | 0.3750 – 0.4375 | 14 | `&` | 0.8750 – 0.9375 |
| 7 | `=` | 0.4375 – 0.5000 | 15 | `@` | 0.9375 – 1.0000 |

The original 10-level ramp is `--ramp " .:-=+*#%@"`.

### Background

The ground plane's mean brightness follows `--bg-lum` linearly: 5 is the original ground and 10 is
twice as bright. At 0 the plane is removed entirely, so the solids float in a black void with no
ground or contact shadows. Patterns alternate their tiles above and below that mean by
`--bg-contrast`, so changing the pattern doesn't change the overall brightness. `hex` uses three
tones, and `radial` is a polar checkerboard centred on the focal point. Far-away tiles smaller than
a character cell fade to the mean instead of flickering.

Motion is set in the pattern's own frame and runs on wall-clock time. `--bg-scroll` translates at a
constant velocity, `--bg-sway` adds a circular back-and-forth, and `--bg-rotate` spins the pattern
about the camera's focal point (the layout centroid the camera looks at). Rotation and the
`--camera orbit` direction use the same `cw`/`ccw` convention, so they can turn with or against
each other. With `--bg-pattern solid` (the default) motion has nothing visible to move.

| Pattern | Description |
|---|---|
| `solid` | uniform (original look) |
| `checker` | square checkerboard |
| `diamond` | checkerboard rotated 45° |
| `brick` | checkerboard, alternate rows offset half a tile |
| `triangles` | equilateral triangles, alternating; with *Triangle colours* (`--bg-tri-colors`) above 2, in that many tones of the palette, no two triangles sharing an edge alike |
| `voronoi` | Voronoi cells, about one per tile, round seeds that slowly wander (at the flow speed, `--bg-wave-speed`), each cell's colour drifting through the palette at its own pace (`--bg-cell-cycle`), with dark edges between them (`--bg-cell-edge`) |
| `hex` | hexagonal tiles, three tones |
| `radial` | rings × 12 sectors around the focal point |
| `quasicrystal` | `--bg-waves` plane waves at evenly spaced angles, summed and folded into bands: a never-repeating, many-fold symmetric tiling that flows (`--bg-wave-speed`) |
| `rain` | a raindrop simulation: `--bg-drops` drops land at random places, each sending out a ring of ripples (a short wave train behind a front spreading at about 1.4 tiles/s, ripples 0.9 tiles apart) that weakens as it spreads and fades over its 3–6 s life, when a new drop lands somewhere else; overlapping rings add up |
| `ocean` | an approximate ocean surface: 12 waves round a random wind direction, wavelengths from 4 tiles down by a factor 0.76, taller the longer, each moving at its deep-water speed (√(g/k): long swells overtake short chop), with sharpened crests and flat troughs |
| `fractal` | a fractal (`--bg-fractal`, 4 tiles per unit of the complex plane): the **Julia set** (the default; the old `julia` pattern), in bands by how fast points escape, its constant drifting slowly round a circle of radius 0.7885 so the set keeps changing shape; the **Mandelbrot set**; the **Burning Ship** (the Mandelbrot iteration on the absolute values of z's parts); **Newton**'s fractal of z³ − 1 (three tones by the root each point runs to, banded by how many steps it took); or the **Sierpinski triangle** (light triangles, dark holes, the largest 16 tiles across, repeating). See *Infinite zoom* below |
| `carpet` | the Sierpinski carpet fractal: squares cut out at five scales, the smallest a third of a tile |
| `clouds` | fractal (Brownian) noise: five octaves of value noise, each twice as fine and half as strong, drifting |
| `polka` | polka dots `--bg-dot-size` across on a triangular lattice `--bg-dot-spacing` apart (rows offset half a spacing, each dot with six equidistant neighbours); `--bg-dot-variability` spreads both (random sizes, dots nudged off the lattice); `--bg-invert-half` inverts one half of the floor, dark dots on light. Dots much smaller than a tile fade to the floor's mean tone sooner with distance, so they don't flicker |

**Infinite zoom** (`--bg-zoom`). The fractal floor dives
toward a point whose detail never runs out, its magnification doubling `--bg-zoom-rate` times a
minute (0.5–60; 6 = twice as close every 10 seconds), about the floor's centre. Its
iterations grow with the depth (5 more a doubling, up to 1000), so the set's edge stays sharp all the
way down. The points: for the Mandelbrot set, Misiurewicz points (a branch tip at i, where three
branches meet, the antenna, two on the main bulb's edge), whose orbits land on a strongly repelling
cycle so the set is self-similar there ever deeper; for the Burning Ship its antenna, the armada of
small ships beside it and its bow; for a Julia set its repelling fixed point, which drifts with the
constant; for Newton's fractal 0, where every scale holds the three basins' meeting again. Single
precision runs out about 20 doublings in, so these are iterated as a small difference from a reference
orbit of the point computed in double precision (perturbation, restarted from the orbit's beginning
whenever the difference outgrows the point: rebasing), on the CPU and the GPU alike. Each dive goes
40 doublings (a trillion times closer), fades through grey and starts again at the next point. The
Sierpinski triangle repeats itself exactly: its dive closes in on the point its right, top and left
sub-triangles fix in turn, so every 3 doublings the view is the same again and it never stops.

**Keeping the edge in view.** The camera sees only so much of the floor round its centre (about 6
world units, a fraction of a tile when the tiles are big), and the set's edge must run through that
part. The Julia set is always centred on its fixed point, which lies on the edge. A still Mandelbrot
set or Burning Ship is centred on the liveliest place near the set's middle, judged over the view:
the one whose tones vary most, the more the nearer the set it reaches, and the less the more they
speckle (the Burning Ship's dust, only noise on screen). Diving, the zoom **steers**: about every
second (every half doubling at high speeds) it looks over the view for the liveliest place and
glides there, faster than the zoom closes in, so it keeps diving into the busiest parts of the
edge instead of a smooth band beside it; when nothing in view is lively it looks up to 256 times
further afield and glides over. Each dive starts at one of the points above and wanders from it.

**Colour cycling and sound colouring** (`--bg-cycle`, `--bg-sound`; for every pattern but
plain). Cycling moves every tone round the
palette at `--bg-cycle` cycles a minute: each tone travels round the cosine it sits on, so a
checker's squares swap light and dark through the colours between, and the fractals' escape bands
flow outward from the set (the set itself, Newton's basins and the Sierpinski triangle cycle like
the tiles). Sound colouring, in the Windows screensaver with a sound source: **pulse**, the
pattern's contrast swells with the loudness (0.35 to 1.6 times) and fades in quiet; **beat**, loud
sounds push the colour cycle on (up to 0.6 cycles a second at full loudness), so the colours lurch
with the beat, on top of any steady cycling; **pitch**, the colours shift round the palette with the
sound's place on the spectrum (half a cycle from bass to treble, smoothed over 0.6 s).

### Legend and wireframe

The legend lists every slot in `--show` order: a small wireframe of its solid, turning with the
solid and seen from the camera's direction (visible edges as `- | / \`, hidden edges dotted),
next to the live reading (`CPU 37%`, `NIC Wi-Fi ↓1.0 ↑0.5 MB/s`). Sizes 3–5 draw the label in
3×5 block letters with a compact reading (`NIC WI-FI 1.5M`, read + write MB/s). A terminal can't
change its font for part of the screen, so the size is measured in cells. When the entries don't
fit in one column they wrap into more columns, and entries that still don't fit are left out.

`--wireframe` traces each solid's edges into the picture and inverts the luminosity under them:
dark on bright faces, bright on shadow or a black background. Mid-grey cells are pushed at least
6 glyph levels away, so edges stay visible everywhere. Edges on the far side of a solid, or behind
another solid, are hidden.

### Solid tags

`--tags` (key `t`) labels every solid with its live reading (`__RAM 42%__`). Each tag travels with
its solid, on the diagonal pointing from the inside out: toward the picture's corner nearest the
solid (up and left for a solid in the upper left quarter, and so on), with its text running
outward and a short diagonal leader line (`/`, `\`, or `|` when steep; never horizontal) that only
spans the gap from the tag's inner corner to the solid's surface or wireframe. Tags are placed for
the solid at full size, so they hold still while solids grow and shrink with their load and only
move with the camera. Each tag box sits as close to its solid as it can while staying clear of it
and of every other solid; when that diagonal is blocked it takes the other corner on the same side,
never one toward the centre. Leader lines never cross each other when any other spot allows it. Tags avoid each other and the edges of the picture, keep their corner until
a solid is well past the centre, and are drawn over everything, legend included.

With a colour gradient, `--tag-color` picks the tag colour: `complement` (default) uses the hue
opposite the gradient's dominant one, `theme` its most vivid bright colour, `white` plain white, or a
`#RRGGBB` of your own. Every choice is lifted toward white until it reaches at least 11:1 contrast
against the black background. Monochrome tags use the terminal's text colour. `--tag-blocks` draws
the text as three-row block letters made of ordinary glyphs (`_ | / \ ( )`), easier to read when the
font is only a few pixels high:

```
  _   _               _
 |_) |_| |\/|    |_|  _) o/
 | \ | | |  |      | (_  /o
```
### Metrics

| Metric | Scale | Spin | Default solid |
|---|---|---|---|
| `cpu[:N]` | utilisation (minus platomon's own); `cpu:N` one logical core | utilisation | icosahedron |
| `ram` | used ÷ total | rate of change | cube |
| `disk` | all disks, read+write | Y = read, X = write | octahedron |
| `net` | all adapters, rx+tx | Y = rx, X = tx | tetrahedron |
| `gpu` | busiest GPU's utilisation | memory-controller util, else utilisation | dodecahedron |
| `nic[:NAME]` | one adapter, rx+tx | Y = rx, X = tx | rhombic-dodecahedron |
| `disk-dev[:NAME]` | one disk/volume, read+write | Y = read, X = write | truncated-cube |
| `cpu-temp`, `gpu-temp` | temperature, 30 °C → 0 to 95 °C → 1 | temperature | truncated-tetrahedron, truncated-dodecahedron |
| `cpu-freq`, `gpu-freq` | clock ÷ the most it reaches (the CPU's nominal clock, the GPU's rated maximum, else 1 GHz, raised by any higher clock seen) | clock | cuboctahedron, icosidodecahedron |
| `cpu-volt`, `gpu-volt` | core voltage across the range seen since the start (at least 0.25 V wide) | voltage | truncated-octahedron, rhombic-triacontahedron |
| `disk-temp[:NAME]` | one disk's temperature (without a name, the hottest's), 30 °C → 0 to 95 °C → 1 | temperature | rhombicuboctahedron |
| `sound[:CHANNEL]` | the sound's level, auto-gained to the last few seconds | level | truncated-icosahedron |
| `sound-bass`, `sound-mid`, `sound-treble` `[:CHANNEL]` | one part of the spectrum (below 250 Hz, to 4 kHz, above), auto-gained | level | cube, octahedron, icosahedron |
| `sound-pitch[:CHANNEL]` | where the sound sits on the spectrum, 0 = bass to 1 = treble | pitch | dodecahedron |

`nic` and `disk-dev` without a name follow the busiest instance and can appear several times with
different names. `platomon --list sensors` shows the names this machine has. Disks also match by
mount point, e.g. `disk-dev:C:\` or `disk-dev:/home`, and `disk-temp` takes the same names.

The sound metrics hear the Windows screensaver's sound source, so solids there can be driven by
sound alone, with no performance metric; platomon itself has no sound source, so here they stay
silent. `CHANNEL` picks a channel: `mix`, `left`, `right`, `centre`, `lfe`,
`rear-left`, `rear-right`, `side-left`, `side-right`, or `1` to `8`. They follow the sound at the
screensaver's own response, not `--smoothing`.

The first seven work on Linux, macOS and Windows with any GPU vendor. The temperatures, clocks and
voltages depend on what the machine reports:

| | Windows | Linux |
|---|---|---|
| CPU temperature | LibreHardwareMonitor / OpenHardwareMonitor (package temperature) while it runs, else the hottest ACPI thermal zone (many desktops have none) | thermal zones, `k10temp` / `coretemp` |
| CPU clock | PDH: nominal clock × *% Processor Performance* (so boost shows) | the cores' mean clock |
| CPU voltage | LibreHardwareMonitor / OpenHardwareMonitor only (the CPU's core voltage, else the motherboard's Vcore) | hwmon `Vcore` |
| GPU temperature, clock | NVIDIA: NVML. AMD: the driver's ADL (Overdrive 8 on Navi and later, 5/6 on older GCN such as the HD 7000s). Else the hardware monitor | `amdgpu` hwmon |
| GPU voltage | NVIDIA: NVAPI (an undocumented call: not every card and driver answers it). AMD: ADL. Else the hardware monitor | `amdgpu` hwmon |
| Disk temperature | the storage driver's (NVMe, some SATA), else the disk's SMART data; none behind a RAID controller or USB adapter | none yet |

With several GPUs the GPU metrics are all the busiest one's, never a mix: each NVIDIA card has its
own readings, and an AMD or Intel GPU beside it has its own.

Disk temperatures need no administrator rights (disks behind a RAID controller or a USB adapter
give none). A solid-state disk is read every 5 seconds and a
spinning one once a minute, but a spinning disk is left alone while it is asleep, or when nothing has
read or written it since the last reading, so that asking doesn't keep it awake; after 10 minutes
like that its reading becomes `n/a` until it is used again.

platomon samples this machine in its own process, through `daemon/driver` (the readings) and
`daemon/proto` (the metrics types).

`platomon --list sensors` prints what this machine gives. When a metric is unavailable on a
particular machine, its solid sits at minimum scale with idle spin and the stats bar shows `n/a`.

**Split CPU** (`--split-cpu`, or `split_cpu = true` in the config file): every
solid driven by the whole CPU becomes one solid per logical core (`cpu:0`, `cpu:1`, ...), alike in
shape and in its other inputs; their tags read `CPU0 12%`, `CPU1 40%`. Platomon's own share comes off
each core alike. At most 32 solids in all: with more cores than fit, the first cores that do.

### Per-solid inputs

Normally each solid's metric drives its size, spin and colour. With `--bind` (or `bindings = [...]`
in the config file) each solid gets its own inputs instead,
written `SHAPE|SIZE|SPIN|COLOUR|COMPLEXITY[|CURVATURE]`:

- `SHAPE`: a solid id, or `auto` (the metric's own solid while it is free, else the first free one).
- Each input: a metric (`cpu`, `nic:Ethernet`, ...), `delta:METRIC`, or `off`. Missing spin and
  colour inputs follow size, and a missing complexity input is off.
- **Size** sets the solid's size (off: always the smallest). **Spin** sets its spin (off: idle
  spin). **Colour** sets its colour when colouring by load (off: the gradient's start).
- **Complexity** changes the solid's shape: at rest it is `SHAPE` (the tetrahedron for `auto`), and
  more load steps it up through solids with more edges, to the most complex at full load. It only
  steps once the input is well past the middle between two shapes, so it does not flicker.
- **Curvature** (the optional sixth field) bends the solid's faces, from -10 to +10. 0 is the
  flat-faced solid. Toward +10 the faces bulge out until, at +10, it is the sphere through its
  corners. Toward -10 each face is dished in by a sphere through its corners, so the faces cave in
  and the edges pinch into concave arcs (hyperboloid-like); at -10 a dish is 60% of the way to the
  centre (or 80% of the face's corner radius, whichever is less). `VALUE` alone is fixed;
  `VALUE@INPUT` (`-8@cpu-temp`, `10@delta:gpu`) is flat while the input is idle and reaches
  `VALUE` at full load, following it every frame; `VALUE@INPUT@both` sweeps both ways, `-VALUE` when idle, flat at half load and `VALUE` at full load.
  `--curvature` sets it for every solid that sets none of its own. Both stay true distance
  bounds, so curved solids march, shadow and render on the GPU like flat ones; a dished solid
  costs about twice a flat one to trace.
- **Truncation** (the optional seventh field; give the sixth as `0` to leave curvature flat) cuts
  every corner off, from 0 (none) to 1, where each corner is cut down to its edges' midpoints: a
  cube becomes a cuboctahedron, a tetrahedron an octahedron, a dodecahedron or icosahedron an
  icosidodecahedron. The cut solid is scaled back out to the same circumsphere. The truncated
  solids are points on the way: a cube at 0.59 is exactly the truncated cube, and a tetrahedron,
  octahedron or icosahedron at 0.67 (a dodecahedron at 0.55) is its truncated self. `VALUE` alone
  is fixed; `VALUE@INPUT` (`0.8@ram`, `1@delta:net`) is untruncated while the input is idle and
  reaches `VALUE` at full load; `VALUE@INPUT@inv` inverts
  it, `VALUE` when idle and none at full load, so the solid sharpens as it gets busy.
  `--truncation` sets it for every solid that sets none of its own. Truncation combines with
  curvature, and like it changes smoothly rather than jumping.
- **`delta:`** uses how much the metric changed over the delta period (`--delta-period`, 10 s by
  default) instead of its value: the difference from the value that long ago, scaled to the largest
  change lately (which fades by 2% a second, never below 5% of the range). A steady load reads as 0,
  and a rise or fall as up to 1.

Several solids can share a metric, and a metric is read once however many solids use it. The tag,
the orbit centre and the activity weight follow a solid's size input (else its first input).

```powershell
platomon --bind "auto|cpu" --bind "cube|ram|delta:ram|ram" --bind "auto|delta:net|net|delta:net|cpu" --delta-period 30
platomon --bind "auto|cpu|cpu|cpu|off|10@cpu" --bind "cube|gpu|gpu|gpu|off|-8@gpu-temp" --curvature 4
platomon --bind "cube|cpu|cpu|cpu|off|0|1@cpu" --bind "icosahedron|ram|ram|ram|off|-4|0.67@gpu-temp@inv" --truncation 0.3
```

### Solids

| Family | IDs |
|---|---|
| Platonic | `tetrahedron`, `cube`, `octahedron`, `dodecahedron`, `icosahedron` |
| Archimedean | `truncated-tetrahedron`, `cuboctahedron`, `truncated-cube`, `truncated-octahedron`, `rhombicuboctahedron`, `icosidodecahedron`, `truncated-icosahedron`, `truncated-dodecahedron` |
| Catalan | `rhombic-dodecahedron`, `rhombic-triacontahedron` |

All 15 work everywhere a solid is named, and complexity still steps through all of them. Each of
the five `truncated-` ones is its parent at a truncation (see *Truncation* above), and
`--list solids` shows which.

### Rings

Solids are placed on concentric rings. Without `--ring`, slots fill ring 0 (up to 8), then ring 1,
and so on. Ring numbers only set the order of the rings; empty ones are skipped, so `--ring nic=5`
on its own just makes an outer ring. A ring holding a single solid puts it at the centre. Odd rings
are offset by half a step so neighbouring rings interleave.

### Aspect presets

`vga` 4:3, `svga` 4:3, `xga` 4:3, `sxga` 5:4, `wxga` 16:10, `hd` 16:9, `wxga+` 16:10, `fhd` 16:9,
`wuxga` 16:10, `qhd` 16:9, `uwfhd` 64:27, `uwqhd` 43:18, `uhd` 16:9, `square` 1:1, or any `W:H`.
`letterbox` shrinks the picture to the ratio inside the terminal; `crop` fills the terminal with a
picture framed for the ratio and cuts off the overflow.

### Examples

Instance names (`nic:NAME`, `disk-dev:NAME`) are machine-specific; `platomon --list sensors` prints
yours. The examples use Windows names (`Ethernet`, `C:\`); on Linux use e.g. `nic:eth0` and
`disk-dev:/` or `disk-dev:nvme0n1p2`. Quote any argument that contains `\` or spaces, and quote
`--show` lists in PowerShell, which otherwise splits `cpu,ram,disk` into separate arguments.

**Getting started**

```
platomon --stats                                   # default 5 solids, stats bar on
platomon --list sensors                            # this machine's disks and adapters
platomon --list solids                             # all 15 solids with face/vertex counts
platomon --print-config > my.toml                  # start a config from the current settings
```

**Choosing metrics, solids and rings**

```
# CPU alone in the centre, everything else on a ring around it
platomon --show "cpu,ram,disk,net,gpu" --ring cpu=0 --ring ram=1 --ring disk=1 --ring net=1 --ring gpu=1

# One solid per disk on an outer ring, all truncated octahedra except C:
platomon --show "cpu,ram,gpu,disk-dev:C:\,disk-dev:D:\,disk-dev:E:\" --ring disk-dev=1 --solid disk-dev=truncated-octahedron --solid "disk-dev:C:\=rhombicuboctahedron"

# Two adapters, compared side by side
platomon --show "cpu,nic:Ethernet,nic:Wi-Fi" --solid nic:Ethernet=rhombic-dodecahedron --solid nic:Wi-Fi=rhombic-triacontahedron --stats

# Archimedean-only theme for the classic five metrics
platomon --solid cpu=truncated-icosahedron --solid ram=cuboctahedron --solid disk=truncated-octahedron --solid net=truncated-tetrahedron --solid gpu=icosidodecahedron

# All 15 solids on three rings: 1 in the centre, 6 in the middle, 8 outside.
# Named instances that don't exist on a machine simply show n/a at minimum size.
platomon --camera orbit --orbit-period 45 --stats --show "cpu,ram,disk,net,gpu,nic:Ethernet,disk-dev:C:\,nic,disk-dev,disk-dev:D:\,disk-dev:X:\,disk-dev:Z:\,nic:Wi-Fi,nic:vEthernet,nic:Bluetooth" --ring cpu=0 --ring ram=1 --ring disk=1 --ring net=1 --ring gpu=1 --ring nic:Ethernet=1 --ring "disk-dev:C:\=1" --ring nic=2 --ring disk-dev=2 --solid cpu=icosahedron --solid ram=cube --solid disk=octahedron --solid net=tetrahedron --solid gpu=dodecahedron --solid nic:Ethernet=rhombic-dodecahedron --solid "disk-dev:C:\=truncated-cube" --solid nic=rhombic-triacontahedron --solid disk-dev=cuboctahedron --solid "disk-dev:D:\=truncated-octahedron" --solid "disk-dev:X:\=rhombicuboctahedron" --solid "disk-dev:Z:\=icosidodecahedron" --solid nic:Wi-Fi=truncated-icosahedron --solid nic:vEthernet=truncated-dodecahedron --solid nic:Bluetooth=truncated-tetrahedron
```

**Camera and display ratio**

```
platomon --camera orbit --orbit-period 90 --aspect uwqhd               # slow orbit, ultrawide letterbox
platomon --camera orbit --orbit-dir ccw --orbit-bob 0 --aspect fhd     # level ccw circle, 16:9
platomon --camera orbit --seed 7                                       # random direction, same every run
platomon --aspect 21:9 --aspect-mode crop                              # fill the terminal, framed for 21:9
platomon --aspect vga --orbit-height 9 --orbit-radius 7                # 4:3, steep top-down static view
platomon --camera orbit --orbit-period 20 --orbit-radius 14 --orbit-height 3 --orbit-bob 1.5   # low, wide, bobbing fly-around
```

**Background**

```
platomon --bg-lum 1                                                    # dark floor, solids pop
platomon --bg-lum 0 --camera orbit                                     # no floor: solids floating in a void
platomon --bg-lum 8 --bg-pattern checker --bg-contrast 0.8 --bg-scale 2
platomon --bg-pattern hex --bg-scale 1.2 --bg-scroll 0.3:0.3           # three-tone hexes drifting diagonally
platomon --bg-pattern brick --bg-sway 0.6 --bg-sway-period 6           # floor swaying in a slow circle
platomon --bg-pattern quasicrystal --bg-lum 7 --bg-contrast 1 --bg-scale 3   # flowing 7-fold quasicrystal floor
platomon --bg-pattern quasicrystal --bg-waves 5 --bg-wave-speed 0 --bg-rotate ccw  # still Penrose-like 5-fold floor, turning
platomon --bg-pattern rain --bg-lum 7 --bg-contrast 1 --bg-drops 20        # a shower of ripples
platomon --bg-pattern ocean --bg-lum 6 --bg-contrast 0.9 --bg-scale 2      # rolling swell
platomon --bg-pattern fractal --bg-lum 7 --bg-contrast 1 --bg-wave-speed 2   # a Julia set changing shape quickly
platomon --bg-pattern fractal --bg-fractal mandelbrot --bg-zoom --bg-zoom-rate 12 --bg-contrast 1   # dive into the Mandelbrot set
platomon --bg-pattern fractal --bg-fractal sierpinski --bg-zoom --bg-scale 2   # a dive into the Sierpinski triangle that never ends
platomon --bg-pattern hex --bg-contrast 1 --bg-cycle 6   # hexagons cycling slowly through the palette
platomon --bg-pattern triangles --bg-scale 0.6 --bg-contrast 1 --bg-scroll -0.5:0
platomon --bg-pattern radial --bg-rotate ccw --bg-rotate-period 20 --camera orbit --orbit-dir cw   # floor and camera turn against each other
platomon --bg-pattern diamond --bg-rotate cw --bg-rotate-period 30 --bg-scroll 0.4:0 --bg-sway 0.5 # rotate, scroll and sway at once
```

**Focus camera, sphere layout and colour**

```
platomon --camera focus                                                # glide toward the busiest solid
platomon --camera focus --focus-zoom 1 --focus-tau 3                   # slow, full close-ups
platomon --camera tilt --orbit-period 40                               # orbit, rising 20-80 degrees over 40 s
platomon --camera resonance --orbit-period 60                          # three 20-degree waves per minute-long orbit
platomon --layout sphere --show "cpu,ram,disk,net,gpu,nic,disk-dev"    # one shell of 7
platomon --layout sphere --ring cpu=0 --ring ram=1 --ring disk=1 --ring net=1 --ring gpu=1   # CPU at the centre of a shell
platomon --color inferno                                               # brightness through inferno
platomon --color-by load                                               # each solid green → red with its load (traffic)
platomon --color viridis --color-by load --colors 64                   # 64-colour palette
platomon --color plasma --color-by spin --bg-color ice                 # solids by spin, floor in ice
platomon --color-by load --bg-color off                                # solids only, background uncoloured
platomon --color "#001020:#0080ff:#ffffff" --bg-lum 1                  # custom three-stop gradient
platomon --layout sphere --camera focus --color-by load --legend --wireframe   # everything at once
```

**Legend and wireframe**

```
platomon --legend --wireframe                                          # both overlays, default size/corner
platomon --legend-pos br --legend-size 1 --legend-opacity 0.5          # compact, half see-through, bottom right
platomon --legend-pos tr --legend-size 4 --legend-opacity 1            # block-letter labels on a solid panel
platomon --wireframe --bg-lum 0 --camera orbit                         # bright edges on solids floating in a void
platomon --show "cpu,ram,disk,net,gpu,nic,disk-dev" --legend-size 3 --legend-pos bl --wireframe --stats
platomon --tags --color inferno --camera orbit                         # metric tags that follow the solids
platomon --tags --tag-blocks --tag-color theme --color viridis         # block-letter tags in the theme's colour
```

**Shading and performance**

```
platomon --ramp " .:-=+*#%@"                                           # the original 10-level ramp
platomon --ramp " ░▒▓█"                                                # Unicode block shading (needs a font with these glyphs)
platomon --spp 4 --bounces 3 --fps-max 60                              # smoother, slower, capped at 60 fps
platomon --spp 1 --bounces 1 --fps-max 30                              # light on CPU
platomon --fps-min 30 --fps-max 30                                     # constant 30 fps, ignore activity
platomon --fps-invert --fps-max 60                                     # fast when idle, slows to 5 fps under load
```

**Snapshots (no terminal needed)**

```
platomon --snapshot 120x40 > frame.txt                                 # one frame of the default scene
platomon --snapshot 160x48 --snapshot-time 10 --camera orbit --orbit-period 40 --bg-pattern radial --bg-rotate ccw   # 10 s into an animation
```

**Maximum density fullscreen (Windows console)**

On a 2560×1440 display the classic Windows console's smallest bitmap font (Terminal, 4×6 px)
gives a 640 × 240 grid. Cells that size are 4:6 rather than 1:2, so pass the matching
`--char-aspect`. Set the font in the window's Properties › Font, press Alt+Enter for fullscreen, then:

```
platomon --char-aspect 0.6667 --bg-lum 1 --camera orbit --stats
```

At that resolution expect the adaptive quality to drop to `q-1`/`q-2` and tens of fps rather than 150.

## Config file

All options have TOML keys (dashes become underscores); see `config.example.toml`. Solid and ring
choices go in tables. A kind-wide key like `nic` applies to every `nic:*` slot, and an exact key
wins over it. Command-line options override the file.

```toml
show = ["cpu", "ram", "nic:Ethernet", "nic:Wi-Fi"]
camera = "orbit"
aspect = "wxga"
bg_lum = 3.0
bg_pattern = "hex"
bg_scroll = [0.3, 0.0]
bg_rotate = "ccw"

[solids]
cpu = "truncated-icosahedron"
nic = "rhombic-dodecahedron"

[rings]
nic = 1

[weights]   # activity-score weight per metric kind
cpu = 2.0
```

## Build

```
cargo build --release                       # with NVIDIA NVML support (loaded at runtime)
cargo build --release --no-default-features # without
cargo test
cargo bench --bench render
cargo run --release --example ground_bench  # frame time with the background off, solid and in each pattern
```

## Notes

- **GPU backends**: NVML for NVIDIA cards (feature `nvidia`, no link-time dependency); for the rest
  Linux sysfs `gpu_busy_percent` (AMD), else sysinfo `Gpus` (Windows PDH, macOS).
- **Feedback guard**: platomon's own CPU (per-core % ÷ cores) is subtracted from system CPU.
- **Activity score**: weighted mean over available metrics. For RAM it uses the rate of change, since
  a fill level isn't activity.
- **Background plane**: rays only test the solids whose bounding spheres they pass through, and only
  over that stretch; two per-frame lookup tables list the solids each 8×8-cell screen tile can show
  and the solids that can shadow each cell of a 128×128 grid on the ground, so most background
  pixels test no solid at all; ground bounces and light sampling use precomputed direction tables.
  A 640×240 frame with 16 solids and a checkerboard renders in about 6 ms instead of 14 ms.
- **Adaptive quality**: when render time exceeds ~90% of the frame budget, spp drops to 1, then
  bounces to 1 (`q-1` / `q-2` in the stats bar); restored once there is headroom.
- **Polyhedra** are intersections of face planes. Vertices are recovered from the planes, and tests
  check face/vertex counts, unit circumradius and equal edge lengths for every solid.
- Every frame repaints the whole terminal area, margins included, so it doesn't depend on the terminal
  honouring clear-screen codes. Terminal size is polled each frame, for hosts that don't send resize
  events.
