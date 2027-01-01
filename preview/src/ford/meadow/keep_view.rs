//! Fortifications sit on the same two-unit grid as the ordinary road mesh.
use super::super::valley::{block, quad, rect, roof};
use super::*;
use crate::actors::rod;
use CastleAction::*;

type C = [f32; 3];
const WALL: C = [0.57, 0.51, 0.40];
const TRIM: C = [0.84, 0.76, 0.57];
const BASE: C = [0.32, 0.30, 0.29];
const BLUE: C = [0.044, 0.115, 0.225];
const VERMILION: C = [0.79, 0.055, 0.035];
const WOOD: C = [0.22, 0.099, 0.039];
const DARK: C = [0.037, 0.026, 0.036];
const GOLD: C = [1., 0.61, 0.083];
const JADE: C = [0.036, 0.61, 0.39];
const GLOW: C = [19., 1., 0.];
const GLASS: C = [0.035, 0.12, 0.145];
const SAPPHIRE: C = [18., 1.16, 1.];
const PATINA: C = [18., 1.08, 2.];
const SKY: C = [0.055, 0.78, 1.];

fn lantern(m: &mut Mesh, p: V, r: f32, top: f32, h: f32) {
    let start = m.0.len();
    m.ring(p.to_array(), r, top, h, 8, GOLD);
    for v in &mut m.0[start..] {
        v[3..].copy_from_slice(&GLOW);
    }
}
fn flag(m: &mut Mesh, p: V, tint: C) {
    block(m, p, 0.052, 1.06, 0.052, WOOD);
    let q = p + V::Y * 0.97;
    m.ring(q.to_array(), 0.078, 0.038, 0.15, 6, GOLD);
    let edge = |i: usize, t: f32| {
        let x = i as f32 / 8.;
        let y = 0.035 * (x * 6.).sin() - 0.05 * x - t * (0.365 - 0.278 * x);
        q + V::new(0.79 * x, y - 0.049, 0.092 * (x * 7.).sin())
    };
    for i in 0..8 {
        for (u, v, c) in [
            (0., 0.11, GOLD),
            (0.11, 0.89, if i == 1 { GOLD } else { tint }),
            (0.89, 1., GOLD),
        ] {
            quad(
                m,
                [edge(i, u), edge(i + 1, u), edge(i + 1, v), edge(i, v)],
                c,
            )
        }
    }
}

fn spin(m: &mut Mesh, p: V, start: usize) {
    for v in &mut m.0[start..] {
        let x = v[0] - p.x;
        v[0] = p.x + v[2] - p.z;
        v[2] = p.z - x;
    }
}

const COPPER: C = [0.047, 0.31, 0.235];
const TILE: C = [0.56, 0.112, 0.043];
const VIOLET: C = [0.20, 0.062, 0.34];
fn roofing(kind: Option<CastleKind>) -> C {
    match kind {
        Some(CastleKind::Keep) => TILE,
        Some(CastleKind::Refuge) => PATINA,
        Some(CastleKind::Citadel) => SAPPHIRE,
        None => BLUE,
    }
}

// Use constant roof pigments on every facet. The generic ring helper
// assigns cylindrical texture coordinates instead.
fn spire(m: &mut Mesh, p: V, r: f32, h: f32, c: C) {
    let phases = [
        (0., 1.),
        (0.13, 0.772),
        (0.42, 0.535),
        (0.52, 0.51),
        (0.55, 0.586),
        (0.74, 0.287),
        (0.94, 0.078),
        (1., 0.024),
    ];
    let side = |i: usize| {
        let (s, t) = (std::f32::consts::TAU * i as f32 / 12.).sin_cos();
        V::new(s, 0., t)
    };
    for i in 0..12 {
        let at =
            |index: usize, j: usize| p + side(index) * phases[j].1 * r + V::Y * (h * phases[j].0);
        for j in 0..phases.len() - 1 {
            let tone = match j {
                3 | 6 => GOLD,
                _ => c,
            };
            quad(
                m,
                [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)],
                tone,
            );
        }
    }
    m.ring(p.to_array(), r, r * 0.979, 0.036, 12, GOLD);
    m.ring((p + V::Y * h).to_array(), 0.075, 0.092, 0.109, 8, GOLD);
    m.ring(
        (p + V::Y * (h + 0.109)).to_array(),
        0.092,
        0.,
        0.204,
        8,
        GOLD,
    );
}

// Recessed pointed arches with a raised keystone and a narrow central mullion.
fn lancet(m: &mut Mesh, q: V, w: f32, h: f32) {
    for (inset, z, c) in [(1., 0., TRIM), (0.81, 0.009, DARK), (0.63, 0.017, GLASS)] {
        let origin = q + V::new(0., h * 0.48 * (1. - inset), z);
        let x = V::X * (w * inset * 0.5);
        let y = V::Y * h * inset;
        let a = origin + x + y * 0.78;
        let b = origin - x + y * 0.78;
        quad(m, [origin - x, origin + x, a, b], c);
        m.tri(a.to_array(), (origin + y).to_array(), b.to_array(), c);
    }
    block(
        m,
        q + V::new(0., h * 0.1, 0.023),
        w * 0.072,
        h * 0.68,
        0.018,
        BASE,
    );
    block(m, q + V::Z * 0.014, w * 1.17, h * 0.081, 0.073, TRIM);
}
fn banner(m: &mut Mesh, q: V, c: C) {
    for (scale, z, tint) in [(1., 0., GOLD), (0.89, 0.007, c)] {
        let a = q + V::Z * z;
        let x = V::X * 0.212 * scale;
        let b = a - V::Y * (0.794 * scale);
        quad(m, [a - x, a + x, b + x, b - x], tint);
        m.tri(
            (b - x).to_array(),
            (b + x).to_array(),
            (b - V::Y * 0.238).to_array(),
            tint,
        );
    }
    let a = q + V::new(0., -0.382, 0.021);
    for sign in [-1., 1.] {
        m.tri(
            (a - V::Y * 0.226).to_array(),
            (a + V::X * (sign * 0.137)).to_array(),
            (a + V::Y * 0.226).to_array(),
            GOLD,
        );
    }
    block(m, q, 0.542, 0.052, 0.056, WOOD);
}
// A tall rear hall gives the larger castles their own skyline. Keep the
// stair and the open gallery above it unobstructed on the cutaway level.
fn crown_hall(m: &mut Mesh, p: V, kind: CastleKind) {
    let refuge = kind == CastleKind::Refuge;
    let h = if refuge { 1.78 } else { 2.72 };
    let top = p + V::Y * h;
    let clay = roofing(Some(kind));
    block(m, p, 1.56, h, 1.56, WALL);
    block(m, top - V::Y * 0.19, 1.746, 0.13, 1.746, TRIM);
    block(m, top - V::Y * 0.06, 1.82, 0.062, 1.82, GOLD);
    for i in 0..4 {
        let start = m.0.len();
        for x in [-0.344, 0., 0.344] {
            lancet(m, top + V::new(x, -1.16, 0.791), 0.283, 0.922);
        }
        if !refuge {
            banner(m, top + V::new(0., -1.308, 0.79), VIOLET);
        }
        let turret = top + V::new(0.709, -0.73, 0.709);
        m.ring(turret.to_array(), 0.069, 0.225, 0.398, 8, BASE);
        m.ring(
            (turret + V::Y * 0.398).to_array(),
            0.226,
            0.223,
            0.517,
            8,
            TRIM,
        );
        spire(m, turret + V::Y * 0.915, 0.273, 0.88, clay);
        for _ in 0..i {
            spin(m, p, start)
        }
    }
    if refuge {
        for (y, r, t, dy) in [
            (0., 0.912, 0.937, 0.223),
            (0.223, 0.937, 0.807, 0.329),
            (0.552, 0.807, 0.523, 0.274),
            (0.826, 0.523, 0.239, 0.137),
        ] {
            m.ring((top + V::Y * y).to_array(), r, t, dy, 16, COPPER);
        }
        lantern(m, top + V::Y * 0.96, 0.262, 0.161, 0.35);
        spire(m, top + V::Y * 1.31, 0.33, 0.64, clay);
        flag(m, top + V::Y * 2., JADE)
    } else {
        spire(m, top, 0.99, 2.71, clay);
        flag(m, top + V::Y * 2.72, VIOLET);
    }
}

