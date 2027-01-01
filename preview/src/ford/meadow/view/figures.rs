//! Dress the walking rig in local coordinates. Keep far crowds inexpensive.
use super::*;
use crate::actors::rod;
pub(super) mod visitors;
use std::f32::consts::TAU;
#[cfg(test)]
pub(in crate::ford::meadow) use visitors::calibration;
pub(in crate::ford::meadow) use visitors::{guest, CALIBRATION_NAMES};

const BRASS: Color = [0.95, 0.52, 0.095];
const LEATHER: Color = [0.091, 0.036, 0.014];
const DYES: [Color; 6] = [
    BRICK,
    SLATE,
    [0.39, 0.094, 0.18],
    [0.042, 0.24, 0.13],
    [0.064, 0.136, 0.36],
    [0.73, 0.27, 0.03],
];

pub(super) fn distance(g: &Meadow, p: V) -> f32 {
    let camera = g.surface_camera();
    let (s, c) = camera.yaw.sin_cos();
    let (h, r) = camera.pitch.sin_cos();
    (camera.target + camera.radius * V::new(r * s, h, r * c)).distance(p + V::Y * height(g.layer))
}

const GOWN_LENGTH: f32 = 1.139;
const GOWN_RADIUS: f32 = 0.447;
const HEM_SWAY: f32 = 0.043;
const LINEN: Color = [0.96, 0.77, 0.51];
const RUSSET: Color = [0.28, 0.089, 0.027];
const INK: Color = [0.025, 0.009, 0.012];

// A rounded lobe with shared cuts around its equator. Useful for curls,
// cheeks, sleeves and other small forms where a sphere costs too much.
fn lobe(m: &mut Mesh, p: V, size: V, color: Color) {
    let first = m.0.len();
    let rim = |i: usize| {
        let (s, c) = (TAU * i as f32 / 6.).sin_cos();
        let d = size * V::new(c, 0., s);
        (
            p + d * 0.84 - V::Y * size.y * 0.49,
            p + d * 0.95 + V::Y * size.y * 0.32,
        )
    };
    for i in 0..6 {
        let (a, b) = rim(i);
        let (c, d) = rim(i + 1);
        quad(m, [a, b, d, c], color);
        m.tri(
            a.to_array(),
            c.to_array(),
            (p - V::Y * size.y).to_array(),
            color,
        );
        m.tri(
            d.to_array(),
            b.to_array(),
            (p + V::Y * size.y).to_array(),
            color,
        );
    }
    smooth::round(m, first, p, size);
}

// Skip the cap where another piece already covers the opening.
fn band(m: &mut Mesh, p: V, base: f32, top: f32, height: f32, n: usize, color: Color) {
    let seam = |i: usize| {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        let out = V::new(s, 0., c);
        (p + out * base, p + out * top + V::Y * height)
    };
    for i in 0..n {
        let (a, b) = seam(i);
        let (c, d) = seam(i + 1);
        quad(m, [a, c, d, b], color);
    }
}

struct Costume {
    dye: u32,
    cloth: Color,
    skin: Color,
    hair: Color,
    dwarf: bool,
    elf: bool,
    gown: bool,
    close: bool,
}

