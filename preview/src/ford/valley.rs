use super::*;
use crate::{
    actors::{rod, walker},
    scene::Mesh,
};
type C = [f32; 3];
const WOOD: C = [0.212, 0.083, 0.029];
const INK: C = [0.06, 0.032, 0.021];
const CANVAS: C = [0.97, 0.73, 0.399];
const MINT: C = [0.044, 0.79, 0.51];
const RED: C = [0.81, 0.111, 0.048];
const STONE: C = [0.42, 0.384, 0.302];
pub(super) fn quad(m: &mut Mesh, p: [V; 4], c: C) {
    let [a, b, d, e] = p.map(|v| v.to_array());
    m.tri(a, b, d, c);
    m.tri(a, d, e, c)
}
pub(super) fn rect(m: &mut Mesh, p: V, w: f32, d: f32, c: C) {
    let a = V::X * w * 0.5;
    let b = V::Z * d * 0.5;
    quad(m, [p - a - b, p - a + b, p + a + b, p + a - b], c)
}
pub(super) fn block(m: &mut Mesh, p: V, w: f32, h: f32, d: f32, c: C) {
    let a = V::X * w * 0.5;
    let b = V::Z * d * 0.5;
    let u = V::Y * h;
    let corners = [p - a - b, p - a + b, p + a + b, p + a - b];
    for i in 0..4 {
        let v = corners[i];
        let j = corners[(i + 1) % 4];
        quad(m, [v, j, j + u, v + u], c)
    }
    rect(m, p + u, w, d, c)
}
pub(super) fn roof(m: &mut Mesh, p: V, w: f32, d: f32, h: f32, c: C) {
    let b = V::Z * d * 0.5;
    let up = V::Y * h;
    for s in [-1., 1.] {
        let a = V::X * w * 0.5 * s;
        quad(m, [p + a - b, p + a + b, p + up + b, p + up - b], c);
        let end = p + b * s;
        m.tri(
            (end - a).to_array(),
            (end + a).to_array(),
            (end + up).to_array(),
            c,
        );
        rod(m, end + a, end + up, 0.043, 0.043, WOOD)
    }
    rod(m, p + up - b, p + up + b, 0.064, 0.064, WOOD)
}
fn flag(m: &mut Mesh, p: V, c: C) {
    rod(m, p, p + 3.7 * V::Y, 0.068, 0.047, WOOD);
    m.tri(
        (p + 3.67 * V::Y).to_array(),
        (p + V::new(1.52, 3.27, 0.2)).to_array(),
        (p + 2.83 * V::Y).to_array(),
        c,
    )
}
pub fn landscape() -> Mesh {
    let mut m = Mesh::default();
    let mut seed = 485u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    rect(
        &mut m,
        V::new(0., 0.49, 0.),
        160.,
        160.,
        [0.18, 0.37, 0.079],
    );
    for i in -18..18 {
        for j in -14..14 {
            let k = rand() * 0.03;
            rect(
                &mut m,
                V::new(i as f32 * 2., 0.5, j as f32 * 2.),
                2.,
                2.,
                [0.233 + k, 0.434 + k, 0.085 + k],
            )
        }
    }
    for i in -36..36 {
        let p = |x: f32| V::new(x, 0.515, -15. + (x * 0.24).sin() * 1.1);
        let a = p(i as f32);
        let b = p(i as f32 + 1.);
        for (w, y, col) in [(2.75, 0., [0.64, 0.5, 0.22]), (2.32, 0.017, [-1., 0., 0.])] {
            let z = V::Z * w;
            let d = V::Y * y;
            quad(&mut m, [a - z + d, a + z + d, b + z + d, b - z + d], col)
        }
    }
    for i in -5..=5 {
        block(
            &mut m,
            V::new(8., 0.54, -14. + i as f32 * 0.62),
            3.,
            0.17,
            0.59,
            WOOD,
        )
    }
    for i in 0..580 {
        let x = rand() * 68. - 34.;
        let z = rand() * 55. - 27.;
        if (x.abs() < 21. && z.abs() < 10.)
            || (z + 15.).abs() < 4.
            || (z < -8. && x.abs() < 6.)
            || (x - 8.).abs() < 2. && z < -10.
        {
            continue;
        }
        let p = V::new(x, 0.48, z);
        if i % 4 == 0 {
            m.ring(p.to_array(), 0.73, 0.42, rand() + 0.5, 6, STONE);
        } else {
            let h = 1.4 + rand() * 2.65;
            m.ring(p.to_array(), 0.17, 0.12, h * 0.67, 6, WOOD);
            let color = [0.05 + rand() * 0.17, 0.21 + rand() * 0.25, 0.062];
            m.ring(
                (p + V::Y * h * 0.28).to_array(),
                h * 0.37,
                h * 0.26,
                h * 0.41,
                8,
                color,
            );
            m.ring(
                (p + V::Y * h * 0.64).to_array(),
                h * 0.32,
                0.,
                h * 0.62,
                8,
                color,
            )
        }
    }
    for _ in 0..1300 {
        let x = rand() * 49. - 24.5;
        let z = rand() * 24. - 12.;
        if x.abs() < 13. && z.abs() < 9. || x < -13. && z.abs() < 8. || z < -9. && x.abs() < 4. {
            continue;
        }
        let p = V::new(x, 0.49, z);
        m.ring(
            p.to_array(),
            0.144,
            0.,
            0.18 + rand() * 0.21,
            4,
            [0.18, 0.31, 0.038],
        );
        if rand() < 0.19 {
            m.ring(
                (p + 0.2 * V::Y).to_array(),
                0.084,
                0.065,
                0.083,
                5,
                [1., 0.71, 0.14],
            )
        }
    }
    // A timber landing, a path to the warehouse door and two stone hearths.
    rect(
        &mut m,
        V::new(13.7, 0.541, 0.),
        1.62,
        1.92,
        [0.60, 0.371, 0.163],
    );
    rect(
        &mut m,
        V::new(8., 0.54, -10.57),
        2.8,
        2.91,
        [0.571, 0.353, 0.147],
    );
    for x in [-18.6, -14.35] {
        let p = V::new(x, 0.514, 7.88);
        for j in 0..9 {
            let a = std::f32::consts::TAU * j as f32 / 9.;
            m.ring(
                (p + V::new(a.cos(), 0., a.sin()) * 0.65).to_array(),
                0.234,
                0.175,
                0.195,
                6,
                STONE,
            );
        }
        m.ring(p.to_array(), 0.47, 0.07, 0.83, 7, [1., 0.52, 0.088]);
        m.ring(
            (p + V::Z * 0.23).to_array(),
            0.2,
            0.01,
            0.57,
            7,
            [0.98, 0.19, 0.023],
        );
    }
    for j in 0..29 {
        let x = j as f32 * 3. - 42.;
        m.ring(
            [x, 0.4, -31. + rand() * 3.],
            6.9,
            1.78,
            4.5 + rand() * 7.,
            9,
            [0.124, 0.266, 0.105],
        );
    }
    for i in 0..8 {
        let x = -18.7 + 3.4 * (i % 2) as f32;
        let z = -6.4 + 3.6 * (i / 2) as f32;
        let p = V::new(x, 0.51, z);
        roof(
            &mut m,
            p,
            2.89,
            2.65,
            1.92,
            if i % 3 == 0 {
                [0.84, 0.36, 0.132]
            } else {
                CANVAS
            },
        );
        m.tri(
            (p + V::new(-0.61, 0., 1.34)).to_array(),
            (p + V::new(0.61, 0., 1.34)).to_array(),
            (p + V::new(0., 1.42, 1.34)).to_array(),
            INK,
        )
    }
    flag(&mut m, V::new(-13.65, 0.52, -1.6), RED);
    let depot = V::new(16.75, 0.51, -0.65);
    block(&mut m, depot, 5., 2.94, 5.5, CANVAS);
    for i in -2..=2 {
        block(
            &mut m,
            depot + V::X * i as f32 * 1.24,
            0.17,
            2.95,
            5.69,
            WOOD,
        )
    }
    for i in 0..3 {
        block(
            &mut m,
            depot + V::Y * (i as f32 * 1.29 + 0.12),
            5.22,
            0.17,
            5.64,
            WOOD,
        )
    }
    block(
        &mut m,
        depot + V::X * (-2.65) + V::Z * 0.65,
        0.26,
        2.21,
        1.71,
        INK,
    );
    roof(
        &mut m,
        depot + 2.94 * V::Y,
        5.86,
        6.17,
        2.1,
        [0.738, 0.146, 0.029],
    );
    block(
        &mut m,
        depot + V::new(1.53, 2.17, -1.2),
        0.76,
        3.12,
        0.75,
        STONE,
    );
    for i in 0..7 {
        let p = V::new(
            14.4 + (i % 3) as f32 * 1.26,
            0.51,
            3.1 + (i / 3) as f32 * 1.05,
        );
        block(&mut m, p, 1.04, 0.93, 0.91, WOOD);
        block(
            &mut m,
            p + 0.92 * V::Y,
            1.13,
            0.137,
            0.95,
            [0.47, 0.24, 0.083],
        )
    }
    let well = V::new(0., 0.5, -11.13);
    m.ring(well.to_array(), 1.38, 1.32, 0.97, 14, STONE);
    m.ring(
        (well + 0.975 * V::Y).to_array(),
        1.,
        1.,
        0.012,
        14,
        [0.02, 0.24, 0.36],
    );
    for s in [-1., 1.] {
        block(&mut m, well + 1.05 * s * V::X, 0.21, 2.87, 0.21, WOOD);
        for j in 0..5 {
            block(
                &mut m,
                V::new(s * (1.46 + j as f32 * 0.92), 0.5, -9.34),
                0.9,
                1.38,
                0.64,
                STONE,
            )
        }
    }
    roof(
        &mut m,
        well + V::Y * 2.85,
        3.36,
        2.72,
        0.91,
        [0.064, 0.26, 0.257],
    );
    m
}
pub fn point(id: u8) -> V {
    let (x, z) = pos(id);
    V::new(x as f32, 0.55, z as f32)
}
pub fn roads(m: &mut Mesh, t: &Town, hidden: u128) {
    works(m, t, hidden);
    if !t.gate {
        block(m, V::new(0., 0.5, -9.34), 2.11, 1.55, 0.55, WOOD)
    }
    for s in [-1., 1.] {
        block(m, V::new(s * 1.15, 0.5, -9.34), 0.4, 2.1, 0.79, STONE)
    }
    for id in 0..CELLS {
        if !allowed(id) {
            continue;
        }
        let p = point(id);
        if let Some(r) = t.roads.get(&id) {
            if r.material == Surface::Dirt {
                rect(m, p, 2., 2., [0.74, 0.45, 0.202]);
                for s in [-1., 1.] {
                    rect(
                        m,
                        p + V::new(0., 0.009, s * 0.58),
                        1.97,
                        0.114,
                        [0.52, 0.296, 0.114],
                    )
                }
            } else {
                rect(m, p, 2., 2., INK);
                for a in 0..4 {
                    for b in 0..5 {
                        let v = 0.31 + ((id as i32 + a * 3 + b * 4) % 5) as f32 * 0.042;
                        rect(
                            m,
                            p + V::new(a as f32 * 0.5 - 0.75, 0.018, b as f32 * 0.4 - 0.8),
                            0.477,
                            0.375,
                            [v, v, v * 0.9],
                        )
                    }
                }
            }
            if r.closed {
                for a in [-1., 1.] {
                    rod(
                        m,
                        p + V::new(a, 0.24, 0.8),
                        p + V::new(-a, 0.24, -0.8),
                        0.137,
                        0.137,
                        RED,
                    )
                }
            } else if t.junction(id) {
                m.ring(
                    (p + 0.03 * V::Y).to_array(),
                    0.38,
                    0.34,
                    0.04,
                    8,
                    [0.94, 0.65, 0.12],
                )
            }
        } else {
            rect(m, p, 0.117, 0.117, [0.86, 0.896, 0.51]);
        }
    }
}
fn tint(k: Kind) -> C {
    match k {
        Kind::Home => [0.055, 0.68, 0.29],
        Kind::Market => [0.07, 0.47, 0.98],
        Kind::Farm => [0.98, 0.61, 0.06],
        Kind::Pave => STONE,
    }
}
pub fn highlight(m: &mut Mesh, g: &Game, t: &Town) {
    let guide = g.path();
    for id in 0..CELLS {
        if !allowed(id) {
            continue;
        }
        let p = point(id) + V::Y * 0.09;
        let mut color = None;
        if let Some(&k) = t.city.zones.get(&id) {
            if !t.city.sites.contains_key(&id) {
                rect(m, p, 1.84, 1.84, tint(k));
            }
            if matches!(g.tool, Action::Plan(_) | Action::Erase | Action::Inspect) {
                color = Some(tint(k))
            }
        }
        if matches!(id, CAMP | STORE | WELL) {
            color = Some([0.98, 0.77, 0.19]);
        }
        let selected = g
            .stroke
            .zip(g.hover)
            .is_some_and(|(a, b)| brush(a, b).any(|i| i == id));
        if selected || g.hover == Some(id) || guide.contains(&id) {
            color = Some(MINT);
            if let Action::Plan(k) = g.tool {
                let valid = !t.city.sites.contains_key(&id)
                    && !matches!(id, CAMP | STORE | WELL)
                    && if k == Kind::Pave {
                        t.roads
                            .get(&id)
                            .is_some_and(|r| r.material == Surface::Dirt)
                    } else {
                        !t.roads.contains_key(&id)
                    };
                if valid {
                    rect(m, p + V::Y * 0.02, 1.78, 1.78, tint(k));
                } else {
                    color = Some(RED)
                }
            } else if g.tool == Action::Erase {
                color = Some(RED)
            }
        }
        if let Some(c) = color {
            for s in [-1., 1.] {
                rect(m, p + V::new(0.91 * s, 0.05, 0.), 0.079, 1.9, c);
                rect(m, p + V::new(0., 0.05, 0.91 * s), 1.9, 0.079, c);
            }
        }
    }
}
pub fn people(m: &mut Mesh, t: &Town, progress: f32, moving: &[bool; 24], focus: Option<u8>) {
    for (i, &walking) in moving.iter().enumerate() {
        if t.city.families[i / 3].home.is_some() && focus != Some(i as u8 / 3) && i % 3 != 0 {
            continue;
        }
        if walking || i == 0 && t.scout.is_some() {
            continue;
        }
        let a = std::f32::consts::TAU * (i % 9) as f32 / 9.;
        let offset = resident_point(t, i);
        let start = V::new(
            -24. - (i / 3) as f32 * 0.97,
            0.53,
            8.57 + (i % 3) as f32 * 0.96,
        );
        let bend = V::new(offset.x, 0.53, start.z);
        let p = if progress < 0.56 {
            start.lerp(bend, progress / 0.56)
        } else {
            bend.lerp(offset, (progress - 0.56) / 0.44)
        };
        let angle = if progress < 0.56 {
            0.
        } else if progress < 1. {
            -std::f32::consts::FRAC_PI_2
        } else if i < 6 {
            0.
        } else {
            a + std::f32::consts::PI
        };
        let (s, c) = angle.sin_cos();
        let first = m.0.len();
        walker(
            m,
            if progress < 1. {
                progress * 10. + i as f32 * 0.2
            } else {
                0.25
            },
            i >= 15,
            t.seed.rotate_right(i as u32),
        );
        for v in &mut m.0[first..] {
            let (x, z) = (v[0], v[2]);
            v[0] = p.x + c * x - s * z;
            v[1] += p.y;
            v[2] = p.z + s * x + c * z;
        }
    }
}
pub fn resident_point(t: &Town, i: usize) -> V {
    if i == 0 {
        if let Some(id) = t.scout {
            return point(id);
        }
    }
    if let Some(id) = t.city.families[i / 3].home {
        let front = (point(t.city.sites[&id].door) - point(id)) * 0.5;
        point(id)
            + front * 1.04
            + V::Y * 0.03
            + V::new(front.z, 0., -front.x) * ((i % 3) as f32 * 0.61 - 0.61)
    } else {
        camp_point(i)
    }
}
fn camp_point(i: usize) -> V {
    let a = std::f32::consts::TAU * (i % 9) as f32 / 9.;
    if i < 6 {
        V::new(-13.61, 0.53, i as f32 * 1.95 - 6.5)
    } else {
        V::new(if i < 15 { -18.6 } else { -14.35 }, 0.53, 7.88)
            + V::new(a.cos(), 0., a.sin()) * 1.52
    }
}
pub fn cutaway(t: &Town, camera: Camera) -> u128 {
    if camera.pitch >= 0.3 {
        return 0;
    }
    t.city.sites.keys().fold(0, |mask, &id| {
        let offset = point(id) - camera.target;
        if offset.z > 0.
            && offset.z < camera.radius + 1.
            && (offset.x.abs() < 1.38 + 0.16 * offset.z)
        {
            mask | (1u128 << id)
        } else {
            mask
        }
    })
}
fn works(m: &mut Mesh, t: &Town, hidden: u128) {
    for (&id, s) in &t.city.sites {
        let p = point(id) + V::Y * 0.045;
        if hidden & (1u128 << id) != 0 {
            rect(m, p, 1.55, 1.21, STONE);
            continue;
        }
        if s.phase < 2 {
            rect(m, p, 1.85, 1.85, if s.phase == 0 { MINT } else { STONE });
            for x in [-0.78, 0.78] {
                for z in [-0.78, 0.78] {
                    block(
                        m,
                        p + V::new(x, 0., z),
                        0.12,
                        0.45 + s.phase as f32,
                        0.12,
                        WOOD,
                    )
                }
            }
            if s.stone {
                block(m, p, 0.68, 0.45, 0.53, STONE)
            }
            continue;
        }
        let first = m.0.len();
        match s.kind {
            Kind::Home => {
                block(m, p, 1.55, 2.14, 1.21, CANVAS);
                roof(
                    m,
                    p + V::Y * 2.14,
                    1.91,
                    1.52,
                    0.94,
                    [RED, [0.17, 0.32, 0.38], [0.44, 0.20, 0.06]][id as usize % 3],
                );
                block(m, p + V::new(-0.51, 2.19, -0.24), 0.28, 0.81, 0.29, STONE);
                for x in [-0.72, 0.72] {
                    block(m, p + V::new(x, 0., 0.61), 0.11, 2.15, 0.1, WOOD)
                }
                for x in [-0.72, 0., 0.72] {
                    block(m, p + V::new(x, 0., -0.61), 0.088, 2.14, 0.095, WOOD);
                }
                for y in [0.56, 1.42, 2.06] {
                    block(m, p + V::new(0., y, -0.63), 1.54, 0.08, 0.08, WOOD);
                }
                for x in [-0.35, 0.35] {
                    block(m, p + V::new(x, 0.75, -0.63), 0.45, 0.56, 0.08, INK);
                    for dx in [-0.09, 0.09] {
                        block(
                            m,
                            p + V::new(x + dx, 0.82, -0.68),
                            0.13,
                            0.41,
                            0.05,
                            [1., 0.57, 0.14],
                        )
                    }
                }
                block(m, p + V::new(0.29, 0., 0.61), 0.54, 1.22, 0.09, WOOD);
                block(m, p + V::new(-0.33, 0.63, 0.61), 0.43, 0.56, 0.08, INK);
                for x in [-0.42, -0.24] {
                    block(
                        m,
                        p + V::new(x, 0.71, 0.66),
                        0.125,
                        0.39,
                        0.04,
                        [1., 0.58, 0.1],
                    )
                }
            }
            Kind::Farm => {
                rect(m, p, 1.9, 1.9, WOOD);
                for i in 0..6 {
                    for j in 0..12 {
                        let q = p + V::new(i as f32 * 0.31 - 0.78, 0., j as f32 * 0.14 - 0.78);
                        block(m, q, 0.12, 0.48, 0.1, [0.37, 0.52, 0.07]);
                        block(
                            m,
                            q + V::Y * 0.45,
                            0.14,
                            0.12 + 0.05 * ((i + j) % 3) as f32,
                            0.11,
                            [1., 0.66, 0.12],
                        )
                    }
                }
            }
            Kind::Market => {
                for x in [-0.79, 0.79] {
                    for z in [-0.55, 0.55] {
                        block(m, p + V::new(x, 0., z), 0.11, 1.7, 0.11, WOOD)
                    }
                }
                for j in 0..7 {
                    let q = p + V::X * (j as f32 - 3.) * 0.27;
                    let color = if j % 2 == 0 { RED } else { CANVAS };
                    block(m, q + V::Y * 1.73, 0.27, 0.12, 1.62, color);
                    block(m, q + V::new(0., 1.53, 0.79), 0.27, 0.25, 0.09, color);
                    block(
                        m,
                        q + V::new(0., 0.71, 0.41),
                        0.19,
                        0.18,
                        0.19,
                        if j < 4 { RED } else { MINT },
                    )
                }
                block(m, p + V::Z * 0.4, 1.78, 0.72, 0.57, WOOD);
            }
            Kind::Pave => {}
        }
        let front = (point(s.door) - point(id)) * 0.5;
        for v in &mut m.0[first..] {
            let x = v[0] - p.x;
            let z = v[2] - p.z;
            v[0] = p.x + x * front.z + z * front.x;
            v[2] = p.z + z * front.z - x * front.x;
        }
    }
}
pub fn moving(m: &mut Mesh, g: &Game) {
    let t = &g.town;
    let time = t.tick as f32 + g.clock;
    for (i, r) in g.routes.iter().enumerate() {
        if let Some((a, b)) = r {
            let pos = a.lerp(*b, g.clock);
            let delta = *b - *a;
            let (s, c) = delta.z.atan2(delta.x).sin_cos();
            let first = m.0.len();
            walker(
                m,
                if delta.length_squared() > 0.001 {
                    time * 1.6 + i as f32 * 0.13
                } else {
                    0.25
                },
                i >= 15,
                t.seed.rotate_right(i as u32),
            );
            for v in &mut m.0[first..] {
                let (x, z) = (v[0], v[2]);
                v[0] = pos.x + c * x - s * z;
                v[1] += pos.y;
                v[2] = pos.z + s * x + c * z;
            }
            if i == 0 && t.scout.is_some() {
                flag(m, pos, MINT)
            }
        }
    }
    if let Some(d) = &t.city.shipment {
        let p = point(g.old_cart.unwrap_or(d.tile)).lerp(point(d.tile), g.clock) + V::Y * 0.29;
        block(m, p, 1.13, 0.45, 0.78, WOOD);
        for s in [-1., 1.] {
            block(m, p + V::Z * 0.45 * s, 0.46, 0.46, 0.1, INK)
        }
        if d.loaded {
            block(m, p + V::Y * 0.43, 0.93, 0.27, 0.63, CANVAS)
        }
        if d.blocked {
            flag(m, p, RED)
        }
    }
}

