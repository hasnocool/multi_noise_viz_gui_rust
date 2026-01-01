use std::hash::{Hash, Hasher};

use colorgrad::{Color, Gradient};
use eframe::egui;
use egui::{ColorImage, TextureHandle, TextureOptions};
use egui_plot::{Legend, Line, Plot, PlotPoints};

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + t * (b - a)
}

fn hash_u32(mut x: u32, seed: u32) -> u32 {
    x = (x ^ seed).wrapping_mul(0x9E37_79B1);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 13;
    x = x.wrapping_mul(0xC2B2_AE35);
    x ^= x >> 16;
    x
}

fn perlin2d(x: f32, y: f32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let xf = x - x0 as f32;
    let yf = y - y0 as f32;

    fn h(ix: i32, iy: i32, seed: u32) -> u32 {
        let v = (ix as i64).wrapping_mul(73_856_093).wrapping_add((iy as i64).wrapping_mul(19_349_663));
        hash_u32(v as u32, seed)
    }

    // 8 gradients like the Python version
    const GRADS: [(f32, f32); 8] = [
        (1.0, 0.0),
        (-1.0, 0.0),
        (0.0, 1.0),
        (0.0, -1.0),
        (0.707_106_77, 0.707_106_77),
        (-0.707_106_77, 0.707_106_77),
        (0.707_106_77, -0.707_106_77),
        (-0.707_106_77, -0.707_106_77),
    ];

    let h00 = h(x0, y0, seed);
    let h10 = h(x0 + 1, y0, seed);
    let h01 = h(x0, y0 + 1, seed);
    let h11 = h(x0 + 1, y0 + 1, seed);

    let grad_dot = |hashv: u32, dx: f32, dy: f32| -> f32 {
        let gi = (hashv % 8) as usize;
        let (gx, gy) = GRADS[gi];
        gx * dx + gy * dy
    };

    let n00 = grad_dot(h00, xf, yf);
    let n10 = grad_dot(h10, xf - 1.0, yf);
    let n01 = grad_dot(h01, xf, yf - 1.0);
    let n11 = grad_dot(h11, xf - 1.0, yf - 1.0);

    let u = fade(xf);
    let v = fade(yf);

    let nx0 = lerp(n00, n10, u);
    let nx1 = lerp(n01, n11, u);
    lerp(nx0, nx1, v)
}

fn perlin3d(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let z0 = z.floor() as i32;
    let xf = x - x0 as f32;
    let yf = y - y0 as f32;
    let zf = z - z0 as f32;

    fn h(ix: i32, iy: i32, iz: i32, seed: u32) -> u32 {
        // Large-ish primes; matches the general hashing style used elsewhere.
        let v = (ix as i64)
            .wrapping_mul(73_856_093)
            .wrapping_add((iy as i64).wrapping_mul(19_349_663))
            .wrapping_add((iz as i64).wrapping_mul(83_492_791));
        hash_u32(v as u32, seed)
    }

    // 12 gradient directions (classic Perlin-style set)
    const GRADS: [(f32, f32, f32); 12] = [
        (1.0, 1.0, 0.0),
        (-1.0, 1.0, 0.0),
        (1.0, -1.0, 0.0),
        (-1.0, -1.0, 0.0),
        (1.0, 0.0, 1.0),
        (-1.0, 0.0, 1.0),
        (1.0, 0.0, -1.0),
        (-1.0, 0.0, -1.0),
        (0.0, 1.0, 1.0),
        (0.0, -1.0, 1.0),
        (0.0, 1.0, -1.0),
        (0.0, -1.0, -1.0),
    ];

    let grad_dot = |hashv: u32, dx: f32, dy: f32, dz: f32| -> f32 {
        let gi = (hashv % 12) as usize;
        let (gx, gy, gz) = GRADS[gi];
        gx * dx + gy * dy + gz * dz
    };

    let h000 = h(x0, y0, z0, seed);
    let h100 = h(x0 + 1, y0, z0, seed);
    let h010 = h(x0, y0 + 1, z0, seed);
    let h110 = h(x0 + 1, y0 + 1, z0, seed);
    let h001 = h(x0, y0, z0 + 1, seed);
    let h101 = h(x0 + 1, y0, z0 + 1, seed);
    let h011 = h(x0, y0 + 1, z0 + 1, seed);
    let h111 = h(x0 + 1, y0 + 1, z0 + 1, seed);

    let n000 = grad_dot(h000, xf, yf, zf);
    let n100 = grad_dot(h100, xf - 1.0, yf, zf);
    let n010 = grad_dot(h010, xf, yf - 1.0, zf);
    let n110 = grad_dot(h110, xf - 1.0, yf - 1.0, zf);
    let n001 = grad_dot(h001, xf, yf, zf - 1.0);
    let n101 = grad_dot(h101, xf - 1.0, yf, zf - 1.0);
    let n011 = grad_dot(h011, xf, yf - 1.0, zf - 1.0);
    let n111 = grad_dot(h111, xf - 1.0, yf - 1.0, zf - 1.0);

    let u = fade(xf);
    let v = fade(yf);
    let w = fade(zf);

    let nx00 = lerp(n000, n100, u);
    let nx10 = lerp(n010, n110, u);
    let nx01 = lerp(n001, n101, u);
    let nx11 = lerp(n011, n111, u);
    let nxy0 = lerp(nx00, nx10, v);
    let nxy1 = lerp(nx01, nx11, v);
    lerp(nxy0, nxy1, w)
}

