//! Household textiles are portable and distinct from a building's cultural
//! facade. Use the family at the address, including people currently at work.
use super::*;

const THREAD: [Color; 8] = [
    [0.49, 0.081, 0.092],
    [0.096, 0.179, 0.316],
    [0.122, 0.281, 0.096],
    [0.021, 0.298, 0.308],
    [0.633, 0.264, 0.042],
    [0.349, 0.058, 0.241],
    [0.157, 0.108, 0.364],
    [0.138, 0.316, 0.228],
];

#[derive(Default, Clone, Copy)]
pub(super) struct Weave {
    pub(super) roots: u8,
    owners: [u8; 6],
}

impl Weave {
    pub(super) fn at(g: &Meadow, id: Id) -> Self {
        let mut result = Self::default();
        // The same stable ordering assigns sleeping places in visit::household.
        for (slot, r) in g
            .city
            .world
            .economy
            .residents
            .values()
            .filter(|r| r.home == id)
            .enumerate()
        {
            result.roots |= r.ancestry;
            if let Some(owner) = result.owners.get_mut(slot) {
                *owner = r.ancestry;
            }
        }
        result
    }
    pub(super) fn dye(&self, slot: Option<usize>, base: Color) -> Color {
        let mask = slot.map_or(self.roots, |i| self.owners[i]);
        if mask == 0 {
            return base;
        }
        let mut result = base;
        let weight = if slot.is_some() { 0.68 } else { 0.45 };
        for i in 0..3 {
            let average = THREAD
                .iter()
                .enumerate()
                .filter(|(j, _)| mask & (1 << j) != 0)
                .map(|(_, c)| c[i])
                .sum::<f32>()
                / mask.count_ones() as f32;
            result[i] = base[i] * (1. - weight) + weight * average;
        }
        result
    }
}

pub(in crate::ford::meadow::view::interior) fn furnished_plan(g: &Meadow, id: Id) -> Plan {
    let mut s = plan(g, id);
    s.textile = Weave::at(g, id);
    s
}

// Five-row woven emblems, one cell per stitch. Gold thread is inlaid flush
// with the runner. Mixed families alternate designs along a common border.
const STITCHES: [[u8; 5]; 8] = [
    [4, 14, 31, 10, 10],  // Gabled house
    [14, 17, 21, 17, 14], // Cut stone
    [3, 7, 14, 12, 16],   // Leaf
    [4, 14, 27, 14, 4],   // Brass cog
    [4, 21, 14, 21, 4],   // Sheaf
    [17, 27, 14, 10, 4],  // Paired scales
    [17, 10, 21, 10, 17], // Crossed threads
    [31, 16, 23, 17, 31], // Spiral
];

pub(super) fn runner(m: &mut Mesh, s: &Plan, dye: Color) {
    let mask = s.textile.roots;
    let d = s.half.z;
    let n = if d < 1. {
        1
    } else if d > 1.4 {
        5
    } else {
        4
    };
    let mut threads = (0..8).filter(|i| mask & (1 << i) != 0).cycle();
    for index in 0..n {
        let center = V::new(0., 0.006, d - 0.247 - index as f32 * 0.264);
        if s.cellar && center.z - 0.108 < 1.707 - d {
            break;
        }
        let family = threads.next();
        let ink = family.map_or(dye, |i| THREAD[i]);
        for (size, tint, raise) in [(0.108, BRASS, 0.), (0.094, ink, 0.001)] {
            let p = center + V::Y * raise;
            quad(
                m,
                [
                    p - V::X * size,
                    p + V::Z * size,
                    p + V::X * size,
                    p - V::Z * size,
                ],
                tint,
            );
        }
        if let Some(i) = family {
            for (row, bits) in STITCHES[i].iter().enumerate() {
                for col in 0..5 {
                    if bits & (1 << col) != 0 {
                        let p = center
                            + V::new((2. - col as f32) * 0.02, 0.002, (row as f32 - 2.) * 0.02);
                        rect(m, p, 0.02, 0.02, LINEN);
                    }
                }
            }
        }
    }
    if mask.count_ones() > 1 {
        // A small selvedge keeps every thread represented even on a tiny rug.
        let count = mask.count_ones() as f32;
        for (i, (_, color)) in THREAD
            .iter()
            .enumerate()
            .filter(|(i, _)| mask & (1 << i) != 0)
            .enumerate()
        {
            let x = 0.308 * ((i as f32 + 0.5) / count - 0.5);
            rect(m, V::new(x, 0.007, d - 0.118), 0.301 / count, 0.021, *color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_household_textiles_fit_the_existing_runner() {
        let mut s = Plan::new(footprint(1., 1.).half, 3);
        let mut patterns = vec![];
        for mask in 1..=u8::MAX {
            s.textile.roots = mask;
            let mut m = Mesh::default();
            runner(&mut m, &s, BRICK);
            assert!(m.0.iter().all(|p| p[0].abs() < 0.20
                && p[1] > 0.004
                && p[1] < 0.01
                && p[2] < s.half.z - 0.075
                && p[2] > s.half.z - 0.445));
            assert!(!patterns.contains(&m.0));
            patterns.push(m.0);
        }
    }
    #[test]
    fn household_changes_follow_residents_and_leave_access_unchanged() {
        let mut g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24]).unwrap());
        let (&person, r) = g.city.world.economy.residents.iter().next().unwrap();
        let id = r.home;
        let base = plan(&g, id);
        for r in g
            .city
            .world
            .economy
            .residents
            .values_mut()
            .filter(|r| r.home == id)
        {
            r.ancestry = 2;
        }
        let dwarves = furnished_plan(&g, id);
        assert_eq!(dwarves.textile.roots, 2);
        g.city
            .world
            .economy
            .residents
            .get_mut(&person)
            .unwrap()
            .ancestry = 2 | 64 | 128;
        let mixed = furnished_plan(&g, id);
        assert_eq!(mixed.textile.roots, 2 | 64 | 128);
        assert_ne!(
            dwarves.textile.dye(Some(0), JADE),
            mixed.textile.dye(Some(0), JADE)
        );
        assert_eq!(base.obstacles, mixed.obstacles);
        assert_eq!(base.beds, mixed.beds);
    }
}
