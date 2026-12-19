use super::super::valley::{block, quad, rect, roof};
use super::*;
type Color = [f32; 3];
const WOOD: Color = [0.22, 0.084, 0.029];
const PLASTER: Color = [0.96, 0.76, 0.46];
const SLATE: Color = [0.073, 0.19, 0.23];
const BRICK: Color = [0.68, 0.13, 0.046];
const ROCK: Color = [0.37, 0.35, 0.29];
pub fn color(k: Use) -> Color {
    match k {
        Road => [0.76, 0.47, 0.20],
        Stone => [0.52, 0.49, 0.42],
        Homes => [0.042, 0.76, 0.26],
        Commerce => [0.035, 0.36, 1.],
        Industry => [1., 0.73, 0.015],
        Farms => [0.95, 0.33, 0.047],
        School => [0.61, 0.29, 0.96],
        Clinic => [0.02, 0.83, 0.83],
        Erase => [1., 0.08, 0.04],
        Inspect => [1., 0.94, 0.6],
    }
}
fn hash(i: u32) -> u32 {
    let n = i.wrapping_mul(0x9e3779b9);
    (n ^ (n >> 16)).wrapping_mul(0x85ebca6b)
}
fn noise(i: u32) -> f32 {
    hash(i) as f32 / u32::MAX as f32
}
// Draw the surface as context below the live deck. Basement rock stays
// beneath the pick plane so that the whole brush remains visible.
fn strata_ground(layer: u16) -> Mesh {
    let mut m = Mesh::default();
    let base = match layer {
        1 => [0.068, 0.056, 0.083],
        2 => [0.034, 0.15, 0.071],
        _ => [0.18, 0.32, 0.105],
    };
    let drop = if layer == 1 { 0.085 } else { 3.7 };
    rect(&mut m, V::Y * (0.4 - drop), 520., 520., base);
    for id in 0..PLANE {
        let p = point(id) - V::Y * drop;
        let seed = noise(id as u32);
        let wave = (p.x * 0.138 + p.z * 0.073).sin() + (p.z * 0.28).cos();
        let k = 1.05 + seed * 0.23 + wave * 0.12;
        rect(&mut m, p, 1.989, 1.989, base.map(|v| v * k));
        if layer == 1 && seed > 0.965 {
            for j in 0..3 {
                let v = noise(id as u32 + j + 72);
                let q = p + V::new(0.19 * j as f32 - 0.22, 0., 0.36 * v - 0.14);
                m.ring(
                    q.to_array(),
                    0.195,
                    0.013,
                    0.035 + v * 0.025,
                    5,
                    if seed > 0.987 {
                        [0.025, 0.54, 0.48]
                    } else {
                        [0.36, 0.21, 0.6]
                    },
                );
            }
        }
    }
    m
}

fn undercroft(g: &Meadow, m: &mut Mesh) {
    let city = &g.city;
    let st = &city.world.strata;
    for i in 0..PLANE {
        let p = point(i) - V::Y * 3.69;
        if let Some(l) = city.world.lots.get(&i) {
            if l.kind.road() {
                rect(m, p, 2., 2., [0.46, 0.31, 0.18]);
            } else if l.built() {
                block(m, p, 1.39, 0.79, 1.13, PLASTER);
                roof(
                    m,
                    p + V::Y * 0.79,
                    1.73,
                    1.52,
                    0.47,
                    if i.is_multiple_of(3) { BRICK } else { SLATE },
                );
            } else if city.root(i) == i {
                rect(m, p, 1.88, 1.88, color(l.kind).map(|v| 0.64 * v));
            }
        } else {
            let seed = noise(i as u32);
            if st.trees.contains(&i) {
                m.ring(p.to_array(), 0.36, 0.21, 3.64, 8, WOOD);
                let crown = p + V::Y * 2.16;
                for j in 0..3 {
                    let (z, x) = (j as f32 * 2.09 + seed * 6.).sin_cos();
                    let a = crown + V::new(x * 0.49, 0.18 * j as f32, z * 0.49);
                    let tint = [0.13, 0.31 + 0.16 * seed, 0.055];
                    m.ring((a - V::Y * 0.6).to_array(), 0.44, 0.92, 0.6, 6, tint);
                    m.ring(a.to_array(), 0.92, 0., 0.78, 6, tint);
                }
                let marker = if st.protected.contains(&i) {
                    color(Inspect)
                } else {
                    [0.12, 0.88, 0.5]
                };
                m.ring((p + V::Y * 3.56).to_array(), 0.29, 0.29, 0.09, 8, marker);
            } else if seed > if g.layer == 2 { 0.78 } else { 0.92 } {
                let q = p + V::new(seed - 0.5, 0., seed - 0.5);
                m.ring(q.to_array(), 0.13, 0.09, 1., 6, WOOD);
                m.ring(
                    (q + V::Y * 0.53).to_array(),
                    0.91,
                    0.1,
                    1.86,
                    6,
                    [0.039, 0.21 + noise(i as u32 + 22) * 0.12, 0.084],
                );
            }
        }
    }
}