fn fbm2d(x: f32, y: f32, seed: u32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let mut out = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;

    for i in 0..octaves {
        let s = seed.wrapping_add(i.wrapping_mul(1013));
        out += amp * perlin2d(x * freq, y * freq, s);
        freq *= lacunarity;
        amp *= gain;
    }

    out
}

fn ridged_fbm2d(x: f32, y: f32, seed: u32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let mut out = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;

    for i in 0..octaves {
        let s = seed.wrapping_add(i.wrapping_mul(1013));
        let n = perlin2d(x * freq, y * freq, s);
        let r = 1.0 - n.abs();
        out += amp * r;
        freq *= lacunarity;
        amp *= gain;
    }

    out
}

fn fbm3d(x: f32, y: f32, z: f32, seed: u32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let mut out = 0.0f32;
    let mut amp = 1.0f32;
    let mut freq = 1.0f32;

    for i in 0..octaves {
        let s = seed.wrapping_add(i.wrapping_mul(1013));
        out += amp * perlin3d(x * freq, y * freq, z * freq, s);
        freq *= lacunarity;
        amp *= gain;
    }

    out
}

fn normalize01(mut a: Vec<f32>) -> Vec<f32> {
    let mut amin = f32::INFINITY;
    let mut amax = f32::NEG_INFINITY;
    for &v in &a {
        amin = amin.min(v);
        amax = amax.max(v);
    }
    if (amax - amin).abs() < 1e-12 {
        a.fill(0.0);
        return a;
    }
    for v in &mut a {
        *v = (*v - amin) / (amax - amin);
    }
    a
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn remap01_to(a01: f32, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * a01
}

fn scale_rgb(c: egui::Color32, s: f32) -> egui::Color32 {
    let s = s.clamp(0.0, 1.5);
    let r = (c.r() as f32 * s).round().clamp(0.0, 255.0) as u8;
    let g = (c.g() as f32 * s).round().clamp(0.0, 255.0) as u8;
    let b = (c.b() as f32 * s).round().clamp(0.0, 255.0) as u8;
    egui::Color32::from_rgba_unmultiplied(r, g, b, c.a())
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum VoxelMode {
    HeightColumns,
    DensityCaves,
}

fn chunk_sample_height01(stacked01: &[f32], map_size: usize, chunk_size: usize, x: usize, y: usize) -> f32 {
    let my = (y * map_size) / chunk_size;
    let mx = (x * map_size) / chunk_size;
    stacked01[my * map_size + mx].clamp(0.0, 1.0)
}

fn chunk_is_solid_density(
    height01: f32,
    x: usize,
    y: usize,
    z: usize,
    chunk_size: usize,
    max_height: usize,
    p: &Params,
) -> bool {
    let surface_z = (height01 * (max_height.saturating_sub(1)) as f32).round() as i32;
    let zi = z as i32;
    if zi > surface_z {
        return false;
    }

    // World coords (keep stable across chunk sizes by normalizing)
    let nx = if chunk_size <= 1 { 0.0 } else { x as f32 / (chunk_size as f32 - 1.0) };
    let ny = if chunk_size <= 1 { 0.0 } else { y as f32 / (chunk_size as f32 - 1.0) };
    let nz = if max_height <= 1 { 0.0 } else { z as f32 / (max_height as f32 - 1.0) };

    // Base density: positive below surface.
    let mut density = (surface_z - zi) as f32;

    if p.voxel_density_strength > 0.0 {
        let dn = fbm3d(
            nx * p.voxel_density_scale,
            ny * p.voxel_density_scale,
            nz * p.voxel_density_scale,
            p.seed.wrapping_add(91),
            p.voxel_density_octaves,
            p.lacunarity,
            p.gain,
        );
        // dn ~ [-1,1]; keep it subtle to avoid floating islands
        density += p.voxel_density_strength * dn * (max_height as f32 * 0.12);
    }

    if density <= 0.0 {
        return false;
    }

    if p.voxel_cave_strength > 0.0 {
        let depth_below_surface = (surface_z - zi) as usize;
        if depth_below_surface >= p.voxel_cave_min_depth_blocks as usize {
            let cn = fbm3d(
                nx * p.voxel_cave_scale,
                ny * p.voxel_cave_scale,
                nz * p.voxel_cave_scale,
                p.seed.wrapping_add(131),
                p.voxel_cave_octaves,
                p.lacunarity,
                p.gain,
            );
            let cave01 = (cn * 0.5 + 0.5).clamp(0.0, 1.0);
            let carve = cave01 > p.voxel_cave_threshold;
            if carve {
                // Strength acts like probability / aggressiveness.
                // For now: carve if above threshold and strength > 0.
                // (Keeps UI simple and predictable.)
                let keep = cave01 < (p.voxel_cave_threshold + (1.0 - p.voxel_cave_strength) * (1.0 - p.voxel_cave_threshold));
                if !keep {
                    return false;
                }
            }
        }
    }

    true
}

fn voxel_chunk_previews(
    stacked01: &[f32],
    map_size: usize,
    p: &Params,
    terrain: &Gradient,
) -> (ColorImage, ColorImage) {
    let chunk_size = p.voxel_chunk_size as usize;
    let max_height = p.voxel_max_height as usize;

    let sea_level01 = p.voxel_sea_level01;
    let sea_blocks = (sea_level01.clamp(0.0, 1.0) * (max_height.saturating_sub(1)) as f32).round() as usize;

    let slice_x = ((p.voxel_slice_x01.clamp(0.0, 1.0)) * (chunk_size.saturating_sub(1)) as f32).round() as usize;

    // Top-down: highest solid voxel per column
    let mut top_pixels = Vec::with_capacity(chunk_size * chunk_size);
    for y in 0..chunk_size {
        for x in 0..chunk_size {
            let h01 = chunk_sample_height01(stacked01, map_size, chunk_size, x, y);
            let mut top_z: Option<usize> = None;

            match p.voxel_mode {
                VoxelMode::HeightColumns => {
                    top_z = Some((h01 * (max_height.saturating_sub(1)) as f32).round() as usize);
                }
                VoxelMode::DensityCaves => {
                    for z in (0..max_height).rev() {
                        if chunk_is_solid_density(h01, x, y, z, chunk_size, max_height, p) {
                            top_z = Some(z);
                            break;
                        }
                    }
                }
            }

            let c = if let Some(z) = top_z {
                let base = if h01 < sea_level01 {
                    colormap_from_gradient(terrain, 0.08)
                } else {
                    colormap_from_gradient(terrain, h01)
                };
                let shade = 0.75 + 0.25 * (z as f32 / (max_height.saturating_sub(1).max(1)) as f32);
                scale_rgb(base, shade)
            } else {
                // No solid found: show water if below sea, else transparent
                if sea_blocks > 0 {
                    egui::Color32::from_rgba_unmultiplied(30, 90, 170, 220)
                } else {
                    egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0)
                }
            };

            top_pixels.push(c);
        }
    }

    let top_img = ColorImage {
        size: [chunk_size, chunk_size],
        pixels: top_pixels,
    };

    // Material colors derived from the same terrain gradient so slice + top-down match.
    let grass_c = colormap_from_gradient(terrain, 0.28);
    let sand_c = colormap_from_gradient(terrain, 0.52);
    let dirt_c = colormap_from_gradient(terrain, 0.62);
    let stone_c = colormap_from_gradient(terrain, 0.78);
    let snow_c = colormap_from_gradient(terrain, 0.95);

    // Slice preview as a square image (chunk_size x chunk_size) so it can be displayed
    // at the same size as the other previews without distortion.
    // X axis = y in the slice; Y axis = z (top to bottom)
    let mut slice_pixels = vec![egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0); chunk_size * chunk_size];
    for y in 0..chunk_size {
        let h01 = chunk_sample_height01(stacked01, map_size, chunk_size, slice_x, y);

        // Find the top-most solid block for material stratification.
        let top_solid_z: Option<usize> = match p.voxel_mode {
            VoxelMode::HeightColumns => Some((h01 * (max_height.saturating_sub(1)) as f32).round() as usize),
            VoxelMode::DensityCaves => {
                let mut tz: Option<usize> = None;
                for z in (0..max_height).rev() {
                    if chunk_is_solid_density(h01, slice_x, y, z, chunk_size, max_height, p) {
                        tz = Some(z);
                        break;
                    }
                }
                tz
            }
        };

        for py in 0..chunk_size {
            // Map square pixel row -> voxel z
            let z01 = if chunk_size <= 1 {
                0.0
            } else {
                (chunk_size - 1 - py) as f32 / (chunk_size as f32 - 1.0)
            };
            let z = (z01 * (max_height.saturating_sub(1)) as f32).round() as usize;
            let idx = py * chunk_size + y;

            let solid = match p.voxel_mode {
                VoxelMode::HeightColumns => {
                    let surface_z = (h01 * (max_height.saturating_sub(1)) as f32).round() as usize;
                    z <= surface_z
                }
                VoxelMode::DensityCaves => chunk_is_solid_density(h01, slice_x, y, z, chunk_size, max_height, p),
            };

            slice_pixels[idx] = if solid {
                // Choose surface material from height + sea level.
                // Then stratify below the top surface: top -> dirt/sand -> stone.
                let surface_mat = if h01 < sea_level01 + 0.03 {
                    sand_c
                } else if h01 > 0.90 {
                    snow_c
                } else if h01 > 0.75 {
                    stone_c
                } else {
                    grass_c
                };

                let base = if let Some(tz) = top_solid_z {
                    let depth = tz.saturating_sub(z);
                    if depth == 0 {
                        surface_mat
                    } else if depth <= 3 {
                        if surface_mat == sand_c { sand_c } else { dirt_c }
                    } else {
                        stone_c
                    }
                } else {
                    surface_mat
                };
                let shade = 0.75 + 0.25 * (z as f32 / (max_height.saturating_sub(1).max(1)) as f32);
                scale_rgb(base, shade)
            } else if z <= sea_blocks {
                // Match top-down water coloration (same gradient band), keep slightly transparent.
                let water = scale_rgb(colormap_from_gradient(terrain, 0.08), 0.95);
                egui::Color32::from_rgba_unmultiplied(water.r(), water.g(), water.b(), 220)
            } else {
                egui::Color32::from_rgba_unmultiplied(0, 0, 0, 0)
            };
        }
    }

    let slice_img = ColorImage {
        size: [chunk_size, chunk_size],
        pixels: slice_pixels,
    };

    (top_img, slice_img)
}

