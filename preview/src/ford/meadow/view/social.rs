//! Street-facing neighborhood venues. Same origin, mirror & terrace as the other workplaces.
#[path = "athletes.rs"]
mod athletes;
pub(super) mod taproom;
use super::institutions::landmarks::{flag, halo};
use super::*;
const CREAM: Color = [0.98, 0.86, 0.55];
const COPPER: Color = [0.85, 0.39, 0.052];
const EMERALD: Color = [0.014, 0.34, 0.239];
const BERRY: Color = [0.53, 0.035, 0.114];
const DARK: Color = [0.033, 0.057, 0.063];

fn trim(kind: &str) -> Color {
    match kind {
        "Tavern" => BRICK,
        "Pub" => [0.08, 0.285, 0.06],
        "Bakery" => COPPER,
        "Inn" => [0.036, 0.167, 0.39],
        "Tea house" => EMERALD,
        "Brewery" => [0.48, 0.19, 0.048],
        "Banquet hall" => [0.28, 0.05, 0.39],
        _ => BERRY,
    }
}

fn table(m: &mut Mesh, q: V) {
    m.ring(q.to_array(), 0.065, 0.045, 0.23, 6, WOOD);
    m.ring((q + V::Y * 0.23).to_array(), 0.21, 0.21, 0.037, 9, PLASTER);
    for sign in [-1., 1.] {
        block(m, q + V::X * sign * 0.28, 0.137, 0.154, 0.22, WOOD);
        m.ring(
            (q + V::new(0.119 * sign, 0.268, 0.)).to_array(),
            0.027,
            0.04,
            0.06,
            6,
            CREAM,
        );
    }
}

fn keg(m: &mut Mesh, p: V) {
    for (y, r, s, h, c) in [
        (0., 0.15, 0.188, 0.22, WOOD),
        (0.22, 0.188, 0.15, 0.22, WOOD),
        (0.065, 0.174, 0.18, 0.036, DARK),
        (0.34, 0.18, 0.174, 0.036, DARK),
        (0.44, 0.148, 0., 0.016, COPPER),
    ] {
        m.ring((p + V::Y * y).to_array(), r, s, h, 8, c);
    }
}

