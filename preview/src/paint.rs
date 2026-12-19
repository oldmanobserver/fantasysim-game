// G04. Bake at load time. All lattice coordinates wrap before hashing.
// Albedo is stored in linear space so both box filtering and sampling preserve energy.
use glam::Vec3;
use observer_content::Materials;
use wgpu::*;
const SIZE: usize = 512;
const LEVELS: u32 = SIZE.ilog2() + 1;

fn hash(seed: u32, x: i32, y: i32) -> f32 {
    let mut a = seed ^ (x as u32).wrapping_mul(0x9e3779b9) ^ (y as u32).wrapping_mul(0x85ebca6b);
    a = (a ^ (a >> 16)).wrapping_mul(0x7feb352d);
    a = (a ^ (a >> 15)).wrapping_mul(0x846ca68b);
    (a ^ (a >> 16)) as f32 / u32::MAX as f32
}
fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn wash(seed: u32, u: f32, v: f32, w: i32, h: i32) -> f32 {
    let (x, y) = (u * w as f32, v * h as f32);
    let (i, j) = (x.floor() as i32, y.floor() as i32);
    let (a, b) = (smooth(x - i as f32), smooth(y - j as f32));
    let row = |r: i32| {
        hash(seed, i.rem_euclid(w), r.rem_euclid(h)) * (1. - a)
            + hash(seed, (i + 1).rem_euclid(w), r.rem_euclid(h)) * a
    };
    row(j) * (1. - b) + row(j + 1) * b - 0.5
}
fn pigment(base: Vec3, tone: f32, warm: f32, edge: f32, joint: f32) -> Vec3 {
    let fill = base * tone + Vec3::new(0.065, 0.012, -0.022) * warm;
    let worn = fill.lerp(Vec3::new(1., 0.79, 0.46), edge);
    worn.lerp(base * 0.21 + Vec3::new(0.022, 0.031, 0.049), joint)
}
fn brush(seed: u32, layer: u32, base: Vec3, u: f32, v: f32) -> Vec3 {
    let broad = wash(seed, u, v, 7, 9);
    let dry = wash(seed ^ 91, u, v, 45, 89);
    let jitter = 0.011 * broad + 0.003 * dry;
    let (x, y) = (u + jitter, v + jitter * 0.73);
    match layer {
        0 => {
            // Irregular stone widths, shared joints, bevel and a broken edge wash.
            let row = (y * 8.).floor() as i32;
            let fy = (y * 8.).rem_euclid(1.);
            let sx = x * 4. + 0.5 * (row & 1) as f32;
            let seam = |i: i32| {
                i as f32 + 0.36 * (hash(seed ^ 73, i.rem_euclid(4), row.rem_euclid(8)) - 0.5)
            };
            let mut i = sx.floor() as i32;
            if sx < seam(i) {
                i -= 1
            } else if sx > seam(i + 1) {
                i += 1
            }
            let dx = (sx - seam(i)).min(seam(i + 1) - sx) * 2.;
            let dy = fy.min(1. - fy);
            let d = dx.min(dy) - 0.22 * (0.16 - dx - dy).max(0.);
            let pick = hash(seed ^ 8, i.rem_euclid(4), row.rem_euclid(8)) - 0.5;
            pigment(
                base,
                0.94 + 0.29 * pick + 0.16 * broad + 0.095 * dry,
                pick,
                (1. - smooth((d - 0.04) * 12.)) * (0.34 + dry * 0.5),
                1. - smooth((d - 0.012) * 27.),
            )
        }
        1 => {
            // Longitudinal grain bends around small knots, confined to each board.
            let sx = 8. * (u + 0.003 * broad);
            let i = (sx.floor() as i32).rem_euclid(8);
            let fx = sx.rem_euclid(1.);
            let pick = hash(seed, i, 2) - 0.5;
            let a = fx - 0.5 - pick * 0.44;
            let b = (v + hash(seed, i, 3)).rem_euclid(1.) - 0.5;
            let knot = (-a * a * 20. - b * b * 470.).exp();
            let phase = (fx * 8. + 0.76 * wash(seed ^ 99, u, v, 16, 5) + 1.45 * knot)
                * std::f32::consts::TAU;
            let grain = 0.085 * phase.sin()
                + 0.08 * (phase * 2.).cos()
                + 0.34 * wash(seed ^ 11, u, v, 120, 5);
            let d = fx.min(1. - fx);
            pigment(
                base,
                0.96 + grain + 0.36 * pick - 0.38 * knot + 0.08 * dry,
                pick,
                (1. - smooth(d * 10.)) * 0.18,
                1. - smooth((d - 0.013) * 28.),
            )
        }
        _ => {
            // Overlapping clay scales with rounded toes and cool recesses.
            let sy = y * 8.;
            let mut j = sy.floor() as i32;
            let local = |j: i32| (x * 6. + 0.5 * (j & 1) as f32).rem_euclid(1.) - 0.5;
            let lip = |j: i32| 1. - 0.49 * local(j).powi(2);
            if sy - j as f32 > lip(j) {
                j += 1
            }
            let t = sy - j as f32;
            let a = local(j);
            let i = ((x * 6. + 0.5 * (j & 1) as f32).floor() as i32).rem_euclid(6);
            let pick = hash(seed ^ 65, i, j.rem_euclid(8)) - 0.5;
            let toe = lip(j) - t;
            let d = toe.min((0.5 - a.abs()) * 1.4);
            pigment(
                base,
                0.91 + 0.4 * pick + 0.2 * broad + 0.105 * dry + 0.16 * (1. - 4. * a * a)
                    - 0.36 * (1. - smooth(t * 3.)),
                pick,
                (1. - smooth((toe - 0.025) * 12.)) * 0.29,
                1. - smooth(d * 19.),
            )
        }
    }
}
fn bake(m: &Materials, layer: u32) -> Vec<u8> {
    let palette = [m.stone, m.timber, m.roof][layer as usize];
    let base = Vec3::from_array(palette.map(|c| (c as f32 / 255.).powf(2.2)));
    let seed = m.seed ^ layer.wrapping_mul(0xa573b9d1);
    let mut data = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let uv = |i: usize| (i as f32 + 0.5) / SIZE as f32;
            let color = brush(seed, layer, base, uv(x), uv(y));
            data.extend(color.to_array().map(|c| (c * 255.).round() as u8));
            data.push(255)
        }
    }
    data
}
fn half(data: &[u8], n: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(n * n);
    for y in (0..n).step_by(2) {
        for x in (0..n).step_by(2) {
            for c in 0..4 {
                let k = (y * n + x) * 4 + c;
                out.push(
                    ((data[k] as u16
                        + data[k + 4] as u16
                        + data[k + 4 * n] as u16
                        + data[k + 4 * n + 4] as u16
                        + 2)
                        / 4) as u8,
                )
            }
        }
    }
    out
}
pub fn atlas(device: &Device, queue: &Queue, m: &Materials) -> TextureView {
    let tex = device.create_texture(&TextureDescriptor {
        label: Some("Valley painted materials"),
        size: Extent3d {
            width: SIZE as u32,
            height: SIZE as u32,
            depth_or_array_layers: 3,
        },
        mip_level_count: LEVELS,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for layer in 0..3 {
        let mut data = bake(m, layer);
        for mip in 0..LEVELS {
            let n = SIZE >> mip;
            queue.write_texture(
                ImageCopyTexture {
                    texture: &tex,
                    mip_level: mip,
                    origin: Origin3d {
                        x: 0,
                        y: 0,
                        z: layer,
                    },
                    aspect: TextureAspect::All,
                },
                &data,
                ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * n as u32),
                    rows_per_image: None,
                },
                Extent3d {
                    width: n as u32,
                    height: n as u32,
                    depth_or_array_layers: 1,
                },
            );
            if n > 1 {
                data = half(&data, n)
            }
        }
    }
    tex.create_view(&Default::default())
}
#[test]
fn tile_wraps() {
    for l in 0..3 {
        for i in 0..512 {
            let t = i as f32 / 512.;
            let p = |x, y| brush(804, l, Vec3::splat(0.4), x, y);
            assert!((p(t, 0.) - p(t, 1.)).length() < 0.002);
            assert!((p(0., t) - p(1., t)).length() < 0.002);
        }
    }
}
#[test]
fn average() {
    assert_eq!(
        half(
            &[0, 0, 0, 255, 100, 100, 100, 255, 0, 0, 0, 255, 100, 100, 100, 255],
            2
        ),
        [50, 50, 50, 255]
    );
}