// Time is in pose cycles. A resident seed offsets the quick lid closure
// so a group looking toward the camera never blinks in unison.
fn aperture(phase: f32, dye: u32) -> f32 {
    let pulse = (phase + ((dye >> 12) & 255) as f32 * 0.079).rem_euclid(4.67);
    ((pulse - 0.11).abs() / 0.092).clamp(0.065, 1.)
}
#[test]
fn blink_cycle_is_seeded_and_reopens() {
    assert!(aperture(0.11, 0) < 0.1);
    assert_eq!(aperture(0.11, 7 << 12), 1.);
    assert_eq!(aperture(0.22, 0), 1.);
}
impl Costume {
    fn face(&self, m: &mut Mesh, h: V, phase: f32) {
        let start = m.0.len();
        let Self {
            dye,
            cloth,
            skin,
            hair,
            dwarf,
            elf,
            gown,
            close,
        } = *self;
        let cap = !gown && !elf && dye & 128 != 0;
        let shade = hair.map(|x| x * 0.59);
        let light = hair.map(|x| x * 1.36 + 0.021);
        // Tapering jaw, broad temples and an offset cap of hair.
        band(m, h - V::Y * 0.169, 0.092, 0.153, 0.116, 10, skin);
        m.ring((h - V::Y * 0.053).to_array(), 0.153, 0.164, 0.18, 10, skin);
        smooth::round(m, start, h, V::new(0.164, 0.205, 0.164));
        lobe(
            m,
            h + V::new(-0.067, 0.049, 0.),
            V::new(0.176, 0.222, 0.194),
            shade,
        );
        lobe(
            m,
            h + V::new(0.018, 0.132, 0.),
            V::new(0.18, 0.125, 0.193),
            hair,
        );
        if gown {
            let bun = h + V::new(-0.211, 0.122, 0.);
            lobe(m, bun, V::new(0.118, 0.123, 0.135), hair);
            m.ring(
                (bun - V::Y * 0.079).to_array(),
                0.091,
                0.113,
                0.038,
                8,
                cloth,
            );
        }
        if cap {
            let wool = if dwarf { [0.085, 0.14, 0.19] } else { cloth };
            let brim = h + V::Y * 0.101;
            m.ring(brim.to_array(), 0.223, 0.218, 0.043, 10, LEATHER);
            m.ring(
                (brim + V::Y * 0.033).to_array(),
                0.219,
                0.22,
                0.016,
                10,
                BRASS,
            );
            lobe(
                m,
                brim + V::new(-0.043, 0.085, 0.034),
                V::new(0.261, 0.135, 0.245),
                wool,
            );
        }
        if dwarf {
            lobe(
                m,
                h + V::new(0.091, -0.133, 0.),
                V::new(0.152, 0.184, 0.19),
                hair,
            );
        }
        if !close {
            return;
        }
        let rose = [skin[0] * 1.08, skin[1] * 0.77, skin[2] * 0.82];
        for s in [-1., 1.] {
            let of = |x, y, z| h + V::new(x, y, s * z);
            let ear = of(-0.014, -0.012, 0.153);
            if elf {
                rod(m, ear, of(-0.156, 0.124, 0.302), 0.063, 0.003, skin);
                rod(
                    m,
                    of(-0.004, 0.004, 0.17),
                    of(-0.111, 0.095, 0.259),
                    0.03,
                    0.004,
                    rose,
                );
            } else {
                lobe(m, ear, V::new(0.049, 0.067, 0.039), rose);
            }
            if gown || elf {
                lobe(
                    m,
                    of(-0.01, -0.069, 0.176),
                    V::new(0.02, 0.031, 0.02),
                    BRASS,
                );
            }
            lobe(
                m,
                of(0.124, -0.031, 0.078),
                V::new(0.036, 0.038, 0.052),
                rose,
            );
            // An almond silhouette with a shaded upper lid, tucked iris and catchlight.
            let lift = ((dye >> 20) & 3) as f32 * 0.003;
            let open = aperture(phase, dye);
            let gaze = (phase * 1.32 + dye.count_ones() as f32).sin() * 0.006 * s;
            let eye =
                |u: f32, y: f32, depth| of(0.155 - 0.41 * u + depth, 0.014 + y * open, 0.059 + u);
            let inner = eye(-0.031, -0.004, 0.);
            let outer = eye(0.034, 0.002, 0.);
            let upper = eye(0., 0.018, 0.);
            quad(
                m,
                [inner, upper, outer, eye(0., -0.014, 0.)],
                [0.89, 0.75, 0.57],
            );
            quad(
                m,
                [inner, upper, upper + V::Y * 0.006, inner + V::Y * 0.002],
                INK,
            );
            quad(
                m,
                [upper, outer, outer + V::Y * 0.003, upper + V::Y * 0.006],
                INK,
            );
            lobe(
                m,
                eye(-0.003 + gaze, 0.002, 0.003),
                V::new(0.009, 0.017 * open, 0.016),
                INK,
            );
            let glint = eye(-0.006 + gaze, 0.008, 0.013);
            let r = V::Y * (0.004 * open);
            let t = V::Z * 0.004;
            quad(
                m,
                [glint - r, glint + t, glint + r, glint - t],
                [1., 0.96, 0.79],
            );
            let brow = of(0.1517, 0.055 + lift, 0.067);
            let root = of(0.1673, 0.046 + lift, 0.029);
            quad(
                m,
                [root, brow, brow + V::Y * 0.014, root + V::Y * 0.013],
                shade,
            );
            quad(
                m,
                [
                    brow,
                    of(0.116, 0.044, 0.109),
                    of(0.116, 0.047, 0.109),
                    brow + V::Y * 0.014,
                ],
                shade,
            );
            let grin = ((dye >> 16) & 3) as f32 / 3. * (0.79 + 0.21 * (phase * 2.21).cos());
            let lip = of(0.145, -0.078, 0.);
            let corner = of(0.134, -0.073 + 0.013 * grin, 0.051);
            let chin = of(0.138, -0.091 - 0.017 * grin, 0.);
            let edge = of(0.133, chin.y - h.y + 0.005, 0.029);
            quad(m, [lip, corner, edge, chin], [0.093, 0.014, 0.012]);
            quad(
                m,
                [chin, edge, edge - V::Y * 0.004, chin - V::Y * 0.006],
                rose,
            );
            if (dye >> 16) & 3 >= 2 {
                let tooth = lip + V::X * 0.002;
                let end = tooth.lerp(corner, 0.79);
                quad(
                    m,
                    [tooth, end, end - V::Y * 0.006, tooth - V::Y * 0.011],
                    [0.99, 0.84, 0.65],
                );
            }
            lobe(
                m,
                of(0.057, 0.091, 0.151),
                V::new(0.077, 0.112, 0.052),
                hair,
            );
            for i in 0..3 {
                let a = i as f32;
                let q = of(-0.175 + 0.049 * a, 0.022 - 0.027 * a, 0.098 + 0.033 * a);
                lobe(
                    m,
                    q,
                    V::new(0.077, if elf { 0.177 } else { 0.092 }, 0.063),
                    [hair, light, shade][i],
                );
            }
            if dwarf {
                rod(
                    m,
                    of(0.217, -0.057, 0.),
                    of(0.181, -0.099, 0.152),
                    0.052,
                    0.032,
                    light,
                );
                for i in 0..3 {
                    let t = i as f32;
                    let lock = of(0.215 + 0.024 * t, -0.143 - 0.083 * t, 0.09 - 0.011 * t);
                    lobe(
                        m,
                        lock,
                        V::new(0.067, 0.089, 0.071),
                        if i == 1 { hair } else { light },
                    );
                    if i < 2 {
                        m.ring(
                            (lock - V::Y * 0.06).to_array(),
                            0.066,
                            0.071,
                            0.038,
                            7,
                            BRASS,
                        );
                    }
                }
            }
        }
        lobe(
            m,
            h + V::new(0.16, -0.024, 0.),
            if dwarf {
                V::new(0.069, 0.054, 0.072)
            } else {
                V::new(0.038, 0.041, 0.027)
            },
            rose,
        );
        if cap {
            // A contrasting quill and pin on the leather hatband.
            let pin = h + V::new(0.132, 0.129, -0.184);
            let tip = pin + V::new(-0.185, 0.194, -0.059);
            let mid = pin.lerp(tip, 0.57);
            let edge = V::new(0.038, 0.031, 0.);
            quad(m, [pin, mid + edge, tip, mid], LINEN);
            quad(m, [pin, mid, tip, mid - edge], BRASS);
            lobe(m, pin, V::splat(0.03), BRASS);
        } else {
            for i in 0..5 {
                let t = i as f32;
                lobe(
                    m,
                    h + V::new(
                        0.163 - (t - 2.).powi(2) * 0.021,
                        0.107 + 0.014 * t,
                        (0.061 * t - 0.124) * if dye & 8192 == 0 { 1. } else { -1. },
                    ),
                    V::new(0.063, 0.068, 0.064),
                    if i % 2 == 0 { light } else { hair },
                );
            }
        }
        // Keep the gaze stable when stopped. Give neighbors distinct directions.
        let yaw = ((dye >> 12) % 9) as f32 * 0.084 - 0.336 + 0.06 * (phase * TAU).sin();
        let (s, c) = yaw.sin_cos();
        for v in &mut m.0[start..] {
            smooth::turn(v, s, c, 1., 1.);
            let (x, z) = (v[0], v[2]);
            v[0] = c * x - s * z;
            v[2] = s * x + c * z;
        }
    }