pub(super) fn draw(
    m: &mut Mesh,
    p: V,
    (w, d): (f32, f32),
    id: Id,
    style: u8,
    grade: u8,
    kind: &str,
) {
    let n = noise(id.into());
    let tint = trim(kind);
    let floor = p + V::Z * (1. - d);
    block(m, floor, 1.962 * w, 0.053, 1.96 * d, [0.39, 0.29, 0.18]);
    if kind == "Skyball arena" {
        arena(m, floor + V::Y * 0.053, w, d);
        return;
    }
    let width = (w * 0.79).min(1.49);
    let tap = matches!(kind, "Tavern" | "Pub").then_some(venues::Taproom {
        wide: w > 1.,
        deep: d > 1.,
    });
    let depth = tap.map_or((d * 0.62).min(1.27), |plan| taproom::half(plan).z);
    let q = floor + V::new(0., 0.055, -(d - depth) * 0.49);
    let stone = style == 1;
    let elf = style == 2;
    let h =
        0.79 + if matches!(kind, "Inn" | "Banquet hall") {
            0.6
        } else {
            0.
        } + f32::from(grade) * 0.38;
    let wall = if stone {
        ROCK
    } else {
        PLASTER.map(|v| v * (0.81 + n * 0.18))
    };
    block(m, q, width * 2., h, depth * 2., wall);
    let door = q + V::Z * depth;
    for side in [-1., 1.] {
        let frame = door + V::X * side * (width - 0.043);
        block(m, frame, 0.085, h, 0.105, WOOD);
        let win = door + V::X * width * 0.58 * side;
        for level in 0..=u8::from(h > 1.22) {
            let a = win + V::Y * (0.24 + f32::from(level) * 0.6);
            block(m, a, 0.29, 0.285, 0.06, DARK);
            block(m, a + V::new(0., 0.028, 0.023), 0.235, 0.222, 0.024, CREAM);
            block(m, a + V::Z * 0.04, 0.034, 0.285, 0.03, WOOD);
        }
    }
    block(m, door, 0.38, 0.54, 0.07, WOOD);
    block(m, door + V::Z * 0.042, 0.28, 0.5, 0.063, DARK);
    let top = q + V::Y * h;
    block(
        m,
        top - V::Y * 0.06,
        width * 2. + 0.15,
        0.07,
        depth * 2. + 0.13,
        WOOD,
    );
    if elf || kind == "Tea house" {
        for (y, r, s, c) in [(0., 1., 0.69, tint), (0.24, 0.76, 0.07, EMERALD)] {
            let a = m.0.len();
            m.ring(
                (top + V::Y * y).to_array(),
                r,
                s,
                if y == 0. { 0.24 } else { 0.58 },
                8,
                c,
            );
            for v in &mut m.0[a..] {
                v[0] = q.x + (v[0] - q.x) * (width + 0.13) * 1.06;
                v[2] = q.z + (v[2] - q.z) * (depth + 0.075) * 1.01;
            }
        }
        m.ring((top + V::Y * 0.82).to_array(), 0.083, 0., 0.21, 6, COPPER);
    } else {
        roof(
            m,
            top,
            2. * width + 0.22,
            2. * depth + 0.17,
            if stone { 0.35 } else { 0.58 },
            if stone { SLATE } else { tint },
        );
        let chimney = top + V::new(width * 0.58, 0., -depth * 0.56);
        block(m, chimney, 0.235, 0.65, 0.235, ROCK);
        block(m, chimney + V::Y * 0.65, 0.287, 0.082, 0.29, WOOD);
    }
    // Striped cloth valance and a hanging lantern above the counter.
    let length = (d - depth) * 1.38;
    let reach = length.min(0.56);
    for j in 0..7 {
        let a = door + V::new((j as f32 - 3.5) * width * 0.24, 0.715, 0.);
        let b = a + V::X * width * 0.24;
        let offset = V::new(0., -0.13, reach);
        let c = if j % 2 == 0 { tint } else { CREAM };
        quad(m, [a, b, b + offset, a + offset], c);
        block(
            m,
            (a + b) * 0.5 + offset - V::Y * 0.072,
            width * 0.24,
            0.072,
            0.035,
            c,
        );
    }
    let post = door + V::new(width - 0.06, 0., reach * 0.72);
    block(m, post, 0.056, 0.72, 0.056, WOOD);
    block(m, post + V::Y * 0.68, 0.14, 0.16, 0.14, [1., 0.54, 0.04]);
    m.ring((post + V::Y * 0.84).to_array(), 0.12, 0., 0.11, 6, SLATE);
    if matches!(kind, "Brewery" | "Tavern" | "Pub") {
        if kind == "Brewery" || d < 2. {
            keg(m, door + V::new(-width * 0.68, 0., 0.24));
        }
        if kind == "Brewery" {
            m.ring((top + V::X * 0.33).to_array(), 0.27, 0.24, 0.77, 9, COPPER);
            m.ring(
                (top + V::new(0.33, 0.77, 0.)).to_array(),
                0.24,
                0.066,
                0.24,
                9,
                COPPER,
            );
        }
    } else if kind == "Bakery" {
        let counter = door + V::new(-width * 0.52, 0., 0.32);
        block(m, counter, 0.54, 0.23, 0.25, WOOD);
        for i in -1..=1 {
            let a = counter + V::new(i as f32 * 0.14, 0.23, 0.);
            block(m, a, 0.115, 0.063, 0.195, COPPER);
            block(m, a + V::Y * 0.063, 0.066, 0.016, 0.165, CREAM);
        }
    } else if kind == "Inn" || kind == "Banquet hall" {
        flag(m, top + V::new(-width * 0.59, 0.35, depth * 0.65), tint);
    }
    if let Some(plan) = tap {
        taproom::patio(m, q, plan, tint);
    } else if length > 1. {
        for side in [-1., 1.] {
            table(m, door + V::new(width * side * 0.53, 0., length - 0.37));
        }
        if n > 0.37 {
            let a = door + V::new(width * 0.53, 0., length - 0.37);
            block(m, a, 0.036, 0.83, 0.036, WOOD);
            m.ring((a + V::Y * 0.78).to_array(), 0.425, 0.052, 0.165, 8, tint);
        }
    }
}

fn oval(m: &mut Mesh, p: V, (w, d): (f32, f32), r: f32, s: f32, h: f32, col: Color) {
    let a = m.0.len();
    m.ring(p.to_array(), r, s, h, 20, col);
    for v in &mut m.0[a..] {
        v[0] = p.x + (v[0] - p.x) * w;
        v[2] = p.z + (v[2] - p.z) * d;
    }
}