// Route sampling is visual only. Keep each segment continuous between fixed ticks.
pub fn trips(g: &mut Game) {
    let t = &g.town;
    for (i, route) in g.routes.iter_mut().enumerate() {
        let home = resident_point(t, i);
        let old = route.map(|(_, b)| b);
        if i == 0 && t.scout.is_some() {
            *route = Some((old.unwrap_or(home), home));
            continue;
        }
        let f = i / 3;
        let job = t.city.sites.values().find(|s| s.worker == Some(i as u8));
        let shop = if i % 3 == 2 {
            t.city.site(Kind::Market)
        } else {
            None
        };
        let Some(site) = job.or(shop) else {
            *route = None;
            continue;
        };
        let origin = t.city.entrance(f as u8);
        let Some(path) = t.path(origin, site.door) else {
            *route = None;
            continue;
        };
        let mut points = vec![home];
        let lane = V::Z * (0.2 + (i % 3) as f32 * 0.2);
        for tile in path {
            let next = point(tile) + lane;
            let last = *points.last().unwrap();
            let steps = (last.distance(next) / 2.).ceil().max(1.) as usize;
            for j in 1..=steps {
                points.push(last.lerp(next, j as f32 / steps as f32))
            }
        }
        let len = points.len() - 1;
        let start = if job.is_some() { 0 } else { 8 + f * 6 };
        let end = if job.is_some() { 55 } else { start + len + 3 };
        let hour = t.tick as usize % 120;
        let n = hour
            .saturating_sub(start)
            .min(len)
            .min((end + len).saturating_sub(hour));
        let dest = points[n];
        let prior = old.unwrap_or(home);
        *route = if n == 0 && prior == home {
            None
        } else if prior.distance(dest) > 2.5 {
            Some((prior, prior + (dest - prior).normalize() * 2.))
        } else {
            Some((prior, dest))
        };
    }
}
