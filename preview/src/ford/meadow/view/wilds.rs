use super::*;
const STONE: Color = [0.36, 0.34, 0.32];
const LICHEN: Color = [0.28, 0.39, 0.09];
const AMBER: Color = [1.0, 0.54, 0.03];
pub(super) fn draw(g: &Meadow, m: &mut Mesh) {
    if g.layer != 0 {
        return;
    }
    for r in &g.city.world.wilds.ruins {
        let s = r.former.map_or(1, |k| k.size() as i32 / 2);
        let x = i32::from(r.at % SIDE);
        let z = i32::from(r.at / SIDE);
        if r.cave() && g.city.ruins_clear(r.at) {
            cave(m, point(r.at), u32::from(r.at), r.found.is_some());
            continue;
        } else {
            for i in -s..=s {
                for j in -s..=s {
                    if i.abs().max(j.abs()) != s {
                        continue;
                    }
                    let Some(id) = tile(x + i, z + j) else {
                        continue;
                    };
                    if !g.city.ruins_clear(id) {
                        continue;
                    }
                    let q = point(id) - V::Y * 0.06;
                    if id == r.gate || (r.former.is_none() && j == s && i == 0) {
                        let side = if i == 0 { V::X } else { V::Z };
                        for d in [-0.64, 0.64] {
                            block(m, q + side * d, 0.4, 1.45, 0.4, STONE);
                        }
                        block(
                            m,
                            q + V::Y * 1.4,
                            0.46 + side.x * 1.46,
                            0.39,
                            0.46 + side.z * 1.46,
                            STONE,
                        );
                        block(m, q + V::Y * 1.36, 0.53, 0.47, 0.53, LICHEN);
                    } else if i.abs() == s && j.abs() == s {
                        let h = 0.55 + noise(u32::from(id)) * 1.3;
                        block(m, q, 1.23, h, 1.23, STONE);
                        block(m, q + V::Y * h, 1.33, 0.14, 1.33, LICHEN);
                        block(
                            m,
                            q + V::Y * (h + 0.12) + V::X * 0.32,
                            0.45,
                            0.36,
                            0.46,
                            STONE,
                        );
                    } else {
                        let a = if i.abs() == s { V::Z } else { V::X };
                        for k in -1..=1 {
                            let h = 0.22 + noise(u32::from(id) * 3 + (k + 1) as u32) * 0.58;
                            block(m, q + a * (k as f32 * 0.64), 0.62, h, 0.62, STONE);
                        }
                    }
                }
            }
        }
        if g.city.ruins_clear(r.at) {
            let q = point(r.at);
            block(m, q, 0.81, 0.28, 0.81, SLATE);
            block(m, q + V::Y * 0.28, 0.95, 0.12, 0.95, STONE);
            if r.found.is_none() && r.job == QuestKind::Relic {
                block(m, q + V::Y * 0.4, 0.57, 0.28, 0.39, WOOD);
                for d in [-0.18, 0.18] {
                    block(m, q + V::Y * 0.39 + V::X * d, 0.07, 0.32, 0.42, AMBER);
                }
            }
        }
    }
}
pub(super) fn actors(g: &Meadow, m: &mut Mesh) {
    if g.layer != 0 {
        return;
    }
    let w = &g.city.world.wilds;
    let phase = (g.city.world.ticks % 120) as f32 * std::f32::consts::TAU / 120.;
    if g.city.threats_enabled() {
        for a in &w.migrants {
            if g.city.ruins_clear(a.at) {
                creature(m, point(a.at), phase, Id::from(a.species));
            }
        }
    }
    if let Some(b) = &w.board.active {
        let a = b.position;
        let next = if b.returning {
            a.saturating_sub(1)
        } else {
            (a + 1).min(b.route.len() - 1)
        };
        let fraction = if g.city.passable_trail(&b.route) {
            ((g.city.world.ticks % 8) as f32 + g.clock) / 8.
        } else {
            0.
        };
        // Stand in front of the ruin plinth on the final approach.
        let waypoint =
            |i: usize| point(b.route[i]) + V::Z * if b.route[i] == b.site { 1.85 } else { 0. };
        let p = waypoint(a).lerp(waypoint(next), fraction);
        for dx in [-0.31, 0.31] {
            let q = p + V::X * dx;
            block(m, q, 0.26, 0.48, 0.24, [0.05, 0.38, 0.36]);
            block(m, q + V::Y * 0.48, 0.2, 0.2, 0.2, PLASTER);
            roof(m, q + V::Y * 0.68, 0.36, 0.36, 0.18, SLATE);
            block(m, q + V::new(0., 0.13, 0.16), 0.27, 0.32, 0.07, AMBER);
        }
    }
    if g.city.threats_enabled() {
        let board = &w.board;
        if let Some((at, n)) = board
            .active
            .as_ref()
            .map(|b| (b.site, b.pack))
            .or(board.den)
        {
            if g.city.ruins_clear(at) {
                for i in 0..n {
                    let t = phase + std::f32::consts::TAU * f32::from(i) / f32::from(n);
                    creature(
                        m,
                        point(at) + V::new(t.sin() * 1.3, 0., 1.1 + t.cos() * 0.8),
                        t,
                        at % 3,
                    );
                }
            }
        }
    }
    for r in &w.ruins {
        if r.returned.is_some() {
            continue;
        }
        if g.city.threats_enabled() && r.found.is_none() && g.city.ruins_clear(r.at) {
            for n in 0..r.beasts {
                let phase = phase + std::f32::consts::TAU * f32::from(n) / f32::from(r.beasts);

                let q = point(r.at)
                    + V::new(
                        phase.sin() * 1.18,
                        0.02,
                        if r.cave() {
                            1.22 + phase.cos() * 0.7
                        } else {
                            phase.cos() * 1.18
                        },
                    );
                creature(m, q, phase, r.at % 3);
            }
        }
        if let Some(k) = r.company {
            let t = &w.teams[k as usize];
            let a = t.progress;
            let b = if t.retreat || r.found.is_some() || r.mission.carrying {
                a.saturating_sub(1)
            } else {
                (a + 1).min(t.route.len() - 1)
            };
            let escort = r.job == QuestKind::Escort && r.found.is_some();
            let period = if escort { 16 } else { 8 };
            let p = point(t.route[a]).lerp(
                point(t.route[b]),
                ((g.city.world.ticks % period) as f32 + g.clock) / period as f32,
            );
            if escort {
                block(m, p, 0.23, 0.47, 0.21, AMBER);
                block(m, p + V::Y * 0.47, 0.18, 0.17, 0.18, PLASTER);
                block(m, p + V::new(0., 0.16, 0.16), 0.26, 0.22, 0.12, WOOD);
            }
            if r.mission.carrying {
                block(m, p + V::Y * 0.31, 0.48, 0.07, 0.94, WOOD);
                block(m, p + V::Y * 0.38, 0.28, 0.16, 0.7, PLASTER);
                block(m, p + V::Y * 0.54, 0.1, 0.02, 0.3, BRICK);
            }
            for d in [-0.31, 0.31] {
                let q = p + V::X * d;
                block(m, q, 0.21, 0.46, 0.2, [SLATE, BRICK, LICHEN][k as usize]);
                block(m, q + V::Y * 0.46, 0.19, 0.18, 0.18, PLASTER);
                roof(m, q + V::Y * 0.64, 0.31, 0.31, 0.21, WOOD);
                block(m, q + V::X * 0.18, 0.04, 0.68, 0.04, WOOD);
                block(m, q + V::X * 0.18 + V::Y * 0.64, 0.1, 0.14, 0.1, AMBER);
            }
        }
    }
}

