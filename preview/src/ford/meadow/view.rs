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
pub fn land() -> Mesh {
    let mut m = Mesh::default();
    rect(&mut m, V::Y * 0.46, 520., 520., [0.19, 0.38, 0.077]);
    for id in 0..SIZE {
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
    for id in 0..SIZE {
        if g.city.world.lots.contains_key(&id) {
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
    let wall = if k == Industry {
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
            if l.kind.road() || !l.built() {
                return None;
            }
            let off = point(id) - cam.target;
            let depth = s * off.x + c * off.z;
            (depth > 0.4
                && depth < cam.radius * cam.pitch.cos() + 0.9
                && (off.x * c - off.z * s).abs() < 1.75
                && depth * cam.pitch.tan() < 2.45)
                .then_some(id)
        })
        .collect()
}
pub fn buildings(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    for (&id, &l) in &g.city.world.lots {
        if g.city.root(id) != id {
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
            rect(&mut m, p, 1.88, 1.88, [0.42, 0.38, 0.25]);
            continue;
        }
        build(&mut m, p, l, id, w, d);
        if let Some(front) = front.filter(|_| !l.kind.road()) {
            for v in &mut m.0[start..] {
                let x = v[0] - p.x;
                let z = v[2] - p.z;
                v[0] = p.x + x * front.z + z * front.x;
                v[2] = p.z + z * front.z - x * front.x;
            }
        }
    }
    m
}
pub fn brush(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    if let Some(id) = g.selected {
        for i in g.city.property(id) {
            outline(&mut m, i, color(Inspect))
        }
    }
    if let Some(b) = g.hover {
        let a = g.stroke.unwrap_or(b);
        if g.tool.special() {
            if let Some(plot) = g.city.placement(a, g.tool) {
                for i in plot.cells(a) {
                    rect(&mut m, point(i) + V::Y * 0.058, 1.95, 1.95, color(g.tool));
                    outline(&mut m, i, PLASTER)
                }
            } else {
                outline(&mut m, a, color(Erase))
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
            let occupied = g.city.root(id) != id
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
pub fn people(g: &Meadow) -> Mesh {
    let mut m = Mesh::default();
    for (&id, l) in &g.city.world.lots {
        if l.kind != Homes || !l.built() {
            continue;
        }
        let Some(d) = g.city.door(id) else { continue };
        let (members, dwarf) = g.city.family(id);
        let p = point(d);
        if p.distance(g.camera.target) > g.camera.radius * 1.3 + 85. {
            continue;
        }
        for j in 0..members.min(2) {
            let links = &g.routes[(id as usize + j as usize) % 2];
            let mut path = [d; 65];
            let mut len = 0;
            while len < 64 {
                let next = links[path[len] as usize];
                if next == SIZE || next == path[len] {
                    break;
                }
                len += 1;
                path[len] = next;
            }
            if len == 0 {
                if let Some(end) = adjacent(d).find(|&i| g.city.network[i as usize] != SIZE) {
                    path[1] = end;
                    len = 1
                }
            }
            let travel = len.max(1) as f32;
            let phase = (g.time() * 0.23 + (noise(id as u32) * 2. + j as f32) * travel)
                .rem_euclid(2. * travel);
            let dir = if phase < travel { 1. } else { -1. };
            let at = travel - (phase - travel).abs();
            let step = (at as usize).min(len.saturating_sub(1));
            let a = point(path[step]);
            let delta = point(path[step + 1]) - a;
            let lane = (if id / SIDE > d / SIDE { -1. } else { 1. })
                * (0.21 + 0.24 * j as f32 + noise(id as u32 + 157) * 0.13);
            let side = V::new(lane, 0.024, lane);
            let pos = a + delta * (at - step as f32) + side;
            let (s, c) = (delta.z * dir).atan2(delta.x * dir).sin_cos();
            if pos.distance(g.camera.target) > g.camera.radius * 1.45 + 4. {
                continue;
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
                    g.time() * 1.24 + id as f32,
                    dwarf,
                    g.city.world.seed.wrapping_add(id as u32 + j),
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
        if m.0.len() > 420000 {
            break;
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
