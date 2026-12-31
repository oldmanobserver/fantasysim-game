//! Territorial building traditions for public sites. Main entrances face +Z.
use super::*;
use crate::actors::rod;
const BRASS: Color = [0.977, 0.591, 0.126];
const IRON: Color = [0.091, 0.117, 0.173];
const IVORY: Color = [0.918, 0.815, 0.543];
const PINE: Color = [0.021, 0.314, 0.193];
const LIGHT: Color = [19., 1., 0.];

pub(in crate::ford::meadow) fn stele(m: &mut Mesh, p: V, h: f32) {
    block(m, p, 0.346, h, 0.315, IRON);
    for y in [0.01, 0.23, h - 0.295, h - 0.107] {
        block(m, p + V::Y * y, 0.421, 0.081, 0.38, BRASS);
    }
    let q = p + V::new(0., 0.464, 0.168);
    block(m, q, 0.046, h - 0.94, 0.025, LIGHT);
    for side in [-1., 1.] {
        let tip = q + V::new(side * 0.127, 0.22, 0.);
        rod(m, q, tip, 0.021, 0.022, BRASS);
        rod(m, tip, q + V::Y * 0.39, 0.022, 0.021, BRASS);
    }
    m.ring((p + V::Y * h).to_array(), 0.192, 0., 0.26, 4, BRASS);
}
pub(in crate::ford::meadow) fn arbor(m: &mut Mesh, p: V, h: f32, seed: u32) {
    let fork = p + V::Y * (h * 0.64);
    canopy::limb(
        m,
        &[
            (p - V::Y * 0.05, 0.242),
            (fork, 0.134),
            (p + V::Y * h, 0.08),
        ],
        7,
        seed,
    );
    for k in 0..5 {
        let (x, z) = (k as f32 * 2.4).sin_cos();
        let q = p + V::new(x * 0.384, h - 0.31 + noise(seed + k) * 0.429, z * 0.385);
        rod(m, fork, q, 0.073, 0.029, WOOD);
        canopy::leaves(m, q, 0.39, seed + k, if k % 2 == 0 { 2. } else { 1. });
        canopy::flowers(m, p + V::new(x * 0.309, 0., z * 0.31), seed + k);
    }
    m.ring((p + V::Y * h).to_array(), 0.16, 0., 0.53, 6, BRASS);
}
pub(in crate::ford::meadow) fn local(
    m: &mut Mesh,
    p: V,
    kind: Use,
    id: Id,
    extent: (f32, f32),
    style: u8,
) {
    let (w, d) = extent;
    let c = p + V::Z * (1. - d);
    let seed = u32::from(id);
    block(
        m,
        c,
        2. * w - 0.06,
        0.072,
        2. * d - 0.06,
        if style == 1 {
            ROCK
        } else {
            [0.17, 0.335, 0.084]
        },
    );
    for i in 0..4 {
        block(
            m,
            p + V::new(0., 0.068, 0.817 - i as f32 * 0.349),
            0.856,
            0.064,
            0.298,
            IVORY,
        );
    }
    let base = c + V::new(0., 0.079, -0.218);
    if style == 2 {
        // Healing grove or round lecture hall held between two living trees.
        m.ring(base.to_array(), 1.058, 0.982, 0.282, 16, WOOD);
        m.ring(
            (base + V::Y * 0.274).to_array(),
            0.961,
            0.887,
            1.014,
            16,
            IVORY,
        );
        for i in 0..12 {
            let (x, z) = (i as f32 * std::f32::consts::TAU / 12.).sin_cos();
            let out = V::new(x, 0., z);
            let a = base + out * 0.936;
            rod(m, a, a + V::Y * 1.32, 0.071, 0.049, WOOD);
            let q = a + V::Y * 0.47;
            if i != 0 {
                m.ring(q.to_array(), 0.117, 0.089, 0.56, 7, LIGHT);
            }
        }
        let first = m.0.len();
        bough::vault(m, V::ZERO, seed);
        for v in &mut m.0[first..] {
            let q = base + V::new(v[0] * 1.59, v[1] * 1.46, v[2] * 1.59);
            v[..3].copy_from_slice(&q.to_array());
        }
        delve::arch(m, base + V::Z * 1.064, 0.328, true);
    } else {
        block(
            m,
            base,
            2.12,
            1.42,
            1.86,
            if style == 1 { IRON } else { IVORY },
        );
        for (i, c) in [BRASS, SLATE, IRON].into_iter().enumerate() {
            let span = 2.44 - i as f32 * 0.21;
            block(
                m,
                base + V::Y * (1.4 + i as f32 * 0.113),
                span,
                0.118,
                span - 0.21,
                c,
            );
        }
        if style == 3 {
            roof(m, base + V::Y * 1.75, 2.13, 1.965, 0.794, PINE);
        } else {
            block(m, base + V::Y * 1.72, 1.556, 0.54, 1.455, ROCK);
            block(m, base + V::Y * 2.248, 1.684, 0.096, 1.574, BRASS);
            copperdeep::geode(m, base + V::Y * 2.328, seed, 0.645);
        }
        delve::arch(m, base + V::Z * 0.947, 0.43, true);
        for s in [-1., 1.] {
            delve::arch(m, base + V::new(s * 0.78, 0.398, 0.947), 0.18, false);
        }
    }
    let emblem = base + V::new(0., 1.432, 1.198);
    block(m, emblem - V::Y * 0.213, 0.506, 0.49, 0.092, SLATE);
    if kind == Clinic {
        block(
            m,
            emblem + V::new(0., -0.16, 0.052),
            0.129,
            0.38,
            0.042,
            IVORY,
        );
        block(
            m,
            emblem + V::new(0., -0.04, 0.054),
            0.371,
            0.132,
            0.051,
            IVORY,
        );
    } else {
        for s in [-1., 1.] {
            block(
                m,
                emblem + V::new(s * 0.105, -0.11, 0.055),
                0.191,
                0.267,
                0.043,
                IVORY,
            );
        }
    }
    for side in [-1., 1.] {
        let at = c + V::new(side * (w - 0.865).max(1.083), 0.072, -0.59);
        if style == 1 || style == 3 && side < 0. {
            stele(m, at, 2.229);
        } else {
            arbor(m, at, 2.78, seed + u32::from(side > 0.));
        }
        for k in 0..3 {
            let q = c + V::new(side * (w - 0.543), 0.078, d - 0.481 - k as f32 * 0.411);
            if kind == Clinic {
                canopy::flowers(m, q, seed + k);
            } else {
                block(m, q, 0.777, 0.19, 0.238, WOOD);
            }
        }
    }
}

