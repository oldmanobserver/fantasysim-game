//! The frontage and the interior use the same physical footprint. World-space
//! furniture never inherits the shell's stretch or the camera's zoom.
mod accents;
mod bedding;
pub(in crate::ford::meadow) use bedding::bedding_open;
mod detail;
mod undercroft;
pub(super) use undercroft::cellar;
mod millwork;
mod storeys;
mod weave;
use super::*;
use detail::Residence;
pub(super) use weave::furnished_plan;

#[derive(Clone, Copy)]
pub(in crate::ford::meadow) struct Footprint {
    pub half: V,
    pub center: f32,
}

pub(in crate::ford::meadow) fn footprint(w: f32, d: f32) -> Footprint {
    let x = if w < 2. {
        0.8
    } else if w < 3. {
        1.38
    } else {
        1.64 + (w - 3.) * 0.64
    };
    let z = if d < 2. {
        0.76
    } else if d < 3. {
        1.27
    } else {
        1.49 + (d - 3.) * 0.62
    };
    Footprint {
        half: V::new(x, 0., z),
        center: if d < 2. { -0.14 } else { 0.22 - z },
    }
}

pub(super) struct Plan {
    pub(super) storeys: usize,
    pub(super) cellar: bool,
    pub(super) stairs: Option<gallery::Stairs>,
    address: Residence,
    textile: weave::Weave,
    pair: Option<[usize; 2]>,
    permanent: usize,
    craft: u8,
    nursery: Vec<usize>,
    unfolded: bool,
    pub door: V,
    pub half: V,
    pub obstacles: Vec<[f32; 4]>,
    pub beds: Vec<V>,
    pub bed_approach: Vec<V>,
    table_places: usize,
    pub table: V,
    pub table2: V,
    pub hearth: V,
    pub wash: V,
    pub chair: V,
    pub companion: V,
    pub idle: V,
    partitions: Vec<[f32; 4]>,
    fixtures: Vec<(Fixture, V, f32, f32)>,
}

enum Fixture {
    Fire,
    Basin,
    Board,

    Pantry,
    Bookcase,
    Chest,
    Desk,
    Cupboard,
    Keys,
    Settee,
    Tea,
    Library,
}

// Link permanent berths in the roster to the *actual* generated bedroom.
pub(in crate::ford::meadow) fn room_links(g: &Meadow, id: Id) -> Vec<usize> {
    if !g.city.world.plots.contains_key(&id) || g.city.home_storeys(id) < 2 {
        return Vec::new();
    }
    let s = plan(g, id);
    (0..s.permanent.min(s.bed_approach.len()))
        .map(|i| s.bed_level(i))
        .collect()
}

pub(super) fn plan(g: &Meadow, id: Id) -> Plan {
    let plot = &g.city.world.plots[&id];
    let area = footprint(plot.width as f32, plot.depth as f32);
    let (permanent, temporary) = g.city.sleeping_spaces(id);
    let address = Residence::at(g, id);
    let count = (permanent as usize).max(address.occupants.min((permanent + temporary) as usize));
    let mut s = address.apply(Plan::new(area.half, count));
    s.craft = g.city.house_craft(id);
    s.permanent = permanent as usize;
    let levels = g.city.home_storeys(id).clamp(1, 4);
    if levels > 1 {
        s.cellar = g.city.home_cellar(id);
        s.add_gallery();
    }
    if let Some([a, b]) = g.city.home_partners(id) {
        let members = g.city.sleeping_order(id);
        let first = members.iter().position(|&key| key == a);
        let second = members.iter().position(|&key| key == b);
        if let (Some(i), Some(j)) = (first, second) {
            s.join_beds(i, j);
        }
    }
    if levels > 1 {
        s.arrange_storeys(levels);
    }
    let members = g.city.sleeping_order(id);
    s.nursery = g
        .city
        .nursery_members(id)
        .filter_map(|key| members.iter().position(|&other| other == key))
        .collect();
    s.prepare_bedding(g, id);
    s
}

