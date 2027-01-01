//! Furniture and partitions attached to the address, not to the observer.
//! Grade 0–7 follows the housing market. Repossessed lodging houses keep the
//! shell but divide the sleeping places and issue individual lockers.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Residence {
    pub grade: u8,
    pub lodging: bool,
    pub occupants: usize,
    pub wear: u8,
    pub arms: u32,
}

impl Residence {
    pub(super) fn at(g: &Meadow, id: Id) -> Self {
        let market = g.city.world.finance.housing.as_ref();
        Self {
            grade: market.map_or(0, |m| m.grade(id)),
            lodging: market.is_some_and(|m| m.residence(id) == "Lodging house"),
            occupants: g.city.family(id).0 as usize,
            wear: market.map_or(0, |m| m.wear(id)),
            arms: g.city.heraldry(id),
        }
    }
    pub(super) fn apply(self, mut s: Plan) -> Plan {
        s.address = self;
        let (w, d) = (s.half.x, s.half.z);
        let g = self.grade;
        if self.lodging {
            // Thin screens lie between the frames. Stop before the foot aisle,
            // preserving the full route between the door and every bunk.
            let mut columns: Vec<_> = s.beds.iter().filter(|b| b.y < 0.3).map(|b| b.x).collect();
            columns.sort_by(f32::total_cmp);
            for pair in columns.windows(2) {
                let x = (pair[0] + pair[1]) * 0.5;
                if pair[1] - pair[0] < 0.46 && x.abs() > 0.01 {
                    s.partition([x - 0.009, -d + 0.068, x + 0.009, -d + 0.781]);
                }
            }
        }
        if w < 1. || d < 1. {
            if w < 1. && d > 1. {
                s.fixture(Fixture::Bookcase, -w + 0.146, d - 0.866, 0.157, 0.336);
                s.fixture(Fixture::Chest, w - 0.267, -d + 1.388, 0.336, 0.166);
            }
            return s;
        }
        if self.lodging {
            s.fixture(Fixture::Keys, w - 0.177, d - 0.53, 0.2, 0.263);
            s.chair = s.table2 + V::X * 0.28;
            return s;
        }
        // A recessed food cupboard for a renovated cottage. A family house
        // adds a return wall at the cook's end of the common room.
        if g >= 1 {
            s.fixture(Fixture::Cupboard, -w + 0.169, 0.441, 0.187, 0.268);
        } else {
            s.fixture(Fixture::Bookcase, -w + 0.146, 0.473, 0.157, 0.336);
        }
        if g >= 2 {
            s.partition([-0.287, d - 0.361, -0.25, d - 0.063]);
        }
        if g >= 3 && (w < 2. || d < 2.) {
            s.fixture(Fixture::Desk, w - 0.178, d - 0.53, 0.20, 0.273);
            s.chair = s.table2 + V::X * 0.28;
        }
        if w >= 2. && d >= 2. {
            // The quiet study and receiving room open onto the central runner.
            // Preserve the seats at the dining table for meals.
            let split = d - 1.19;
            for sign in [-1., 1.] {
                let (a, b) = if sign < 0. {
                    (-w + 0.065, -0.66)
                } else {
                    (0.66, w - 0.065)
                };
                s.partition([a, split - 0.023, b, split + 0.023]);
            }
            let desk_z = split - 0.48;
            // An upholstered settee faces a low tea table. The gap on the
            // wall side is the standing position for a host or visitor.
            let tea_z = split - 0.545;
            s.fixture(Fixture::Settee, -0.94, tea_z, 0.245, 0.647);
            s.fixture(Fixture::Tea, -1.412, tea_z, 0.315, 0.424);
            s.fixture(Fixture::Desk, w - 0.224, desk_z, 0.294, 0.427);
            s.chair = V::new(w - 0.57, 0., desk_z);
            s.fixture(Fixture::Bookcase, w - 0.157, desk_z - 0.471, 0.157, 0.336);
            s.fixture(Fixture::Chest, -w + 0.398, split - 0.186, 0.47, 0.189);
            s.companion = V::new(-1.773, 0., tea_z);
            s.fixture(Fixture::Library, 1.004, split - 0.157, 0.485, 0.173);
            if w > 2.65 && d > 2.5 {
                // A screened washroom with its own linen storage.
                s.fixture(Fixture::Desk, 1.595, -0.514, 0.62, 0.416);
                s.fixture(Fixture::Chest, 2.347, -0.441, 0.49, 0.276);
                s.fixture(Fixture::Bookcase, -w + 0.158, 0.96, 0.164, 0.361);
                s.fixture(Fixture::Library, -1.36, d - 0.168, 0.48, 0.175);

                s.partition([-w + 0.06, 0.107, -1.325, 0.153]);
                s.partition([-1.37, -0.88, -1.325, -0.51]);
                s.fixture(Fixture::Cupboard, -w + 0.175, -0.515, 0.19, 0.33);
                s.fixture(Fixture::Bookcase, w - 0.157, desk_z - 0.935, 0.157, 0.336);
                s.partition([1.26, -0.246, w - 0.065, -0.20]);
            }
        }
        if g >= 4 {
            s.partition([0.25, d - 0.102, 0.42, d - 0.064]);
        }
        if g >= 5 {
            // The mansion's visitor screen leaves the front aisle open.
            s.partition([0.261, -d + 1.263, 0.298, -d + 1.593]);
        }
        if g >= 6 {
            s.partition([-0.298, -d + 1.263, -0.261, -d + 1.593]);
            if w < 2. || d < 2. {
                s.companion = V::new(-0.548, 0., 0.537);
            }
        }
        if g == 7 {
            // Two independent bedroom entries with a shared family table.
            s.partition([-0.023, -d + 1.255, 0.023, -d + 1.521]);
        }
        s
    }

