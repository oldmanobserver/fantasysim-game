//! Road-facing workplaces. The parcel transform handles frontage and slope.
//! Keep productive beds, machinery and merchandise within the owned footprint.
use super::*;
use crate::actors::rod;

const BRASS: Color = [0.93, 0.48, 0.11];
const JADE: Color = [0.03, 0.31, 0.23];
const IRON: Color = [0.085, 0.078, 0.104];
const EMBER: Color = [19., 1., 0.];

fn exchange(m: &mut Mesh, p: V, seed: u32, elf: bool) {
    let frame = if elf { WOOD } else { SLATE };
    for x in [-0.68, 0.68] {
        for z in [-0.56, 0.55] {
            let q = p + V::new(x, 0., z);
            block(m, q, 0.115, 1.07, 0.115, frame);
            for h in [0.1, 0.85] {
                block(m, q + V::Y * h, 0.145, 0.06, 0.145, BRASS);
            }
        }
    }
    if elf {
        bough::vault(m, p + V::Y * 0.23, seed);
        for x in [-0.51, 0.51] {
            canopy::leaves(m, p + V::new(x, 0.94, 0.56), 0.23, seed, 1.2);
        }
    } else {
        roof(m, p + V::Y * 1.05, 1.77, 1.62, 0.39, [0.51, 0.043, 0.13]);
        copperdeep::geode(m, p + V::Y * 1.4, seed, 0.48);
    }
    for i in 0..7 {
        let c = if i % 2 == 0 {
            PLASTER
        } else if elf {
            JADE
        } else {
            BRICK
        };
        block(
            m,
            p + V::new((i as f32 - 3.) * 0.24, 0.901, 0.715),
            0.24,
            0.123,
            0.41,
            c,
        );
    }
    block(m, p + V::Z * 0.424, 1.45, 0.35, 0.48, frame);
    block(m, p + V::new(0., 0.35, 0.424), 1.53, 0.045, 0.53, BRASS);
    for i in 0..3 {
        let q = p + V::new((i as f32 - 1.) * 0.421, 0.395, 0.45);
        if elf {
            m.ring(q.to_array(), 0.102, 0.134, 0.126, 7, BRICK);
            canopy::leaves(m, q + V::Y * 0.176, 0.15, seed + i, 1.);
        } else {
            copperdeep::geode(m, q, seed + i, 0.315);
        }
    }
}

fn grove(m: &mut Mesh, p: V, seed: u32, resin: bool) {
    let h = if resin { 1.47 } else { 0.85 };
    let top = p + V::Y * h;
    rod(m, p, top, 0.15, 0.089, WOOD);
    for i in 0..4 {
        let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_2 + noise(seed)).sin_cos();
        let dir = V::new(s, 0., c);
        let b = top + dir * 0.352 + V::Y * (0.47 * noise(seed + i));
        rod(m, top - V::Y * 0.32, b, 0.067, 0.032, WOOD);
        canopy::leaves(m, b, 0.461, seed + i, 1.24);
        if !resin {
            for sign in [-1., 1.] {
                let a = b + dir * 0.27 + V::new(c * sign, -1.6, -s * sign) * 0.17;
                m.ring(a.to_array(), 0.043, 0.088, 0.089, 6, BRICK);
                m.ring((a + V::Y * 0.089).to_array(), 0.088, 0.018, 0.064, 6, BRICK);
            }
        }
    }
    if resin {
        let tap = p + V::new(0., 0.66, 0.14);
        rod(m, tap, tap + V::new(0., -0.086, 0.185), 0.043, 0.036, BRASS);
        let tub = p + V::Z * 0.328;
        m.ring(tub.to_array(), 0.18, 0.215, 0.348, 9, WOOD);
        m.ring((tub + V::Y * 0.348).to_array(), 0.217, 0., 0.036, 9, BRASS);
    }
}

