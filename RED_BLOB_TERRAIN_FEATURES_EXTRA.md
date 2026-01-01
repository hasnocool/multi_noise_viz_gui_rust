# Extra terrain/noise features to explore (non-copied suggestions)

This file lists additional, commonly useful terrain-from-noise enhancements that fit the same interactive visualization goals as `RED_BLOB_TERRAIN_FEATURES.md`.

> Design goal: expose each field as a heatmap, and keep intermediate buffers so parameters can be toggled without recomputing everything unnecessarily.

> Notation: value ranges are written as **[0.0, 1.0]** or **[-1.0, 1.0]** (to avoid confusion with Rust’s `0..1` range syntax).

---

## A) Normalization & value management (make maps comparable)

**Why:** Noise stacks often drift in min/max depending on octaves, lacunarity, and masks; sliders feel “unstable”.

**Add:**

- Per-layer min/max tracking + optional normalization modes:
  - `None`
  - `MinMax` (map observed min..max to [0.0, 1.0])
  - `StdDev` (z-score remap using mean/stddev, then clamp to [0.0, 1.0])
- UI: show live min/max (and optionally mean/stddev) readouts for each buffer

**Implementation notes:**

- Guard against degenerate ranges: if `max <= min + eps`, return 0.0 (or 0.5) instead of dividing by ~0.
- Normalization should be **explicit** and optionally cached so comparisons stay meaningful.

---

## B) Sea level, beaches, and coastal transition

**Why:** A single elevation threshold creates harsh coastlines.

**Add:**

- Parameter: `sea_level01` in **[0.0, 1.0]**
- Parameter: `beach_width01` in **[0.0, 1.0]** (typically small)
- Compute:
  - `is_water = elevation01 < sea_level01`
  - `coast01 = 1.0 - smoothstep(sea_level01, sea_level01 + beach_width01, elevation01)`

**UI:**

- Toggle “show coast mask” heatmap

**Definitions:**

- `smoothstep(edge0, edge1, x)`:
  - `t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0)`
  - `t * t * (3.0 - 2.0 * t)`
- If `beach_width01 == 0.0`, treat the coast as a hard step to avoid divide-by-zero.

---

## C) Slope, aspect, and hillshading (lighting)

**Why:** Hillshading makes structure readable; slope/aspect are useful for biomes and cliffs.

**Add:**

- Compute approximate gradient from elevation buffer (finite differences; consider using texel size)
- Outputs:
  - `slope01` (steepness; remap/clamp to [0.0, 1.0] with a tunable scale)
  - `aspect01` (direction; visualize as hue or angle)
  - `hillshade01` (dot(N, light_dir) remapped to [0.0, 1.0])

**UI:**

- Light direction controls (azimuth + elevation) and an intensity slider

**Implementation notes:**

- Use consistent coordinate conventions (y-down vs y-up) so aspect/hillshade aren’t mirrored unexpectedly.
- Consider an optional “height exaggeration” parameter for shading only.

---

## D) Cliffs/rock exposure based on slope + elevation

**Why:** Rock bands and cliffs add realism without full erosion.

**Add:**

- Parameter: `rock_slope_threshold01` in **[0.0, 1.0]**
- Parameter: `rock_height_threshold01` in **[0.0, 1.0]**
- Mask:
  - `is_rock = slope01 > rock_slope_threshold01 && elevation01 > rock_height_threshold01`
- Blend: override biome/terrain color with rock color where `is_rock == true`

---

## E) Domain warping (a.k.a. coordinate distortion)

**Why:** Breaks up “blobby” fBm and reduces obvious octave banding.

**Add:**

- Warp field: a 2D offset sampled from noise (e.g., two independent noise calls for x/y)
- Parameters:
  - `warp_amp` (in pixels, or normalized units — pick one and document it)
  - `warp_freq`
- Sample base fields at `(x + warp_dx, y + warp_dy)`

**UI:**

- Toggle warp per-layer (elevation/moisture/temp)

**Implementation notes:**