fn creature(m: &mut Mesh, q: V, phase: f32, species: Id) {
    let c = [SLATE, BRICK, WOOD][species as usize];
    block(m, q + V::Y * 0.22, 0.58, 0.37, 0.86, c);
    block(m, q + V::Y * 0.45 + V::Z * 0.35, 0.41, 0.33, 0.4, c);
    for d in [-1., 1.] {
        block(m, q + V::new(d * 0.13, 0.62, 0.56), 0.08, 0.06, 0.05, AMBER);
        block(m, q + V::new(d * 0.15, 0.75, 0.33), 0.11, 0.18, 0.12, c);
        for a in [-0.3, 0.3] {
            block(m, q + V::new(d * 0.2, 0., a), 0.14, 0.28, 0.16, c);
        }
        if species == 1 {
            block(
                m,
                q + V::new(d * 0.47, 0.42 + phase.sin() * 0.12, 0.),
                0.53,
                0.1,
                0.51,
                BRICK,
            );
        }
    }
}

// Build an actual arch with a recessed tunnel. The sloping apron lets a camera
// high above the valley see into the cave without a flat black facade.
fn cave(m: &mut Mesh, q: V, seed: u32, explored: bool) {
    let rim = [
        (-0.69, 0.),
        (-0.70, 0.62),
        (-0.55, 1.22),
        (-0.24, 1.53),
        (0.16, 1.62),
        (0.58, 1.17),
        (0.71, 0.57),
        (0.69, 0.),
    ];
    let opening = rim.map(|(x, y)| q + V::new(x, y, 0.58 - y * 0.38));
    let inner = opening.map(|p| q + (p - q) * 0.76 - V::Z * 0.73);
    for i in 0..7 {
        let a = opening[i];
        let b = opening[i + 1];
        let col = STONE.map(|v| v * (0.33 + 0.26 * noise(seed + i as u32)));
        quad(m, [a, b, inner[i + 1], inner[i]], col);
        m.tri(
            inner[i].to_array(),
            inner[i + 1].to_array(),
            (q - V::Z * 0.38).to_array(),
            [0.018, 0.011, 0.027],
        );
    }
    let mut crag = |base: V, r: f32, h: f32, i: u32| {
        let n = noise(seed + i);
        let shade = STONE.map(|v| v * (0.55 + n * 0.63));
        let waist = base + V::new((n - 0.5) * 0.23, h * 0.72, -0.08);
        let cap = base + V::new((n - 0.5) * 0.27, h, -0.15);
        let contour = |j: usize| {
            let t = j as f32 * std::f32::consts::TAU / 7.;
            let edge = (t.cos() * V::X + t.sin() * V::Z)
                * r
                * (0.86 + noise(seed + i * 7 + j as u32) * 0.25);
            [base + edge, waist + edge * 0.79, cap + edge * 0.51]
        };
        for j in 0..7 {
            let [a, b, c] = contour(j);
            let [d, e, f] = contour((j + 1) % 7);
            quad(m, [a, b, e, d], shade);
            quad(m, [b, c, f, e], shade.map(|v| v * 1.14));
            m.tri(
                c.to_array(),
                (cap + V::Y * 0.08).to_array(),
                f.to_array(),
                if n > 0.35 { LICHEN } else { shade },
            );
        }
    };
    for (i, (x, y, z, r, h)) in [
        (0., -0.09, -0.96, 0.88, 2.29),
        (-0.44, 1.29, -0.09, 0.58, 1.29),
        (0.36, 1.47, -0.11, 0.54, 0.81),
        (-1.04, -0.08, -0.17, 0.74, 2.04),
        (1.04, -0.1, -0.2, 0.68, 1.91),
        (-1., -0.08, 0.45, 0.39, 1.11),
        (1., -0.07, 0.49, 0.4, 0.88),
        (1.43, -0.07, 0.32, 0.38, 0.69),
        (-1.38, -0.06, 0.36, 0.39, 0.53),
    ]
    .into_iter()
    .enumerate()
    {
        crag(q + V::new(x, y, z), r, h, i as u32);
    }
    for j in 0..14 {
        let side = if j % 2 == 0 { 1. } else { -1. };
        let p = q + V::new(
            side * (0.52 + noise(seed + j) * 0.88),
            -0.04,
            0.68 + noise(seed + j + 57) * 0.63,
        );
        crag(
            p,
            0.09 + 0.13 * noise(seed + j + 90),
            0.09 + 0.18 * noise(seed + j + 170),
            j + 9,
        );
    }
    for j in 0..6 {
        let p = q + V::new(
            (noise(seed + j) - 0.5) * 0.27,
            0.012 + j as f32 * 0.002,
            -0.26 + j as f32 * 0.28,
        );
        m.ring(p.to_array(), 0.41, 0., 0.02, 7, [0.44, 0.29, 0.16]);
    }
    for (i, x) in [-1.25, 1.22].into_iter().enumerate() {
        canopy::flowers(m, q + V::new(x, 0., 0.87), seed + i as u32);
        let t = q + V::new(x * 0.56, 0., 0.84);
        block(m, t, 0.07, 0.67, 0.07, WOOD);
        m.ring((t + V::Y * 0.57).to_array(), 0.05, 0.13, 0.11, 6, SLATE);
        m.ring(
            (t + V::Y * 0.68).to_array(),
            0.11,
            0.,
            0.26,
            6,
            if explored { [0.07, 0.93, 0.85] } else { AMBER },
        );
    }
    if explored {
        institutions::landmarks::flag(m, q + V::new(-0.43, 2.49, -0.21), [0.02, 0.67, 0.56]);
    }
}
#[test]
fn drake_cave_has_a_recessed_floor_and_survey_marker() {
    let mut unseen = Mesh::default();
    let mut explored = Mesh::default();
    cave(&mut unseen, V::ZERO, 21, false);
    cave(&mut explored, V::ZERO, 21, true);
    assert!(explored.0.len() > unseen.0.len());
    assert!(unseen.0.iter().any(|p| p[2] < 0. && p[3] == 0.018));
    assert!(explored.0.iter().flatten().all(|x| x.is_finite()));
}