// The watch keep has a square lookout with an open parapet.
fn lookout(m: &mut Mesh, p: V, central: bool) {
    let h = if central { 4.55 } else { 3.13 };
    block(m, p, 1.68, h, 1.68, WALL);
    for (y, w, d, c) in [
        (0., 1.87, 0.32, BASE),
        (1.39, 1.77, 0.13, TRIM),
        (h - 0.32, 1.81, 0.17, BASE),
        (h - 0.15, 1.98, 0.16, TRIM),
        (h + 0.01, 1.83, 0.06, WOOD),
    ] {
        block(m, p + V::Y * y, w, d, w, c)
    }
    for turn in 0..4 {
        let start = m.0.len();
        for x in [-0.39, 0.39] {
            lancet(m, p + V::new(x, h - 1.28, 0.847), 0.25, 0.766);
        }
        block(m, p + V::new(0., h + 0.06, 0.84), 1.94, 0.13, 0.25, WALL);
        for x in [-0.82, -0.28, 0.28] {
            block(m, p + V::new(x, h + 0.19, 0.84), 0.29, 0.36, 0.28, TRIM)
        }
        banner(m, p + V::new(0., h - 0.515, 0.857), VERMILION);
        for _ in 0..turn {
            spin(m, p, start)
        }
    }
    if central {
        block(m, p + V::Y * (h + 0.07), 1., 0.69, 1., BASE);
        spire(m, p + V::Y * (h + 0.76), 0.788, 1.78, SAPPHIRE);
        flag(m, p + V::Y * (h + 2.54), VERMILION);
    } else {
        flag(m, p + V::Y * (h + 0.08), VERMILION);
    }
}
fn tower(m: &mut Mesh, p: V, kind: Option<CastleKind>, central: bool) {
    if kind == Some(CastleKind::Keep) {
        lookout(m, p, central);
        return;
    }
    let roof_color = roofing(kind);
    for (y, r, t, h, color) in [
        (0., 0.99, 0.84, 0.54, BASE),
        (0.54, 0.84, 0.83, 1.86, WALL),
        (1.28, 0.87, 0.87, 0.09, TRIM),
        (2.4, 0.84, 1., 0.25, BASE),
        (2.65, 1., 1., 0.29, TRIM),
        (2.94, 0.84, 0.84, 0.53, WALL),
        (3.44, 1.07, 0.97, 0.13, DARK),
        (
            3.57,
            1.,
            0.48,
            0.56,
            if kind == Some(CastleKind::Refuge) {
                COPPER
            } else {
                BLUE
            },
        ),
    ] {
        m.ring((p + V::Y * y).to_array(), r, t, h, 12, color);
    }
    for turn in 0..4 {
        let start = m.0.len();
        block(m, p + V::new(0., 1.67, 0.83), 0.11, 0.48, 0.035, DARK);
        for x in [-0.28, 0.28] {
            lancet(m, p + V::new(x, 2.954, 0.816), 0.214, 0.464);
            block(m, p + V::new(x, 2.35, 0.82), 0.17, 0.31, 0.18, WALL);
        }
        if let Some(k) = kind {
            banner(
                m,
                p + V::new(0., 2.365, 0.876),
                if k == CastleKind::Citadel {
                    VIOLET
                } else {
                    JADE
                },
            );
        }
        // Rotate each successive facade into place.
        for _ in 0..turn {
            spin(m, p, start);
        }
    }
    let (finial, banner) = match kind {
        Some(CastleKind::Refuge) => {
            // Open bell lantern over the covered wards.
            for x in [-0.32, 0.32] {
                for z in [-0.32, 0.32] {
                    block(m, p + V::new(x, 4.12, z), 0.09, 0.67, 0.09, TRIM);
                }
            }
            m.ring((p + V::Y * 4.26).to_array(), 0.24, 0.082, 0.52, 10, GOLD);
            spire(m, p + V::Y * 4.78, 0.704, 0.93, PATINA);
            (5.71, JADE)
        }
        Some(CastleKind::Citadel) => {
            m.ring((p + V::Y * 4.13).to_array(), 0.5, 0.45, 0.41, 10, TRIM);
            m.ring((p + V::Y * 4.54).to_array(), 0.69, 0.62, 0.09, 12, GOLD);
            spire(m, p + V::Y * 4.63, 0.797, 1.98, roof_color);
            (6.61, VIOLET)
        }
        _ => {
            m.ring((p + V::Y * 4.13).to_array(), 0.55, 0.064, 0.84, 12, BLUE);
            (4.97, VERMILION)
        }
    };
    m.ring((p + V::Y * finial).to_array(), 0.09, 0.06, 0.1, 8, GOLD);
    flag(m, p + V::Y * finial, banner);
}

