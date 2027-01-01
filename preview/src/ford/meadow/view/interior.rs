//! Close zoom replaces only the focused building shell. Keep parcel gardens,
//! thresholds and raised foundations, including the canopy bridges below the floor.
use super::*;
use services::Kind;
pub(in crate::ford::meadow) mod home;
pub(super) mod visit;
pub(super) mod workplace;
use std::f32::consts::FRAC_PI_4;

const OAK: Color = [0.48, 0.226, 0.085];
const INK: Color = [0.087, 0.065, 0.048];
const LINEN: Color = [0.95, 0.854, 0.648];
const BRASS: Color = [0.96, 0.573, 0.116];
const JADE: Color = [0.025, 0.328, 0.234];
const GLOW: Color = [19., 1., 0.];

pub(in crate::ford::meadow) fn interior_key(g: &Meadow) -> Option<(Id, i32)> {
    if let Some(root) = visit::room_for(g) {
        return Some((
            root,
            if g.first_person() {
                8
            } else {
                ((g.camera.yaw / FRAC_PI_4).round() as i32).rem_euclid(8)
            },
        ));
    }
    if g.camera.radius > 8. || g.in_district {
        return None;
    }
    let cam = g.surface_camera();
    if cam.radius > 8. {
        return None;
    }
    let target = cam.target;
    let cell = tile(
        ((target.x + SIDE as f32) * 0.5).floor() as i32,
        ((target.z + SIDE as f32) * 0.5).floor() as i32,
    )?;
    let mut result = None;
    let mut nearest = 2.36;
    for layer in [0, 1, 2, 3] {
        let y = point(cell).y
            + height(layer)
            + if layer == 0 {
                g.relief.rise(target)
            } else {
                0.
            };
        let distance = (target.y - y - 0.54).abs();
        if distance >= nearest {
            continue;
        }
        let id = cell + layer * PLANE;
        let root = if let Some(r) = g.city.service_at(id) {
            if g.city.world.services.sites[&r].progress < 6 {
                continue;
            }
            r
        } else {
            let r = g.city.root(id);
            if !g.city.world.plots.contains_key(&r)
                || !g.city.world.lots.get(&r).is_some_and(|l| l.built())
            {
                continue;
            }
            r
        };
        // The arena already has an open roof and its own spectator placements.
        if g.city.sport_at(root).is_some() {
            continue;
        }
        nearest = distance;
        result = Some((root, ((cam.yaw / FRAC_PI_4).round() as i32).rem_euclid(8)));
    }
    result
}

#[derive(Clone, Copy)]
struct Room {
    origin: V,
    scale: V,
    kind: Use,
    style: u8,
}
impl Room {
    fn new(origin: V, scale: V, kind: Use, style: u8) -> Self {
        Self {
            origin,
            scale,
            kind,
            style,
        }
    }
    fn at(self, x: f32, y: f32, z: f32) -> V {
        self.origin + V::new(x, y, z) * self.scale
    }
    fn finish(self, m: &mut Mesh, start: usize) {
        for v in &mut m.0[start..] {
            let p = self.at(v[0], v[1], v[2]);
            v[..3].copy_from_slice(&p.to_array());
        }
    }
}
fn rooms(g: &Meadow, p: V, id: Id) -> Vec<Room> {
    let plot = &g.city.world.plots[&id];
    let (w, d) = (plot.width as f32, plot.depth as f32);
    let kind = g.city.world.lots[&id].kind;
    let layer = floor(id);
    let mut style = if kind.special() {
        g.city.civic_style(id)
    } else {
        g.city.operator(id)
    };
    if style == 0 && !kind.special() && matches!(layer, 1 | 2) {
        style = layer as u8;
    }
    if kind == Homes {
        let dims = home::footprint(w, d);
        let base = match layer {
            0 => 0.15,
            2 => 0.082,
            _ => 0.09,
        };
        let material = if layer == 0 {
            g.city.home_design(id)
        } else {
            style
        };
        return vec![Room::new(
            p + V::new(0., base, dims.center),
            V::ONE,
            kind,
            material,
        )];
    }
    let z = if d >= 2. { -0.69 } else { -0.14 };
    let q = p + V::Z * z;
    let simple = |base: V, f: f32| Room::new(base + V::Y * 0.15, V::new(f, 1., f), kind, style);
    if kind.special() {
        return vec![if style == 0 {
            simple(q - V::Z * 0.35, 1.28)
        } else {
            Room::new(
                p + V::new(0., 0.151, 1. - d - 0.218),
                V::new(1.41, 1.32, 1.43),
                kind,
                style,
            )
        }];
    }
    if kind != Homes && style != 0 {
        // Orchards, mushroom beds and quarries are already open-air.
        if kind == Farms || kind == Industry && g.city.extraction(id) {
            return vec![];
        }
        let mut result = vec![];
        for i in 0..plot.width {
            if kind == Industry && i != plot.width / 2 {
                continue;
            }
            let at = p + V::new(
                2. * i as f32 + 1. - w,
                0.065,
                if kind == Industry { -0.224 } else { 0. },
            );
            result.push(Room::new(at, V::ONE, kind, style));
        }
        return result;
    }
    if kind == Industry && g.city.extraction(id) {
        return vec![];
    }
    vec![match kind {
        Farms if w > 1. => simple(p + V::new(1. - w, 0., -0.22), 0.77),
        Farms => simple(p - V::Z * 0.32, 0.59),
        Commerce => Room::new(q + V::Y * 0.04, V::ONE, kind, style),
        _ => simple(
            q,
            if w > 1. {
                0.96
            } else {
                0.68 + noise(id.into()) * 0.094
            },
        ),
    }]
}