impl Plan {
    // The rear store replaces the ground-floor bedroom. Preserve each bed's
    // identity and textile on the sleeping gallery directly above.
    pub(super) fn add_gallery(&mut self) {
        self.storeys = 2;
        self.stairs = Some(gallery::Stairs { half: self.half });
        let (w, d) = (self.half.x, self.half.z);
        for p in self.beds.iter_mut().chain(&mut self.bed_approach) {
            p.y += gallery::Stairs::RISE;
        }
        // Remove only the former bedroom and screens below the landing.
        self.partitions
            .retain(|r| r[1] > d - 0.422 || r[1] > 1.65 - d);
        self.fixtures
            .retain(|(kind, ..)| !matches!(kind, Fixture::Pantry));
        self.obstacles = self.partitions.clone();
        for (_, p, w, d) in &self.fixtures {
            self.obstacles
                .push([p.x - w * 0.5, p.z - d * 0.5, p.x + w * 0.5, p.z + d * 0.5]);
        }
        self.obstacles.push([-w, -d, w, 0.297 - d]);
        // Keep the west landing open for the flight from the cellar.
        self.obstacles.push([
            if self.cellar { -1.01 } else { -w },
            1.205 - d,
            0.011,
            1.622 - d,
        ]);
        if w < 2. || d < 2. {
            self.companion = V::new(-0.402, 0., 0.548);
        }
    }
    fn join_beds(&mut self, a: usize, b: usize) {
        if self.address.lodging
            || self.half.x <= 1.
            || self.half.z <= 1.
            || self.permanent < 4
            || a == b
            || a.max(b) >= self.permanent
        {
            return;
        }
        // Keep each person's index stable. Move both the berth and its approach.
        self.beds.swap(a, 1);
        self.bed_approach.swap(a, 1);
        let at = if a == 3 { 1 } else { 3 };
        self.beds.swap(b, at);
        self.bed_approach.swap(b, at);
        self.pair = Some([a, b]);
    }
    pub(super) fn seats(&self) -> impl Iterator<Item = V> {
        let start = self.table;
        let step = self.table2 - start;
        let columns = if self.table_places == 2 {
            2
        } else {
            self.table_places / 2
        };
        (0..self.table_places)
            .map(move |i| start + step * (i % columns) as f32 + V::Z * (i / columns) as f32 * 0.64)
    }
    fn fixture(&mut self, kind: Fixture, x: f32, z: f32, w: f32, d: f32) {
        self.fixtures.push((kind, V::new(x, 0., z), w, d));
        self.obstacles
            .push([x - w * 0.5, z - d * 0.5, x + w * 0.5, z + d * 0.5]);
    }
    fn partition(&mut self, rect: [f32; 4]) {
        self.partitions.push(rect);
        self.obstacles.push(rect);
    }
    pub(super) fn new(half: V, count: usize) -> Self {
        let (w, d) = (half.x, half.z);
        let spot = |x, z| V::new(x, 0., z);
        let wide = w > 1.;
        let deep = d > 1.;
        let lane = d - 0.53;
        let washroom = w > 2.65 && d > 2.5;
        let meal = if wide { w - 0.64 } else { 0.328 };
        let mut s = Self {
            textile: weave::Weave::default(),
            pair: None,
            permanent: count,
            craft: 0,
            nursery: Vec::new(),
            unfolded: true,
            stairs: None,
            storeys: 1,
            cellar: false,
            address: Residence {
                occupants: count,
                ..Residence::default()
            },
            door: spot(0., d),
            half,
            obstacles: vec![],
            beds: vec![],
            bed_approach: vec![],
            table_places: 2,
            table: spot(meal, lane),
            table2: spot(meal + if wide { 0.31 } else { 0.245 }, lane),
            hearth: spot(-w + 0.222, lane),
            wash: if washroom {
                spot(-w + 0.89, -0.358)
            } else {
                spot(if wide { -w + 0.716 } else { -0.313 }, lane)
            },
            chair: spot(meal, lane),
            companion: spot(-0.305, if deep { 0.34 } else { lane }),
            idle: spot(0., if deep { 0.52 } else { lane }),
            partitions: vec![],
            fixtures: vec![],
        };
        // Bed slots are ordered left to right, then the upper sleeping berths.
        // On a narrow frontage use built-in bunks with one shared foot aisle.
        let columns = count.min(s.columns());
        for i in 0..count {
            let column = i % columns;
            let x = if wide {
                let sx = if column.is_multiple_of(2) { -1. } else { 1. };
                sx * (w - 0.30 - (column / 2) as f32 * 0.419)
            } else {
                (column as f32 - (columns - 1) as f32 * 0.5) * 0.448
            };
            let y = (i / columns) as f32 * 0.374;
            s.beds.push(V::new(x, y + 0.255, -d + 0.728));
            s.bed_approach.push(spot(x, -d + 0.992));
            if i < columns {
                s.obstacles
                    .push([x - 0.197, -d + 0.04, x + 0.197, -d + 0.811]);
            }
        }
        if deep {
            let split = -d + 1.235;
            let mut opening = |from: f32, to: f32| {
                let mid = (from + to) * 0.5;
                s.partition([from, split - 0.025, mid - 0.2, split + 0.025]);
                s.partition([mid + 0.2, split - 0.025, to, split + 0.025]);
            };
            if wide {
                opening(-w + 0.055, -0.023);
                opening(0.023, w - 0.055);
                s.partition([-0.023, -d + 0.055, 0.023, split + 0.024]);
            } else {
                opening(-w + 0.055, w - 0.055);
            }
        }
        if deep && wide {
            // Extend the dining board only across the open kitchen bay.
            // Keep the main runner clear for late arrivals and the cook.
            let extra =
                (((w - 1.38) / 0.28).floor() as usize).min(count.saturating_sub(6).div_ceil(2));
            let extension = 0.28 * extra as f32;
            s.table_places = 2 * (3 + extra);
            s.table = spot(w - 0.93 - extension, d - 0.85);
            s.table2 = s.table + V::X * 0.28;
            s.chair = s.table;
            s.fixture(
                Fixture::Board,
                w - 0.65 - extension * 0.5,
                d - 0.53,
                0.79 + extension,
                0.32,
            );
        } else {
            s.fixture(
                Fixture::Board,
                if wide { w - 0.48 } else { 0.464 },
                d - 0.196,
                if wide { 0.735 } else { 0.46 },
                0.247,
            );
        }
        s.fixture(
            Fixture::Fire,
            s.hearth.x,
            d - 0.192,
            if wide { 0.31 } else { 0.27 },
            0.25,
        );
        s.fixture(
            Fixture::Basin,
            s.wash.x,
            if washroom { -0.035 } else { d - 0.18 },
            if wide { 0.29 } else { 0.212 },
            0.211,
        );
        if deep && wide {
            s.fixture(Fixture::Pantry, -w + 0.325, -d + 1.384, 0.47, 0.167);
            s.fixture(Fixture::Chest, w - 0.296, -d + 1.406, 0.392, 0.211);
        }
        s
    }
}