    fn dress(&self, m: &mut Mesh, shoulder: f32, width: f32, phase: f32) {
        let Self {
            cloth,
            dwarf,
            elf,
            gown,
            close,
            ..
        } = *self;
        let waist = V::Y * (shoulder - 0.42);
        let collar = V::Y * shoulder;
        let vest = if dwarf || gown {
            [RUSSET, LEATHER, cloth][((self.dye >> 23) % 3) as usize]
        } else {
            cloth
        };
        let cloak = elf || (!gown && !dwarf && self.dye & 64 != 0);
        let linen = if cloak {
            cloth.map(|v| v * 0.71)
        } else {
            LINEN
        };
        let w = width * 1.05;
        let first = m.0.len();
        band(m, waist, w * 0.9, w * 1.09, 0.337, 9, vest);
        m.ring(
            (collar - V::Y * 0.086).to_array(),
            w * 1.1,
            0.107,
            0.154,
            9,
            linen,
        );
        smooth::round(m, first, waist + V::Y * 0.19, V::new(w, 0.49, w));
        let hem = shoulder - if gown { GOWN_LENGTH } else { 0.71 };
        let radius = if gown { GOWN_RADIUS } else { width * 1.35 };
        let folds = if close { 20 } else { 8 };
        let rim = |i: usize, r: f32, y: f32| {
            let (s, c) = (TAU * i as f32 / folds as f32).sin_cos();
            V::new(c * r * 0.89, y, s * r)
        };
        let pleat = |i: usize| {
            let r = if close && i % 2 == 1 {
                radius * 0.887
            } else {
                radius
            };
            rim(
                i,
                r,
                hem + HEM_SWAY * (phase * TAU).cos() * (TAU * i as f32 / folds as f32).cos(),
            )
        };
        for i in 0..folds {
            let (a, b) = (pleat(i), pleat(i + 1));
            let (c, d) = (rim(i, w, waist.y), rim(i + 1, w, waist.y));
            let apron = gown && (i < folds / 5 || i >= folds - folds / 5);
            let shade = if apron {
                LINEN
            } else if dwarf {
                LEATHER
            } else {
                cloth
            };
            quad(
                m,
                [a.lerp(c, 0.072), c, d, b.lerp(d, 0.072)],
                if i % 2 == 1 {
                    shade.map(|v| v * 0.82)
                } else {
                    shade
                },
            );
            quad(
                m,
                [a, a.lerp(c, 0.072), b.lerp(d, 0.072), b],
                if apron { RUSSET } else { BRASS },
            );
        }
        m.ring(
            (waist - V::Y * 0.031).to_array(),
            w * 1.07,
            w,
            0.075,
            10,
            LEATHER,
        );
        if !close {
            return;
        }
        block(
            m,
            waist + V::X * w * 1.04 - V::Y * 0.038,
            0.039,
            0.091,
            0.12,
            BRASS,
        );
        block(
            m,
            waist + V::X * w * 1.12 - V::Y * 0.023,
            0.019,
            0.055,
            0.083,
            LEATHER,
        );
        for i in 0..3 {
            lobe(
                m,
                waist + V::new(w * (0.961 + 0.043 * i as f32), 0.119 + 0.077 * i as f32, 0.),
                V::splat(0.018),
                BRASS,
            );
        }
        // Folded revers below the shoulders. Gold piping meets above the buttons.
        for side in [-1., 1.] {
            let notch = collar + V::new(w * 1.08, -0.128, 0.);
            let shoulder = collar + V::new(w * 0.62, 0.021, side * w * 0.62);
            let seam = collar + V::new(w * 0.83, -0.086, side * w * 0.71);
            let fold = collar + V::new(w * 0.88, -0.044, side * w * 0.4);
            quad(m, [notch, fold, shoulder, seam], vest.map(|x| x * 0.68));
            let trim = V::Z * side * 0.013;
            quad(m, [notch, fold, fold + trim, notch + trim], BRASS);
            quad(m, [fold, shoulder, shoulder + trim, fold + trim], BRASS);
        }
        let bag = waist + V::new(w * 0.59, -0.084, w * 0.91);
        lobe(m, bag, V::new(0.098, 0.122, 0.122), RUSSET);
        lobe(m, bag + V::Y * 0.05, V::new(0.105, 0.064, 0.132), LEATHER);
        lobe(m, bag + V::new(0.089, 0.034, 0.042), V::splat(0.022), BRASS);
        if cloak {
            let back = V::new(-0.391 - 0.04 * (phase * TAU).cos(), 0.256, 0.);
            for side in [-1., 1.] {
                let a = collar + V::new(-0.069, 0.013, 0.269 * side);
                let b = back + V::new(0.069, 0.066, 0.339 * side);
                let c = collar + V::new(-0.218, 0.034, 0.);
                let d = back + V::new(-0.063, -0.017, 0.17 * side);
                quad(m, [a, b, d, c], cloth);
                quad(m, [c, d, back, c - V::Y * 0.083], cloth.map(|v| v * 0.65));
                rod(m, b, d, 0.014, 0.014, BRASS);
                rod(m, d, back, 0.014, 0.014, BRASS);
            }
            lobe(m, collar - V::Y * 0.03, V::new(0.205, 0.101, 0.323), cloth);
            lobe(m, collar + V::new(0.183, -0.04, 0.), V::splat(0.053), BRASS);
        }
    }
}