fn eye(octant: i32, front: V, sign: f32) -> V {
    if octant == 8 {
        return V::ZERO;
    }
    let (x, z) = (octant as f32 * FRAC_PI_4).sin_cos();
    V::new(
        (x * front.z - z * front.x) * sign,
        0.,
        x * front.x + z * front.z,
    )
}

pub(super) fn reveal(g: &Meadow, m: &mut Mesh, start: usize, p: V, id: Id, front: Option<V>) {
    let Some((root, octant)) = interior_key(g) else {
        return;
    };
    if id != root {
        return;
    }
    let rooms = rooms(g, p, id);
    if rooms.is_empty() {
        return;
    }
    let front = front.unwrap_or(V::Z);
    let side = V::new(front.z, 0., -front.x);
    let sign = if (point(id) - p).dot(side) > 0. {
        -1.
    } else {
        1.
    };
    // Mesh uses unindexed triangles. Keep complete triangles only, so removing
    // an attic doesn't stretch a stray vertex to the next fence or tree.
    let footprint = home::footprint(
        g.city.world.plots[&id].width as f32,
        g.city.world.plots[&id].depth as f32,
    );
    let mut write = start;
    for i in (start..m.0.len()).step_by(3) {
        let position = |v: [f32; 6]| V::new(v[0], v[1], v[2]);
        let (a, b, c) = (position(m.0[i]), position(m.0[i + 1]), position(m.0[i + 2]));
        let center = (a + b + c) / 3.;
        let cut = rooms.iter().any(|room| {
            let offset = (center - room.origin) / room.scale;
            if a.y.max(b.y).max(c.y) <= room.origin.y + 0.001 {
                return false;
            }
            if room.kind == Commerce && room.style == 0 {
                // The rear stockroom starts just behind the striped canopy.
                return offset.x.abs() < 0.89 && (-0.55..0.817).contains(&offset.z);
            }
            if room.kind.special() && room.style != 0 {
                // These civic sites have side trees or obelisks intersecting
                // the roof. Replace both intact after the cut.
                return true;
            }
            if room.kind == Homes {
                let margin = if offset.y > 0.48 { 0.71 } else { 0.096 };
                return offset.x.abs() < footprint.half.x + margin
                    && offset.z.abs() < footprint.half.z + margin;
            }
            let margin = if room.kind.special() { 1.04 } else { 1.14 };
            offset.x.abs() < margin && offset.z.abs() < margin
        });
        if !cut {
            m.0.copy_within(i..i + 3, write);
            write += 3;
        }
    }
    m.0.truncate(write);
    let focus = rooms[0];
    if focus.kind.special() && focus.style != 0 {
        let w = g.city.world.plots[&id].width as f32;
        for s in [-1., 1.] {
            let at = focus.origin + V::new(s * (w - 0.46), -0.079, -0.74);
            if focus.style == 1 || focus.style == 3 && s < 0. {
                public_sites::stele(m, at, 1.47);
            } else {
                public_sites::arbor(m, at, 1.69, u32::from(id) + u32::from(s > 0.));
            }
        }
    }
    if focus.kind == Homes {
        home::furnish(
            m,
            focus,
            eye(octant, front, sign),
            id.into(),
            &home::plan(g, id),
        );
        return;
    }
    for (index, room) in rooms.into_iter().enumerate() {
        workplace::furnish(
            g,
            id,
            m,
            room,
            eye(octant, front, sign),
            u32::from(id) + index as u32,
        );
    }
}