// Covered ground-floor stalls, open stands above and two suspended goals.
pub(super) fn distant_arena(m: &mut Mesh, p: V, w: f32, d: f32) {
    let q = p + V::Z * (1. - d);
    oval(m, q, (w, d), 0.78, 0.94, 1.14, BRICK);
    oval(m, q + V::Y * 1.14, (w, d), 0.94, 0.7, 0.002, CREAM);
    oval(m, q + V::Y * 1.14, (w, d), 0.7, 0., 0.001, EMERALD);
}
// The tiers need open centres. Mesh::ring closes its top, which would
// hide both the smaller terraces and the pitch beneath the highest rim.
fn terrace_band(
    m: &mut Mesh,
    center: V,
    width: f32,
    depth: f32,
    outer: f32,
    inner: f32,
    color: Color,
) {
    let at = |i: usize, r: f32| {
        let (x, z) = (std::f32::consts::TAU * (i % 48) as f32 / 48.).sin_cos();
        (center + V::new(x * width * r, 0., z * depth * r)).to_array()
    };
    for i in 0..48 {
        m.tri(at(i, outer), at(i + 1, outer), at(i, inner), color);
        if inner > 0. {
            m.tri(at(i + 1, outer), at(i + 1, inner), at(i, inner), color);
        }
    }
}

pub(super) fn arena(m: &mut Mesh, p: V, w: f32, d: f32) {
    let n = 16;
    for i in 0..n {
        let (x, z) = (std::f32::consts::TAU * i as f32 / n as f32).sin_cos();
        let a = p + V::new(x * w * 0.78, 0., z * d * 0.78);
        block(m, a, 0.09, 0.7, 0.09, ROCK);
        block(m, a + V::Y * 0.56, 0.145, 0.135, 0.145, COPPER);
        if i % 2 == 1 {
            block(m, a, 0.23, 0.21, 0.21, WOOD);
            block(
                m,
                a + V::Y * 0.21,
                0.24,
                0.06,
                0.22,
                if i % 4 == 1 { BRICK } else { EMERALD },
            );
        }
    }
    oval(m, p, (w, d), 0.79, 0.96, 0.19, SLATE); // stall footing
    let q = p + V::Y * 0.72;
    oval(m, q - V::Y * 0.12, (w, d), 0.77, 0.92, 0.12, WOOD);
    for (r, s, h, c) in [
        (0.94, 0.89, 0.4, BRICK),
        (0.89, 0.83, 0.35, CREAM),
        (0.83, 0.77, 0.3, SLATE),
        (0.77, 0.7, 0.21, WOOD),
        (0.7, 0., 0.13, EMERALD),
    ] {
        for i in 0..48 {
            let edge = |j: usize| {
                let (x, z) = (std::f32::consts::TAU * (j % 48) as f32 / 48.).sin_cos();
                q + V::new(x * w * r, 0., z * d * r)
            };
            let (a, b) = (edge(i), edge(i + 1));
            quad(m, [a, b, b + V::Y * h, a + V::Y * h], c);
        }
        terrace_band(m, q + V::Y * (h + 0.001), w, d, r, s, c);
    }
    let turf = q + V::Y * 0.136;
    terrace_band(m, turf, w, d, 0.675, 0.658, CREAM);
    terrace_band(m, turf, w, d, 0.189, 0.174, CREAM);
    for sign in [-1., 1.] {
        block(
            m,
            turf + V::Z * sign * 0.425 * d,
            0.037,
            0.004,
            0.47 * d,
            CREAM,
        );
        terrace_band(m, turf + V::X * w * sign * 0.535, w, d, 0.095, 0.082, CREAM);
    }
    for s in [-1., 1.] {
        let end = q + V::X * w * 0.59 * s;
        block(m, end, 0.055, 0.72, 0.055, WOOD);
        halo(m, end + V::Y * 0.92, 0.24, V::Z, COPPER);
        let start = m.0.len();
        flag(
            m,
            q + V::new(w * s * 0.65, 0.35, d * 0.6),
            if s < 0. { BERRY } else { EMERALD },
        );
        if s > 0. {
            for v in &mut m.0[start..] {
                v[0] = 2. * (q.x + w * 0.65) - v[0];
            }
        }
    }
}