fn step_ankle(f: f32, side: f32, z: f32, walking: bool, dwarf: bool, gown: bool) -> V {
    // Cubic return step and a planted stance, with each knee bending forward.
    let u = if walking { (2. * f - 1.).max(0.) } else { 0. };
    let x = if !walking {
        side * 0.046
    } else if f < 0.5 {
        0.25 - f
    } else {
        0.5 * u * u * (3. - 2. * u) - 0.25
    };
    V::new(
        x * if dwarf { 0.92 } else { 1.16 },
        0.09 + (if gown { 0.061 } else { 0.133 }) * (TAU * 0.5 * u).sin(),
        z,
    )
}

fn boot(m: &mut Mesh, ankle: V, shoulder: f32, gown: bool, dwarf: bool, close: bool) {
    if gown {
        // The skirt covers the knees for the whole stride. Tuck the boot
        // shaft inside the narrowest pleat, leaving the shoe free below it.
        let cuff = V::new(ankle.x * 0.48, shoulder - GOWN_LENGTH + 0.079, ankle.z);
        rod(m, cuff, ankle, 0.072, 0.067, LEATHER);
    } else {
        let hip = V::new(0., shoulder - 0.52, ankle.z);
        let d = ankle - hip;
        let len: f32 = if dwarf { 0.308 } else { 0.442 };
        let knee = (hip + ankle) * 0.5
            + V::new(-d.y, d.x, 0.).normalize_or_zero()
                * (len * len - 0.25 * d.length_squared()).max(0.).sqrt();
        rod(
            m,
            hip,
            knee,
            0.123,
            0.088,
            if dwarf { INK } else { [0.156, 0.089, 0.071] },
        );
        rod(m, knee, ankle, 0.094, 0.067, LEATHER);
        if close {
            rod(
                m,
                knee.lerp(ankle, 0.07),
                knee.lerp(ankle, 0.244),
                0.116,
                0.101,
                RUSSET,
            );
        }
    }
    lobe(
        m,
        ankle + V::new(0.051, -0.009, 0.),
        V::new(0.161, 0.081, 0.108),
        LEATHER,
    );
    if close {
        lobe(
            m,
            ankle + V::new(0.051, -0.06, 0.),
            V::new(0.171, 0.029, 0.109),
            INK,
        );
    }
}

#[test]
fn gown_boot_stays_inside_the_pleats_through_each_step() {
    for step in 0..128 {
        let phase = step as f32 / 128.;
        let shoulder = 1.434 + 0.025 * (phase * TAU * 2.).cos();
        let hem = shoulder - GOWN_LENGTH - HEM_SWAY;
        for side in [-1.0_f32, 1.] {
            let mut m = Mesh::default();
            let ankle = step_ankle(phase, side, side * 0.192 * 0.53, true, false, true);
            boot(&mut m, ankle, shoulder, true, false, true);
            let mut tucked = false;
            for tri in m.0.as_chunks::<3>().0 {
                for i in 0..3 {
                    let xyz = |j: usize| V::from_slice(&tri[j]);
                    let mut v = xyz(i);
                    let next = xyz((i + 1) % 3);
                    // Clip each crossing edge at the lowest possible hem.
                    if v.y < hem {
                        if next.y < hem {
                            continue;
                        }
                        v = v.lerp(next, (hem - v.y) / (next.y - v.y));
                    }
                    tucked = true;
                    let t = (v.y - hem) / (GOWN_LENGTH + HEM_SWAY - 0.42);
                    // Bound the inscribed ellipse using the deepest fold
                    // and account for the chord between adjacent pleats.
                    let radius =
                        (GOWN_RADIUS * 0.887 * (1. - t) + 0.192 * 1.05 * t) * (TAU / 40.).cos();
                    assert!((v.x / 0.89).hypot(v.z) < radius, "{step} {v:?}");
                }
            }
            assert!(tucked);
        }
    }
}

pub(super) fn walker(
    m: &mut Mesh,
    phase: f32,
    dwarf: bool,
    elf: bool,
    seed: u32,
    distance: f32,
    walking: bool,
) {
    draw_walker(m, phase, (dwarf, elf), seed, distance, walking, None);
}