fn walls(m: &mut Mesh, plan: &Plan, view: V, plaster: Color, upper: bool) {
    let (w, d) = (plan.half.x, plan.half.z);
    for axis in [V::X, -V::X, V::Z, -V::Z] {
        let side = axis.x != 0.;
        let edge = if side { d } else { w };
        let base = axis * (if side { w } else { d } - 0.03);
        let tangent = V::new(axis.z, 0., -axis.x);
        let mut beam = |lo: f32, hi: f32, y: f32, height: f32, depth: f32, color| {
            let p = base + tangent * ((lo + hi) * 0.5) + V::Y * y;
            let len = hi - lo;
            block(
                m,
                p,
                if side { depth } else { len },
                height,
                if side { len } else { depth },
                color,
            );
        };
        let front = axis == V::Z && (!upper || plan.textile.roots & 32 != 0);
        let raised = axis.dot(view) <= 0.1;
        if !raised {
            if front {
                beam(-edge, -0.19, 0., 0.061, 0.059, WOOD);
                beam(0.19, edge, 0., 0.061, 0.059, WOOD);
            } else {
                beam(-edge, edge, 0., 0.061, 0.059, WOOD);
            }
            continue;
        }
        beam(-edge, edge, 0.747, 0.064, 0.082, OAK);
        if !front {
            beam(-0.19, 0.19, 0., 0.754, 0.05, plaster);
        }
        let offset = edge * if side { 0.46 } else { 0.63 };
        for sign in [-1., 1.] {
            let mid = offset * sign;
            let (lo, hi) = if sign < 0. {
                (-edge, -0.19)
            } else {
                (0.19, edge)
            };
            beam(lo, mid - 0.148, 0., 0.75, 0.05, plaster);
            beam(mid + 0.148, hi, 0., 0.75, 0.05, plaster);
            beam(mid - 0.148, mid + 0.148, 0., 0.306, 0.05, plaster);
            beam(mid - 0.148, mid + 0.148, 0.668, 0.082, 0.05, plaster);
            beam(mid - 0.178, mid + 0.178, 0.294, 0.033, 0.097, OAK);
            beam(mid - 0.156, mid + 0.156, 0.487, 0.02, 0.032, WOOD);
            beam(mid - 0.011, mid + 0.011, 0.302, 0.368, 0.038, WOOD);
            for x in [mid - 0.15, mid + 0.15] {
                beam(x - 0.014, x + 0.014, 0.306, 0.374, 0.065, WOOD);
            }
            let post = (edge - 0.04) * sign;
            beam(post - 0.035, post + 0.035, 0., 0.809, 0.079, WOOD);
            if front {
                let jamb = sign * 0.209;
                beam(jamb - 0.02, jamb + 0.02, 0., 0.746, 0.088, OAK);
            }
        }
    }
    if upper {
        return;
    }
    for &[x, z, r, b] in &plan.partitions {
        let p = V::new((x + r) * 0.5, 0., (z + b) * 0.5);
        // In free inspection leave a readable sill. At eye level these are
        // solid privacy walls, with the same openings used by the walker.
        let h = if view == V::ZERO { 0.766 } else { 0.122 };
        block(m, p, r - x, h, b - z, plaster);
        block(m, p + V::Y * h, r - x + 0.014, 0.026, b - z + 0.014, WOOD);
        for sign in [-1., 1.] {
            let end = p + V::new((r - x - 0.05) * 0.5 * sign, 0., (b - z - 0.05) * 0.5 * sign);
            block(m, end, 0.059, h + 0.03, 0.059, OAK);
        }
    }
    if view == V::ZERO && plan.stairs.is_none() {
        rect(m, V::Y * 0.812, -2. * w, 2. * d, WOOD);
        block(m, V::Y * 0.812, 2. * w, 0.04, 2. * d, WOOD);
    }
}

