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
            let q = point(r.at);
            for i in -2i32..=2 {
                let h = 2.65 - i.abs() as f32 * 0.56;
                let base = q + V::new(i as f32 * 0.65, 0., -0.62);
                block(m, base, 0.72, h, 1.55, STONE);
                block(m, base + V::Y * h, 0.74, 0.15, 1.57, LICHEN);
            }
            block(m, q + V::Z * 0.18, 1.26, 1.44, 0.11, [0.045, 0.036, 0.052]);
            block(m, q + V::Z * 0.18, 0.76, 1.73, 0.11, [0.045, 0.036, 0.052]);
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
            let q = point(r.at) + V::Z * if r.cave() { 0.82 } else { 0. };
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