fn infrastructure(g: &Meadow, m: &mut Mesh) {
    let st = &g.city.world.strata;
    if g.layer >= 2 {
        undercroft(g, m);
    }
    if g.layer == 0 {
        for &i in &st.trees {
            heights_view::tree(m, point(i), st.protected.contains(&i));
        }
    }
    for &i in st.terrain.iter().filter(|&&i| floor(i) == g.layer) {
        let p = point(i);
        let q = p - V::Y * 0.033;
        if g.layer == 1 {
            rect(m, q, 2., 2., [0.344, 0.245, 0.165]);
            for n in adjacent(i).filter(|n| !st.terrain.contains(n)) {
                let edge = (point(n) - p) * 0.5;
                let center = q + edge * 0.93;
                let h = 0.13 + noise(n as u32) * 0.24;
                block(
                    m,
                    center,
                    if edge.x == 0. { 2. } else { 0.14 },
                    h,
                    if edge.z == 0. { 2. } else { 0.14 },
                    [0.19, 0.15, 0.205],
                );
            }
            if st.supports.contains(&i) {
                for x in [-0.85, 0.85] {
                    let post = p + V::new(x, 0., -0.85);
                    block(m, post, 0.13, 0.76, 0.13, WOOD);
                    block(m, post + V::Y * 0.72, 0.23, 0.18, 0.23, [1., 0.49, 0.068]);
                    block(m, post + V::Y * 0.9, 0.24, 0.04, 0.24, SLATE);
                }
            }
        } else {
            heights_view::planks(m, q);
            for n in adjacent(i).filter(|n| !st.terrain.contains(n)) {
                let off = (point(n) - p) * 0.5;
                let fence = p + off * 0.93;
                let along = V::new(off.z, 0., -off.x);
                for a in [-0.82, 0.82] {
                    block(m, fence + along * a, 0.085, 0.32, 0.085, WOOD);
                }
                block(
                    m,
                    fence + V::Y * 0.23,
                    if off.x == 0. { 2. } else { 0.075 },
                    0.065,
                    if off.z == 0. { 2. } else { 0.075 },
                    WOOD,
                );
            }
            if g.layer == 3 {
                block(m, p - V::Y * 3.68, 1.89, 3.49, 1.89, PLASTER);
            } else {
                for x in [-0.86, 0.86] {
                    block(m, p + V::new(x, -3.69, 0.86), 0.14, 3.52, 0.14, WOOD);
                }
            }
        }
    }
    if g.layer == 1 {
        // Survey lines locate the roads above before the first shaft is cut.
        for (&id, lot) in g.city.world.lots.range(..PLANE) {
            let i = id + PLANE;
            if st.terrain.contains(&i) {
                continue;
            }
            let p = point(i) - V::Y * 0.019;
            if lot.kind.road() {
                rect(m, p, 1.91, 1.91, [0.19, 0.17, 0.22]);
                rect(m, p + V::Y * 0.002, 0.17, 0.17, [0.52, 0.44, 0.29]);
            } else if lot.built() || g.city.root(id) != id {
                rect(m, p, 1.91, 1.91, [0.13, 0.098, 0.135]);
            }
        }
        for &id in &st.protected {
            let p = point(id);
            m.ring(p.to_array(), 0.57, 0.23, 0.33, 7, [0.31, 0.16, 0.068]);
            m.ring(
                (p + V::Y * 0.33).to_array(),
                0.25,
                0.19,
                0.08,
                7,
                color(Inspect),
            );
        }
    }
    // Multiple links can share an address. Give each a separate gate.
    let mut portals = std::collections::BTreeMap::<Id, Vec<(bool, bool)>>::new();
    for (lift, links) in [(false, &st.stairs), (true, &st.lifts)] {
        for &i in links {
            if g.layer != 0 && floor(i) != g.layer {
                continue;
            }
            let slot = if g.layer == 0 { i % PLANE } else { i };
            portals
                .entry(slot)
                .or_default()
                .push((lift, !g.city.links(i, lift).is_empty()));
        }
    }
    for (id, links) in portals {
        let width = if links.len() > 1 { 2 } else { 1 };
        let rows = links.len().div_ceil(width);
        let scale = if rows > 1 {
            0.45
        } else if width == 2 {
            0.69
        } else {
            1.
        };
        for (index, (lift, open)) in links.into_iter().enumerate() {
            let offset = |n: usize, count: usize| (2. * n as f32 + 1.) / count as f32 - 1.;
            let p = point(id)
                + V::new(
                    offset(index % width, width),
                    0.,
                    offset(index / width, rows),
                );
            let start = m.0.len();
            heights_view::portal(m, p, lift, open);
            for v in &mut m.0[start..] {
                v[0] = p.x + (v[0] - p.x) * scale;
                v[2] = p.z + (v[2] - p.z) * scale;
            }
        }
    }
}
pub fn land(g: &Meadow) -> Mesh {
    if g.layer != 0 {
        return strata_ground(g.layer);
    }
    let mut m = Mesh::default();
    rect(&mut m, V::Y * 0.46, 520., 520., [0.19, 0.38, 0.077]);
    for id in 0..PLANE {
        let p = point(id) - V::Y * 0.05;
        let n = 0.026 * noise(id as u32)
            + 0.02 * (p.x * 0.23 + p.z * 0.1).sin()
            + 0.012 * (p.z * 0.63).cos();
        rect(&mut m, p, 2., 2., [0.205 + n, 0.44 + n, 0.094 + n * 0.4]);
    }
    for i in 0..220 {
        let x = i as f32 * 2. - 220.;
        let bank = |a: f32| V::new(a, 0.51, -106. + 4. * (a * 0.069).sin());
        let (a, b) = (bank(x), bank(x + 2.));
        for (w, h, c) in [(5., 0., [0.59, 0.42, 0.18]), (4.4, 0.02, [-1., 0., 0.])] {
            let z = V::Z * w;
            let y = V::Y * h;
            quad(&mut m, [a - z + y, a + z + y, b + z + y, b - z + y], c)
        }
    }
    for i in 0..220 {
        let x = noise(i) * 320. - 160.;
        let z = noise(i + 500) * 320. - 160.;
        if x.abs() > 118. || z.abs() > 126. {
            m.ring(
                [x, 0., z],
                10. + noise(i + 810) * 15.,
                1.,
                9. + noise(i + 42) * 26.,
                7,
                [0.16, 0.28, 0.125],
            )
        }
    }
    m
}
pub fn groves(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    infrastructure(g, &mut m);
    if g.layer != 0 {
        return m;
    }
    for id in 0..PLANE {
        if g.city.castle_reserved(id)
            || g.city.world.strata.trees.contains(&id)
            || g.city.world.lots.contains_key(&id)
        {
            continue;
        }
        let i = id as u32 + g.city.world.seed;
        let p = point(id) + V::new(noise(i + 33) - 0.5, -0.06, noise(i + 21) - 0.5);
        let forest =
            (p.x * 0.25).sin() * (p.z * 0.17).cos() + (p.z * 0.31 + p.x * 0.14).sin() * 0.44;
        if (p.x.abs() > 15. || p.z.abs() > 9.) && forest > 0.42 && noise(i) > 0.38 {
            let h = 1.4 + noise(i + 3) * 1.86;
            m.ring(p.to_array(), 0.105, 0.084, h * 0.53, 5, WOOD);
            let c = [
                0.036 + noise(i + 7) * 0.09,
                0.20 + noise(i + 91) * 0.21,
                0.065,
            ];
            if i.is_multiple_of(4) {
                m.ring((p + V::Y * h * 0.32).to_array(), 0.53, 0.92, h * 0.36, 7, c);
                m.ring((p + V::Y * h * 0.68).to_array(), 0.92, 0.28, h * 0.34, 7, c)
            } else {
                for j in 0..3 {
                    let y = j as f32;
                    m.ring(
                        (p + V::Y * h * (0.2 + y * 0.21)).to_array(),
                        h * (0.31 - y * 0.048),
                        0.,
                        h * 0.52,
                        7,
                        c,
                    )
                }
            }
        } else if noise(i + 630) > 0.74 {
            for j in 1..4 {
                let q = p + V::new(noise(i + j) * 0.55, 0., noise(i + 14 * j) * 0.48);
                m.ring(
                    q.to_array(),
                    0.065,
                    0.,
                    0.08 + noise(i + 11) * 0.13,
                    3,
                    [0.21, 0.32, 0.045],
                );
            }
            if noise(i) > 0.85 {
                m.ring(
                    (p + V::Y * 0.04).to_array(),
                    0.069,
                    0.045,
                    0.068,
                    5,
                    [1., 0.76, 0.31],
                )
            }
        }
    }
    m
}
fn cottage(m: &mut Mesh, p: V, k: Use, id: Id) {
    let roof_color = match k {
        Homes if floor(id) == 1 => [0.21, 0.17, 0.29],
        Homes if floor(id) == 2 => [0.056, 0.4, 0.27],
        Industry => SLATE,
        Clinic => [0.05, 0.4, 0.32],
        School => [0.28, 0.14, 0.37],
        _ => [BRICK, SLATE, [0.50, 0.19, 0.04], [0.57, 0.26, 0.09]][id as usize % 4],
    };
    let y = if k == Homes && id % 3 != 1 {
        0.89
    } else {
        1.54
    };
    let wall = if floor(id) == 1 {
        [0.65, 0.48, 0.32]
    } else if k == Industry {
        [0.54, 0.31, 0.17]
    } else {
        PLASTER
    };
    block(m, p, 1.56, 0.12, 1.33, ROCK);
    block(m, p + V::Y * 0.12, 1.48, y - 0.12, 1.25, wall);
    roof(m, p + V::Y * y, 1.81, 1.56, 0.63, roof_color);
    for sign in [-1., 1.] {
        let face = p + V::Z * sign * 0.63;
        for x in [-0.7, -0.24, 0.24, 0.7] {
            block(m, face + V::X * x, 0.055, y, 0.055, WOOD)
        }
        for h in [0.13, 0.78, y - 0.03] {
            block(m, face + V::Y * h, 1.52, 0.055, 0.063, WOOD)
        }
        for x in [-0.47, 0.47] {
            for h in [0.31, 1.01] {
                if h >= y {
                    continue;
                }
                let w = face + V::new(x, h, sign * 0.02);
                block(m, w, 0.28, 0.34, 0.071, [0.09, 0.042, 0.02]);
                for d in [-0.055, 0.055] {
                    block(
                        m,
                        w + V::new(d, 0.04, 0.05 * sign),
                        0.085,
                        0.25,
                        0.03,
                        [1., 0.52, 0.088],
                    );
                }
            }
        }
        for x in [-0.74, 0.74] {
            block(m, p + V::new(x, 0., sign * 0.54), 0.06, y, 0.06, WOOD)
        }
    }
    block(m, p + V::Z * 0.65, 0.38, 0.63, 0.055, WOOD);
    block(m, p + V::Z * 0.77, 0.48, 0.073, 0.23, ROCK);
    block(
        m,
        p + V::new(0.11, 0.32, 0.69),
        0.044,
        0.044,
        0.03,
        [1., 0.61, 0.09],
    );
    let chimney = p + V::new(-0.49, y, -0.23);
    let height = if k == Industry { 1.45 } else { 0.72 };
    block(m, chimney, 0.22, height, 0.23, ROCK);
    block(m, chimney + V::Y * height, 0.27, 0.08, 0.28, WOOD);
    if k == Industry {
        block(m, p + V::new(0.51, 0., 0.79), 0.56, 0.51, 0.33, ROCK);
        block(
            m,
            p + V::new(0.51, 0.1, 0.96),
            0.35,
            0.32,
            0.04,
            [1., 0.31, 0.033],
        )
    }
    if matches!(k, Clinic | School) {
        let q = p + V::new(0., y, 0.42);
        block(m, q, 0.49, 0.83, 0.52, wall);
        roof(m, q + V::Y * 0.83, 0.64, 0.63, 0.44, roof_color);
        let sign = q + V::new(0., 0.53, 0.29);
        if k == Clinic {
            block(m, sign, 0.33, 0.095, 0.06, roof_color);
            block(m, sign - V::Y * 0.11, 0.095, 0.33, 0.06, roof_color)
        } else {
            m.ring(sign.to_array(), 0.12, 0.055, 0.16, 8, [1., 0.62, 0.09]);
        }
    }
}
#[path = "grounds.rs"]
mod grounds;
fn build(m: &mut Mesh, p: V, l: Lot, id: Id, w: f32, d: f32) {
    let k = l.kind;
    if k.road() {
        rect(m, p, 2., 2., color(k));
        if k == Stone {
            for a in 0..5 {
                for b in 0..5 {
                    rect(
                        m,
                        p + V::new(a as f32 * 0.4 - 0.8, 0.012, b as f32 * 0.4 - 0.8),
                        0.375,
                        0.375,
                        ROCK,
                    )
                }
            }
        } else {
            for s in [-1., 1.] {
                rect(
                    m,
                    p + V::new(0., 0.01, s * 0.92),
                    2.,
                    0.07,
                    [0.56, 0.32, 0.11],
                )
            }
        }
        return;
    }
    if !l.built() {
        rect(
            m,
            p + V::Z * (1. - d),
            2. * w - 0.08,
            2. * d - 0.08,
            if k.special() {
                [0.61, 0.49, 0.31]
            } else {
                color(k)
            },
        );
        if l.progress > 0 {
            block(m, p, 1.56, 0.1, 1.28, ROCK);
            for x in [-0.72, 0.72] {
                for z in [-0.57, 0.57] {
                    block(
                        m,
                        p + V::new(x, 0., z),
                        0.09,
                        l.progress as f32 * 0.19,
                        0.09,
                        WOOD,
                    )
                }
            }
            if l.progress >= 4 {
                block(m, p, 1.42, 0.61, 1.12, PLASTER)
            }
        }
        return;
    }
    grounds::draw(m, p, k, id, w, d)
}
fn stall(m: &mut Mesh, p: V) {
    for s in [-1., 1.] {
        for z in [-0.43, 0.43] {
            block(m, p + V::new(s * 0.69, 0., z), 0.065, 0.74, 0.065, WOOD)
        }
    }
    block(m, p + V::Z * 0.42, 1.48, 0.32, 0.41, WOOD);
    for i in 0..9 {
        let q = p + V::X * (i as f32 - 4.) * 0.185;
        let c = if i % 2 == 0 { BRICK } else { PLASTER };
        block(m, q + V::Y * 0.75, 0.185, 0.1, 1.22, c);
        block(m, q + V::new(0., 0.65, 0.6), 0.185, 0.12, 0.07, c);
        block(
            m,
            q + V::new(0., 0.33, 0.39),
            0.14,
            0.14,
            0.18,
            if i < 5 { BRICK } else { color(Homes) },
        )
    }
}
pub fn occluders(g: &Meadow) -> Vec<Id> {
    let cam = g.camera;
    if cam.radius > 15. || cam.pitch > 0.62 {
        return vec![];
    }
    let (s, c) = cam.yaw.sin_cos();
    g.city
        .world
        .lots
        .iter()
        .filter_map(|(&id, l)| {
            if floor(id) != g.layer || l.kind.road() || !l.built() {
                return None;
            }
            g.city
                .property(id)
                .into_iter()
                .any(|cell| {
                    let off = point(cell) - cam.target;
                    let depth = s * off.x + c * off.z;
                    depth > 0.4
                        && depth < cam.radius * cam.pitch.cos() + 0.9
                        && (off.x * c - off.z * s).abs() < 1.75
                        && depth * cam.pitch.tan() < 2.45
                })
                .then_some(id)
        })
        .collect()
}
pub fn buildings(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    for (&id, &l) in &g.city.world.lots {
        if floor(id) != g.layer || g.city.root(id) != id {
            continue;
        }
        let plot = g.city.world.plots.get(&id);
        let (w, d) = plot.map_or((1., 1.), |r| (r.width as f32, r.depth as f32));
        let mut p = point(id);
        let front = plot
            .map(|r| r.front)
            .or_else(|| g.city.door(id))
            .map(|i| (point(i) - point(id)) * 0.5);
        if let Some(r) = plot {
            let cells = r.cells(id);
            p = (point(cells[0]) + point(*cells.last().unwrap())) * 0.5 + front.unwrap() * (d - 1.);
        }
        let start = m.0.len();
        if g.hidden.binary_search(&id).is_ok() {
            for cell in g.city.property(id) {
                rect(&mut m, point(cell), 1.98, 1.98, [0.42, 0.38, 0.25]);
            }
            continue;
        }
        if g.layer == 3 && l.built() && l.kind == Homes {
            for i in g.city.property(id) {
                heights_view::loft(&mut m, point(i));
            }
            continue;
        }
        build(&mut m, p, l, id, w, d);
        if let Some(front) = front.filter(|_| !l.kind.road()) {
            for v in &mut m.0[start..] {
                let side = V::new(front.z, 0., -front.x);
                let x = (v[0] - p.x)
                    * if (point(id) - p).dot(side) > 0. {
                        -1.
                    } else {
                        1.
                    };
                let z = v[2] - p.z;
                v[0] = p.x + x * front.z + z * front.x;
                v[2] = p.z + z * front.z - x * front.x;
            }
        }
    }
    keep_view::draw(g, &mut m);
    street_view::draw(g, &mut m);
    m
}
pub fn brush(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    keep_view::preview(g, &mut m);
    if g.estate.is_some() {
        return m;
    }
    street_view::preview(g, &mut m);
    if let Some(id) = g
        .selected
        .filter(|&i| floor(i) == g.layer && g.city.estate_at(i).is_none())
    {
        if let Some(plot) = g.city.world.plots.get(&g.city.root(id)) {
            rect(
                &mut m,
                point(plot.front) + V::Y * 0.08,
                0.58,
                0.58,
                color(Inspect),
            );
        }
        for i in g.city.property(id) {
            outline(&mut m, i, color(Inspect))
        }
    }
    if g.hover.is_some_and(|i| g.city.estate_at(i).is_some())
        && matches!(g.tool, Inspect | Erase)
        && g.build.is_none()
        && g.breach.tab.is_none()
        && g.lantern.tab.is_none()
    {
        return m;
    }
    if g.lantern.tab == Some(lantern::Tab::Street) && !g.lantern.look {
        return m;
    }
    if let Some(b) = g.hover.filter(|&i| floor(i) == g.layer) {
        let a = g.stroke.unwrap_or(b);
        if let Some(tool) = g.build {
            match g.city.layer_preview(a, b, tool) {
                Ok(ids) => {
                    let tint = if tool == Build::Remove {
                        color(Erase)
                    } else {
                        [0.034, 0.61, 0.46]
                    };
                    for i in ids {
                        rect(&mut m, point(i) + V::Y * 0.056, 1.91, 1.91, tint);
                        outline(&mut m, i, color(Inspect));
                    }
                }
                Err(_) => {
                    for i in area(a, b, Inspect) {
                        outline(&mut m, i, color(Erase));
                    }
                }
            }
            return m;
        }
        if g.tool.special() {
            if let Some(plot) = g.city.placement(a, g.tool) {
                rect(
                    &mut m,
                    point(plot.front) + V::Y * 0.08,
                    0.58,
                    0.58,
                    color(Inspect),
                );
                rect(
                    &mut m,
                    (point(a) + point(plot.front)) * 0.5 + V::Y * 0.08,
                    0.42,
                    0.42,
                    color(Inspect),
                );
                for i in plot.cells(a) {
                    rect(&mut m, point(i) + V::Y * 0.058, 1.95, 1.95, color(g.tool));
                    outline(&mut m, i, PLASTER)
                }
            } else {
                if let Some(plot) = g.city.preview_site(a, g.tool) {
                    for i in plot.cells(a) {
                        outline(&mut m, i, color(Erase));
                    }
                } else {
                    outline(&mut m, a, color(Erase))
                }
            }
            return m;
        }
        for id in area(a, b, g.tool) {
            if matches!(g.tool, Inspect | Erase) {
                for i in g.city.property(id) {
                    outline(&mut m, i, color(g.tool))
                }
                continue;
            }
            let c = color(g.tool);
            let occupied = !g.city.can_zone(id, g.tool)
                || g.city.root(id) != id
                || g.city.world.lots.get(&id).is_some_and(|l| {
                    if l.kind.road() {
                        !g.tool.road()
                    } else {
                        l.progress > 0
                    }
                });
            if occupied {
                outline(&mut m, id, BRICK)
            } else {
                rect(&mut m, point(id) + V::Y * 0.046, 1.94, 1.94, c);
                outline(&mut m, id, [0.93, 0.94, 0.73])
            }
        }
    }
    m
}
fn outline(m: &mut Mesh, id: Id, c: Color) {
    for s in [-1., 1.] {
        rect(m, point(id) + V::new(s * 0.94, 0.064, 0.), 0.08, 1.96, c);
        rect(m, point(id) + V::new(0., 0.064, s * 0.94), 1.96, 0.08, c)
    }
}
// The default template has three open water cells between the two landings.
// Custom crossings keep their bank markers without covering player buildings.
fn ferry(g: &Meadow, m: &mut Mesh) {
    let Some(([a, b], sailing)) = g.city.ferry_crossing() else {
        return;
    };
    let lamp = if sailing {
        [0.18, 0.95, 0.74]
    } else {
        [1., 0.33, 0.08]
    };
    for id in [a, b] {
        if floor(id) != g.layer {
            continue;
        }
        let post = point(id) + V::new(0., 0., -0.78);
        block(m, post, 0.11, 1.05, 0.11, WOOD);
        block(m, post + V::Y * 0.94, 0.31, 0.29, 0.31, lamp);
        block(m, post + V::Y * 1.23, 0.37, 0.07, 0.37, SLATE);
    }
    let left = a.min(b);
    if floor(left) != g.layer || a.abs_diff(b) != 4 || a / SIDE != b / SIDE {
        return;
    }
    let center = point(left + 2) + V::Y * 0.03;
    let clear = |row: i32| {
        (1..4).all(|dx| {
            let Some(local) = tile(
                i32::from(left % SIDE) + dx,
                i32::from(left % PLANE / SIDE) + row,
            ) else {
                return false;
            };
            let id = local + g.layer * PLANE;
            !g.city.world.lots.contains_key(&id)
                && !g.city.castle_reserved(id)
                && !g.city.world.strata.trees.contains(&id)
                && g.city.ready(id)
        })
    };
    if !clear(0) {
        return;
    }
    let mut lo = 0;
    let mut hi = 0;
    while lo > -2 && clear(lo - 1) {
        lo -= 1
    }
    while hi < 3 && clear(hi + 1) {
        hi += 1
    }
    let water = center + V::Z * (lo + hi) as f32;
    let length = (hi - lo + 1) as f32 * 2.;
    rect(m, water, 6., length, [0.035, 0.32, 0.45]);
    rect(m, water + V::Y * 0.005, 4.8, length, [0.026, 0.24, 0.38]);
    for i in 0..25 {
        let p = water
            + V::new(
                (noise(i) - 0.5) * 4.6,
                0.012,
                (noise(i + 87) - 0.5) * (length - 0.3),
            );
        rect(m, p, 0.25 + noise(i + 1) * 0.48, 0.038, [0.27, 0.73, 0.81]);
    }
    for side in [-1., 1.] {
        let pier = center + V::X * side * 2.48;
        for n in -2..=2 {
            block(
                m,
                pier + V::Z * n as f32 * 0.3,
                1.16,
                0.115,
                0.27,
                [0.48, 0.26, 0.1],
            );
        }
        for end in [-0.69, 0.69] {
            block(
                m,
                pier + V::new(-side * 0.49, 0., end),
                0.14,
                0.44,
                0.14,
                WOOD,
            );
        }
    }
    let phase = if sailing {
        (g.time() * 0.14).cos()
    } else {
        -1.
    };
    let boat = center + V::X * phase * 1.02;
    block(m, boat, 1.65, 0.22, 0.81, WOOD);
    block(m, boat + V::Y * 0.22, 1.84, 0.10, 0.92, [0.76, 0.44, 0.16]);
    block(m, boat + V::Y * 0.32, 0.07, 1.19, 0.07, WOOD);
    for i in [-1., 1.] {
        block(
            m,
            boat + V::new(i * 0.49, 0.32, 0.),
            0.38,
            0.29,
            0.43,
            [0.9, 0.61, 0.23],
        );
    }
    if sailing {
        for i in 0..6 {
            let width = 0.83 - 0.11 * i as f32;
            block(
                m,
                boat + V::new(width * 0.5, 0.67 + 0.13 * i as f32, 0.),
                width,
                0.13,
                0.06,
                if i % 2 == 0 { PLASTER } else { BRICK },
            );
        }
    }
}
pub fn people(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    ferry(g, &mut m);
    keep_view::actors(g, &mut m);
    lantern::actors(g, &mut m);
    let e = &g.city.world.economy;
    let mut occupied = std::collections::BTreeSet::new();
    for (&farm, r) in &e.deliveries {
        if r.at >= SIZE || r.next >= SIZE || floor(r.at) != g.layer {
            continue;
        }
        let p = point(r.at).lerp(point(r.next), g.clock) + V::Y * 0.018;
        block(&mut m, p + V::Y * 0.09, 0.38, 0.14, 0.38, WOOD);
        for x in [-0.15, 0.15] {
            for z in [-0.15, 0.15] {
                block(&mut m, p + V::new(x, 0., z), 0.09, 0.16, 0.09, SLATE);
            }
        }
        if r.picked {
            block(&mut m, p + V::Y * 0.23, 0.33, 0.21, 0.33, color(Industry));
        }
        if r.blocked || g.follow == Some(Focus::Freight(farm)) {
            m.ring(
                (p + V::Y * 0.63).to_array(),
                0.02,
                0.12,
                0.19,
                6,
                if r.blocked {
                    color(Erase)
                } else {
                    color(Inspect)
                },
            );
        }
    }
    for (&id, r) in &e.residents {
        if g.city.is_guard(id) {
            continue;
        }
        if r.at >= SIZE || r.next >= SIZE || floor(r.at) != g.layer {
            continue;
        }
        let a = point(r.at);
        let delta = point(r.next) - a;
        let dwarf = g.city.family(r.home).1 || g.city.mixed(r.home) && id.is_multiple_of(2);
        let mut pos = a + delta * g.clock + V::Y * 0.016;
        if r.target.is_none() && !g.city.evacuating(id) && g.follow != Some(Focus::Person(id)) {
            continue;
        }
        for j in 0..32 {
            let lane = (hash(id as u32).wrapping_add(j)) % 32;
            let offset = |v: u32| {
                if v < 2 {
                    -0.78 + v as f32 * 0.27
                } else {
                    0.51 + (v - 2) as f32 * 0.27
                }
            };
            let candidate = pos + V::new(offset(lane % 4), 0., (lane / 4) as f32 * 0.22 - 0.77);
            pos = candidate;
            if occupied.insert((
                (candidate.x * 4.).round() as i32,
                (candidate.z * 4.).round() as i32,
            )) {
                break;
            }
            pos = a + delta * g.clock + V::Y * 0.016;
        }
        let (s, c) = delta.z.atan2(delta.x).sin_cos();
        if g.follow == Some(Focus::Person(id)) {
            m.ring(
                (pos + V::Y * 0.68).to_array(),
                0.01,
                0.1,
                0.16,
                6,
                color(Inspect),
            );
        }
        let elf = g.city.elves(r.home);
        if elf {
            m.ring(
                (pos + V::Y * 0.42).to_array(),
                0.12,
                0.,
                0.23,
                6,
                [0.05, 0.64, 0.49],
            );
        }
        let start = m.0.len();
        if g.camera.radius > 36. {
            m.ring(
                pos.to_array(),
                0.064,
                0.057,
                if dwarf { 0.29 } else { 0.43 },
                5,
                if dwarf { BRICK } else { SLATE },
            );
        } else {
            crate::actors::walker(
                &mut m,
                if r.at == r.next {
                    0.
                } else {
                    g.time() * 1.24 + noise(id as u32)
                },
                dwarf,
                g.city.world.seed.wrapping_add(id as u32),
            );
            for v in &mut m.0[start..] {
                let x = v[0] * 0.22;
                let z = v[2] * 0.22;
                v[0] = pos.x + c * x - s * z;
                v[2] = pos.z + s * x + c * z;
                v[1] = pos.y + v[1] * height_scale(dwarf);
            }
        }
    }
    m
}