fn table(m: &mut Mesh, p: V, w: f32, d: f32, h: f32) {
    for x in [-1., 1.] {
        for z in [-1., 1.] {
            block(
                m,
                p + V::new(x * (w * 0.5 - 0.032), 0., z * (d * 0.5 - 0.032)),
                0.038,
                h - 0.02,
                0.038,
                WOOD,
            );
        }
    }
    block(m, p + V::Y * (h - 0.031), w, 0.031, d, OAK);
    block(m, p + V::Y * (h - 0.04), w - 0.02, 0.011, d - 0.02, BRASS);
}
fn bed(m: &mut Mesh, p: V, cloth: Color) {
    table(m, p, 0.371, 0.724, 0.132);
    block(m, p + V::new(0., 0.1, -0.36), 0.392, 0.244, 0.039, WOOD);
    block(m, p + V::Y * 0.132, 0.352, 0.065, 0.696, LINEN);
    block(
        m,
        p + V::new(0., 0.195, -0.236),
        0.281,
        0.052,
        0.137,
        [1., 0.912, 0.783],
    );
    block(m, p + V::new(0., 0.168, 0.103), 0.366, 0.057, 0.489, cloth);
    for z in [0.252, 0.301] {
        block(m, p + V::new(0., 0.224, z), 0.364, 0.005, 0.021, LINEN);
    }
}
fn book(m: &mut Mesh, p: V) {
    block(m, p, 0.166, 0.009, 0.106, BRICK);
    for x in [-0.04, 0.04] {
        block(m, p + V::new(x, 0.009, 0.), 0.075, 0.012, 0.094, LINEN);
        for i in 0..4 {
            block(
                m,
                p + V::new(x, 0.021, i as f32 * 0.016 - 0.024),
                0.052,
                0.002,
                0.004,
                WOOD,
            );
        }
    }
}
fn bottle(m: &mut Mesh, p: V, c: Color) {
    m.ring(p.to_array(), 0.035, 0.033, 0.061, 8, c);
    m.ring((p + V::Y * 0.061).to_array(), 0.033, 0.014, 0.019, 8, c);
    m.ring((p + V::Y * 0.08).to_array(), 0.014, 0.014, 0.026, 8, BRASS);
}
fn shelf(m: &mut Mesh, p: V, seed: u32, books: bool) {
    block(m, p, 0.465, 0.556, 0.117, WOOD);
    for i in 0..3 {
        let q = p + V::new(0., 0.099 + 0.154 * i as f32, 0.082);
        block(m, q, 0.483, 0.024, 0.139, OAK);
        for j in 0..5 {
            let at = q + V::new((j as f32 - 2.) * 0.086, 0.024, 0.021);
            let dye = [JADE, BRICK, BRASS, SLATE, LINEN][(hash(seed + i * 5 + j) % 5) as usize];
            if books {
                block(
                    m,
                    at,
                    0.07,
                    0.089 + noise(seed + i * 5 + j) * 0.036,
                    0.071,
                    dye,
                );
                block(m, at + V::new(0., 0.024, 0.036), 0.063, 0.011, 0.003, BRASS);
            } else {
                bottle(m, at, dye);
            }
        }
    }
}
fn wall(m: &mut Mesh, axis: V, view: V, dye: Color) {
    let x = axis.x != 0.;
    let p = axis * if x { 0.699 } else { 0.59 };
    let tangent = V::new(axis.z, 0., -axis.x);
    let len = if x { 1.25 } else { 1.46 };
    let beam = |m: &mut Mesh, u: f32, y: f32, w: f32, h: f32, d: f32, c| {
        block(
            m,
            p + tangent * u + V::Y * y,
            if x { d } else { w },
            h,
            if x { w } else { d },
            c,
        )
    };
    if axis.dot(view) > 0.1 {
        if axis == V::Z {
            for side in [-1., 1.] {
                beam(m, 0.455 * side, 0., 0.53, 0.08, 0.061, WOOD);
            }
            return;
        }
        beam(m, 0., 0., len, 0.069, 0.061, WOOD);
        beam(m, 0., 0.069, len, 0.012, 0.065, OAK);
        return;
    }
    let door = axis == V::Z;
    let span = (len - 0.38) * 0.5;
    for s in [-1., 1.] {
        beam(m, s * (0.19 + span * 0.5), 0., span, 0.73, 0.057, dye);
        beam(m, s * (len * 0.5 - 0.043), 0., 0.07, 0.79, 0.077, WOOD);
        beam(m, s * 0.197, 0., 0.04, 0.726, 0.084, OAK);
    }
    beam(m, 0., 0.667, len, 0.078, 0.086, WOOD);
    if !door {
        beam(m, 0., 0., 0.38, 0.287, 0.056, dye);
        beam(m, 0., 0.281, 0.466, 0.038, 0.127, OAK);
        beam(m, 0., 0.308, 0.023, 0.363, 0.033, WOOD);
        beam(m, 0., 0.49, 0.372, 0.021, 0.033, WOOD);
    }
}
fn shell(m: &mut Mesh, room: Room, view: V, seed: u32) -> Color {
    let (plank, plaster, cloth) = match room.style {
        1 => (ROCK, [0.387, 0.407, 0.454], BRICK),
        2 => (OAK, [0.741, 0.674, 0.389], JADE),
        3 => (ROCK, LINEN, SLATE),
        _ => (OAK, PLASTER, [BRICK, SLATE, JADE][seed as usize % 3]),
    };
    block(m, -V::Y * 0.05, 1.48, 0.048, 1.26, INK);
    for i in 0..12 {
        block(
            m,
            V::new(0., -0.013, (i as f32 - 5.5) * 0.104),
            1.463,
            0.014,
            0.101,
            plank.map(|c| c * (0.79 + 0.31 * noise(seed + i))),
        );
    }
    for axis in [V::X, -V::X, V::Z, -V::Z] {
        wall(m, axis, view, plaster);
    }
    if !matches!(room.kind, Industry | Farms) {
        rect(m, V::Y * 0.004, 0.552, 0.893, cloth);
        for x in [-0.24, 0.24] {
            rect(m, V::new(x, 0.006, 0.), 0.019, 0.87, BRASS);
        }
        for z in [-0.395, 0.395] {
            rect(m, V::new(0., 0.007, z), 0.499, 0.015, BRASS);
        }
    }
    cloth
}
fn furnish(m: &mut Mesh, room: Room, view: V, seed: u32) {
    let start = m.0.len();
    let cloth = shell(m, room, view, seed);
    let q = |x, z| V::new(x, 0., z);
    match room.kind {
        Clinic => {
            for x in [-0.431, 0.431] {
                bed(m, q(x, 0.125), JADE);
            }
            shelf(m, q(0., -0.483), seed, false);
            for a in [V::new(0.185, 0.005, 0.053), V::new(0.053, 0.005, 0.185)] {
                block(m, V::new(0., 0.008, 0.301), a.x, a.y, a.z, LINEN);
            }
        }
        School => {
            for x in [-0.36, 0.36] {
                for z in [-0.161, 0.228] {
                    table(m, q(x, z), 0.437, 0.198, 0.239);
                    book(m, V::new(x, 0.239, z));
                    table(m, q(x, z + 0.194), 0.248, 0.121, 0.139);
                }
            }
            block(m, q(0., -0.478), 0.96, 0.619, 0.067, WOOD);
            block(
                m,
                V::new(0., 0.268, -0.44),
                0.872,
                0.315,
                0.017,
                [0.02, 0.098, 0.085],
            );
            for i in 0..10 {
                block(
                    m,
                    V::new(-0.346 + 0.077 * i as f32, 0.319, -0.427),
                    0.044,
                    0.05 + noise(seed + i) * 0.19,
                    0.008,
                    LINEN,
                );
            }
        }
        Industry => {
            block(m, q(-0.401, -0.316), 0.458, 0.461, 0.405, ROCK);
            block(m, q(-0.401, -0.102), 0.331, 0.335, 0.032, INK);
            for i in 0..5 {
                m.ring(
                    V::new(-0.51 + i as f32 * 0.055, 0.051, -0.074).to_array(),
                    0.053,
                    0.,
                    0.113 + noise(seed + i) * 0.153,
                    6,
                    GLOW,
                );
            }
            block(m, q(0.341, 0.105), 0.246, 0.212, 0.219, WOOD);
            for (y, w, h) in [
                (0.212, 0.326, 0.036),
                (0.248, 0.144, 0.057),
                (0.305, 0.411, 0.056),
            ] {
                block(m, V::new(0.341, y, 0.105), w, h, 0.169, INK);
            }
            table(m, q(0.32, -0.389), 0.579, 0.237, 0.294);
            block(m, V::new(0.314, 0.294, -0.386), 0.344, 0.03, 0.036, OAK);
            block(m, V::new(0.455, 0.295, -0.386), 0.082, 0.067, 0.125, ROCK);
        }
        Commerce | Farms => {
            shelf(m, q(-0.342, -0.483), seed, false);
            table(m, q(0., 0.272), 1.096, 0.284, 0.283);
            if room.kind == Farms {
                let crate_base = V::new(-0.267, 0.283, 0.259);
                block(m, crate_base, 0.398, 0.074, 0.224, WOOD);
                for row in 0..2 {
                    for i in 0..4 {
                        let v = crate_base
                            + V::new(i as f32 * 0.092 - 0.138, 0.065, row as f32 * 0.095 - 0.048);
                        m.ring(
                            v.to_array(),
                            0.047,
                            0.028,
                            0.062,
                            6,
                            if row == 0 { BRASS } else { BRICK },
                        );
                        block(m, v + V::Y * 0.061, 0.02, 0.019, 0.018, JADE);
                    }
                }
            } else {
                book(m, V::new(-0.296, 0.283, 0.256));
            }
            for i in 0..3 {
                bottle(
                    m,
                    V::new(0.125 + i as f32 * 0.134, 0.283, 0.267),
                    [JADE, BRASS, BRICK][i],
                );
            }
            for x in [0.244, 0.496] {
                m.ring(q(x, -0.337).to_array(), 0.108, 0.135, 0.296, 10, OAK);
                m.ring(
                    V::new(x, 0.295, -0.337).to_array(),
                    0.136,
                    0.,
                    0.037,
                    10,
                    BRASS,
                );
                for y in [0.059, 0.256] {
                    m.ring(
                        V::new(x, y, -0.337).to_array(),
                        0.132,
                        0.134,
                        0.026,
                        10,
                        INK,
                    );
                }
            }
        }
        _ => {
            bed(m, q(-0.412, -0.141), cloth);
            shelf(m, q(0.342, -0.489), seed, true);
            table(m, q(0.375, 0.087), 0.429, 0.349, 0.258);
            book(m, V::new(0.314, 0.258, 0.086));
            bottle(m, V::new(0.501, 0.258, 0.045), JADE);
            table(m, q(0.375, 0.371), 0.203, 0.188, 0.144);
            block(m, q(-0.414, 0.389), 0.362, 0.179, 0.176, WOOD);
            block(m, V::new(-0.414, 0.179, 0.389), 0.381, 0.034, 0.188, OAK);
            block(m, V::new(-0.414, 0.133, 0.481), 0.061, 0.063, 0.013, BRASS);
        }
    }
    if view == V::ZERO {
        block(m, V::Y * 0.80, 1.47, 0.04, 1.25, WOOD);
    }
    room.finish(m, start);
}