fn wall(m: &mut Mesh, p: V, vertical: bool) {
    let start = m.0.len();
    for (y, d, h, c) in [
        (0., 1., 0.26, BASE),
        (0.26, 0.82, 1.26, WALL),
        (1.52, 0.98, 0.17, TRIM),
        (1.69, 0.78, 0.045, WOOD),
    ] {
        block(m, p + V::Y * y, 2., h, d, c)
    }
    for z in [-1., 1.] {
        block(m, p + V::Z * z * 0.405, 0.26, 1.53, 0.14, BASE);
        block(m, p + V::new(0., 1.69, z * 0.397), 2., 0.13, 0.18, WALL);
        for i in -1..=1 {
            block(
                m,
                p + V::new(i as f32 * 0.667, 1.82, z * 0.395),
                0.35,
                0.27,
                0.2,
                TRIM,
            );
        }
        for x in [-0.53, 0.53] {
            block(m, p + V::new(x, 0.86, z * 0.411), 0.085, 0.39, 0.025, DARK);
        }
    }
    if vertical {
        spin(m, p, start)
    }
}

fn gate(m: &mut Mesh, p: V, vertical: bool, closed: bool, kind: Option<CastleKind>) {
    let start = m.0.len();
    for x in [-0.78, 0.78] {
        block(m, p + V::X * x, 0.45, 2.34, 1.54, WALL);
        for (y, c) in [(0., BASE), (1.35, TRIM), (2.14, TRIM)] {
            block(m, p + V::new(x, y, 0.), 0.52, 0.17, 1.62, c);
        }
        for z in [-0.8, 0.8] {
            block(m, p + V::new(x, 0.92, z), 0.17, 0.27, 0.17, GLOW);
            block(m, p + V::new(x, 1.78, z), 0.097, 0.26, 0.03, DARK);
        }
    }
    let y = if closed { 0.04 } else { 1.15 };
    for i in -3..=3 {
        block(
            m,
            p + V::new(i as f32 * 0.16, y, 0.),
            0.075,
            1.43,
            0.12,
            DARK,
        );
    }
    for h in [0.22, 1.07] {
        block(m, p + V::Y * (y + h), 1.15, 0.1, 0.15, WOOD);
    }
    block(m, p + V::Y * 1.42, 1.15, 0.8, 1.4, WALL);
    block(m, p + V::Y * 2.22, 2., 0.16, 1.55, TRIM);
    for z in [-0.738, 0.738] {
        block(
            m,
            p + V::new(0., 1.53, z),
            0.46,
            0.69,
            0.06,
            if closed {
                VERMILION
            } else {
                match kind {
                    Some(CastleKind::Keep) => TILE,
                    Some(CastleKind::Citadel) => VIOLET,
                    _ => JADE,
                }
            },
        );
        block(m, p + V::new(0., 1.68, z), 0.11, 0.31, 0.085, GOLD);
    }
    roof(m, p + V::Y * 2.38, 2.23, 1.76, 0.87, roofing(kind));
    if kind == Some(CastleKind::Refuge) {
        for z in [-0.79, 0.79] {
            block(m, p + V::new(0., 1.78, z), 0.32, 0.1, 0.04, GOLD);
        }
    }
    if !vertical {
        spin(m, p, start)
    }
}

fn room(m: &mut Mesh, p: V, kind: CastleAction, stacked: bool, estate: Option<CastleKind>) {
    block(m, p, 1.995, 0.13, 1.995, BASE);
    if kind == Floor {
        for i in [-0.49, 0.49] {
            for j in [-0.49, 0.49] {
                rect(m, p + V::new(i, 0.14, j), 0.96, 0.96, WALL);
            }
        }
    } else if kind == Stair {
        for i in 0..8 {
            let f = i as f32;
            block(
                m,
                p + V::new(0., 0.12, 0.78 - f * 0.22),
                1.16,
                (f + 1.) * 0.22,
                0.22,
                TRIM,
            );
        }
        for x in [-0.66, 0.66] {
            rod(
                m,
                p + V::new(x, 0.72, 0.86),
                p + V::new(x, 2.26, -0.84),
                0.045,
                0.045,
                WOOD,
            );
        }
    } else {
        block(m, p + V::Y * 0.13, 1.92, 1.58, 1.92, TRIM);
        for x in [-0.9, 0.9] {
            for z in [-0.9, 0.9] {
                block(m, p + V::new(x, 0.12, z), 0.185, 1.6, 0.185, BASE);
            }
        }
        for z in [-0.966, 0.966] {
            if kind == Store {
                block(m, p + V::new(0., 0.13, z), 1., 1.19, 0.05, WOOD);
                for y in [0.36, 1.04] {
                    block(m, p + V::new(0., y, z), 1.03, 0.073, 0.08, DARK);
                }
            } else {
                for x in [-0.48, 0., 0.48] {
                    block(m, p + V::new(x, 0.67, z), 0.285, 0.74, 0.05, DARK);
                    block(m, p + V::new(x, 0.74, z), 0.165, 0.57, 0.074, GLASS);
                }
            }
        }
        block(m, p + V::Y * 1.71, 2., 0.14, 2., WOOD);
        if !stacked {
            roof(
                m,
                p + V::Y * 1.85,
                1.99,
                1.99,
                0.81,
                if kind == Store && estate.is_none() {
                    TILE
                } else {
                    roofing(estate)
                },
            );
        }
    }
}