fn furniture(m: &mut Mesh, s: &Plan, seed: u32, cloth: Color) {
    for at in s.seats() {
        table(m, at, 0.155, 0.15, 0.16);
    }
    beds(m, s, cloth, 0);
    for &(ref kind, p, w, d) in &s.fixtures {
        match kind {
            Fixture::Desk
            | Fixture::Cupboard
            | Fixture::Keys
            | Fixture::Settee
            | Fixture::Tea
            | Fixture::Library => detail::fixture(m, kind, p, w, d, cloth),
            Fixture::Fire => {
                block(m, p, w, 0.248, d, BRICK);
                block(m, p - V::Z * (d * 0.5), w * 0.71, 0.174, 0.012, INK);
                block(m, p + V::Y * 0.247, w + 0.014, 0.028, d + 0.014, ROCK);
                for dx in [-0.047, 0., 0.047] {
                    let at = p + V::new(dx, 0.032, -d * 0.5 - 0.014);
                    m.ring(
                        at.to_array(),
                        0.039,
                        0.002,
                        if dx == 0. { 0.118 } else { 0.077 },
                        6,
                        [1., 0.33, 0.038],
                    );
                }
                m.ring((p + V::Y * 0.274).to_array(), 0.064, 0.08, 0.084, 10, INK);
                if s.half.x <= 1. || s.half.z <= 1. {
                    m.ring((p + V::Y * 0.358).to_array(), 0.082, 0.021, 0.029, 10, ROCK);
                }
            }
            Fixture::Basin => {
                table(m, p, w, d, 0.224);
                m.ring(
                    (p + V::Y * 0.224).to_array(),
                    0.061,
                    0.097,
                    0.071,
                    12,
                    LINEN,
                );
                m.ring(
                    (p + V::Y * 0.296).to_array(),
                    0.084,
                    0.084,
                    0.002,
                    12,
                    [0.155, 0.52, 0.703],
                );
            }
            Fixture::Board => {
                table(m, p, w, d, 0.247);
                for seat in s.seats() {
                    let plate = p + V::new(seat.x - p.x, 0.247, (seat.z - p.z).signum() * d * 0.25);
                    m.ring(plate.to_array(), 0.053, 0.073, 0.025, 12, LINEN);
                    m.ring(
                        (plate + V::Y * 0.025).to_array(),
                        0.047,
                        0.032,
                        0.022,
                        10,
                        BRASS,
                    );
                }
                bottle(m, p + V::new(0., 0.248, 0.051), JADE);
                if w > 0.65 && d < 0.3 {
                    book(m, p + V::new(0.255, 0.247, 0.016));
                }
            }

            Fixture::Bookcase => accents::bookcase(m, p, seed),
            Fixture::Pantry => shelf(m, p - V::Z * 0.032, seed, false),
            Fixture::Chest => {
                block(m, p, w, 0.183, d, WOOD);
                block(m, p + V::Y * 0.183, w + 0.016, 0.033, d + 0.016, OAK);
                block(
                    m,
                    p + V::new(0., 0.141, d * 0.5),
                    0.053,
                    0.068,
                    0.023,
                    BRASS,
                );
            }
        }
    }
}