    pub(super) fn cloth(self, plain: Color) -> Color {
        if self.wear >= 2 {
            return plain.map(|c| c * 0.54 + 0.082);
        }
        if self.lodging {
            return [0.15, 0.242, 0.309];
        }
        if self.grade < 3 {
            return plain;
        }
        [
            [0.49, 0.059, 0.109],
            [0.074, 0.188, 0.41],
            [0.038, 0.296, 0.214],
            [0.353, 0.106, 0.382],
        ][(hash(self.arms) % 4) as usize]
    }
}

pub(super) fn fixture(m: &mut Mesh, kind: &Fixture, p: V, w: f32, d: f32, cloth: Color) {
    match kind {
        Fixture::Settee => {
            table(m, p, w, d, 0.125);
            block(m, p + V::new(0.094, 0.121, 0.), 0.056, 0.206, d, WOOD);
            block(
                m,
                p + V::new(0.064, 0.166, 0.),
                0.039,
                0.145,
                d - 0.019,
                cloth,
            );
            for side in [-1., 1.] {
                block(
                    m,
                    p + V::new(-0.035, 0.123, side * 0.145),
                    0.183,
                    0.051,
                    0.278,
                    cloth,
                );
                block(m, p + V::new(0., 0.122, side * 0.302), w, 0.104, 0.037, OAK);
                block(
                    m,
                    p + V::new(0.038, 0.174, side * 0.207),
                    0.063,
                    0.081,
                    0.116,
                    LINEN,
                );
            }
        }
        Fixture::Tea => {
            table(m, p, w, d, 0.187);
            let q = p + V::Y * 0.187;
            rect(m, q + V::Y * 0.001, w - 0.045, d - 0.059, LINEN);
            m.ring((q + V::Y * 0.003).to_array(), 0.061, 0.05, 0.075, 12, JADE);
            m.ring((q + V::Y * 0.078).to_array(), 0.05, 0.018, 0.017, 12, BRASS);
            for side in [-1., 1.] {
                let cup = q + V::new(0.064 * side, 0.003, 0.122 * side);
                m.ring(cup.to_array(), 0.033, 0.037, 0.041, 9, BRICK);
                m.ring((cup + V::Y * 0.041).to_array(), 0.03, 0.03, 0.002, 9, WOOD);
            }
        }
        Fixture::Library => {
            // Shelves mounted against the forward partition open into the study.
            let start = m.0.len();
            shelf(m, p + V::Z * 0.025, 29, true);
            for v in &mut m.0[start..] {
                v[0] = 2. * p.x - v[0];
                v[2] = 2. * p.z - v[2] + 0.05;
            }
        }
        Fixture::Desk => {
            table(m, p, w, d, 0.257);
            book(m, p + V::Y * 0.258);
            let inkwell = p + V::new(0.051, 0.257, -0.096);
            m.ring(inkwell.to_array(), 0.033, 0.024, 0.042, 8, INK);
            block(m, inkwell + V::Y * 0.04, 0.012, 0.093, 0.011, LINEN);
        }
        Fixture::Cupboard => {
            block(m, p, w, 0.368, d, WOOD);
            for dy in [0.061, 0.213] {
                block(m, p + V::new(w * 0.5, dy, 0.), 0.024, 0.124, d - 0.018, OAK);
                block(
                    m,
                    p + V::new(w * 0.5 + 0.011, dy + 0.051, 0.),
                    0.02,
                    0.026,
                    0.068,
                    BRASS,
                );
            }
            let jar = p + V::new(0., 0.368, -0.047);
            m.ring(jar.to_array(), 0.067, 0.052, 0.119, 10, LINEN);
            m.ring(
                (jar + V::Y * 0.119).to_array(),
                0.055,
                0.03,
                0.027,
                10,
                cloth,
            );
            bottle(m, p + V::new(0., 0.368, 0.072), JADE);
        }
        Fixture::Keys => {
            table(m, p, w, d, 0.256);
            book(m, p + V::Y * 0.256);
            let board = p + V::new(0.075, 0.256, 0.);
            block(m, board, 0.034, 0.292, d - 0.016, WOOD);
            for i in 0..6 {
                let key = board
                    + V::new(
                        -0.023,
                        0.061 + 0.116 * (i / 3) as f32,
                        0.073 * ((i % 3) as f32 - 1.),
                    );
                block(m, key, 0.016, 0.066, 0.014, BRASS);
                block(m, key, 0.018, 0.014, 0.031, BRASS);
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn berth(m: &mut Mesh, address: Residence, p: V, slot: usize, dye: Color) {
    if slot >= address.occupants && !address.lodging {
        // Reserve the same rectangle for a spare pull-out bed with folded
        // linen and storage. No resident is assigned to the stowed berth.
        block(m, p - V::Z * 0.19, 0.361, 0.149, 0.311, WOOD);
        block(m, p + V::new(0., 0.149, -0.19), 0.376, 0.031, 0.325, OAK);
        block(m, p + V::new(0., 0.108, -0.032), 0.057, 0.048, 0.015, BRASS);
        for row in 0..3 {
            block(
                m,
                p + V::new(0., 0.18 + row as f32 * 0.036, -0.18),
                0.279,
                0.035,
                0.211,
                if row == 1 { LINEN } else { dye },
            );
        }
        return;
    }
    bed(m, p, dye);
    if address.lodging {
        block(m, p + V::new(0., 0.012, 0.176), 0.276, 0.086, 0.307, OAK);
        block(m, p + V::new(0., 0.044, 0.329), 0.045, 0.036, 0.016, BRASS);
    } else {
        accents::bedding(m, p, slot, dye);
    }
    if !address.lodging && address.grade >= 2 {
        for side in [-1., 1.] {
            let post = p + V::new(side * 0.164, 0., -0.348);
            block(m, post, 0.031, 0.371, 0.035, OAK);
            m.ring(
                (post + V::Y * 0.37).to_array(),
                0.023,
                0.01,
                0.042,
                6,
                BRASS,
            );
        }
        block(m, p + V::new(0., 0.294, -0.351), 0.332, 0.058, 0.025, dye);
    }
}

pub(super) fn finish(m: &mut Mesh, s: &Plan, dye: Color) {
    let a = s.address;
    if a.grade == 0 || a.lodging {
        return;
    }
    let (w, d) = (s.half.x, s.half.z);
    if let Some((_, p, length, _)) = s
        .fixtures
        .iter()
        .find(|(k, ..)| matches!(k, Fixture::Board))
    {
        rect(m, *p + V::Y * 0.248, *length - 0.036, 0.142, dye);
    }
    if a.grade < 3 || w < 1. || d < 1. {
        return;
    }
    // The gallery has room between the bedroom divider and the inner
    // berth for matching bedside cabinets. Keep the foot aisle clear.
    if let Some(stairs) = s.stairs {
        if w >= 2. {
            for sign in [-1., 1.] {
                let p = V::new(sign * (w - 1.685), stairs.top().y, -d + 0.319);
                table(m, p, 0.32, 0.281, 0.202);
                let q = p + V::Y * 0.202;
                book(m, q + V::Z * 0.061);
                let light = q + V::new(0.07 * sign, 0., -0.066);
                m.ring(light.to_array(), 0.061, 0.024, 0.084, 10, BRASS);
                m.ring(
                    (light + V::Y * 0.084).to_array(),
                    0.083,
                    0.048,
                    0.102,
                    10,
                    LINEN,
                );
            }
        }
    }
    // Framed wool rugs mark the study and reception alcove.
    if w >= 2. && d >= 2. {
        for side in [-1., 1.] {
            let at = V::new(side * (w + 0.51) * 0.5, 0.004, d - 1.821);
            let width = w - 0.704;
            let color = if side > 0. { JADE } else { dye };
            rect(m, at, width, 1.011, color);
            rect(m, at + V::Y * 0.001, width - 0.076, 0.933, BRASS);
            rect(
                m,
                at + V::Y * 0.002,
                width - 0.101,
                0.906,
                color.map(|v| v * 0.77),
            );
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let corner = at + V::new(x * (width * 0.5 - 0.126), 0.003, z * 0.377);
                    rect(m, corner, 0.076, 0.076, BRASS);
                    rect(m, corner + V::Y * 0.001, 0.043, 0.043, LINEN);
                }
            }
            if w > 2.65 && d > 2.5 {
                let q = V::new(side * 1.47, 0.004, -0.7);
                rect(m, q, 1.49, 0.672, dye);
                rect(m, q + V::Y * 0.001, 1.407, 0.591, LINEN);
                rect(m, q + V::Y * 0.002, 1.364, 0.548, dye);
            }
        }
    }
    // Paired woven rugs mark the places where the family gathers.
    for side in [-1., 1.] {
        let center = V::new(side * (w * 0.5), 0.004, d - 0.569);
        rect(m, center, w - 0.624, 0.338, dye);
        for offset in [-0.127, 0.127] {
            rect(
                m,
                center + V::new(0., 0.001, offset),
                w - 0.659,
                0.012,
                BRASS,
            );
        }
    }
    let top = V::new(w - 0.296, 0.216, -d + 1.406);
    if a.grade >= 4 {
        // A household crest and lamp above the chest.
        let banner = top + V::new(0., 0.014, -0.101);
        block(m, banner, 0.271, 0.324, 0.017, dye);
        block(m, banner + V::Y * 0.317, 0.324, 0.022, 0.021, BRASS);
        for i in 0..=a.arms % 3 {
            block(
                m,
                banner + V::new(-0.066 + i as f32 * 0.064, 0.09, 0.013),
                0.025,
                0.157,
                0.014,
                BRASS,
            );
        }
        let lamp = top + V::new(-0.112, 0., 0.023);
        m.ring(lamp.to_array(), 0.058, 0.025, 0.058, 8, BRASS);
        m.ring(
            (lamp + V::Y * 0.058).to_array(),
            0.03,
            0.029,
            0.118,
            8,
            LINEN,
        );
        m.ring(
            (lamp + V::Y * 0.174).to_array(),
            0.017,
            0.,
            0.036,
            7,
            [1., 0.55, 0.059],
        );
    }
    if a.grade >= 5 {
        for row in 0..a.grade - 3 {
            let at = top + V::new(0.062, row as f32 * 0.035, 0.021);
            block(
                m,
                at,
                0.144,
                0.033,
                0.099,
                if row % 2 == 0 { JADE } else { BRICK },
            );
            block(m, at + V::new(0., 0.007, 0.004), 0.139, 0.016, 0.10, LINEN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routes_survive_all_grades_and_lodging_conversion() {
        for (w, d) in [
            (1., 1.),
            (1., 2.),
            (2., 1.),
            (2., 2.),
            (3., 3.),
            (4., 4.),
            (5., 5.),
            (3., 2.),
            (2., 3.),
        ] {
            let fp = footprint(w, d);
            for kind in 0..=8 {
                let a = Residence {
                    grade: kind.min(7),
                    lodging: kind == 8,
                    occupants: 3,
                    wear: 0,
                    arms: 22,
                };
                for count in 1..=6 {
                    let s = a.apply(Plan::new(fp.half, count));
                    for target in s.bed_approach.iter().copied().chain(s.seats()).chain([
                        s.table,
                        s.table2,
                        s.wash,
                        s.hearth,
                        s.chair,
                        s.idle,
                        s.companion,
                    ]) {
                        assert!(
                            visit::can_walk(s.half, &s.obstacles, s.door - V::Z * 0.15, target),
                            "grade={kind} {w}×{d}, count={count} {target:?}"
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn mansion_rooms_remain_reachable_with_stairs() {
        for (side, grade) in [(3., 4), (4., 5), (5., 6), (5., 7)] {
            let mut s = Residence {
                grade,
                occupants: 6,
                ..Residence::default()
            }
            .apply(Plan::new(footprint(side, side).half, 6));
            s.add_gallery();
            let stair = s.stairs.unwrap().bottom();
            if side >= 4. {
                for (i, &[x, z, r, b]) in s.obstacles.iter().enumerate() {
                    for &[l, t, a, y] in &s.obstacles[..i] {
                        assert!(
                            x >= a || r <= l || z >= y || b <= t,
                            "overlap tier {grade} {x} {z} {r} {b} vs {l} {t} {a} {y}"
                        );
                    }
                }
            }
            for target in s
                .seats()
                .chain([s.companion, s.chair, s.hearth, s.wash, s.idle, stair])
            {
                assert!(
                    visit::can_walk(s.half, &s.obstacles, s.door - V::Z * 0.15, target),
                    "tier {grade} unreachable {target:?}"
                );
            }
            if side >= 4. {
                assert!(s.chair.z < s.half.z - 1.19 && s.companion.z < s.half.z - 1.19);
                assert!(s.partitions.iter().any(|r| r[2] - r[0] > 1.));
            }
            if side >= 5. {
                assert!(s.wash.z < 0.);
            }
        }
    }
    #[test]
    fn every_grade_and_lodging_is_visibly_distinct() {
        let mut seen = vec![];
        for kind in 0..=8 {
            let a = Residence {
                grade: kind.min(7),
                lodging: kind == 8,
                occupants: 3,
                wear: 0,
                arms: 22,
            };
            let s = a.apply(Plan::new(footprint(3., 3.).half, 6));
            let mut m = Mesh::default();
            furnish(&mut m, Room::new(V::ZERO, V::ONE, Homes, 0), V::Z, 79, &s);
            assert!(m.0.iter().flatten().all(|x| x.is_finite()));
            assert!(!seen.contains(&m.0));
            seen.push(m.0);
        }
    }
}