fn moat(g: &Meadow, m: &mut Mesh, p: V, id: Id) {
    rect(m, p, 2., 2., [-1., 0., 0.]);
    for v in [V::X, -V::X, V::Z, -V::Z] {
        if !adjacent(id).any(|i| {
            (point(i) - point(id)).dot(v) > 1.
                && g.city
                    .world
                    .castle
                    .parts
                    .get(&i)
                    .is_some_and(|part| part.kind == Moat && part.built)
        }) {
            block(
                m,
                p + v * 0.93,
                2. - v.x.abs() * 1.86,
                0.15,
                2. - v.z.abs() * 1.86,
                BASE,
            );
        }
    }
    for f in [-0.5, 0., 0.5] {
        let s = (id as f32 + f * 3.).sin();
        rect(
            m,
            p + V::new(s * 0.45, 0.041, f),
            0.37 + 0.16 * s,
            0.036,
            [0.43, 0.79, 0.91],
        );
    }
}
fn draft(m: &mut Mesh, p: V, tint: C) {
    for i in [-0.925, 0.925] {
        rect(m, p + V::X * i, 0.093, 1.94, tint);
        rect(m, p + V::Z * i, 1.94, 0.093, tint);
    }
}
fn part(g: &Meadow, m: &mut Mesh, id: Id, p: V, piece: &CastlePart, has_upper: bool) {
    if !piece.built {
        let h = if piece.approved {
            0.17 + piece.progress as f32 * 0.26
        } else {
            0.06
        };
        let c = if piece.approved { GOLD } else { SKY };
        draft(m, p + V::Y * 0.047, c);
        let (w, d) = match piece.kind {
            Wall if piece.vertical => (0.71, 1.76),
            Wall => (1.76, 0.71),
            Tower => (1.33, 1.33),
            Gate => (1.27, 0.46),
            _ => (1.61, 1.61),
        };
        block(
            m,
            p,
            w,
            h,
            d,
            if piece.approved {
                BASE
            } else {
                [0.04, 0.195, 0.35]
            },
        );
        if piece.kind == Tower {
            m.ring((p + V::Y * h).to_array(), 0.61, 0.6, 0.081, 8, c);
        } else {
            rect(m, p + V::Y * (h + 0.01), w * 0.74, d * 0.74, c);
        }
        if piece.approved {
            for x in [-0.77, 0.77] {
                block(m, p + V::new(x, 0., 0.81), 0.06, h + 0.38, 0.06, WOOD);
            }
            rod(
                m,
                p + V::new(0.77, 0., 0.81),
                p + V::new(-0.77, h + 0.37, 0.81),
                0.047,
                0.047,
                WOOD,
            );
        }
        return;
    }
    let root = g.city.estate_at(id);
    let kind = root.map(|r| g.city.world.castle.estates[&r].kind);
    match piece.kind {
        Wall => wall(m, p, piece.vertical),
        Gate => gate(m, p, piece.vertical, piece.closed, kind),
        Tower => tower(m, p, kind, root == Some(id)),
        Moat => moat(g, m, p, id),
        Hall | Store | Floor | Stair => room(m, p, piece.kind, has_upper, kind),
        _ => {}
    }
}

// On F10, show the actual floor and open the walls along shared edges.
// The stair opening is tied to the support below, even when the room changes.
fn interior(g: &Meadow, m: &mut Mesh, id: Id, kind: CastleAction, p: V) {
    let parts = &g.city.world.castle.parts;
    room(m, p, Floor, false, None);
    let q = p + V::Y * 0.155;
    for n in adjacent(id) {
        if parts.get(&n).is_some_and(|v| v.built) {
            continue;
        }
        let d = (point(n) - point(id)) * 0.5;
        let along = V::new(d.z, 0., -d.x);
        let edge = q + d * 0.94;
        let w = 0.12 + 1.88 * d.z.abs();
        let z = 0.12 + 1.88 * d.x.abs();
        block(m, edge, w, 0.25, z, WALL);
        block(m, edge + V::Y * 0.25, w, 0.05, z, TRIM);
        for s in [-0.86, 0.86] {
            let post = edge + along * s;
            block(m, post, 0.16, 0.46, 0.16, BASE);
            block(m, post + V::Y * 0.46, 0.17, 0.05, 0.17, GOLD);
        }
    }
    if view::shelter::quarters(g, m, id, kind, q) {
        return;
    }
    if parts.get(&(id % PLANE)).is_some_and(|s| s.kind == Stair) {
        rect(m, q, 1.22, 1.54, DARK);
        for j in 0..7 {
            let t = j as f32;
            block(
                m,
                q + V::new(0., 0.01, 0.64 - t * 0.2),
                1.14,
                0.025 + 0.044 * t,
                0.17,
                TRIM,
            );
        }
        for x in [-0.65, 0.65] {
            rod(
                m,
                q + V::new(x, 0.31, 0.76),
                q + V::new(x, 0.62, -0.7),
                0.04,
                0.04,
                WOOD,
            );
        }
    } else if kind == Store {
        for (x, z, h) in [
            (-0.47, -0.47, 0.62),
            (0.18, -0.47, 0.39),
            (-0.47, 0.23, 0.35),
        ] {
            let b = q + V::new(x, 0., z);
            block(m, b, 0.56, h, 0.56, WOOD);
            for u in [-0.19, 0.19] {
                block(m, b + V::X * u, 0.05, h + 0.02, 0.58, BASE);
            }
        }
        m.ring(
            (q + V::new(0.48, 0., 0.39)).to_array(),
            0.25,
            0.22,
            0.49,
            9,
            WOOD,
        );
    } else if kind == Hall {
        rect(m, q, 1.6, 1.87, BLUE);
        rect(m, q + V::Y * 0.005, 1.49, 1.78, GOLD);
        rect(m, q + V::Y * 0.01, 1.43, 1.72, VERMILION);
        for x in [-0.51, 0.51] {
            block(m, q + V::new(x, 0.12, 0.), 0.16, 0.09, 1.2, WOOD);
            for z in [-0.41, 0.41] {
                block(m, q + V::new(x, 0., z), 0.1, 0.13, 0.11, WOOD);
                block(m, q + V::new(x * 0.32, 0., z), 0.08, 0.34, 0.08, WOOD);
                m.ring(
                    (q + V::new(x * 0.29, 0.41, z)).to_array(),
                    0.08,
                    0.09,
                    0.026,
                    10,
                    TRIM,
                );
            }
        }
        block(m, q + V::Y * 0.33, 0.55, 0.08, 1.36, WOOD);
        block(m, q + V::Y * 0.41, 0.14, 0.016, 1.34, TRIM);
        m.ring((q + V::Y * 0.43).to_array(), 0.09, 0.04, 0.19, 8, GOLD);
        lantern(m, q + V::Y * 0.62, 0.046, 0., 0.096);
    }
}
// The inner five cells rise above the moat. Leave the gate at road level,
// and replace the first floor inside the portcullis with a flanked stair.
const BLUFF: f32 = 1.52;
fn bluff(m: &mut Mesh, p: V, offset: V, front: V) -> bool {
    if offset.dot(front) > 3.9 && offset.length_squared() < 16.1 {
        let side = V::new(front.z, 0., -front.x);
        for i in 0..12 {
            let t = (i as f32 + 0.5) / 12.;
            let h = 0.14 + BLUFF * (i + 1) as f32 / 12.;
            let q = p + front * (1. - 2. * t);
            let (x, z) = if front.x == 0. {
                (1.997, 0.167)
            } else {
                (0.167, 1.997)
            };
            block(m, q, x, h, z, if i % 2 == 0 { WALL } else { BASE });
            if i % 3 == 0 {
                for s in [-1., 1.] {
                    block(m, q + side * s * 0.764 + V::Y * h, 0.12, 0.43, 0.12, WOOD);
                }
            }
        }
        for s in [-1., 1.] {
            let q = p + side * s * 0.764;
            rod(
                m,
                q + front * 0.94 + V::Y * 0.67,
                q - front * 0.94 + V::Y * (BLUFF + 0.57),
                0.052,
                0.052,
                GOLD,
            );
        }
        return true;
    }
    block(m, p, 2., BLUFF, 2., BASE);
    for n in [V::X, -V::X, V::Z, -V::Z] {
        if offset.dot(n) < 3.9 {
            continue;
        }
        let along = V::new(n.z, 0., -n.x);
        let cut = |j: usize, k: usize| {
            let t = j as f32 / 6.;
            let q = p + along * (2. * t - 1.);
            let r = ((q.x * 27.31 + q.z * 58.13 + k as f32 * 4.82).sin() * 0.5 + 0.5).powi(2);
            let (x, y) = match k {
                0 => (1.25 + 0.32 * r, 0.012),
                1 => (1.07 + 0.32 * r, 0.38 + r * 0.51),
                2 => (1.01 + r * 0.07, BLUFF - 0.225 + r * 0.18),
                _ => (0.942, BLUFF + 0.003),
            };
            q + n * x + V::Y * y
        };
        for j in 0..6 {
            for k in 0..3 {
                let a = cut(j, k);
                let b = cut(j + 1, k);
                let c = cut(j + 1, k + 1);
                let d = cut(j, k + 1);
                let shade = 0.82 + 0.16 * (b.x + a.z * 4.7).sin();
                let stone = BASE.map(|v| v * shade);
                m.tri(a.to_array(), b.to_array(), c.to_array(), stone);
                m.tri(
                    c.to_array(),
                    d.to_array(),
                    a.to_array(),
                    stone.map(|v| v * 1.21),
                );
                if j == 0 || j == 5 {
                    let (u, v) = if j == 0 { (a, d) } else { (b, c) };
                    let edge = if j == 0 { -along } else { along };
                    quad(
                        m,
                        [
                            u,
                            v,
                            p + edge + n * 0.97 + V::Y * (v.y - p.y),
                            p + edge + n * 0.97 + V::Y * (u.y - p.y),
                        ],
                        stone,
                    );
                }
            }
        }
        for j in [-0.61, 0.26, 0.59] {
            let q = p + n * 0.84 + along * j + V::Y * BLUFF;
            let h = 0.19 + 0.066 * (q.x + q.z).sin();
            m.ring(q.to_array(), 0.21, 0.132, h, 6, [0.119, 0.297, 0.037]);
            m.ring(
                (q + V::Y * h).to_array(),
                0.132,
                0.033,
                0.062,
                6,
                [0.49, 0.526, 0.058],
            );
        }
    }
    false
}