// Larger institutions keep the entrance and staff standard, and expose two
// working bays flanking the aisle. Their size follows the reserved footprint.
pub(super) fn institution(g: &Meadow, m: &mut Mesh, start: usize, id: Id, front: V) {
    let Some((root, octant)) = interior_key(g) else {
        return;
    };
    if root != id {
        return;
    }
    let site = &g.city.world.services.sites[&id];
    let r = site.kind.size() as f32;
    let style = g.city.civic_style(id);
    let kind = match site.kind {
        Kind::Hospital
        | Kind::Grove
        | Kind::Moonwell
        | Kind::SacredGrove
        | Kind::Druids
        | Kind::LifeTree => Clinic,
        Kind::Kitchen | Kind::Granary => Farms,
        Kind::Shelter | Kind::Temple | Kind::Ancestors | Kind::Cathedral => Homes,
        Kind::Forge
        | Kind::GreatForge
        | Kind::Engineering
        | Kind::Masons
        | Kind::Watch
        | Kind::Fire => Industry,
        Kind::University | Kind::Academy | Kind::Library | Kind::Runes | Kind::Archive => School,
        _ => Commerce,
    };
    m.0.truncate(start);
    block(m, V::ZERO, 2. * r - 0.04, 0.08, 2. * r - 0.04, ROCK);
    let facing = eye(octant, front, 1.);
    for side in [-1., 1.] {
        let q = V::new(side * r * 0.48, 0.116, -0.19);
        let room = Room::new(q, V::new(r * 0.574, 1.28, r * 0.974), kind, style);
        workplace::furnish(g, id, m, room, facing, u32::from(id) + u32::from(side > 0.));
        let flag = V::new(side * (r - 0.17), 0.08, r - 0.214);
        block(m, flag, 0.078, 1.19, 0.078, WOOD);
        let tint = if site.staff == 0 {
            ROCK
        } else if site.staff < site.kind.required() {
            BRASS
        } else {
            JADE
        };
        block(
            m,
            flag + V::new(-side * 0.239, 0.678, 0.),
            0.481,
            0.464,
            0.028,
            tint,
        );
        for i in 0..site.staff {
            block(
                m,
                flag + V::new(-side * (0.098 + i as f32 * 0.096), 0.75, 0.),
                0.044,
                0.305,
                0.04,
                LINEN,
            );
        }
        for j in 0..5 {
            block(
                m,
                V::new(side * r * 0.359, 0.08, r - 0.229 - j as f32 * 0.112),
                r * 0.551,
                0.058,
                0.097,
                OAK,
            );
        }
    }
    for n in 0..8 {
        block(
            m,
            V::new(0., 0.08, (n as f32 - 3.5) * r * 0.219),
            r * 0.092,
            0.016,
            r * 0.205,
            LINEN,
        );
    }
}