pub(super) fn draw_walker(
    m: &mut Mesh,
    phase: f32,
    (dwarf, elf): (bool, bool),
    seed: u32,
    distance: f32,
    walking: bool,
    grip: Option<V>,
) {
    let dye = seed.wrapping_mul(0x9e3779b9).rotate_left(13);
    let cloth = if elf {
        [0.089, 0.239, 0.062]
    } else {
        DYES[(dye % 6) as usize]
    };
    let skin = [
        [0.79, 0.40, 0.205],
        [0.54, 0.245, 0.125],
        [0.33, 0.113, 0.063],
        [0.89, 0.51, 0.29],
    ][((dye >> 6) % 4) as usize];
    let hair = if dwarf {
        [[0.565, 0.119, 0.015], RUSSET][(dye & 1) as usize]
    } else if elf {
        [0.76, 0.443, 0.122]
    } else {
        [LEATHER, [0.034, 0.014, 0.01], RUSSET, [0.49, 0.273, 0.071]][((dye >> 9) % 4) as usize]
    };
    let gown = !elf && !dwarf && dye & 256 != 0;
    let close = distance < 9.;
    let shoulder = if dwarf { 1.13 } else { 1.434 } + 0.025 * (phase * TAU * 2.).cos();
    let width = if dwarf { 0.255 } else { 0.192 };
    if distance > 26. {
        m.ring([0., 0., 0.], width * 1.31, width, shoulder, 5, cloth);
        band(m, V::Y * shoulder, 0.126, 0.165, 0.33, 5, skin);
        m.ring([0., shoulder + 0.29, 0.], 0.204, 0., 0.184, 5, hair);
        return;
    }
    let costume = Costume {
        dye,
        cloth,
        hair,
        skin,
        gown,
        dwarf,
        elf,
        close,
    };
    costume.dress(m, shoulder, width, phase);
    costume.face(m, V::Y * (shoulder + 0.217), phase);

    for side in [-1.0_f32, 1.] {
        let f = (phase + side.max(0.) * 0.5).rem_euclid(1.);
        let z = width * 0.53 * side;
        let ankle = step_ankle(f, side, z, walking, dwarf, gown);
        boot(m, ankle, shoulder, gown, dwarf, close);
        let arm = V::new(0., shoulder - 0.065, side * width * 1.1);
        let gesture = if !walking && side > 0. && dye & 4 != 0 {
            0.46 + 0.38 * (TAU * phase).sin()
        } else {
            0.
        };
        let swing = if walking {
            -(TAU * f).cos() * 0.41
        } else {
            0.12 * gesture
        };
        let elbow = arm + V::new(swing.sin(), -swing.cos(), side * 0.1) * 0.275;
        let bend = swing + 0.38 + gesture;
        let (elbow, hand) = if let Some(target) = grip {
            // Keep both hands on the shafts through the shoulder bob.
            let hand = V::new(target.x, target.y, side * target.z);
            (arm.lerp(hand, 0.5) - V::X * 0.082, hand)
        } else {
            (elbow, elbow + V::new(bend.sin(), -bend.cos(), 0.) * 0.27)
        };
        let sleeve = if dye & 0x40000 != 0 {
            cloth.map(|x| x * 0.81 + 0.05)
        } else {
            LINEN
        };
        rod(m, arm, elbow, 0.109, 0.102, sleeve);
        rod(m, elbow, hand, 0.081, 0.049, skin);
        lobe(m, hand, V::new(0.072, 0.093, 0.062), skin);
        lobe(
            m,
            arm.lerp(elbow, 0.22),
            V::new(0.131, 0.176, 0.136),
            sleeve,
        );
        if close {
            rod(
                m,
                arm.lerp(elbow, 0.74),
                elbow,
                0.124,
                0.117,
                [0.74, 0.51, 0.272],
            );
            rod(
                m,
                elbow.lerp(hand, 0.613),
                elbow.lerp(hand, 0.874),
                0.073,
                0.064,
                LEATHER,
            );
            lobe(
                m,
                hand + V::new(0.048, 0.026, -side * 0.034),
                V::new(0.031, 0.053, 0.025),
                skin,
            );
        }
    }
}

#[test]
fn smiles_and_caps_fit_the_close_budget() {
    let mut counts = std::collections::BTreeSet::new();
    for seed in 0..96 {
        for (dwarf, elf) in [(false, false), (true, false), (false, true)] {
            let mut m = Mesh::default();
            walker(&mut m, 0., dwarf, elf, seed, 1., false);
            assert!(m.0.len() < 8500, "{} vertices for seed {seed}", m.0.len());
            assert!(m
                .0
                .iter()
                .all(|v| v[1] < 2.1 && v.iter().all(|x| x.is_finite())));
            if !dwarf && !elf {
                counts.insert(m.0.len());
            }
        }
    }
    assert!(counts.len() >= 6);
}

#[test]
fn stationary_boot_contact() {
    for step in 0..12 {
        let mut m = Mesh::default();
        walker(&mut m, step as f32 / 12., false, false, 17, 2., false);
        for s in [-1., 1.] {
            assert!(m.0.iter().any(|v| v[1] < 0.011 && s * v[2] > 0.08));
        }
    }
}
#[test]
fn clothing_and_stride_stay_grounded() {
    for (dwarf, elf) in [(false, false), (true, false), (false, true)] {
        for step in 0..12 {
            let mut counts = Vec::new();
            for distance in [4., 16., 50.] {
                let mut m = Mesh::default();
                walker(&mut m, step as f32 / 12., dwarf, elf, step, distance, true);
                assert!(m
                    .0
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite()) && v[1] >= -0.001 && v[1] < 2.1));
                assert!(m.0.iter().any(|v| v[1] < 0.01));
                counts.push(m.0.len());
            }
            assert!(
                counts[0] < 8500 && counts[1] < 2500 && counts[2] <= 90,
                "{counts:?}"
            );
            assert!(
                counts[0] > counts[1] * 2 && counts[1] > counts[2] * 8,
                "{counts:?}"
            );
        }
    }
}

/// Props follow the existing two-link arm rather than floating above a head.
pub(super) fn carrying_hand(phase: f32, dwarf: bool, walking: bool) -> V {
    let width = if dwarf { 0.255 } else { 0.192 };
    let shoulder = if dwarf { 1.13 } else { 1.434 } + 0.025 * (phase * TAU * 2.).cos();
    let swing = if walking {
        -(TAU * phase).cos() * 0.41
    } else {
        0.
    };
    V::new(
        swing.sin() * 0.275 + (swing + 0.38).sin() * 0.27,
        shoulder - 0.065 - swing.cos() * 0.275 - (swing + 0.38).cos() * 0.27,
        -width * 1.1 - 0.0275,
    )
}