#[test]
fn citadel_terrace_leaves_moat_and_entrance_clear() {
    for front in [V::X, -V::X, V::Z, -V::Z] {
        let mut m = Mesh::default();
        for x in -2..=2 {
            for z in -2..=2 {
                let p = V::new(x as f32 * 2., 0., z as f32 * 2.);
                assert_eq!(bluff(&mut m, p, p, front), p == front * 4.);
            }
        }
        assert!(
            m.0.len() < 15000
                && m.0
                    .iter()
                    .all(|v| v[0].abs() <= 5.6 && v[2].abs() <= 5.6 && v[1] >= 0.)
        );
    }
}

// Retain the same walls, gate clearances and room layouts for every charter.
fn charter(m: &mut Mesh, start: usize, p: V, style: u8, tower: bool, seed: u32) {
    let (wall, base, trim, roof) = match style {
        1 => (
            [0.215, 0.244, 0.312],
            [0.08, 0.091, 0.131],
            [0.864, 0.435, 0.078],
            COPPER,
        ),
        2 => (
            [0.862, 0.754, 0.502],
            [0.289, 0.138, 0.054],
            [0.983, 0.832, 0.395],
            PATINA,
        ),
        3 => ([0.391, 0.407, 0.485], [0.13, 0.154, 0.191], GOLD, PATINA),
        _ => return,
    };
    for v in &mut m.0[start..] {
        let old = &v[3..];
        let tint = if old == WALL {
            wall
        } else if old == BASE {
            base
        } else if old == TRIM {
            trim
        } else if old == SAPPHIRE || old == PATINA || old == COPPER {
            roof
        } else if old == BLUE && style == 2 {
            JADE
        } else {
            continue;
        };
        v[3..].copy_from_slice(&tint);
    }
    if tower {
        for (k, (x, z)) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)]
            .into_iter()
            .enumerate()
        {
            let q = p + V::new(x * 0.72, 0., z * 0.72);
            if style == 2 || style == 3 && x == z {
                view::public_sites::arbor(m, q, 2.31, seed + k as u32);
            } else {
                view::public_sites::stele(m, q, 2.5);
            }
        }
    }
}

