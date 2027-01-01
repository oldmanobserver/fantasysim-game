//! A sleeping place reserves a frame, a foot aisle and, in compact rooms,
//! a second berth immediately above the first. The same ordered slots are
//! used at night, in the inspect panel and for household morale.
use super::*;
use gallery::Stairs;

impl Plan {
    pub(super) fn columns(&self) -> usize {
        if self.half.x <= 1. {
            return 3;
        }
        // A central partition and two mirrored rows of fixed-width beds.
        let pairs = ((self.half.x - 0.30 - 0.225) / 0.419).floor() as usize + 1;
        2 * pairs
    }

    pub(super) fn distribute_beds(&mut self) {
        let columns = self.columns();
        let mut used = vec![0usize; self.storeys - 1];
        let (w, d) = (self.half.x, self.half.z);
        for (i, (bed, aisle)) in self.beds.iter_mut().zip(&mut self.bed_approach).enumerate() {
            // The first four slots include two contiguous places for a
            // double frame. Fill the remaining floors evenly after that.
            let floor = if i < 4 {
                0
            } else {
                (0..used.len()).min_by_key(|&k| used[k]).unwrap()
            };
            let slot = used[floor];
            used[floor] += 1;
            let column = slot % columns;
            let sign = if column.is_multiple_of(2) { -1. } else { 1. };
            let x = sign * (w - 0.30 - (column / 2) as f32 * 0.419);
            let y = (floor + 1) as f32 * Stairs::RISE;
            *bed = V::new(x, y + 0.255 + (slot / columns) as f32 * 0.374, 0.728 - d);
            *aisle = V::new(x, y, 0.992 - d);
        }
        if let Some([a, b]) = self.pair.take() {
            self.join_beds(a, b);
        }
    }

    pub(super) fn prepare_bedding(&mut self, g: &Meadow, id: Id) {
        if self.permanent >= self.beds.len() {
            return;
        }
        self.unfolded = bedding_open(g, id);
        for bed in self.beds.iter_mut().skip(self.permanent) {
            // Lower sleeping pose on a thin pallet or a suspended canvas cot.
            bed.y -= 0.128;
        }
    }
}

pub(in crate::ford::meadow) fn bedding_open(g: &Meadow, id: Id) -> bool {
    !(480..1200).contains(&g.city.minute())
        || g.city.world.economy.residents.iter().any(|(&key, r)| {
            r.home == id && matches!(g.city.daily_action(key), "Sleeping" | "Recovering")
        })
}

pub(super) fn pallet(m: &mut Mesh, feet: V, base: f32, open: bool, dye: Color) {
    let at = feet - V::new(0., 0.127, 0.293);
    let upper = at.y - base > 0.2;
    if !open {
        // Carry straps and the rolled blanket stay at the head of the bay.
        let roll = at - V::Z * 0.26;
        crate::actors::rod(
            m,
            roll - V::X * 0.17 + V::Y * 0.088,
            roll + V::X * 0.17 + V::Y * 0.088,
            0.085,
            0.085,
            dye,
        );
        for x in [-0.095, 0.095] {
            block(m, roll + V::X * x, 0.031, 0.179, 0.173, WOOD);
            block(
                m,
                roll + V::new(x, 0.083, 0.086),
                0.043,
                0.042,
                0.012,
                BRASS,
            );
        }
        if upper {
            block(m, roll - V::Y * 0.022, 0.376, 0.022, 0.2, OAK);
        }
        return;
    }
    if upper {
        for side in [-1., 1.] {
            for z in [-0.34, 0.34] {
                block(
                    m,
                    V::new(at.x + side * 0.181, base, at.z + z),
                    0.025,
                    0.45,
                    0.025,
                    WOOD,
                );
            }
            block(m, at + V::X * (side * 0.181), 0.025, 0.043, 0.71, OAK);
        }
        for i in 1..=3 {
            block(
                m,
                V::new(at.x, base + 0.112 * i as f32, at.z + 0.353),
                0.375,
                0.024,
                0.024,
                WOOD,
            );
        }
    }
    block(m, at, 0.355, 0.044, 0.704, [0.61, 0.425, 0.196]);
    block(m, at + V::Y * 0.044, 0.339, 0.023, 0.686, LINEN);
    block(
        m,
        at + V::new(0., 0.067, -0.227),
        0.256,
        0.047,
        0.133,
        LINEN,
    );
    block(m, at + V::new(0., 0.067, 0.107), 0.348, 0.034, 0.452, dye);
    for z in [0.222, 0.254] {
        block(m, at + V::new(0., 0.101, z), 0.348, 0.004, 0.017, LINEN);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn temporary_bedding_folds_away_and_paid_frames_reuse_the_same_bays() {
        for (width, levels, n, permanent) in
            [(1., 1, 3, 2), (1., 1, 5, 4), (2., 2, 8, 6), (5., 4, 38, 30)]
        {
            let mut s = Plan::new(footprint(width, width).half, n);
            if levels > 1 {
                s.add_gallery();
                s.arrange_storeys(levels);
            }
            let render = |s: &Plan| {
                let mut m = Mesh::default();
                for i in 0..levels {
                    beds(&mut m, s, BRICK, i);
                }
                assert!(m.0.iter().all(|v| v[0].abs() < s.half.x
                    && v[1] >= -0.001
                    && v[1] < levels as f32 * Stairs::RISE
                    && v[2].abs() < s.half.z));
                m.0
            };
            let furnished = render(&s);
            let access = s.bed_approach.clone();
            s.permanent = permanent;
            for point in &mut s.beds[permanent..] {
                point.y -= 0.128;
            }
            let sleeping = render(&s);
            s.unfolded = false;
            let folded = render(&s);
            assert!(furnished != sleeping && sleeping != folded);
            assert_eq!(s.bed_approach, access);
        }
    }
}