pub(super) fn carry(
    m: &mut Mesh,
    phase: f32,
    dwarf: bool,
    meals: u32,
    minute: u16,
    seed: u32,
    walking: bool,
) {
    let lantern = !(370..1080).contains(&minute) && seed.is_multiple_of(3);
    if meals == 0 && !lantern {
        return;
    }
    let hand = carrying_hand(phase, dwarf, walking);
    let base = hand + V::new(0., -0.36, -0.127);
    let r = if meals > 0 { 0.164 } else { 0.089 };
    for side in [-1., 1.] {
        rod(
            m,
            hand,
            base + V::new(r * side, 0.175, 0.),
            0.017,
            0.015,
            LEATHER,
        );
    }
    if meals > 0 {
        for i in 0..5 {
            let low = base + V::Y * (i as f32 * 0.038);
            let w = 0.125 + 0.011 * i as f32;
            m.ring(
                low.to_array(),
                w,
                w + 0.013,
                0.038,
                8,
                if i % 2 == 0 {
                    [0.58, 0.26, 0.074]
                } else {
                    WOOD
                },
            );
        }
        for i in 0..meals.min(4) {
            let q = base
                + V::new(
                    if i % 2 == 0 { -0.066 } else { 0.066 },
                    0.184,
                    if i < 2 { -0.06 } else { 0.06 },
                );
            m.ring(
                q.to_array(),
                0.082,
                0.04,
                0.107,
                6,
                [BRICK, BRASS, [0.24, 0.47, 0.045], PLASTER][i as usize],
            );
        }
    } else {
        m.ring(base.to_array(), 0.094, 0.095, 0.034, 6, LEATHER);
        m.ring(
            (base + V::Y * 0.034).to_array(),
            r,
            r,
            0.141,
            6,
            [1., 0.52, 0.088],
        );
        m.ring(
            (base + V::Y * 0.175).to_array(),
            0.118,
            0.021,
            0.089,
            6,
            BRASS,
        );
    }
}

#[test]
fn resting_lantern_stays_in_hand() {
    let mut a = Mesh::default();
    let mut b = Mesh::default();
    carry(&mut a, 0., false, 0, 1180, 3, false);
    carry(&mut b, 0.5, false, 0, 1180, 3, false);
    assert!(!a.0.is_empty() && a.0 == b.0);
}

pub(super) struct Hauler {
    pub seed: u32,
    pub range: f32,
    pub stride: Option<f32>,
}

impl Hauler {
    pub(super) fn draw(&self, m: &mut Mesh, p: V, dir: V, travel: f32, full: bool, size: f32) {
        let first = m.0.len();
        let near = self.range < if size > 1. { 24. } else { 19. };
        cart_body(m, travel, full, near);
        if size != 1. {
            for v in &mut m.0[first..] {
                for x in &mut v[..3] {
                    *x *= size;
                }
            }
        }
        // Only the wagon grows for gate trade. Keep its grips at waist height.
        let grip = V::new(0.49 * size, 0.283, 0.09);
        for side in [-1., 1.] {
            let end = V::new(grip.x, grip.y, side * grip.z);
            rod(
                m,
                V::new(0.12, 0.128, side * 0.108) * size,
                end + V::X * 0.025,
                0.012,
                0.011,
                WOOD,
            );
        }
        let feet = V::X * (grip.x + 0.055);
        let scale = height_scale(false);
        let start = m.0.len();
        draw_walker(
            m,
            self.stride.unwrap_or_default(),
            (false, false),
            self.seed,
            self.range,
            self.stride.is_some(),
            Some((grip - feet) / scale),
        );
        for v in &mut m.0[start..] {
            let q = feet + V::new(v[0], v[1], v[2]) * scale;
            v[..3].copy_from_slice(&q.to_array());
        }
        orient_cart(m, first, p, dir);
    }
}

pub(super) fn cart(m: &mut Mesh, p: V, dir: V, travel: f32, full: bool, near: bool) {
    let first = m.0.len();
    cart_body(m, travel, full, near);
    for side in [-1., 1.] {
        if near {
            rod(
                m,
                V::new(0.12, 0.128, side * 0.108),
                V::new(0.49, 0.21, side * 0.108),
                0.012,
                0.011,
                WOOD,
            );
        }
    }
    orient_cart(m, first, p, dir);
}

fn cart_body(m: &mut Mesh, travel: f32, full: bool, near: bool) {
    block(m, V::Y * 0.106, 0.47, 0.042, 0.324, LEATHER);
    for side in [-1., 1.] {
        block(
            m,
            V::new(side * 0.222, 0.148, 0.),
            0.026,
            0.132,
            0.328,
            WOOD,
        );
        let hub = V::new(0., 0.119, 0.198 * side);
        if near {
            for j in 0..3 {
                block(
                    m,
                    V::new(0., 0.148 + j as f32 * 0.048, 0.152 * side),
                    0.42,
                    0.04,
                    0.021,
                    [0.42, 0.158, 0.042],
                );
            }
            let rim = |i: usize| {
                let (sin, cos) = (TAU * i as f32 / 12. - travel / 0.108).sin_cos();
                hub + V::new(cos, sin, 0.) * 0.108
            };
            for j in 0..12 {
                rod(m, rim(j), rim(j + 1), 0.012, 0.012, LEATHER);
                if j % 2 == 0 {
                    rod(m, hub, rim(j), 0.008, 0.008, WOOD)
                }
            }
            rod(m, hub, hub + V::Z * side * 0.024, 0.03, 0.02, BRASS);
        } else {
            block(m, V::new(0., 0.148, 0.152 * side), 0.43, 0.138, 0.021, WOOD);
            rod(m, hub, hub + V::Z * side * 0.025, 0.109, 0.109, LEATHER);
        }
        if full {
            for z in [-0.074, 0.074] {
                let sack = V::new(side * 0.1, 0.153, z);
                m.ring(sack.to_array(), 0.068, 0.088, 0.16, 6, PLASTER);
                m.ring(
                    (sack + V::Y * 0.16).to_array(),
                    0.088,
                    0.025,
                    0.069,
                    6,
                    BRASS,
                );
                if near {
                    m.ring(
                        (sack + V::Y * 0.228).to_array(),
                        0.018,
                        0.03,
                        0.031,
                        5,
                        WOOD,
                    );
                }
            }
        }
    }
}