// Keep the service's silhouette and staff flag. Dress its courtyard with
// the local masons' stonework or the grove's living columns.
pub(super) fn tradition(m: &mut Mesh, style: u8, start: usize, r: f32, seed: u32) {
    if style == 0 {
        return;
    }
    for v in &mut m.0[start..] {
        let c = [v[3], v[4], v[5]];
        if c == BRICK || c == [0.59, 0.106, 0.045] || c == SLATE {
            v[3..].copy_from_slice(&[IRON, PINE, [0.35, 0.126, 0.359]][style as usize - 1]);
        } else if c == PLASTER || c == [0.94, 0.822, 0.62] {
            v[3..].copy_from_slice(&[ROCK, IVORY, PLASTER][style as usize - 1]);
        }
    }
    for side in [-1., 1.] {
        if style == 1 || style == 3 && side < 0. {
            stele(m, V::new(side * (r - 0.347), 0.078, r - 0.756), r * 0.87);
        } else {
            arbor(
                m,
                V::new(side * (r - 0.919), 0.07, r - 0.976),
                1.14 * r,
                seed + u32::from(side > 0.),
            );
        }
    }
}
#[test]
fn cultural_schools_and_clinics_fit() {
    for (kind, w) in [(Clinic, 2.), (School, 3.)] {
        let mut profiles = std::collections::BTreeSet::new();
        for style in 1..4 {
            let mut m = Mesh::default();
            local(&mut m, V::ZERO, kind, 42, (w, 2.), style);
            assert!(m.0.iter().all(|v| v[0].abs() <= w
                && v[2] <= 1.
                && v[2] >= -3.
                && v.iter().all(|x| x.is_finite())));
            assert!(profiles.insert(m.0.len()));
        }
    }
}