fn mushrooms(m: &mut Mesh, p: V, seed: u32) {
    for x in [-0.45, 0.45] {
        let bed = p + V::X * x;
        block(m, bed, 0.73, 0.162, 1.77, ROCK);
        block(m, bed + V::Y * 0.162, 0.633, 0.034, 1.672, WOOD);
        for j in 0..5 {
            let h = 0.162 + noise(seed + j) * 0.27;
            let a = bed
                + V::new(
                    if j % 2 == 0 { 0.115 } else { -0.115 },
                    0.194,
                    (j as f32 - 2.) * 0.305,
                );
            let cap = a + V::Y * h;
            m.ring(a.to_array(), 0.085, 0.046, h, 6, PLASTER);
            let color = if j % 2 == 0 {
                [0.81, 0.227, 0.085]
            } else {
                [0.447, 0.165, 0.338]
            };
            m.ring(cap.to_array(), 0.201, 0.102, 0.116, 8, color);
            m.ring(
                (cap + V::Y * 0.116).to_array(),
                0.102,
                0.,
                0.028,
                8,
                PLASTER,
            );
        }
    }
}

fn workshop(m: &mut Mesh, p: V, elf: bool) {
    let q = p - V::Z * 0.224;
    let frame = if elf { WOOD } else { ROCK };
    block(m, q, 1.52, 1.046, 1.162, frame);
    roof(
        m,
        q + V::Y * 1.046,
        1.695,
        1.323,
        0.512,
        if elf { JADE } else { SLATE },
    );
    if elf {
        block(m, q + V::Z * 0.593, 1.171, 0.919, 0.045, IRON);
        for x in [-0.51, 0.51] {
            block(m, p + V::new(x, 0., 0.632), 0.08, 0.432, 0.3, WOOD);
            for y in [0.42, 0.726] {
                rod(
                    m,
                    p + V::new(x, y, 0.514),
                    p + V::new(x, y + 0.204, 0.721),
                    0.025,
                    0.025,
                    BRASS,
                );
            }
        }
        block(
            m,
            p + V::new(0., 0.432, 0.632),
            1.359,
            0.078,
            0.484,
            PLASTER,
        );
        for i in 0..3 {
            let a = p + V::new(0., 0.592 + i as f32 * 0.22, 0.541);
            rod(m, a - V::X * 0.51, a + V::Y * 0.104, 0.021, 0.021, BRASS);
            rod(m, a + V::Y * 0.104, a + V::X * 0.51, 0.021, 0.021, BRASS);
            rod(m, a - V::X * 0.51, a + V::X * 0.51, 0.01, 0.01, PLASTER);
        }
    } else {
        let stack = q + V::new(-0.417, 0., -0.236);
        block(m, stack, 0.44, 2.135, 0.413, IRON);
        for h in [1.57, 1.93, 2.135] {
            block(m, stack + V::Y * h, 0.498, 0.084, 0.472, BRASS);
        }
        block(m, stack + V::Y * 2.22, 0.339, 0.015, 0.304, IRON);
        delve::arch(m, p + V::new(-0.248, 0.103, 0.364), 0.291, false);
        for i in 0..4 {
            block(
                m,
                p + V::new(-0.45 + i as f32 * 0.134, 0., 0.453),
                0.028,
                0.484,
                0.05,
                IRON,
            );
        }
        block(
            m,
            p + V::new(-0.249, 0.099, 0.601),
            0.689,
            0.079,
            0.283,
            EMBER,
        );
        let anvil = p + V::new(0.47, 0., 0.672);
        block(m, anvil, 0.236, 0.372, 0.261, WOOD);
        block(m, anvil + V::Y * 0.371, 0.574, 0.143, 0.308, IRON);
    }
}