fn beds(m: &mut Mesh, s: &Plan, cloth: Color, level: usize) {
    if let Some(pair) = s.pair.filter(|p| s.bed_level(p[0]) == level) {
        accents::double_bed(m, s, cloth, pair);
    }
    for (index, &feet) in s.beds.iter().enumerate() {
        if s.bed_level(index) != level || s.pair.is_some_and(|pair| pair.contains(&index)) {
            continue;
        }
        let p = feet - V::new(0., 0.255, 0.293);
        // The ladder and frame of a spare upper berth fold away together.
        // Leave the lower sleeper clear until this bunk is actually needed.
        if s.stairs.is_none() && p.y > 0.2 && index >= s.address.occupants && !s.address.lodging {
            continue;
        }
        let palette = [cloth, JADE, SLATE, BRICK, JADE, cloth];
        let dye = s.textile.dye(Some(index), palette[index % palette.len()]);
        let base = s.bed_approach[index].y;
        if index >= s.permanent {
            bedding::pallet(m, feet, base, s.unfolded, dye);
            continue;
        }
        detail::berth(m, s.address, p, index, dye);
        if s.nursery.contains(&index) {
            for side in [-0.171, 0.171] {
                for z in -3..=3 {
                    block(
                        m,
                        p + V::new(side, 0.19, z as f32 * 0.078),
                        0.014,
                        0.158,
                        0.014,
                        OAK,
                    );
                }
                block(m, p + V::new(side, 0.348, 0.), 0.023, 0.024, 0.52, JADE);
            }
        }
        if p.y > base + 0.2 {
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    let at = V::new(p.x + a * 0.175, base, p.z + b * 0.342);
                    block(m, at, 0.032, 0.675, 0.032, WOOD);
                }
            }
            for row in 1..=4 {
                block(
                    m,
                    V::new(p.x, base + 0.115 * row as f32, p.z + 0.353),
                    0.37,
                    0.024,
                    0.024,
                    OAK,
                );
            }
        }
    }
}