pub fn draw(g: &Meadow, m: &mut Mesh) {
    let focused = if g.city.world.castle.estates.is_empty() {
        None
    } else {
        view::interior_key(g)
            .map(|(id, _)| id)
            .filter(|id| g.city.world.castle.estates.contains_key(id))
    };
    let parts = &g.city.world.castle.parts;
    for (&id, piece) in parts {
        if g.layer == 3
            && id < PLANE
            && g.city.estate_at(id).is_none()
            && piece.built
            && matches!(piece.kind, Floor | Stair | Hall | Store)
            && !parts.contains_key(&(id + 3 * PLANE))
        {
            draft(
                m,
                point(id) + V::Y * 0.04,
                if piece.kind == Stair { GOLD } else { SKY },
            );
        }
        if floor(id) != g.layer {
            continue;
        }
        if g.layer == 3 && piece.built {
            if focused.is_none() || focused != g.city.estate_at(id) {
                interior(g, m, id, piece.kind, point(id));
            }
            continue;
        }
        let mut p = point(id);
        if g.layer == 0 && piece.built && !matches!(piece.kind, Moat | Gate) {
            if let Some(root) = g.city.estate_at(id) {
                let estate = &g.city.world.castle.estates[&root];
                if estate.kind == CastleKind::Citadel {
                    let front = (point(estate.gate) - point(root)).normalize();
                    if bluff(m, p, p - point(root), front) {
                        continue;
                    }
                    p.y += BLUFF;
                }
            }
        }
        let start = m.0.len();
        if let Some(root) = focused.filter(|&root| {
            g.layer == 0
                && piece.built
                && matches!(piece.kind, Hall | Store | Floor | Stair)
                && g.city.estate_at(id) == Some(root)
        }) {
            let mode = g.floor_mode(root);
            if mode.visible(0) {
                interior(g, m, id, piece.kind, p);
            }
            let upper = id + 3 * PLANE;
            if let Some(next) = parts.get(&upper).filter(|x| x.built && mode.visible(1)) {
                interior(
                    g,
                    m,
                    upper,
                    next.kind,
                    p + V::Y * (view::interior::rise(g, root) + mode.extra(1)),
                );
            }
            continue;
        }
        let style = if piece.built && g.layer == 0 {
            g.city
                .estate_at(id)
                .map_or(0, |root| g.city.civic_style(root))
        } else {
            0
        };
        if g.layer == 0 && matches!(piece.kind, Hall | Store | Floor | Stair) && piece.built {
            let upper = id + PLANE * 3;
            if let Some(second) = parts.get(&upper) {
                room(m, p, piece.kind, true, None);
                part(g, m, upper, p + V::Y * 1.85, second, false);
                if second.built && second.kind == Hall {
                    if let Some(root) = g.city.estate_at(id) {
                        let estate = &g.city.world.castle.estates[&root];
                        let toward_gate = (point(estate.gate) - point(root)).normalize();
                        if point(id).distance_squared(point(root) - toward_gate * 2.) < 0.01 {
                            crown_hall(m, p + V::Y * 3.69, estate.kind);
                        }
                    }
                }
                charter(m, start, p, style, false, u32::from(id));
                continue;
            }
        }
        part(g, m, id, p, piece, false);
        charter(m, start, p, style, piece.kind == Tower, u32::from(id));
    }
    let evidence = g.city.explored();
    let vertical = evidence
        .get(1)
        .is_some_and(|next| next.0.abs_diff(evidence[0].0) == SIDE);
    for (id, label) in evidence {
        if floor(id) != g.layer {
            continue;
        }
        let p = point(id) + V::Y * 0.031;
        let start = m.0.len();
        if matches!(label, "Habitat" | "Relic" | "Trail")
            && g.layer == 1
            && !g.city.world.strata.terrain.contains(&id)
        {
            block(m, p - V::Y * 0.085, 2., 0.08, 2., [0.32, 0.245, 0.239]);
            for sign in [-1., 1.] {
                for x in [-0.78, -0.26, 0.26, 0.78] {
                    let q = p + V::new(x, 0., sign * 0.8);
                    m.ring(
                        q.to_array(),
                        0.28,
                        0.084,
                        0.23 + 0.18 * (x * 9. + id as f32).cos(),
                        5,
                        BASE,
                    );
                }
            }
        }
        match label {
            "Survey" => flag(m, p + V::Z * 0.69, SKY),
            "Breach" => {
                for z in [-0.71, 0.71] {
                    block(m, p + V::Z * z, 0.18, 1.21, 0.18, WOOD);
                    block(m, p + V::new(0., 0.77, z * 0.8), 0.16, 0.24, 0.16, GLOW);
                }
                block(m, p + V::Y * 1.21, 0.23, 0.21, 1.78, WOOD);
            }
            "Trail" => {
                for x in [-0.65, -0.21, 0.21, 0.65] {
                    rect(
                        m,
                        p + V::new(x, 0.032, x.signum() * 0.075),
                        0.17,
                        0.09,
                        TRIM,
                    );
                }
            }
            "Habitat" | "Relic" => {
                for i in 0..6 {
                    let (x, z) = (i as f32 * 1.047).sin_cos();
                    let q = p + V::new(x, 0., z) * 0.67;
                    m.ring(
                        q.to_array(),
                        0.16,
                        0.21,
                        0.52 + x * 0.19,
                        5,
                        [0.18, 0.15, 0.53],
                    );
                    m.ring(
                        (q + V::Y * (0.52 + x * 0.19)).to_array(),
                        0.21,
                        0.016,
                        0.26,
                        5,
                        [0.011, 0.99, 0.982],
                    );
                }
                if label == "Relic" {
                    flag(m, p, GOLD);
                }
            }
            "Fallen" => block(m, p, 0.41, 0.56, 0.18, TRIM),
            _ => {}
        }
        if vertical {
            spin(m, p, start)
        }
    }
}

fn perimeter(m: &mut Mesh, center: V, size: u16, tint: C) {
    let r = size as f32 - 0.05;
    for sign in [-1., 1.] {
        rect(m, center + V::X * (r * sign), 0.12, r * 2., tint);
        rect(m, center + V::Z * (r * sign), r * 2., 0.12, tint);
        for z in [-r, r] {
            let corner = center + V::new(sign * r, 0., z);
            block(m, corner, 0.09, 0.76, 0.09, tint);
            m.ring((corner + V::Y * 0.77).to_array(), 0.15, 0., 0.19, 6, tint);
        }
    }
}
pub fn preview(g: &Meadow, m: &mut Mesh) {
    if let Some(kind) = g.estate {
        let Some(id) = g.stroke.or(g.hover) else {
            return;
        };
        let size = kind.size();
        let valid = g.city.estate_preview(id, kind).is_ok();
        let tint = if valid { JADE } else { VERMILION };
        let origin = point(id) + V::Y * 0.15;
        perimeter(m, origin, size, tint);
        let half = i32::from(size / 2);
        for i in -half..=half {
            for j in -half..=half {
                let q = origin + V::new(2. * i as f32, 0., 2. * j as f32);
                draft(m, q, tint);
                if i.abs() == half && j.abs() == half {
                    m.ring((q + V::Y * 0.02).to_array(), 0.63, 0.57, 0.24, 8, tint);
                }
            }
        }
        if valid {
            let gate = point(g.city.estate_entrance(id, kind)) + V::Y * 0.19;
            rect(m, gate, 1.72, 1.72, GOLD);
            flag(m, gate, roofing(Some(kind)));
        }
        return;
    }
    if g.build.is_some() || !matches!(g.tool, Inspect | Erase) {
        return;
    }
    let id = g.hover.and_then(|i| g.city.estate_at(i)).or_else(|| {
        if g.tool == Inspect {
            g.selected.and_then(|i| g.city.estate_at(i))
        } else {
            None
        }
    });
    if let Some(root) = id {
        let estate = &g.city.world.castle.estates[&root];
        perimeter(
            m,
            point(root) + V::Y * 0.22,
            estate.kind.size(),
            if g.tool == Erase { VERMILION } else { GOLD },
        );
    }
}

