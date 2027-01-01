//! Compare homes along nearby streets on the same floor and road network.
use super::*;
impl HousingMarket {
    pub fn wear(&self, id: Id) -> u8 {
        self.wear.get(&id).copied().unwrap_or(0)
    }
    /// None for occupied or new builds, false for boarded, true during refit.
    pub fn vacancy(&self, id: Id, tick: u64) -> Option<bool> {
        self.turnover
            .get(&id)
            .map(|until| until.saturating_sub(tick) <= 3 * 720)
    }
    pub(in crate::meadow) fn reopen(&mut self, id: Id, demand: bool) {
        if self.turnover.contains_key(&id) && self.wear(id) == 6 {
            // An outside builder rehabilitates the repossessed unit. Add
            // space only when families are waiting, preserving higher grades.
            if demand && self.grade(id) >= 4 {
                self.lodgings.insert(id);
            }
            if demand && self.grade(id) < 1 {
                self.improvements.insert(id, 1);
            }
            self.redeveloped = self.redeveloped.saturating_add(1);
        }
        self.remove(id);
    }
    pub fn grade(&self, id: Id) -> u8 {
        self.improvements.get(&id).copied().unwrap_or(0)
    }
    pub fn rating(&self, id: Id) -> u8 {
        self.ratings.get(&id).copied().unwrap_or(50)
    }
    pub(in crate::meadow) fn demolish(&mut self, id: Id) {
        self.remove(id);
        self.projects.remove(&id);
        self.lodgings.remove(&id);
        self.features.remove(&id);
        self.ancestral.remove(&id);
        self.lost.remove(&id);
        self.building_log.remove(&id);
        self.improvements.remove(&id);
        self.ratings.remove(&id);
    }
}
impl City {
    pub(super) fn maintain_homes(&mut self) {
        let m = self.world.finance.housing.as_ref().unwrap();
        let day = self.day();
        let landlords: BTreeMap<_, _> = m
            .rentals
            .iter()
            .map(|(&owner, &unit)| (unit, owner))
            .collect();
        let disconnected: std::collections::BTreeSet<_> = m
            .contracts
            .keys()
            .copied()
            .filter(|&id| self.district(id).is_none())
            .collect();
        let mut failed = vec![];
        let mut jobs = vec![];
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        for (&id, t) in &m.contracts {
            let wear = m.wear(id);
            let grade = m.grade(id);
            if t.owned && grade >= 3 && day % 30 == u64::from(id) % 30 {
                let Some(account) = f.households.get_mut(&id) else {
                    continue;
                };
                if !estate::upkeep(grade, account, &mut f.outside) {
                    m.wear.insert(id, (wear + 2).min(6));
                    if wear >= 4 && grade >= 4 && t.debt == 0 && !m.rentals.contains_key(&id) {
                        failed.push(id);
                    } else if wear >= 4 {
                        m.improvements.insert(id, grade - 1);
                        m.wear.insert(id, 2);
                    }
                    continue;
                }
                jobs.push((id, grade));
            }
            if t.missed > 0 || t.late > 0 || disconnected.contains(&id) {
                m.wear.insert(id, (wear + 1).min(6));
            } else if wear > 0 {
                // Outside landlords cover their own work. Local owners
                // retain a cash buffer before commissioning repairs.
                if let Some(owner) = if t.owned {
                    Some(&id)
                } else {
                    landlords.get(&id)
                } {
                    // Timber and roofing supplies kept on site save a
                    // delivery without reducing the cost of skilled labour.
                    let bill = if m.has_storehouse(id) { 4 } else { 6 };
                    let Some(a) = f.households.get_mut(owner).filter(|a| a.cash >= 50 + bill)
                    else {
                        continue;
                    };
                    a.cash -= bill;
                    f.outside += bill;
                }
                if wear == 1 {
                    m.wear.remove(&id);
                } else {
                    m.wear.insert(id, wear - 1);
                }
                m.repairs = m.repairs.saturating_add(1);
            }
        }
        self.estate_jobs(jobs);
        for home in failed {
            self.estate_auction(home);
        }
    }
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
        let mut profiles = BTreeMap::new();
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
                    *score += 3 * i32::from(m.grade(id).min(4))
                        - 5 * i32::from(crowded)
                        - i32::from(m.wear(id));
                    if m.contracts
                        .get(&id)
                        .is_some_and(|t| t.missed > 0 || t.late > 0)
                    {
                        *score -= 4;
                    }
                    if self.world.enterprises.hiring
                        && f.market.is_some()
                        && !f.unlimited
                        && self.vulnerable_home(id)
                    {
                        *score -= 4;
                    }
                    let counts = profiles.entry(key).or_insert([0u32; 3]);
                    counts[if m.wear(id) >= 2 {
                        0
                    } else if m.grade(id) >= 3 {
                        2
                    } else {
                        1
                    }] += 1;
                    let nights = self.crowding(id).0;
                    homes.push((
                        key,
                        id,
                        n,
                        crowded,
                        nights,
                        self.taste(id).reserves(m.grade(id)),
                    ));
                }
                Commerce if workers.contains(&id) => *score += 8,
                School | Clinic => *score += 10,
                Industry if workers.contains(&id) => *score -= 6,
                _ => {}
            }
        }
        let day = self.day();
        let mut projects = Vec::new();
        let f = &mut self.world.finance;
        let m = f.housing.as_mut().unwrap();
        m.ratings.clear();
        for (key, id, n, crowded, nights, reserve) in homes {
            let [worn, ordinary, large] = profiles[&key];
            let shift = if worn > ordinary + large {
                -6
            } else if large >= 2 && large >= ordinary {
                5
            } else {
                0
            };
            let score = (blocks[&key] + shift).clamp(0, 100) as u8;
            m.ratings.insert(id, score);
            // Stagger improvements across the month. Crowded owners may
            // add space even where resale demand is weak.
            let grade = m.grade(id);
            if let Some(&end) = m.projects.get(&id) {
                if end <= day && m.wear(id) == 0 {
                    m.improvements.insert(id, grade + 1);
                    let log = m.building_log.entry(id).or_default();
                    if log.len() == 16 {
                        log.remove(1);
                    }
                    log.push((day, grade + 1));
                    m.projects.remove(&id);
                }
                continue;
            }
            // Reconsider a build weekly after two weeks of unrelieved crowding.
            let urgent = crowded && nights >= 14 && nights.is_multiple_of(7);
            if grade >= 7
                || m.orders.contains_key(&id)
                || m.wear(id) > 0
                || !(urgent || estate::review_due(id, grade, day))
                || (!crowded && score < if grade < 2 { 35 } else { 50 })
                || !m.contracts.get(&id).is_some_and(|t| t.owned && t.debt == 0)
            {
                continue;
            }
            let Some(a) = f.households.get_mut(&id) else {
                continue;
            };
            if let Some(cost) = estate::budget(id, grade, a.cash - reserve, a.wages, n) {
                projects.push((id, grade, cost));
            }
        }
        for (id, g, cost) in projects {
            self.expand_home(id, g, cost);
        }
    }
}