#[derive(Clone, Copy, Debug)]
struct Params {
    // Global
    seed: u32,
    size: u32,
    slice_y: f32,
    lacunarity: f32,
    gain: f32,

    // Layer params
    scale_cont: f32,
    scale_eros: f32,
    scale_pv: f32,
    oct_cont: u32,
    oct_eros: u32,
    oct_pv: u32,

    // Weights
    w_cont: f32,
    w_pv: f32,
    w_eros: f32,
    erosion_flattens: f32,

    // Voxel preview
    show_voxel_preview: bool,
    voxel_chunk_size: u32,
    voxel_max_height: u32,
    voxel_sea_level01: f32,
    voxel_slice_x01: f32,

    voxel_mode: VoxelMode,
    voxel_density_scale: f32,
    voxel_density_octaves: u32,
    voxel_density_strength: f32,
    voxel_cave_scale: f32,
    voxel_cave_octaves: u32,
    voxel_cave_threshold: f32,
    voxel_cave_strength: f32,
    voxel_cave_min_depth_blocks: u32,

    // 1D plot sampling for 3D fields (maps to z in [0..voxel_max_height))
    voxel_plot_z01: f32,

    auto_update: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            seed: 42,
            size: 256,
            slice_y: 0.5,
            lacunarity: 2.0,
            gain: 0.5,