fn quarry(m: &mut Mesh, p: V, mine: bool, seed: u32) {
    for j in 0..3 {
        let h = j as f32;
        block(
            m,
            p + V::new(0., h * 0.33, -0.199 - h * 0.186),
            1.806 - h * 0.123,
            0.333,
            1.473 - h * 0.391,
            ROCK.map(|x| x * (0.72 + h * 0.18)),
        );
    }
    if mine {
        block(m, p + V::Z * 0.167, 0.804, 0.916, 0.792, IRON);
        for side in [-1., 1.] {
            block(
                m,
                p + V::new(side * 0.434, 0., 0.573),
                0.126,
                0.91,
                0.17,
                WOOD,
            );
            block(
                m,
                p + V::new(side * 0.263, 0., 0.749),
                0.053,
                0.057,
                0.461,
                BRASS,
            );
            copperdeep::geode(m, p + V::new(side * 0.724, 0.328, 0.313), seed, 0.441);
        }
        block(m, p + V::new(0., 0.895, 0.571), 1.21, 0.136, 0.176, WOOD);
        copperdeep::geode(m, p + V::new(0., 0.991, -0.534), seed, 0.661);
    } else {
        let post = p + V::new(-0.603, 0., 0.695);
        rod(m, post, post + V::Y * 1.681, 0.089, 0.067, WOOD);
        let arm = post + V::Y * 1.531;
        let end = arm + V::X * 1.152;
        rod(m, arm, end, 0.074, 0.05, WOOD);
        rod(m, end, end - V::Y * 0.65, 0.024, 0.024, IRON);
        block(m, end - V::Y * 1.01, 0.45, 0.37, 0.415, PLASTER);
    }
}

pub(super) fn workplace(
    m: &mut Mesh,
    p: V,
    (w, d): (f32, f32),
    id: Id,
    k: Use,
    (style, grade): (u8, u8),
    extract: bool,
) {
    let elf = style == 2;
    let center = p + V::Z * (1. - d);
    block(
        m,
        center,
        2. * w - 0.025,
        0.061,
        2. * d - 0.025,
        if elf { WOOD } else { IRON },
    );
    let bays = premises::rear_bays(k, w, d, grade, true);
    for j in 0..d as u32 {
        for i in 0..w as u32 {
            // A new granary or workshop takes the place of a productive bed.
            if j + 1 == d as u32 && ((i == 0 && bays > 0) || (i + 1 == w as u32 && bays > 1)) {
                continue;
            }
            let q = p + V::new(2. * i as f32 + 1. - w, 0.061, -2. * j as f32);
            let seed = u32::from(id) + j * 17 + i;
            let front = j == 0 && i == w as u32 / 2;
            match k {
                Farms if elf => grove(m, q, seed, false),
                Farms => mushrooms(m, q, seed),
                Industry if extract && elf => grove(m, q, seed, true),
                Industry if extract => quarry(m, q, style == 1, seed),
                Industry if front => workshop(m, q, elf),
                Commerce if j == 0 => exchange(m, q, seed, elf),
                _ => {
                    // Store raw materials behind the counter or next to the forge.
                    for n in 0..3 {
                        let a = q + V::Z * (n as f32 - 1.) * 0.431;
                        if elf {
                            rod(
                                m,
                                a + V::Y * 0.18 - V::X * 0.718,
                                a + V::Y * 0.18 + V::X * 0.718,
                                0.181,
                                0.181,
                                BRASS,
                            );
                        } else {
                            block(m, a, 1.32, 0.319, 0.365, ROCK);
                            copperdeep::geode(m, a + V::Y * 0.306, seed + n, 0.43);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn work_sites_fit_their_plots_and_have_distinct_silhouettes() {
    for style in [1, 2] {
        let mut sizes = std::collections::BTreeSet::new();
        for (k, extract) in [
            (Commerce, false),
            (Farms, false),
            (Industry, false),
            (Industry, true),
        ] {
            for (w, d) in [(1., 1.), (2., 3.)] {
                let mut m = Mesh::default();
                workplace(&mut m, V::ZERO, (w, d), 23, k, (style, 0), extract);
                assert!(
                    m.0.iter().all(|v| v.iter().all(|x| x.is_finite())
                        && v[0].abs() <= w
                        && v[2] <= 1.
                        && v[2] >= 1. - 2. * d),
                    "{k:?} {style}"
                );
                if w == 1. {
                    assert!(sizes.insert(m.0.len()));
                }
            }
        }
    }
}