fn height_scale(dwarf: bool) -> f32 {
    if dwarf {
        0.177
    } else {
        0.22
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_current_level_draws_properties() {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&t);
        let base = tile(32, 47).unwrap();
        let below = base + PLANE;
        g.city.build_layer(below, below, Build::Stairs).unwrap();
        let surface = buildings(&g).0.len();
        assert!(surface > 0);
        g.city
            .build_layer(below + 1, below + 2, Build::Dig)
            .unwrap();
        g.city.edit(below + 1, below + 2, Road);
        assert_eq!(surface, buildings(&g).0.len());
        g.layer = 1;
        assert!(buildings(&g).0.len() > surface);
        assert_eq!(point(base), point(below));
        g.layer = 2;
        assert!(buildings(&g).0.is_empty());
    }
    #[test]
    fn strata_keep_the_pick_plane_clear() {
        for layer in 1..=3 {
            let m = strata_ground(layer);
            assert!(!m.0.is_empty());
            assert!(m.0.iter().all(|v| v[1] < point(0).y));
        }
    }
    #[test]
    fn proportions() {
        let height = |dwarf: bool| {
            let mut m = Mesh::default();
            crate::actors::walker(&mut m, 0.25, dwarf, 46);
            m.0.iter()
                .map(|v| v[1] * height_scale(dwarf))
                .fold(0., f32::max)
        };
        let human = height(false);
        let dwarf = height(true);
        assert!(
            human < 0.63 && human > 0.36 && dwarf < human * 0.8 && dwarf > human * 0.55,
            "human {human} dwarf {dwarf}"
        );
    }
}