// Only draw someone actually present; the caller skips their outdoor pose.
// Match the street rig even in a very small room. Body proportions depend on
// ancestry, individual stature and growth, never on the destination.
pub(super) fn body_scale(ancestry: u8, seed: u32, growth: f32) -> (f32, f32) {
    let dwarf = ancestry & 2 != 0;
    let height = if dwarf && ancestry != 2 {
        (height_scale(true) + height_scale(false)) * 0.5
    } else {
        height_scale(dwarf)
    };
    (
        0.308 * growth,
        height * growth * (0.94 + 0.12 * noise(seed.rotate_left(3))),
    )
}

#[test]
fn street_and_home_body_proportions() {
    for ancestry in 1..=7 {
        for id in 0..128 {
            let (width, height) = body_scale(ancestry, id, 1.);
            let (child_width, child_height) = body_scale(ancestry, id, 0.5);
            assert_eq!((width, height), (2. * child_width, 2. * child_height));
            assert_eq!(width, 0.308);
            assert!((0.248..0.317).contains(&height));
        }
    }
}

pub(super) fn resident(g: &Meadow, m: &mut Mesh, layer: Id) -> Option<u64> {
    if g.visit.is_some() {
        return None;
    }
    let (id, _) = interior_key(g)?;
    if floor(id) != layer {
        return None;
    }
    let plot = g.city.world.plots.get(&id)?;
    let kind = g.city.world.lots[&id].kind;
    if kind == Commerce && courts(g).contains(&id) {
        return None;
    }
    let cells = plot.cells(id);
    let front = (point(plot.front) - point(id)) * 0.5;
    let side = V::new(front.z, 0., -front.x);
    let p = (point(cells[0]) + point(*cells.last()?)) * 0.5 + front * (plot.depth as f32 - 1.);
    let sign = if (point(id) - p).dot(side) > 0. {
        -1.
    } else {
        1.
    };
    let room = rooms(g, p, id).into_iter().next()?;
    let (&person, r) = g.city.world.economy.residents.iter().find(|&(&key, r)| {
        r.at == r.next
            && r.at == plot.front
            && !r.blocked
            && !g.city.evacuating(key)
            && !g.city.is_guard(key)
            && g.follow != Some(Focus::Person(key))
            && if kind == Homes {
                r.home == id
                    && g.city.activity(key) == "At home"
                    && g.city.institution_job(key).is_none()
            } else {
                r.job == Some(id) && r.target == Some(id) && g.city.activity(key) == "Working"
            }
    })?;
    let (pos, look) = match kind {
        Homes => {
            let plan = home::plan(g, id);
            ((plan.idle.x, plan.idle.z), V::X)
        }
        Commerce | Farms => ((0., -0.013), V::Z),
        School => ((0., -0.221), V::Z),
        Clinic => ((0., 0.157), -V::X),
        _ => ((0., 0.083), V::X),
    };
    let offset = room.at(pos.0, 0.012, pos.1) - p;
    let mut at = p + offset.x * side * sign + offset.z * front + V::Y * offset.y;
    if layer == 0 {
        let mut terrace = 0f32;
        for cell in cells {
            for corner in [V::X + V::Z, V::X - V::Z, -V::X + V::Z, -V::X - V::Z] {
                terrace = terrace.max(g.relief.rise(point(cell) + corner));
            }
        }
        at.y += terrace;
    }
    let dir = look.x * side * sign + look.z * front;
    let start = m.0.len();
    let seed = person as u32;
    let dwarf = r.ancestry & 2 != 0;
    let (width, scale) = body_scale(r.ancestry, seed, g.city.life_scale(person));
    let phase = g.time() * 0.21 + noise(seed);
    figures::walker(
        m,
        phase,
        dwarf,
        r.ancestry & 4 != 0,
        g.city.world.seed.wrapping_add(seed),
        2.,
        false,
    );
    for v in &mut m.0[start..] {
        smooth::turn(v, dir.z, dir.x, 1., scale / width);
        let q = at + (dir * v[0] + V::new(-dir.z, 0., dir.x) * v[2]) * width + V::Y * v[1] * scale;
        v[..3].copy_from_slice(&q.to_array());
    }
    Some(person)
}