            scale_cont: 3.0,
            scale_eros: 8.0,
            scale_pv: 18.0,
            oct_cont: 5,
            oct_eros: 4,
            oct_pv: 5,

            w_cont: 1.0,
            w_pv: 0.9,
            w_eros: 0.35,
            erosion_flattens: 0.85,

            show_voxel_preview: true,
            voxel_chunk_size: 48,
            voxel_max_height: 64,
            voxel_sea_level01: 0.45,
            voxel_slice_x01: 0.5,

            voxel_mode: VoxelMode::DensityCaves,
            voxel_density_scale: 5.0,
            voxel_density_octaves: 3,
            voxel_density_strength: 0.35,
            voxel_cave_scale: 10.0,
            voxel_cave_octaves: 3,
            voxel_cave_threshold: 0.62,
            voxel_cave_strength: 0.85,
            voxel_cave_min_depth_blocks: 4,

            voxel_plot_z01: 0.5,

            auto_update: true,
        }
    }
}

impl Params {
    fn clamp(self) -> Self {
        let size = (self.size / 64).max(1).min(16) * 64;
        let voxel_chunk_size = self.voxel_chunk_size.clamp(8, 128);
        let voxel_max_height = self.voxel_max_height.clamp(8, 256);
        Self {
            seed: self.seed.min(999_999),
            size,
            slice_y: self.slice_y.clamp(0.0, 1.0),
            lacunarity: self.lacunarity.clamp(1.0, 4.0),
            gain: self.gain.clamp(0.1, 1.0),

            scale_cont: self.scale_cont.clamp(0.5, 50.0),
            scale_eros: self.scale_eros.clamp(0.5, 50.0),
            scale_pv: self.scale_pv.clamp(0.5, 50.0),
            oct_cont: self.oct_cont.clamp(1, 12),
            oct_eros: self.oct_eros.clamp(1, 12),
            oct_pv: self.oct_pv.clamp(1, 12),

            w_cont: self.w_cont.clamp(0.0, 3.0),
            w_pv: self.w_pv.clamp(0.0, 3.0),
            w_eros: self.w_eros.clamp(0.0, 3.0),
            erosion_flattens: self.erosion_flattens.clamp(0.0, 1.0),

            show_voxel_preview: self.show_voxel_preview,
            voxel_chunk_size,
            voxel_max_height,
            voxel_sea_level01: self.voxel_sea_level01.clamp(0.0, 1.0),
            voxel_slice_x01: self.voxel_slice_x01.clamp(0.0, 1.0),

            voxel_mode: self.voxel_mode,
            voxel_density_scale: self.voxel_density_scale.clamp(0.25, 50.0),
            voxel_density_octaves: self.voxel_density_octaves.clamp(1, 8),
            voxel_density_strength: self.voxel_density_strength.clamp(0.0, 2.0),
            voxel_cave_scale: self.voxel_cave_scale.clamp(0.25, 80.0),
            voxel_cave_octaves: self.voxel_cave_octaves.clamp(1, 8),
            voxel_cave_threshold: self.voxel_cave_threshold.clamp(0.0, 1.0),
            voxel_cave_strength: self.voxel_cave_strength.clamp(0.0, 1.0),
            voxel_cave_min_depth_blocks: self.voxel_cave_min_depth_blocks.clamp(0, voxel_max_height.saturating_sub(1)),

            voxel_plot_z01: self.voxel_plot_z01.clamp(0.0, 1.0),

            auto_update: self.auto_update,
        }
    }
}

#[derive(Default)]
struct Computed {
    // Images are stored as 0..1 maps (row-major y,x)
    cont01: Vec<f32>,
    eros01: Vec<f32>,
    pv_vis01: Vec<f32>,
    stacked01: Vec<f32>,

    // Lines (x is implicit 0..1)
    cont_line: Vec<f32>,
    eros_line_centered: Vec<f32>,
    pv_line: Vec<f32>,
    stacked_line: Vec<f32>,

    // 3D voxel debug lines (x is implicit 0..1)
    density3d_line: Vec<f32>,
    cave3d_line: Vec<f32>,
    solid3d_line: Vec<f32>,

    // Textures
    tex_cont: Option<TextureHandle>,
    tex_eros: Option<TextureHandle>,
    tex_pv: Option<TextureHandle>,
    tex_stacked: Option<TextureHandle>,

    // Voxel preview textures
    tex_voxel_top: Option<TextureHandle>,
    tex_voxel_slice: Option<TextureHandle>,

    last_params_hash: u64,
}