pub(super) fn coaches(g: &Meadow, m: &mut Mesh) {
    for (origin, id, site, cell) in g
        .city
        .regional_mechanics()
        .into_iter()
        .chain(g.city.walking_drivers())
    {
        if site != g.city.district_number() {
            continue;
        }
        let Some(person) = g
            .city
            .regional_city(origin)
            .and_then(|c| c.world.economy.residents.get(&id))
        else {
            continue;
        };
        let first = m.0.len();
        walker(
            m,
            g.clock * TAU,
            person.ancestry & 2 != 0,
            person.ancestry & 4 != 0,
            id as u32,
            8.,
            false,
        );
        orient_cart(
            m,
            first,
            world::travel(g, cell, cell, 0., true) + V::Z * 0.31,
            V::X,
        );
    }

    for ((a, b, t, label, passenger, home), driver) in g
        .city
        .local_vehicles_at(g.clock)
        .into_iter()
        .zip(g.city.local_drivers())
    {
        let crew = driver.and_then(|id| {
            Some((
                id,
                g.city
                    .regional_city(home)?
                    .world
                    .economy
                    .residents
                    .get(&id)?
                    .ancestry,
            ))
        });
        if matches!(label, "Barge" | "Empty barge") {
            let z = point(a).lerp(point(b), t).z;
            let x = landscape::reach(z).0;
            let water = V::new(x, 0.526 - landscape::drop_at(z), z);
            let first = m.0.len();
            let dir = if b < a { -V::Z } else { V::Z };
            block(m, V::Y * 0.015, 1.48, 0.135, 0.54, WOOD);
            for sign in [-1., 1.] {
                block(
                    m,
                    V::new(0., 0.131, sign * 0.26),
                    1.52,
                    0.134,
                    0.052,
                    LEATHER,
                );
                block(
                    m,
                    V::new(sign * 0.74, 0.131, 0.),
                    0.05,
                    0.134,
                    0.54,
                    LEATHER,
                );
                if label == "Barge" {
                    block(m, V::new(sign * 0.22, 0.218, 0.), 0.39, 0.26, 0.41, BRASS);
                }
            }
            if let Some((id, race)) = crew {
                driver_model(m, id, race, true);
            }
            orient_cart(m, first, water, dir);
            continue;
        }
        let bay = passenger
            .and_then(|rider| g.city.coach_ground(home, rider))
            .and_then(|ground| interior::workplace::sports::coach_bay(g, ground));
        let (p, dir) = bay.unwrap_or_else(|| {
            let p = world::travel(g, a, b, t, true) + V::Y * 0.02;
            let dir = (roads::center(&g.city, b) - roads::center(&g.city, a))
                .try_normalize()
                .unwrap_or(V::X);
            (p, dir)
        });
        if let Some((id, race)) = crew {
            let first = m.0.len();
            driver_model(m, id, race, false);
            orient_cart(m, first, p - dir * 0.3, dir);
        }
        if label == "Private carriage" {
            let first = m.0.len();
            block(m, V::Y * 0.52, 0.49, 0.045, 0.37, BRASS);
            block(m, V::Y * 0.57, 0.38, 0.055, 0.29, [0.34, 0.06, 0.11]);
            orient_cart(m, first, p - dir * 0.3, dir);
        }
        if matches!(label, "Covered wagon" | "Empty covered wagon") {
            let first = m.0.len();
            for i in 0..7 {
                let z = (i as f32 - 3.) * 0.058;
                let top = 0.34 + (0.034 - z * z).sqrt();
                block(m, V::new(0., top, z), 0.46, 0.055, 0.064, PLASTER);
                if i == 0 || i == 6 {
                    block(m, V::new(0., 0.315, z), 0.46, 0.2, 0.023, PLASTER);
                }
            }
            orient_cart(m, first, p - dir * 0.3, dir);
        }
        if label == "Horse sale" {
            let first = m.0.len();
            draft_horse(m, t + 0.25, a != b, false);
            orient_cart(m, first, p - dir * 1.95, dir);
        }
        coach_model(
            m,
            p,
            dir,
            t,
            matches!(label, "Wagon" | "Tools" | "Covered wagon"),
            passenger.is_some(),
            a != b,
        );
    }
}
fn driver_model(m: &mut Mesh, id: u64, race: u8, boat: bool) {
    let seat = if boat {
        V::new(-0.535, 0.255, 0.)
    } else {
        V::new(0.291, 0.402, 0.)
    };
    let dye = (id as u32).wrapping_mul(0x9e3779b9).rotate_left(13);
    let cloth = DYES[(dye % 6) as usize];
    let skin = if race & 128 != 0 {
        [0.37, 0.53, 0.13]
    } else {
        [
            [0.79, 0.40, 0.205],
            [0.54, 0.245, 0.125],
            [0.33, 0.113, 0.063],
            [0.89, 0.51, 0.29],
        ][((dye >> 6) % 4) as usize]
    };
    let h = if race & (2 | 8 | 16 | 128) != 0 {
        0.169
    } else {
        0.224
    };
    block(m, seat - V::Y * 0.047, 0.141, 0.045, 0.317, WOOD);
    let shoulder = seat + V::Y * h;
    rod(m, seat, shoulder, 0.086, 0.081, cloth);
    let head = shoulder + V::Y * 0.078;
    lobe(m, head, V::new(0.065, 0.079, 0.068), skin);
    band(m, head + V::Y * 0.048, 0.094, 0.089, 0.019, 8, LEATHER);
    band(m, head + V::Y * 0.065, 0.068, 0.051, 0.049, 8, LEATHER);
    for side in [-1., 1.] {
        let knee = seat + V::new(0.102, 0., side * 0.044);
        rod(m, seat + V::Z * (side * 0.043), knee, 0.043, 0.035, cloth);
        rod(m, knee, knee - V::Y * 0.143, 0.033, 0.027, LEATHER);
        let hand = shoulder + V::new(0.135, -0.079, side * 0.083);
        rod(
            m,
            shoulder + V::Z * (side * 0.072),
            hand,
            0.035,
            0.021,
            cloth,
        );
        lobe(m, hand, V::splat(0.028), skin);
        if !boat {
            rod(
                m,
                hand,
                V::new(0.937, 0.526, side * 0.063),
                0.006,
                0.006,
                LEATHER,
            );
        }
    }
}
#[test]
fn seated_driver_and_reins_remain_on_the_rig() {
    for race in [1, 2, 4, 8, 16, 32, 64, 128] {
        let mut m = Mesh::default();
        driver_model(&mut m, 24, race, false);
        assert!(m.0.iter().any(|p| p[0] > 0.9));
        assert!(m.0.iter().all(|p| p[1] > 0.1 && p[1] < 0.92));
    }
}
pub(super) fn coach_model(
    m: &mut Mesh,
    p: V,
    dir: V,
    t: f32,
    loaded: bool,
    passenger: bool,
    moving: bool,
) {
    let first = m.0.len();
    cart_body(m, t * 2., loaded, true);
    if passenger {
        block(m, V::Y * 0.27, 0.42, 0.29, 0.31, [0.04, 0.25, 0.24]);
        block(m, V::Y * 0.47, 0.51, 0.06, 0.39, WOOD);
        for side in [-1., 1.] {
            block(
                m,
                V::new(0., 0.345, side * 0.157),
                0.26,
                0.126,
                0.016,
                BRASS,
            );
        }
    }
    draft_horse(m, t, moving, true);
    orient_cart(m, first, p - dir * 0.3, dir);
}