- Document units clearly:
  - **Pixel warp:** `warp_dx = warp_amp_px * warp_noise(x, y)`
  - **Normalized warp:** `warp_dx = warp_amp01 * width * warp_noise(x, y)`
- Clamp or wrap sampling coordinates intentionally (edge behavior matters).

---

## F) Feature size controls (lacunarity/gain + octave weighting)

**Why:** Separating “continent scale” from “detail scale” helps art direction.

**Add:**

- Expose:
  - `lacunarity` (frequency multiplier per octave)
  - `gain` / `persistence` (amplitude multiplier per octave)
- Add octave weighting curve presets:
  - `Flat`
  - `LowFreqDominant`
  - `HighFreqDominant`
- UI: preset dropdown + manual sliders

**Implementation notes:**

- If you allow both `gain` and custom weights, define precedence (e.g., weights multiply the usual gain schedule).

---

## G) River candidates from flow accumulation (simple hydrology)

**Why:** Rivers add strong plausibility cues; can be derived from a heightfield.

**Add (simple version):**

- Compute downhill direction per cell (steepest neighbor among 8 neighbors, or D4)
- Accumulate flow counts (topological order over cells sorted by height, or iterative relaxation)
- Outputs:
  - `flow_accum` heatmap (visualize with log scaling)
  - `river_mask = flow_accum > river_threshold && elevation01 > sea_level01`
- UI: `river_threshold`, optional `max_river_width_px`

**Implementation notes:**

- For visualization, use `log1p(flow_accum)` then normalize to [0.0, 1.0].
- Decide whether flats/sinks are allowed; optionally add a cheap “fill sinks” step later.

---

## H) Erosion-lite (optional, fast approximations)

**Why:** Full hydraulic erosion is heavier; “lite” versions can still improve results.

**Add (cheap options):**

- Thermal erosion step (talus angle): diffuse from steep cells to neighbors
- Smoothing only above a slope threshold (reduces spikes, preserves flats)
- UI: iterations + strength sliders, plus “before/after” diff heatmap

**Implementation notes:**

- Keep erosion steps deterministic and seed-independent (so runs are reproducible given the same params).

---

## I) Biome refinement: temperature + moisture + elevation (3D rules)

**Why:** Two inputs can still feel banded; adding temperature reduces artifacts.

**Add:**

- Classifier inputs: `(elevation01, moisture01, temp01)`
- UI:
  - mode: `2D (E,M)` vs `2D (E,T)` vs `3D (E,M,T)`
  - debug view: biome id map (indexed colors)

**Implementation notes:**

- Document tie-breaking/order when multiple rules match.
- Keep thresholds in [0.0, 1.0] for consistent sliders.

---

## J) Color ramps, contours, and debugging overlays

**Why:** Visualization tooling matters as much as generation.

**Add:**

- Selectable palettes:
  - grayscale
  - heatmap
  - terrain ramp
- Contour lines:
  - parameter: `contour_step01` (> 0.0)
  - draw lines where `fract(elevation01 / contour_step01)` is near 0.0 (with a line thickness)
- Overlay toggles:
  - coast, rivers, slope, rock, biome boundaries
- Optional: per-panel cursor readout (x, y + sampled values from all buffers)

**Definitions:**

- `fract(x) = x - floor(x)` (in [0.0, 1.0) for finite `x`)

**Implementation notes:**

- Guard `contour_step01` against 0.0 to avoid division by zero.

---

## K) Export & reproducibility

**Why:** Compare parameter sets and share results.

**Add:**

- Export PNG per-layer + composite
- Export “settings preset” as JSON or RON
- Include seed + all params in filenames (optional)

---

## L) Performance/caching notes (for the Rust GUI)

- Cache fields by: `(seed, frequency, octaves, lacunarity, gain, warp params, offsets, normalization mode)`.
- Keep a dependency graph: if only coloring changes, don’t recompute noise.
- Consider computing buffers in tiles or using `rayon` for CPU parallelism (if not already).
- Track “dirty flags” per buffer so UI interactions remain responsive.

---