fn params_hash(p: &Params) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    // Quantize floats so tiny UI jitter doesn't thrash recompute.
    (p.seed, p.size).hash(&mut h);
    ((p.slice_y * 1000.0) as i32).hash(&mut h);
    ((p.lacunarity * 1000.0) as i32).hash(&mut h);
    ((p.gain * 1000.0) as i32).hash(&mut h);

    ((p.scale_cont * 1000.0) as i32).hash(&mut h);
    ((p.scale_eros * 1000.0) as i32).hash(&mut h);
    ((p.scale_pv * 1000.0) as i32).hash(&mut h);
    (p.oct_cont, p.oct_eros, p.oct_pv).hash(&mut h);

    ((p.w_cont * 1000.0) as i32).hash(&mut h);
    ((p.w_pv * 1000.0) as i32).hash(&mut h);
    ((p.w_eros * 1000.0) as i32).hash(&mut h);
    ((p.erosion_flattens * 1000.0) as i32).hash(&mut h);

    (p.show_voxel_preview, p.voxel_chunk_size, p.voxel_max_height).hash(&mut h);
    ((p.voxel_sea_level01 * 1000.0) as i32).hash(&mut h);
    ((p.voxel_slice_x01 * 1000.0) as i32).hash(&mut h);

    p.voxel_mode.hash(&mut h);
    ((p.voxel_density_scale * 1000.0) as i32).hash(&mut h);
    (p.voxel_density_octaves).hash(&mut h);
    ((p.voxel_density_strength * 1000.0) as i32).hash(&mut h);
    ((p.voxel_cave_scale * 1000.0) as i32).hash(&mut h);
    (p.voxel_cave_octaves).hash(&mut h);
    ((p.voxel_cave_threshold * 1000.0) as i32).hash(&mut h);
    ((p.voxel_cave_strength * 1000.0) as i32).hash(&mut h);
    (p.voxel_cave_min_depth_blocks).hash(&mut h);
    ((p.voxel_plot_z01 * 1000.0) as i32).hash(&mut h);

    h.finish()
}

fn colormap_gray(t: f32) -> egui::Color32 {
    let v = (t.clamp(0.0, 1.0) * 255.0).round() as u8;
    egui::Color32::from_rgb(v, v, v)
}

fn colormap_from_gradient(grad: &Gradient, t: f32) -> egui::Color32 {
    let Color { r, g, b, a } = grad.at(f64::from(t.clamp(0.0, 1.0)));
    egui::Color32::from_rgba_unmultiplied(
        (r * 255.0).round() as u8,
        (g * 255.0).round() as u8,
        (b * 255.0).round() as u8,
        (a * 255.0).round() as u8,
    )
}

fn gradient_coolwarm() -> Gradient {
    // Simple diverging palette: blue -> off-white -> red
    // (close to matplotlib "coolwarm" vibe, not a byte-for-byte match)
    colorgrad::CustomGradient::new()
        .html_colors(&["#3b4cc0", "#f7f7f7", "#b40426"])
        .build()
        .unwrap()
}

fn gradient_terrain() -> Gradient {
    // Simple terrain-ish ramp: deep water -> green -> tan -> rock -> snow
    colorgrad::CustomGradient::new()
        .html_colors(&["#1e4e8c", "#2ca25f", "#d9c27e", "#8c6d31", "#ffffff"])
        .build()
        .unwrap()
}

fn field_to_texture(
    ctx: &egui::Context,
    name: &str,
    size: usize,
    data01: &[f32],
    map_pixel: impl Fn(f32) -> egui::Color32,
) -> TextureHandle {
    let mut pixels = Vec::with_capacity(size * size);
    for &v in data01 {
        pixels.push(map_pixel(v));
    }
    let image = ColorImage {
        size: [size, size],
        pixels,
    };

    ctx.load_texture(name, image, TextureOptions::NEAREST)
}

fn compute(params: Params) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>, Vec<f32>) {
    let p = params.clamp();
    let n = p.size as usize;

    let mut cont_raw = vec![0.0f32; n * n];
    let mut eros_raw = vec![0.0f32; n * n];
    let mut pv_ridged = vec![0.0f32; n * n];

    let step_cont = p.scale_cont / p.size as f32;
    let step_eros = p.scale_eros / p.size as f32;
    let step_pv = p.scale_pv / p.size as f32;

    for y in 0..n {
        let yc = y as f32 * step_cont;
        let ye = y as f32 * step_eros;
        let yp = y as f32 * step_pv;
        for x in 0..n {
            let xc = x as f32 * step_cont;
            let xe = x as f32 * step_eros;
            let xp = x as f32 * step_pv;
            let idx = y * n + x;

            cont_raw[idx] = fbm2d(
                xc,
                yc,
                p.seed.wrapping_add(11),
                p.oct_cont,
                p.lacunarity,
                p.gain,
            );
            eros_raw[idx] = fbm2d(
                xe,
                ye,
                p.seed.wrapping_add(23),
                p.oct_eros,
                p.lacunarity,
                p.gain,
            );
            pv_ridged[idx] = ridged_fbm2d(
                xp,
                yp,
                p.seed.wrapping_add(37),
                p.oct_pv,
                p.lacunarity,
                p.gain,
            );
        }
    }

    let cont01 = normalize01(cont_raw);
    let eros01 = normalize01(eros_raw);
    let pv01 = normalize01(pv_ridged);

    // cont = remap(cont01, -1..1)
    let mut cont = vec![0.0f32; n * n];
    for i in 0..(n * n) {
        cont[i] = remap01_to(cont01[i], -1.0, 1.0);
    }

    // pv = sign(centered) * abs(centered)^1.35
    let mut pv = vec![0.0f32; n * n];
    for i in 0..(n * n) {
        let centered = pv01[i] * 2.0 - 1.0;
        let s = if centered >= 0.0 { 1.0 } else { -1.0 };
        pv[i] = s * centered.abs().powf(1.35);
    }

    // stack
    let mut stacked = vec![0.0f32; n * n];
    for i in 0..(n * n) {
        let landmask = smoothstep(0.45, 0.65, cont01[i]);
        let peak_amp = 1.0 - p.erosion_flattens * eros01[i];
        let v = p.w_cont * cont[i]
            + p.w_pv * (pv[i] * landmask * peak_amp)
            - p.w_eros * (eros01[i] * 0.5);
        stacked[i] = v;
    }
    let stacked01 = normalize01(stacked.clone());

    // For PV heatmap visualization: normalize01(pv)
    let pv_vis01 = normalize01(pv.clone());

    // 1D slice
    let y_idx = ((p.slice_y * (p.size as f32 - 1.0)).round() as i32)
        .clamp(0, p.size as i32 - 1) as usize;
    let row0 = y_idx * n;

    let cont_line = cont[row0..row0 + n].to_vec();
    let mut eros_line_centered = Vec::with_capacity(n);
    let pv_line = pv[row0..row0 + n].to_vec();
    let stacked_line = stacked[row0..row0 + n].to_vec();

    for i in 0..n {
        eros_line_centered.push(eros01[row0 + i] * 2.0 - 1.0);
    }

    (cont01, eros01, pv_vis01, stacked01, cont_line, eros_line_centered, pv_line, stacked_line)
}

