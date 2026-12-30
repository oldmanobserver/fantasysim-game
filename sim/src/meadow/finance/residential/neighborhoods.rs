//! Compare homes along nearby streets on the same floor and road network.
use super::*;
impl HousingMarket {
    pub fn grade(&self, id: Id) -> u8 {
        self.improvements.get(&id).copied().unwrap_or(0)
    }
    pub fn rating(&self, id: Id) -> u8 {
        self.ratings.get(&id).copied().unwrap_or(50)
    }
    pub(in crate::meadow) fn demolish(&mut self, id: Id) {
        self.remove(id);
        self.improvements.remove(&id);
        self.ratings.remove(&id);
    }
}
impl City {
    pub(super) fn review_blocks(&mut self) {
        let f = &self.world.finance;
        let m = f.housing.as_ref().unwrap();
        let workers: std::collections::BTreeSet<_> = self
            .world
            .economy
            .residents
            .values()
            .filter_map(|r| r.job)
            .collect();
        let mut blocks = BTreeMap::new();
        let mut homes = Vec::new();
        for (&id, p) in &self.world.plots {
            let lot = self.world.lots[&id];
            if !lot.built() {
                continue;
            }
            let Some(net) = self.district(id) else {
                continue;
            };
            let key = (
                net,
                floor(id),
                p.front % SIDE / 10,
                p.front % PLANE / SIDE / 10,
            );
            let score = blocks.entry(key).or_insert(50i32);
            match lot.kind {
                Homes => {
                    let n = self.family(id).0;
                    let crowded = n > self.room(id);
                    *score += 3 * i32::from(m.grade(id)) - 5 * i32::from(crowded);
                    if m.contracts
                        .get(&id)
                        .is_some_and(|t| t.missed > 0 || t.late > 0)
                    {
                        *score -= 4;
                    }
                    homes.push((key, id, n, crowded));
                }
                Commerce if workers.contains(&id) => *score += 8,
                School | Clinic => *score += 10,
                Industry if workers.contains(&id) => *score -= 6,
                _ => {}
            }
        }
        let day = self.day();
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        m.ratings.clear();
        for (key, id, n, crowded) in homes {
            let score = blocks[&key].clamp(0, 100) as u8;
            m.ratings.insert(id, score);
            // Stagger improvements across the month. Crowded owners may
            // add space even where resale demand is weak.
            let grade = m.grade(id);
            if grade >= 2
                || day % 30 != u64::from(id) % 30
                || (!crowded && score < 50)
                || !m.contracts.get(&id).is_some_and(|t| t.owned && t.debt == 0)
            {
                continue;
            }
            let Some(a) = f.households.get_mut(&id) else {
                continue;
            };
            let cost = 120 + 80 * i64::from(grade);
            if a.cash >= cost + 200 + 30 * i64::from(n) {
                a.cash -= cost;
                f.outside += cost;
                m.improvements.insert(id, grade + 1);
            }
        }
    }
}
