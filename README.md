# multi_noise_viz_gui (Rust)

Rust/egui version of `utils/multi_noise_viz_gui.py`.

## Run

From this folder:

```powershell
cargo run --release
```

## What it matches

- Left panel controls (scrollable): seed, size, slice_y, lacunarity, gain; per-layer scales & octaves; weights; erosion flattens; Auto Update + Update button.
- Right panel visualization:
  - Top row: 4 heatmaps (Continentalness, Erosion, Peaks/Valleys, Stacked)
  - Bottom row: 1D slice line plot with the same 4 series.
