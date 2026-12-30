//! Twisting boughs and overlapping sprays for the surface woodland.
//! All variation is parcel-seeded, including the brighter leaves at each rim.
use super::*;
use std::f32::consts::TAU;

fn radial(angle: f32) -> V {
    let (s, c) = angle.sin_cos();
    V::new(s, 0., c)
}

// The two sections share a ring, so the inside of each elbow stays closed.
fn fork(m: &mut Mesh, path: [V; 3], radii: [f32; 3], sides: usize, spin: f32) {
    let edge = |k: usize| radial(spin + TAU * (k % sides) as f32 / sides as f32);
    for i in 0..sides {
        let (a, b) = (edge(i), edge(i + 1));
        let bark = if i % 3 == 1 {
            [0.234, 0.091, 0.035]
        } else {
            [0.155, 0.056, 0.019]
        };
        for t in 0..2 {
            let p = path[t];
            let q = path[t + 1];
            quad(
                m,
                [
                    p + a * radii[t],
                    p + b * radii[t],
                    q + b * radii[t + 1],
                    q + a * radii[t + 1],
                ],
                bark,
            )
        }
    }
}

pub(super) fn spray(m: &mut Mesh, p: V, r: f32, hue: f32, light: f32, seed: u32) {
    let first = m.0.len();
    let spin = noise(seed) * TAU;
    let apex = p + V::new(0.16, 0.73, -0.09) * r;
    let shade = p - V::Y * r * 0.72;
    let mut rim = [V::ZERO; 7];
    for (i, v) in rim.iter_mut().enumerate() {
        let a = noise(seed + i as u32 + 11);
        let direction = radial(spin + i as f32 * TAU / 7.);
        *v = p + (direction * (0.84 + 0.29 * a) + V::Y * (a - 0.5) * 0.45) * r;
    }
    for i in 0..7 {
        let (a, b) = (rim[i], rim[(i + 1) % 7]);
        let k = light * (0.78 + 0.33 * noise(seed + 677 + i as u32));
        m.tri(
            a.to_array(),
            shade.to_array(),
            b.to_array(),
            [15., k * 0.58, hue],
        );
        m.tri(a.to_array(), b.to_array(), apex.to_array(), [15., k, hue]);
        if i % 2 == 1 {
            continue;
        }
        // Raised, paired tips overlap the shell on the outward-facing edge.
        // The crease between their lit and shaded planes catches low sunlight.
        let middle = (a + b) * 0.5;
        let start = middle.lerp(apex, 0.43);
        let tip = middle + (middle - p) * 0.38 + V::Y * (k - 0.73) * 0.36 * r;
        let crease = middle + V::Y * 0.15 * r;
        m.tri(
            start.to_array(),
            a.to_array(),
            tip.to_array(),
            [15., k * 1.28, hue],
        );
        m.tri(
            tip.to_array(),
            b.to_array(),
            crease.to_array(),
            [15., k * 1.07, hue],
        );
    }
    smooth::round(m, first, p, V::new(1., 0.74, 1.));
}

pub(super) fn tree(m: &mut Mesh, p: V, i: u32) {
    wild_tree(m, p, i, 2)
}

pub(super) fn wild_tree(m: &mut Mesh, p: V, i: u32, detail: u8) {
    let i = i % 100000;
    let h = 2.28 + noise(i + 3) * 2.19;
    tree_at_height(m, p, i, h, detail);
}

pub(super) fn planted(m: &mut Mesh, p: V, id: Id, garden: bool, protected: bool) {
    let i = hash(id.into()) % 100000;
    let h = if garden {
        1.72 + noise(i + 3) * 0.66
    } else {
        2.08 + noise(i + 3) * 1.06
    };
    tree_at_height(m, p, i, h, 2);
    if protected {
        m.ring(
            (p + V::Y * 0.34).to_array(),
            0.205,
            0.20,
            0.105,
            8,
            [1., 0.68, 0.12],
        );
    }
}

fn tree_at_height(m: &mut Mesh, p: V, i: u32, h: f32, detail: u8) {
    let leaf = noise(i + 72);
    if leaf < 0.265 {
        m.ring(p.to_array(), h * 0.045, h * 0.019, h * 0.58, 6, WOOD);
        super::landscape::pine(m, p, h, 4);
        return;
    }
    let hue = if leaf > 0.961 {
        4.
    } else if leaf > 0.923 {
        3.
    } else if leaf > 0.756 {
        1.
    } else {
        2.
    };
    let spin = noise(i + 73) * TAU;
    let tilt = radial(spin) * h * (0.028 + noise(i + 1) * 0.064);
    let knee = p + V::Y * h * 0.245 - tilt * 0.27;
    let axis = p + V::Y * h * 0.69 + tilt;
    fork(
        m,
        [p, knee, axis],
        [0.068 * h, 0.039 * h, 0.017 * h],
        6,
        spin,
    );
    // Thin decorative sprays only. Every harvestable trunk stays visible.
    let close = p.x.abs().max(p.z.abs()) < [0., 32., 55., 95.][detail as usize];
    let width = h * (0.202 + noise(i + 23) * 0.046);
    for b in 0..3 {
        let seed = i + 53 * b;
        let dir = radial(spin + b as f32 * TAU / 3.);
        let joint = knee.lerp(axis, 0.064 + 0.28 * noise(seed + 81));
        let bend = joint + dir * width * 0.58 + V::Y * h * 0.106;
        let center = p + tilt * 0.73 + dir * width + V::Y * h * (0.586 + 0.115 * noise(seed + 51));
        fork(
            m,
            [joint, bend, center],
            [0.029 * h, 0.021 * h, 0.008 * h],
            4,
            spin + 1.,
        );
        let size = h * (0.141 + noise(seed + 3) * 0.062);
        let tint = if hue == 2. && noise(seed + 31) > 0.79 {
            1.
        } else {
            hue
        };
        spray(
            m,
            center,
            if close { size } else { size * 1.33 },
            hue,
            0.96,
            seed,
        );
        if !close {
            continue;
        }
        let tangent = dir.cross(V::Y);
        for sign in [-1., 1.] {
            let q = center + size * (tangent * sign * 0.93 + V::Y * 0.49 - dir * 0.22);
            spray(
                m,
                q,
                size * 0.81,
                tint,
                1.08,
                seed + if sign > 0. { 5 } else { 9 },
            );
        }
        if close {
            let q = center + (dir * 0.81 - V::Y * 0.18 + tangent * 0.23) * size;
            spray(m, q, size * 0.64, hue, 0.87, seed + 24);
        }
    }
    let high = axis + V::Y * h * 0.112;
    spray(m, high, h * 0.222, hue, 1.16, i + 98);
    if close {
        spray(
            m,
            high + radial(spin + 1.) * h * 0.12,
            h * 0.151,
            hue,
            1.27,
            i + 117,
        );
    }
}

#[test]
fn stable_tree_cost_and_footprint() {
    let mut m = Mesh::default();
    for i in 0..512 {
        let origin = V::new((i % 96) as f32 * 2. - 95., 0., (i / 96) as f32 * 16. - 40.);
        let start = m.0.len();
        tree(&mut m, origin, i);
        assert!(m.0[start..].iter().all(|v| v[1] >= 0.
            && v[1] < 5.2
            && (v[0] - origin.x).abs() < 3.3
            && (v[2] - origin.z).abs() < 3.3));
    }
    assert!(m.0.len() <= 512 * 850);
}