pub(super) fn package(m: &mut Mesh, dwarf: bool) {
    let p = V::new(-0.28, if dwarf { 0.72 } else { 0.97 }, 0.);
    block(m, p, 0.36, 0.42, 0.48, WOOD);
    for s in [-1., 1.] {
        block(m, p + V::Z * (0.15 * s), 0.39, 0.435, 0.055, CREAM);
    }
}
pub(super) fn spectator(g: &Meadow, id: Id, seat: u32, m: Option<&mut Mesh>) -> Option<(V, V)> {
    let site = g.city.world.services.sites.get(&id)?;
    let cells = site.kind.cells(id)?;
    let mut center = (point(cells[0]) + point(*cells.last()?)) * 0.5;
    if g.layer == 0 {
        center.y += homestead::level(g, &cells);
    }
    let sport = g.city.sport_at(id)?;
    let local = super::interior::workplace::sports::ticket(site.kind, seat, site.grandstand)?;
    let front = site.road.map_or(V::Z, |road| {
        let delta = point(road) - center;
        if delta.x.abs() > delta.z.abs() {
            V::X * delta.x.signum()
        } else {
            V::Z * delta.z.signum()
        }
    });
    let right = V::new(front.z, 0., -front.x);
    let delta = right * local.x + front * local.z;
    let live_mesh = m.filter(|_| seat == 0 && g.city.fixture_live(id));
    if site.kind != services::Kind::Arena {
        if let Some(mesh) = live_mesh {
            if let Some(marks) = g.city.sport_marks(id) {
                let (_, start, end) = sport.schedule();
                let progress = (f32::from(g.city.minute() - start) + 2. * g.time().fract())
                    / f32::from(end - start);
                let offset = mesh.0.len();
                athletes::draw(mesh, site.kind, g.time(), progress, marks);
                for v in &mut mesh.0[offset..] {
                    let pos = center + right * v[0] + V::Y * v[1] + front * v[2];
                    v[..3].copy_from_slice(&pos.to_array());
                }
            }
        }
        return Some((center + delta + V::Y * local.y, -delta));
    }
    let along = V::Z;
    let side = V::X;
    let (w, d) = (3., 3.);
    if let Some(mesh) = live_mesh {
        let t = g.time() * 2.;
        let a = center + side * (w * 0.61 * t.sin()) + V::Y * (1.695 + 0.48 * t.cos().powi(2));
        // Two club pennants follow the ball in opposing arcs.
        for (sign, color) in [(-1., BERRY), (1., EMERALD)] {
            let player = center
                + side * (sign * w * 0.32 * t.cos())
                + along * (sign * d * 0.26)
                + V::Y * (1.18 + 0.15 * (t * 2. + sign).sin());
            mesh.ring(player.to_array(), 0.119, 0.06, 0.23, 6, color);
            mesh.ring(
                (player + V::Y * 0.23).to_array(),
                0.08,
                0.046,
                0.115,
                6,
                COPPER,
            );
            for wing in [-1., 1.] {
                let tip = player + along * wing * 0.19 + V::Y * (0.18 + 0.065 * (t * 5.).sin());
                mesh.tri(
                    (player + V::Y * 0.145).to_array(),
                    tip.to_array(),
                    (player + side * sign * 0.23 + V::Y * 0.12).to_array(),
                    CREAM,
                );
            }
        }
        mesh.ring(a.to_array(), 0.114, 0., 0.116, 7, CREAM);
        mesh.ring((a - V::Y * 0.115).to_array(), 0., 0.114, 0.115, 7, COPPER);
    }
    Some((center + delta + V::Y * local.y, -delta))
}
#[test]
fn venue_roofs_and_market_stands_fit_the_footprint() {
    for k in [
        "Skyball arena",
        "Pub",
        "Restaurant",
        "Bakery",
        "Inn",
        "Tavern",
        "Tea house",
        "Brewery",
        "Banquet hall",
    ] {
        for style in 0..3 {
            for (w, d) in [(1., 1.), (1., 3.), (2., 2.), (3., 1.)] {
                let mut m = Mesh::default();
                draw(&mut m, V::ZERO, (w, d), 103, style, 0, k);
                assert!(!m.0.is_empty());
                for v in m.0 {
                    assert!(
                        v[0].abs() <= w && (v[2] - 1. + d).abs() <= d,
                        "{k} {style} {w} {d} {v:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn arena_tiers_never_cap_the_pitch() {
    let mut m = Mesh::default();
    arena(&mut m, V::Y * 0.08, 3., 3.);
    let mut turf = false;
    for t in m.0.as_chunks::<3>().0 {
        if t.iter().all(|v| v[1] > 0.92) && t.iter().any(|v| v[0].hypot(v[2]) < 0.05) {
            assert!(
                t.iter().all(|v| v[1] < 0.94),
                "A raised tier covers the pitch: {t:?}"
            );
            turf = true;
        }
    }
    assert!(turf);
}