struct App {
    params: Params,
    computed: Computed,
    pending_update: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            params: Params::default(),
            computed: Computed::default(),
            pending_update: true,
        }
    }
}

impl App {
    fn ensure_computed(&mut self, ctx: &egui::Context, force: bool) {
        let p = self.params.clamp();
        let h = params_hash(&p);
        let n = p.size as usize;

        let should = force || self.pending_update || (self.params.auto_update && h != self.computed.last_params_hash);
        if !should {
            return;
        }

        let (cont01, eros01, pv_vis01, stacked01, cont_line, eros_line_centered, pv_line, stacked_line) = compute(p);
        self.computed.cont01 = cont01;
        self.computed.eros01 = eros01;
        self.computed.pv_vis01 = pv_vis01;
        self.computed.stacked01 = stacked01;
        self.computed.cont_line = cont_line;
        self.computed.eros_line_centered = eros_line_centered;
        self.computed.pv_line = pv_line;
        self.computed.stacked_line = stacked_line;

        // Build 3D voxel debug lines for the 1D plot (sampled at Plot-Z).
        self.computed.density3d_line.clear();
        self.computed.cave3d_line.clear();
        self.computed.solid3d_line.clear();
        if p.show_voxel_preview && p.voxel_mode == VoxelMode::DensityCaves {
            let z_idx = (p.voxel_plot_z01 * (p.voxel_max_height.saturating_sub(1) as f32)).round() as usize;
            let z01 = if p.voxel_max_height <= 1 {
                0.0
            } else {
                z_idx as f32 / (p.voxel_max_height as f32 - 1.0)
            };

            let y_idx = ((p.slice_y * (p.size as f32 - 1.0)).round() as i32)
                .clamp(0, p.size as i32 - 1) as usize;
            let y01 = if p.size <= 1 { 0.0 } else { y_idx as f32 / (p.size as f32 - 1.0) };
            let row0 = y_idx * n;

            self.computed.density3d_line.reserve(n);
            self.computed.cave3d_line.reserve(n);
            self.computed.solid3d_line.reserve(n);

            for x in 0..n {
                let x01 = if n <= 1 { 0.0 } else { x as f32 / (n as f32 - 1.0) };
                let h01 = self.computed.stacked01[row0 + x].clamp(0.0, 1.0);

                let dn = fbm3d(
                    x01 * p.voxel_density_scale,
                    y01 * p.voxel_density_scale,
                    z01 * p.voxel_density_scale,
                    p.seed.wrapping_add(91),
                    p.voxel_density_octaves,
                    p.lacunarity,
                    p.gain,
                );
                let cn = fbm3d(
                    x01 * p.voxel_cave_scale,
                    y01 * p.voxel_cave_scale,
                    z01 * p.voxel_cave_scale,
                    p.seed.wrapping_add(131),
                    p.voxel_cave_octaves,
                    p.lacunarity,
                    p.gain,
                );
                let cave01 = (cn * 0.5 + 0.5).clamp(0.0, 1.0);

                let solid = chunk_is_solid_density(
                    h01,
                    x,
                    y_idx,
                    z_idx,
                    n,
                    p.voxel_max_height as usize,
                    &p,
                );

                self.computed.density3d_line.push(dn);
                self.computed.cave3d_line.push(cave01);
                self.computed.solid3d_line.push(if solid { 1.0 } else { 0.0 });
            }
        }

        let magma = colorgrad::magma();
        let coolwarm = gradient_coolwarm();
        let terrain = gradient_terrain();

        self.computed.tex_cont = Some(field_to_texture(ctx, "cont01", n, &self.computed.cont01, colormap_gray));
        self.computed.tex_eros = Some(field_to_texture(ctx, "eros01", n, &self.computed.eros01, |t| colormap_from_gradient(&magma, t)));
        self.computed.tex_pv = Some(field_to_texture(ctx, "pv", n, &self.computed.pv_vis01, |t| colormap_from_gradient(&coolwarm, t)));
        self.computed.tex_stacked = Some(field_to_texture(ctx, "stacked01", n, &self.computed.stacked01, |t| colormap_from_gradient(&terrain, t)));

        if p.show_voxel_preview {
            let (top_img, slice_img) = voxel_chunk_previews(&self.computed.stacked01, n, &p, &terrain);

            self.computed.tex_voxel_top = Some(ctx.load_texture("voxel_top", top_img, TextureOptions::NEAREST));
            self.computed.tex_voxel_slice = Some(ctx.load_texture("voxel_slice", slice_img, TextureOptions::NEAREST));
        } else {
            self.computed.tex_voxel_top = None;
            self.computed.tex_voxel_slice = None;
        }

        self.computed.last_params_hash = h;
        self.pending_update = false;
    }