fn soldier(m: &mut Mesh, p: V, tint: C) {
    for x in [-0.068, 0.068] {
        block(m, p + V::X * x, 0.078, 0.18, 0.08, DARK);
    }
    m.ring((p + V::Y * 0.125).to_array(), 0.14, 0.092, 0.23, 7, tint);
    m.ring(
        (p + V::Y * 0.355).to_array(),
        0.062,
        0.088,
        0.102,
        6,
        [0.85, 0.52, 0.29],
    );
    m.ring((p + V::Y * 0.448).to_array(), 0.126, 0.048, 0.11, 6, BASE);
    // Articulated spear grip and shield arm, with a closed cheek guard
    // underneath the crested helm.
    for s in [-1., 1.] {
        let shoulder = p + V::new(s * 0.091, 0.311, 0.);
        let elbow = p + V::new(s * 0.138, 0.222, -0.016);
        let hand = p + if s > 0. {
            V::new(0.167, 0.296, 0.)
        } else {
            V::new(-0.108, 0.258, 0.082)
        };
        rod(m, shoulder, elbow, 0.044, 0.031, tint);
        rod(m, elbow, hand, 0.031, 0.027, BASE);
        m.ring(shoulder.to_array(), 0.059, 0.038, 0.046, 8, TRIM);
        m.ring(
            (hand - V::Y * 0.02).to_array(),
            0.034,
            0.033,
            0.048,
            7,
            WOOD,
        );
        block(
            m,
            p + V::new(0.063 * s, 0.382, 0.046),
            0.031,
            0.077,
            0.061,
            BASE,
        );
        block(
            m,
            p + V::new(0.029 * s, 0.418, 0.081),
            0.018,
            0.013,
            0.009,
            DARK,
        );
        block(
            m,
            p + V::new(0.068 * s, 0., 0.039),
            0.087,
            0.067,
            0.129,
            WOOD,
        );
    }
    m.ring((p + V::Y * 0.448).to_array(), 0.132, 0.132, 0.018, 10, GOLD);
    m.ring((p + V::Y * 0.545).to_array(), 0.049, 0.027, 0.065, 7, GOLD);
    rod(
        m,
        p + V::Y * 0.607,
        p + V::new(0., 0.634, -0.098),
        0.027,
        0.049,
        tint,
    );
    rod(
        m,
        p + V::new(0., 0.634, -0.098),
        p + V::new(0., 0.514, -0.184),
        0.049,
        0.013,
        tint,
    );
    m.ring((p + V::Y * 0.195).to_array(), 0.132, 0.124, 0.031, 8, WOOD);
    block(
        m,
        p + V::new(-0.108, 0.154, 0.088),
        0.185,
        0.224,
        0.058,
        GOLD,
    );
    block(m, p + V::new(-0.108, 0.16, 0.091), 0.17, 0.21, 0.06, tint);
    block(m, p + V::new(-0.108, 0.2, 0.136), 0.052, 0.12, 0.036, GOLD);
    let q = p + V::X * 0.167;
    block(m, q, 0.035, 0.71, 0.035, WOOD);
    m.ring((q + V::Y * 0.71).to_array(), 0.058, 0., 0.15, 5, TRIM);
}

fn cave_fox(m: &mut Mesh, p: V) {
    let coat = [0.83, 0.246, 0.044];
    for x in [-0.16, 0.16] {
        for z in [-0.085, 0.085] {
            block(m, p + V::new(x, 0., z), 0.064, 0.19, 0.068, DARK);
        }
    }
    block(m, p + V::Y * 0.16, 0.46, 0.21, 0.23, coat);
    block(m, p + V::new(-0.23, 0.29, 0.), 0.24, 0.24, 0.26, coat);
    block(m, p + V::new(-0.37, 0.3, 0.), 0.14, 0.09, 0.12, TRIM);
    block(m, p + V::new(-0.44, 0.35, 0.), 0.05, 0.055, 0.065, DARK);
    for z in [-0.083, 0.083] {
        m.ring(
            (p + V::new(-0.20, 0.52, z)).to_array(),
            0.07,
            0.,
            0.16,
            4,
            coat,
        );
        block(m, p + V::new(-0.35, 0.425, z), 0.03, 0.042, 0.034, DARK);
    }
    let tip = p + V::new(0.49, 0.43, 0.06);
    rod(m, p + V::new(0.18, 0.25, 0.), tip, 0.048, 0.114, coat);
    rod(m, tip, tip + V::new(0.15, 0.12, 0.), 0.115, 0., TRIM);
}

