# Enhancements to implement (based on Red Blob Games: “Terrain from noise”)

This Rust app currently visualizes 3–4 noise-derived layers plus a stacked result (similar to `multi_noise_viz_gui.py`).
The Red Blob Games article outlines additional noise-driven steps that improve terrain realism and variety.

This doc is a **checklist** of what to add to the Rust visualization so these ideas can be explored interactively.
(Notes are paraphrased/summarized from the article — not copied verbatim.)

---

## 1) Elevation shaping (redistribution)

**Why:** Raw fBm tends to produce “all hills” without broad flat lowlands.

**Add:** A post-process curve on elevation, e.g., power/exponent shaping.

- Parameter: `elevation_exponent` (typical > 1.0 pushes mid-values down)
- Optional: `elevation_fudge` multiplier applied before exponent
- UI: slider/spinner; show both “before shaping” and “after shaping” maps

**Implementation sketch:**

- Compute `elevation01_raw` in **[0.0, 1.0]**
- Apply shaping:
  - `elevation01_shaped = clamp((elevation01_raw * elevation_fudge).powf(elevation_exponent), 0.0, 1.0)`

> Note: Prefer writing ranges as “[0.0, 1.0]” in docs to avoid confusion with Rust’s `0..1` range syntax.

---

## 2) Separate noise fields: moisture (and optional others)

**Why:** Elevation-only coloring produces biome “bands” that look artificial.

**Add:** A second independent noise field `moisture01`.

- Separate seed offset (or separate seed entirely)
- Optional: separate frequency/octaves/amplitudes for finer control

**Visualization upgrades:**

- Add a 5th heatmap: `moisture01`
- Add a “biome preview” panel that maps `(elevation01, moisture01) -> color`

---

## 3) Biome lookup (2D classification)

**Why:** Elevation + moisture enables deserts, forests, tundra, etc. in plausible distributions.

**Add:** A simple biome classifier.

- Inputs: `elevation01` and `moisture01`
- Output: biome enum + display color

**UI ideas:**

- Toggle: `show_biomes`
- Optional (later): editable threshold table / 2D LUT editor

---

## 4) Climate / latitude temperature bias

**Why:** Makes poles colder than equator, and mountains colder than lowlands.

**Add:** A latitude function `lat01` based on y position:

- `lat01 = y / (height - 1)` in **[0.0, 1.0]**

Define a temperature proxy (example):

- `lat_curve = sin(pi * lat01)` (0 at poles, 1 near equator)
- `temp01 = clamp(lerp(temp_poles, temp_equator, lat_curve) - elevation_influence * elevation01, 0.0, 1.0)`

Where:

- `lerp(a, b, t) = a + (b - a) * t`

**Visualization upgrades:**

- Add heatmap: `temp01`
- Add biome mode that uses temperature instead of (or in addition to) moisture

---

## 5) Island mask / boundary shaping (distance fields)

**Why:** Useful for maps that fade to ocean near edges (“island” worlds).

**Add:** A distance-from-center field `dist01` and blend it into elevation.

Distance options:

- “Square bump” distance (fills a square map more evenly)
- Radial distance (rounder islands)

**Parameters:**

- `island_mix` (0.0 = no mask, 1.0 = full mask)
- Optional: `island_exponent`, `island_bias`

**Implementation sketch:**

- Build `dist01` in **[0.0, 1.0]** (0 at center, 1 at edge)
- Build `shape01 = 1.0 - dist01` (high in center, low at edges)
- Optional shaping:
  - `shape01 = clamp((shape01 + island_bias).powf(island_exponent), 0.0, 1.0)`
- Blend into elevation:
  - `elevation01 = lerp(elevation01, shape01, island_mix)`

---

## 6) Ridged noise variants

**Why:** Produces sharper mountain ridges than plain fBm.

**Add:**

- Ridged transform:
  - `ridged = 1.0 - abs(n)` (assuming `n` in [-1.0, 1.0])
- Optional: ridge-aware octave mixing (higher-frequency detail stronger where ridged is high)

**UI:**

- Toggle: `use_ridged_for_peaks`
- Slider: `ridge_sharpness` (if adding additional shaping)

---

## 7) Terracing

**Why:** Stylized “stepped” elevation (useful for voxel worlds and certain art styles).

**Add:**

- Parameter: `terrace_levels` (e.g., 4..32; store as integer)
- Apply after shaping:
  - `e = round(e * levels) / levels`

**Optional improvement:** apply terracing only within selected elevation ranges, or smoothstep between steps.

---

## 8) Wraparound / tileable maps (advanced)

**Why:** Makes east-west (and optionally north-south) edges match.

**Add (later):**

- “Cylinder” mapping for x-wrap
- “Torus” mapping for x+y-wrap

**Note:** This typically needs 3D/4D noise (or a tileable noise technique). A basic inline 2D Perlin won’t tile by default.

---

## 9) Infinite scrolling (camera offset)

**Why:** Explore terrain without conceptually “regenerating worlds”.

**Add:** Camera offset `(cx, cy)` that shifts sampling coordinates:

- `noise(nx - cx, ny - cy)`

**UI:**

- Drag controls or WASD-like incremental nudges
- Or click-drag the map to pan

---

## 10) Object placement noise (trees/rocks) (optional)

**Why:** Use a high-frequency field to pick “feature points” (or switch to Poisson-disc later).

**Add:**

- High-frequency noise map
- Local-maximum detector within radius `R`

**Visualization:**

- Overlay points on top of biome/height map

---

## Suggested implementation order for this repo

1. Elevation shaping (exponent + fudge)
2. Moisture noise + biome preview
3. Island mask controls
4. Terracing toggle
5. Temperature/latitude field
6. Optional: camera offset (infinite scrolling)

## Notes for the Rust UI

- Keep intermediate buffers (elevation raw/shaped, moisture, landmask, temperature) to enable toggles and comparisons.
- Cache results and recompute only when parameters change (already partially done).
- Add “Export PNG” later for easier comparisons against Python outputs.