fn orient_cart(m: &mut Mesh, first: usize, p: V, dir: V) {
    let (s, c) = dir.z.atan2(dir.x).sin_cos();
    for v in &mut m.0[first..] {
        smooth::turn(v, s, c, 1., 1.);
        let (x, z) = (v[0], v[2]);
        v[0] = p.x + c * x - s * z;
        v[1] += p.y;
        v[2] = p.z + s * x + c * z;
    }
}

#[test]
fn detail_budget_and_wheel_travel() {
    let mut close = Mesh::default();
    let mut far = Mesh::default();
    walker(&mut close, 0.3, false, true, 46, 4., true);
    walker(&mut far, 0.3, false, true, 46, 50., true);
    assert!(far.0.len() * 8 < close.0.len());
    for i in 0..16 {
        let mut mesh = Mesh::default();
        cart(&mut mesh, V::ZERO, V::Z, i as f32 * 0.125, true, true);
        assert!(mesh
            .0
            .iter()
            .all(|v| v[1] > -0.002 && v[1] < 0.5 && v.iter().all(|x| x.is_finite())));
    }
}

#[test]
fn freight_keeps_puller_at_the_handles() {
    for (range, size, full) in [
        (5., 1., true),
        (22., 1., false),
        (42., 1., true),
        (10., 1.48, true),
    ] {
        for stride in [None, Some(0.25), Some(0.75)] {
            let mut mesh = Mesh::default();
            Hauler {
                seed: 12,
                range,
                stride,
            }
            .draw(&mut mesh, V::ZERO, -V::Z, 0., full, size);
            let front = 0.49 * size;
            assert!(mesh.0.iter().any(|v| v[1] > 0.51 && -v[2] > front));
            assert!(mesh
                .0
                .iter()
                .all(|v| v[1] < 0.7 && v.iter().all(|x| x.is_finite())));
            if range <= 26. {
                for side in [-1., 1.] {
                    let grip = V::new(side * 0.09, 0.283, -front);
                    assert!(mesh
                        .0
                        .iter()
                        .any(|v| v[1] > 0.3 && V::new(v[0], v[1], v[2]).distance(grip) < 0.032));
                }
            }
        }
    }
}

pub(super) fn draft_horse(m: &mut Mesh, t: f32, moving: bool, harnessed: bool) {
    let hide = [0.43, 0.154, 0.055];
    let mane = [0.078, 0.037, 0.019];
    let stride = if !moving { 0. } else { (t * TAU * 2.).sin() };
    let rump = V::new(0.48, 0.345, 0.);
    let chest = V::new(0.81, 0.356, 0.);
    let head = V::new(0.90, 0.565 + stride * 0.015, 0.);
    rod(m, rump, chest, 0.112, 0.116, hide);
    rod(m, chest, head, 0.104, 0.058, hide);
    rod(m, head, head + V::new(0.14, -0.08, 0.), 0.07, 0.041, hide);
    rod(m, rump, rump - V::new(0.116, 0.218, 0.), 0.035, 0.041, mane);
    for side in [-1., 1.] {
        if harnessed {
            rod(
                m,
                V::new(0.15, 0.14, side * 0.135),
                chest + V::Z * (side * 0.112),
                0.013,
                0.011,
                WOOD,
            );
        } else {
            rod(
                m,
                head + V::Z * (side * 0.046),
                V::new(1.43, 0.21, side * 0.059),
                0.006,
                0.006,
                LEATHER,
            );
        }
        let ear = head + V::Z * (side * 0.037);
        rod(m, ear, ear + V::Y * 0.111, 0.026, 0.003, hide);
        for (hip, sign) in [(rump, -1.), (chest, 1.)] {
            let knee = hip + V::new(sign * 0.025, -0.17, side * 0.062);
            let foot = V::new(hip.x + stride * sign * side * 0.081, 0.025, knee.z);
            rod(m, hip + V::Z * (side * 0.058), knee, 0.047, 0.022, hide);
            rod(m, knee, foot, 0.022, 0.016, mane);
            block(m, foot, 0.051, 0.043, 0.041, mane);
        }
    }
}
#[test]
fn sale_mount_is_led_behind_the_wagon() {
    let mut m = Mesh::default();
    draft_horse(&mut m, 0.5, true, false);
    assert!(m.0.iter().any(|p| p[0] > 1.4));
    assert!(m.0.iter().all(|p| p[0] > 0.2));
}