pub fn actors(g: &Meadow, m: &mut Mesh) {
    let visible = |id: &Id| floor(*id) == g.layer;
    for (&root, estate) in &g.city.world.castle.estates {
        if let Some(id) = estate.patrol.filter(visible) {
            let goal = estate.next.filter(visible).unwrap_or(id);
            let p = point(id).lerp(point(goal), g.clock) + V::new(0.28, 0.05, -0.34);
            soldier(m, p, VERMILION);
        }
        if g.layer == 3 && estate.kind == CastleKind::Citadel {
            let outward = (point(estate.gate) - point(root)).normalize();
            let across = V::new(outward.z, 0., -outward.x);
            for i in 0..estate.stock {
                let side = if i % 2 == 0 { -1. } else { 1. };
                let b = point(root)
                    + across * (2.0 * side)
                    + outward * 0.61
                    + V::Y * (0.17 + 0.33 * f32::from(i / 2));
                block(m, b, 0.38, 0.31, 0.38, WOOD);
                block(m, b, 0.41, 0.32, 0.062, GOLD);
            }
        }
        if g.layer != 0 || estate.staff == 0 {
            continue;
        }
        let outward = (point(estate.gate) - point(root)).normalize();
        let across = V::new(outward.z, 0., -outward.x);
        let q = point(estate.gate) + V::Y * 0.04;
        let duty = (g.time() * 1.3 + f32::from(root)).sin();
        match estate.kind {
            CastleKind::Keep => {}
            CastleKind::Refuge => {
                let host = q + across * 0.27 + outward * (duty * 0.63);
                m.ring(host.to_array(), 0.16, 0.08, 0.38, 8, JADE);
                m.ring((host + V::Y * 0.38).to_array(), 0.075, 0.07, 0.14, 8, TRIM);
                block(
                    m,
                    host + V::Y * 0.24 - across * 0.16,
                    0.11,
                    0.13,
                    0.11,
                    GLOW,
                );
            }
            CastleKind::Citadel => {
                soldier(m, q + across * 0.27 + outward * (duty * 0.73), VIOLET);
                if estate.staff >= 2 {
                    soldier(m, q - across * 0.27 - outward * (duty * 0.73), BLUE);
                }
            }
        }
    }
    if let Some(id) = g.city.party_at().filter(visible) {
        let p = point(id) + V::Y * 0.07;
        let state = g.city.party_state();
        if !matches!(state, "Fallen" | "Estate") {
            let c = match state {
                "Encounter" => {
                    cave_fox(m, p + V::new(0.19, 0., -0.48));
                    if g.city.threats_enabled() {
                        VERMILION
                    } else {
                        JADE
                    }
                }
                "Healing" => JADE,
                "Stranded" => GOLD,
                _ => SKY,
            };
            for x in [-0.41, 0., 0.41] {
                soldier(m, p + V::new(x, 0., x * 0.56), c);
            }
            m.ring((p + V::Y * 0.92).to_array(), 0.025, 0.19, 0.29, 5, c);
            m.ring((p + V::Y * 1.21).to_array(), 0.19, 0., 0.28, 5, c);
        }
    }
    let d = &g.city.world.defense;
    // Stable slots preserve formation when several guards converge on one cell.
    for (slot, (at, next)) in g.city.guard_positions().into_iter().enumerate() {
        if !visible(&at) {
            continue;
        }
        let x = (slot % 4) as f32 * 0.39 - 0.585;
        let z = (slot / 4) as f32 * 0.4 - 0.71;
        let p = point(at).lerp(point(next), g.clock) + V::new(x, 0.045, z);
        soldier(m, p, BLUE);
    }
    if let Some(id) = d.rally.filter(visible) {
        let p = point(id) + V::Y * 0.045;
        flag(m, p - V::X * 0.8, BLUE);
        if d.engaged() && d.threats {
            for x in [-0.47, 0., 0.47] {
                soldier(m, p + V::new(x, 0., 0.61), VERMILION);
            }
        }
    }
    if let Some(id) = d.shelter.filter(visible) {
        let p = point(id) + V::new(0.67, 0.037, 0.);
        flag(m, p, JADE);
        for x in [-0.32, 0.32] {
            block(m, p + V::new(x, 0., 0.51), 0.46, 0.39, 0.41, WOOD);
        }
    }
    if let Some(id) = d.carriage.filter(visible) {
        let p = point(id) + V::Y * 0.06;
        block(m, p + V::Y * 0.12, 0.84, 0.24, 0.52, WOOD);
        for x in [-0.28, 0.28] {
            block(m, p + V::X * x, 0.18, 0.27, 0.61, DARK);
            block(m, p + V::new(x, 0.36, 0.), 0.23, 0.21, 0.38, GOLD);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rear_halls_distinguish_refuge_and_citadel() {
        let mut heights = vec![];
        for k in [CastleKind::Refuge, CastleKind::Citadel] {
            let mut m = Mesh::default();
            crown_hall(&mut m, V::ZERO, k);
            assert!(m.0.len() < 8200);
            assert!(m.0.iter().all(|v| v[0].abs() < 1. && v[2].abs() < 1.));
            heights.push(m.0.iter().map(|v| v[1]).fold(0., f32::max));
        }
        assert!(heights[1] > heights[0] + 1.);
    }
    #[test]
    fn estate_footprints_and_roof_colors() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let center = tile(48, 48).unwrap();
        for kind in [CastleKind::Keep, CastleKind::Refuge, CastleKind::Citadel] {
            let mut g = Meadow::new(&t);
            g.estate = Some(kind);
            g.hover = Some(center);
            let mut outline = Mesh::default();
            preview(&g, &mut outline);
            assert!(outline.0.iter().any(|v| v[3..] == JADE));
            let frontage = center + SIDE * (kind.size() / 2 + 1);
            g.city.edit(frontage - 3, frontage + 3, Road);
            g.city.place_estate(center, kind).unwrap();
            let mut blocked = Mesh::default();
            preview(&g, &mut blocked);
            assert!(blocked.0.iter().any(|v| v[3..] == VERMILION));
            for _ in 0..20 {
                g.city.step();
            }
            let mut built = Mesh::default();
            draw(&g, &mut built);
            assert!(built.0.iter().flatten().all(|n| n.is_finite()));
            assert!(built.0.iter().any(|v| v[3..] == roofing(Some(kind))));
            assert!(built.0.iter().any(|v| v[3..] == GLASS));
            assert!(built.0.iter().any(|v| v[3..] == GOLD));
        }
    }

    #[test]
    fn each_fortress_opens_its_working_rooms_only_at_close_range() {
        for kind in [CastleKind::Keep, CastleKind::Refuge, CastleKind::Citadel] {
            let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
            let center = tile(48, 48).unwrap();
            let frontage = center + SIDE * (kind.size() / 2 + 1);
            g.city.edit(frontage - 3, frontage + 3, Road);
            g.city.place_estate(center, kind).unwrap();
            for part in g.city.world.castle.parts.values_mut() {
                part.built = true;
            }
            g.camera.target = point(center);
            g.camera.pitch = 0.85;
            g.camera.radius = 10.;
            let mut closed = Mesh::default();
            draw(&g, &mut closed);
            g.camera.radius = 4.;
            assert_eq!(view::interior_key(&g).unwrap().0, center);
            let mut open = Mesh::default();
            draw(&g, &mut open);
            assert!(open.0 != closed.0);
            if view::interior::storeys(&g, center) > 1 {
                g.set_floor(crate::ford::meadow::floors::Mode::Only(1));
                let mut loft = Mesh::default();
                draw(&g, &mut loft);
                assert!(loft.0 != open.0);
                g.set_floor(crate::ford::meadow::floors::Mode::Auto);
            }
            assert!(open.0.iter().flatten().all(|v| v.is_finite()));
            g.camera.radius = 10.;
            let mut restored = Mesh::default();
            draw(&g, &mut restored);
            assert!(restored.0 == closed.0);
        }
    }

    #[test]
    fn render_finished_keep_and_cutaway() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        g.city = castle_fixture();
        let mut surface = Mesh::default();
        draw(&g, &mut surface);
        assert!(surface.0.iter().flatten().all(|n| n.is_finite()));
        assert!(surface.0.iter().any(|v| v[1] > 5.6));
        g.layer = 3;
        let mut loft = Mesh::default();
        draw(&g, &mut loft);
        assert!(!loft.0.is_empty() && loft.0.iter().all(|v| v[1] < 4.));
        g.layer = 1;
        let mut mine = Mesh::default();
        draw(&g, &mut mine);
        assert!(mine.0.is_empty());
    }
}
