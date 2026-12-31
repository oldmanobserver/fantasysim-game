//! Demand is a planning estimate. Investors can bid beyond it.
use super::*;

fn draw(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

impl City {
    fn investment_seed(&self, id: Id) -> u64 {
        draw((u64::from(self.world.seed) << 16) | u64::from(id))
    }
    fn interest(&self, id: Id, i: usize, d: &District) -> i64 {
        let supply = d.open[i] + d.pending[i];
        let excess = (supply * self.effective_capacity(i)).saturating_sub(d.people);
        let risk = (self.investment_seed(id) % 21) as i64;
        let food = if i < 2 && d.food_gap { 52 } else { 0 };
        let labour = if d.people == 0 {
            -12
        } else if d.staffed[i] < d.open[i] {
            -9
        } else {
            5
        };
        (12 + risk + food + labour
            - i64::from(excess.min(80)) / 3
            - i64::from(self.world.finance.tax) / 2)
            .clamp(2, 95)
    }

    pub(super) fn investment_review(&self, id: Id, k: Use, d: &District) -> bool {
        if k == Homes {
            return self.world.society.awaiting()
                || d.people < 18
                || d.needs[..2] == [0, 0]
                || self.world.ticks.is_multiple_of(5);
        }
        let Some(i) = k.service() else { return false };
        let needed = if self.extraction(id) {
            d.people.div_ceil(self.effective_capacity(2).max(1)) > d.extractors
        } else {
            d.needs[i] > 0
        };
        if needed || i >= 3 {
            return needed;
        }
        // One review per frontage per day, accelerated while households miss meals.
        let period = if i < 2 && d.food_gap { 24 } else { 720 };
        let seed = self.investment_seed(id);
        let tick = self.world.ticks;
        let slot = (seed % period) / 12 * 12;
        tick % period == slot
            && (draw(seed ^ (tick / period)) % 100) < self.interest(id, i, d) as u64
    }
}

#[test]
fn private_development_without_residents() {
    let mut c = City::new(46, [36, 12, 16, 250, 100]);
    c.edit(124, 163, Road);
    c.edit(248, 287, Commerce);
    for _ in 0..1440 {
        c.step();
    }
    assert_eq!(c.total.people, 0);
    assert!(c.total.open[1] > 0);
    assert_eq!(c.total.needs[1], 0);
}