#[test]
fn cutaway_faces_the_view_and_keeps_the_working_floor() {
    let mut meshes = vec![];
    for kind in [Homes, Clinic, School, Industry, Commerce, Farms] {
        let mut mesh = Mesh::default();
        let room = Room::new(V::ZERO, V::ONE, kind, 0);
        furnish(&mut mesh, room, V::Z, 74);
        assert!(mesh.0.len() > 500 && mesh.0.len().is_multiple_of(3));
        assert!(mesh.0.iter().all(|v| v[..3].iter().all(|n| n.is_finite())));
        assert!(!mesh
            .0
            .iter()
            .any(|v| v[0].abs() < 0.59 && v[2] > 0.57 && v[1] > 0.48));
        meshes.push(mesh.0);
    }
    assert_ne!(meshes[0], meshes[1]);
    assert_ne!(meshes[1], meshes[2]);
    assert_ne!(meshes[2], meshes[3]);
}

#[test]
fn cutaway_is_limited_to_the_focused_property() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let road = tile(42, 44).unwrap();
    g.city.edit(road, road + 16, Road);
    g.city.edit(road + SIDE, road + 3 * SIDE + 16, Homes);
    for _ in 0..80 {
        g.city.step();
    }
    let &home = g
        .city
        .world
        .plots
        .keys()
        .find(|&&id| floor(id) == 0 && g.city.world.lots[&id].built())
        .unwrap();
    g.camera.target = point(home);
    g.camera.pitch = 0.85;
    g.camera.radius = 8.1;
    assert!(interior_key(&g).is_none());
    let original = properties(&g, 0).0;
    g.camera.radius = 4.;
    let (root, first) = interior_key(&g).unwrap();
    assert_eq!(root, home);
    let open = properties(&g, 0).0;
    assert!(open != original);
    g.camera.yaw += std::f32::consts::PI;
    assert_ne!(interior_key(&g).unwrap().1, first);
    assert!(properties(&g, 0).0 != open);
    g.camera.radius = 12.;
    assert!(properties(&g, 0).0 == original);
}