    fn controls_ui(&mut self, ui: &mut egui::Ui) -> bool {
        let mut clicked_update = false;

        ui.heading("Global Parameters");
        ui.separator();

        ui.horizontal(|ui| {
            ui.label("Seed:");
            ui.add(egui::DragValue::new(&mut self.params.seed).clamp_range(0..=999_999));
        });
        ui.horizontal(|ui| {
            ui.label("Map Size:");
            ui.add(egui::DragValue::new(&mut self.params.size).clamp_range(64..=1024).speed(64.0));
        });
        ui.horizontal(|ui| {
            ui.label("1D Slice Y:");
            ui.add(egui::DragValue::new(&mut self.params.slice_y).clamp_range(0.0..=1.0).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Lacunarity:");
            ui.add(egui::DragValue::new(&mut self.params.lacunarity).clamp_range(1.0..=4.0).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Gain:");
            ui.add(egui::DragValue::new(&mut self.params.gain).clamp_range(0.1..=1.0).speed(0.05));
        });

        ui.add_space(12.0);
        ui.heading("Continentalness Layer");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Scale:");
            ui.add(egui::DragValue::new(&mut self.params.scale_cont).clamp_range(0.5..=50.0).speed(0.5));
        });
        ui.horizontal(|ui| {
            ui.label("Octaves:");
            ui.add(egui::DragValue::new(&mut self.params.oct_cont).clamp_range(1..=12));
        });

        ui.add_space(12.0);
        ui.heading("Erosion Layer");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Scale:");
            ui.add(egui::DragValue::new(&mut self.params.scale_eros).clamp_range(0.5..=50.0).speed(0.5));
        });
        ui.horizontal(|ui| {
            ui.label("Octaves:");
            ui.add(egui::DragValue::new(&mut self.params.oct_eros).clamp_range(1..=12));
        });

        ui.add_space(12.0);
        ui.heading("Peaks/Valleys Layer");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("Scale:");
            ui.add(egui::DragValue::new(&mut self.params.scale_pv).clamp_range(0.5..=50.0).speed(0.5));
        });
        ui.horizontal(|ui| {
            ui.label("Octaves:");
            ui.add(egui::DragValue::new(&mut self.params.oct_pv).clamp_range(1..=12));
        });

        ui.add_space(12.0);
        ui.heading("Stacking Weights");
        ui.separator();
        ui.horizontal(|ui| {
            ui.label("W Continentalness:");
            ui.add(egui::DragValue::new(&mut self.params.w_cont).clamp_range(0.0..=3.0).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("W Peaks/Valleys:");
            ui.add(egui::DragValue::new(&mut self.params.w_pv).clamp_range(0.0..=3.0).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("W Erosion:");
            ui.add(egui::DragValue::new(&mut self.params.w_eros).clamp_range(0.0..=3.0).speed(0.1));
        });
        ui.horizontal(|ui| {
            ui.label("Erosion Flattens:");
            ui.add(egui::DragValue::new(&mut self.params.erosion_flattens).clamp_range(0.0..=1.0).speed(0.05));
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.params.auto_update, "Auto Update");
            if ui.button("Update").clicked() {
                clicked_update = true;
                self.pending_update = true;
            }
        });

        ui.add_space(12.0);
        ui.heading("Voxel Chunk Preview");
        ui.separator();
        ui.checkbox(&mut self.params.show_voxel_preview, "Show voxel preview");
        ui.horizontal(|ui| {
            ui.label("Mode:");
            ui.radio_value(&mut self.params.voxel_mode, VoxelMode::DensityCaves, "3D density + caves");
            ui.radio_value(&mut self.params.voxel_mode, VoxelMode::HeightColumns, "Height columns");
        });
        ui.horizontal(|ui| {
            ui.label("Chunk Size:");
            ui.add(egui::DragValue::new(&mut self.params.voxel_chunk_size).clamp_range(8..=128).speed(1.0));
        });
        ui.horizontal(|ui| {
            ui.label("Max Height:");
            ui.add(egui::DragValue::new(&mut self.params.voxel_max_height).clamp_range(8..=256).speed(1.0));
        });
        ui.horizontal(|ui| {
            ui.label("Sea Level (0..1):");
            ui.add(egui::DragValue::new(&mut self.params.voxel_sea_level01).clamp_range(0.0..=1.0).speed(0.01));
        });
        ui.horizontal(|ui| {
            ui.label("Slice X (0..1):");
            ui.add(egui::DragValue::new(&mut self.params.voxel_slice_x01).clamp_range(0.0..=1.0).speed(0.01));
        });

        if self.params.voxel_mode == VoxelMode::DensityCaves {
            ui.add_space(4.0);
            ui.label("Density + caves parameters");
            ui.horizontal(|ui| {
                ui.label("Density Scale:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_density_scale).clamp_range(0.25..=50.0).speed(0.25));
            });
            ui.horizontal(|ui| {
                ui.label("Density Octaves:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_density_octaves).clamp_range(1..=8));
            });
            ui.horizontal(|ui| {
                ui.label("Density Strength:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_density_strength).clamp_range(0.0..=2.0).speed(0.05));
            });
            ui.horizontal(|ui| {
                ui.label("Cave Scale:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_cave_scale).clamp_range(0.25..=80.0).speed(0.25));
            });
            ui.horizontal(|ui| {
                ui.label("Cave Octaves:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_cave_octaves).clamp_range(1..=8));
            });
            ui.horizontal(|ui| {
                ui.label("Cave Threshold:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_cave_threshold).clamp_range(0.0..=1.0).speed(0.01));
            });
            ui.horizontal(|ui| {
                ui.label("Cave Strength:");
                ui.add(egui::DragValue::new(&mut self.params.voxel_cave_strength).clamp_range(0.0..=1.0).speed(0.02));
            });
            ui.horizontal(|ui| {
                ui.label("Cave Min Depth (blocks):");
                ui.add(egui::DragValue::new(&mut self.params.voxel_cave_min_depth_blocks).clamp_range(0..=256).speed(1.0));
            });
            ui.horizontal(|ui| {
                ui.label("Plot Z (0..1):");
                ui.add(egui::DragValue::new(&mut self.params.voxel_plot_z01).clamp_range(0.0..=1.0).speed(0.01));
            });
        }

        clicked_update
    }

    fn viz_ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let p = self.params.clamp();
        let n = p.size as usize;

        let desired = egui::vec2(260.0, 260.0);

        egui::Grid::new("heatmaps").num_columns(4).spacing(egui::vec2(12.0, 6.0)).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label("Continentalness (0..1)");
                if let Some(tex) = &self.computed.tex_cont {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(desired));
                }
            });
            ui.vertical(|ui| {
                ui.label("Erosion (0..1)");
                if let Some(tex) = &self.computed.tex_eros {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(desired));
                }
            });
            ui.vertical(|ui| {
                ui.label("Peaks/Valleys (normalized 0..1)");
                if let Some(tex) = &self.computed.tex_pv {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(desired));
                }
            });
            ui.vertical(|ui| {
                ui.label("Stacked Height (normalized 0..1)");
                if let Some(tex) = &self.computed.tex_stacked {
                    ui.add(egui::Image::new(tex).fit_to_exact_size(desired));
                }
            });
            ui.end_row();
        });

        ui.add_space(8.0);

        if p.show_voxel_preview {
            ui.heading("Voxel chunk preview (derived from stacked height)");
            ui.add_space(6.0);

            let desired_top = egui::vec2(260.0, 260.0);
            let desired_slice = egui::vec2(260.0, 260.0);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label("Top-down surface (columns)");
                    if let Some(tex) = &self.computed.tex_voxel_top {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(desired_top));
                    }
                });
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.label("Vertical slice");
                    if let Some(tex) = &self.computed.tex_voxel_slice {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(desired_slice));
                    }
                });
            });

            ui.add_space(8.0);
        }

        let y_idx = ((p.slice_y * (p.size as f32 - 1.0)).round() as i32).clamp(0, p.size as i32 - 1);

        let make_line = |ys: &[f32], name: &str, width: f32| -> Line {
            let pts: PlotPoints = (0..n)
                .map(|i| {
                    let t = if n <= 1 { 0.0 } else { i as f64 / (n as f64 - 1.0) };
                    [t, ys[i] as f64]
                })
                .collect();
            Line::new(pts).name(name).width(width)
        };

        let plot = Plot::new("slice_plot")
            .legend(Legend::default())
            .height(260.0)
            .allow_zoom(true)
            .allow_drag(true);

        plot.show(ui, |plot_ui| {
            plot_ui.line(make_line(
                &self.computed.cont_line,
                "continentalness (remapped -1..1)",
                1.6,
            ));
            plot_ui.line(make_line(&self.computed.eros_line_centered, "erosion (centered)", 1.2));
            plot_ui.line(make_line(&self.computed.pv_line, "peaks/valleys", 1.2));
            plot_ui.line(make_line(&self.computed.stacked_line, "stacked", 2.2));

            if p.show_voxel_preview && p.voxel_mode == VoxelMode::DensityCaves {
                if self.computed.density3d_line.len() == n {
                    plot_ui.line(make_line(&self.computed.density3d_line, "density3d (noise)", 1.1));
                }
                if self.computed.cave3d_line.len() == n {
                    plot_ui.line(make_line(&self.computed.cave3d_line, "cave3d (0..1)", 1.1));
                }
                if self.computed.solid3d_line.len() == n {
                    plot_ui.line(make_line(&self.computed.solid3d_line, "solid@plotZ (0/1)", 1.6));
                }
            }
        });

        ui.label(format!("1D slice at y={:.2} (row {})", p.slice_y, y_idx));

        // keep redrawing while auto update is on (smooth UI)
        if self.params.auto_update {
            ctx.request_repaint();
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("controls")
            .min_width(350.0)
            .max_width(400.0)
            .resizable(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let clicked_update = self.controls_ui(ui);
                    if clicked_update {
                        self.pending_update = true;
                    }
                });
            });

        // Compute/update textures if needed
        self.ensure_computed(ctx, false);

        egui::CentralPanel::default().show(ctx, |ui| {
            self.viz_ui(ui, ctx);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1600.0, 900.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Multi-Noise Visualization - Interactive",
        options,
        Box::new(|_cc| Box::<App>::default()),
    )
}