#[cfg(test)]
pub(super) fn furnish(m: &mut Mesh, room: Room, view: V, seed: u32, s: &Plan) {
    for level in 0..s.storeys {
        furnish_floor(m, room, view, seed, s, level);
    }
}

pub(super) fn furnish_floor(m: &mut Mesh, room: Room, view: V, seed: u32, s: &Plan, level: usize) {
    if level >= s.storeys {
        return;
    }
    let start = m.0.len();
    let (w, d) = (s.half.x, s.half.z);
    let (floor, plaster, cloth) = match s.craft.max(room.style) {
        3 => (OAK, [0.93, 0.72, 0.44], [0.04, 0.49, 0.56]),
        4 => (WOOD, [0.92, 0.83, 0.57], [0.52, 0.63, 0.16]),
        5 => (ROCK, [0.66, 0.48, 0.33], [0.72, 0.26, 0.12]),
        6 => (WOOD, [0.70, 0.72, 0.48], [0.31, 0.51, 0.34]),
        7 => (ROCK, [0.59, 0.51, 0.63], [0.52, 0.17, 0.44]),
        1 => (ROCK, [0.49, 0.409, 0.386], BRICK),
        2 => (OAK, [0.757, 0.711, 0.404], JADE),
        _ => (OAK, PLASTER, [BRICK, SLATE, JADE][seed as usize % 3]),
    };
    let cloth = s.textile.dye(None, s.address.cloth(cloth));
    if level > 0 {
        storeys::upper(m, s, level, view, seed, plaster, cloth);
        room.finish(m, start);
        return;
    }
    if let Some(stair) = s.stairs.filter(|_| s.cellar) {
        stair.deck(m, seed);
        undercroft::hatch(m, stair);
    } else {
        block(m, -V::Y * 0.141, 2. * w, 0.136, 2. * d, ROCK);
        // Surface residences retain their stone foundation at local y=0.
        // Keep the finished boards above it and below the woven rugs.
        let boards = (d * 17.).ceil() as u32;
        let step = 2. * d / boards as f32;
        for i in 0..boards {
            let tint = 0.78 + 0.33 * noise(seed + i);
            block(
                m,
                V::new(0., -0.01, -d + step * (i as f32 + 0.5)),
                2. * w,
                0.012,
                step - 0.001,
                floor.map(|x| x * tint),
            );
        }
    }
    let length = (2. * d - if s.cellar { 1.757 } else { 1.39 }).max(0.37);
    let center = V::new(0., 0.004, d - 0.075 - length * 0.5);
    rect(m, center, 0.46, length, cloth);
    for sign in [-1., 1.] {
        rect(
            m,
            center + V::new(sign * 0.201, 0.001, 0.),
            0.012,
            length - 0.04,
            BRASS,
        );
        rect(
            m,
            center + V::new(0., 0.001, sign * (length * 0.5 - 0.025)),
            0.403,
            0.012,
            BRASS,
        );
    }
    walls(m, s, view, plaster, false);
    if let Some(stairs) = s.stairs {
        stairs.draw(m);
        for x in [-w + 0.347, -w + 0.897, w - 0.373] {
            shelf(m, V::new(x, 0., 0.167 - d), seed, false);
        }
    }
    furniture(m, s, seed, cloth);
    detail::finish(m, s, cloth);
    weave::runner(m, s, cloth);
    accents::accents(m, s, view);
    accents::kitchen(m, s, view);
    room.finish(m, start);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_actual_partners_share_a_frame_and_keep_access() {
        for a in 0..6 {
            for b in 0..6 {
                if a == b {
                    continue;
                }
                let mut s = Plan::new(footprint(2., 3.).half, 6);
                assert!(s.pair.is_none());
                let positions = s.beds.clone();
                s.join_beds(a, b);
                assert_eq!([s.beds[a], s.beds[b]], [positions[1], positions[3]]);
                for (i, p) in s.beds.iter().enumerate() {
                    assert_eq!(p.x, s.bed_approach[i].x);
                    assert!(!s.beds[..i].contains(p));
                }
            }
        }
    }
    #[test]
    fn usable_rooms_fit_plot_and_have_clear_approaches() {
        for width in 1..=5 {
            for depth in 1..=5 {
                let fp = footprint(width as f32, depth as f32);
                assert!(fp.half.x < width as f32);
                assert!(fp.half.z + fp.center < 0.8);
                assert!(fp.center - fp.half.z > 1. - 2. * depth as f32);
                for count in 1..=6 {
                    let s = Plan::new(fp.half, count);
                    assert_eq!(s.beds.len(), count);
                    for p in s.bed_approach.iter().copied().chain([
                        s.table,
                        s.table2,
                        s.wash,
                        s.hearth,
                        s.chair,
                        s.idle,
                        s.companion,
                        s.door,
                    ]) {
                        for &[x, z, r, b] in &s.obstacles {
                            let dist = (p.x - p.x.clamp(x, r)).hypot(p.z - p.z.clamp(z, b));
                            assert!(dist>0.101,"{width}x{depth} {count} residents at {p:?}, blocked by {x} {z} {r} {b}");
                        }
                    }
                    for (i, &bed) in s.beds.iter().enumerate() {
                        assert!(bed.x.abs() + 0.196 < s.half.x - 0.055);
                        assert!(bed.y + 0.178 < 0.812);
                        for &other in &s.beds[..i] {
                            assert!(
                                (other.x - bed.x).abs() > 0.39 || (other.y - bed.y).abs() > 0.35
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn upper_berths_unfold_only_when_occupied() {
        let mut plan = Plan::new(footprint(1., 2.).half, 6);
        let draw = |p: &Plan| {
            let mut m = Mesh::default();
            furniture(&mut m, p, 78, SLATE);
            m.0
        };
        plan.address.occupants = 3;
        let spare = draw(&plan);
        assert!(spare.iter().all(|v| v[2] > 0. || v[1] < 0.43));
        plan.address.occupants = 4;
        assert!(draw(&plan).iter().any(|v| v[2] < 0. && v[1] > 0.6));
    }
    #[test]
    fn mansion_floors_grow_around_fixed_size_furniture() {
        let mut previous = V::ZERO;
        for side in 3..=5 {
            let n = side as f32;
            let fp = footprint(n, n);
            assert!(fp.half.x > previous.x && fp.half.z > previous.z);
            assert!((fp.center + fp.half.z - 0.22).abs() < 0.001);
            assert!(fp.half.x + 1.23 < n);
            let s = Plan::new(fp.half, 6);
            assert!((s.table.distance(s.table2) - 0.28).abs() < 0.001);
            assert!((s.beds[0].distance(s.beds[2]) - 0.419).abs() < 0.001);
            let mut mesh = Mesh::default();
            furnish(
                &mut mesh,
                Room::new(V::ZERO, V::ONE, Homes, 0),
                V::Z,
                23,
                &s,
            );
            let bounds = mesh
                .0
                .iter()
                .filter(|v| v[1] < -0.08)
                .fold(V::ZERO, |a, v| a.max(V::new(v[0].abs(), 0., v[2].abs())));
            assert!((bounds - fp.half).length() < 0.001);
            println!(
                "{side}x{side} floor {:.2} by {:.2}",
                2. * bounds.x,
                2. * bounds.z
            );
            previous = fp.half;
        }
    }

    #[test]
    fn full_and_cutaway_home_meshes_are_finite() {
        for style in 0..=7 {
            let room = Room::new(V::ZERO, V::ONE, Homes, style);
            for size in 1..=5 {
                let fp = footprint(size as f32, size as f32);
                let s = Plan::new(fp.half, 6);
                for octant in 0..=8 {
                    let mut m = Mesh::default();
                    furnish(&mut m, room, eye(octant, V::Z, 1.), 221, &s);
                    assert!(m.0.len() > 500 && m.0.len().is_multiple_of(3));
                    assert!(m.0.iter().flatten().all(|x| x.is_finite()));
                }
            }
        }
    }
}
