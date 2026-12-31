//! Shared housing and emergency support for families between permanent homes.
use super::*;
impl City {
    pub(super) fn host_offers(&self) -> Vec<(Id, usize)> {
        let w = &self.world;
        if !w.society.awaiting() {
            return Vec::new();
        }
        let mut offers = Vec::new();
        for (&id, a) in &w.finance.households {
            if a.emergency_due > 0 || a.cash < 100 || self.hungry(id) || self.district(id).is_none()
            {
                continue;
            }
            let residents = self.family(id).0;
            let beds = self.room(id).saturating_sub(residents);
            if residents > 0 && beds > 0 && a.cash >= 100 * i64::from(residents) + i64::from(beds) {
                offers.push((id, beds as usize));
            }
        }
        offers.sort_by_key(|&(id, beds)| (beds, id));
        offers
    }
}

#[test]
fn housing_relief_host_keeps_family_together() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 * 4 {
        c.step();
    }
    let home = *c
        .world
        .finance
        .households
        .keys()
        .min_by_key(|&&i| c.family(i).0)
        .unwrap();
    c.quake(home, false, false);
    c.crisis_action(crises::Action::Camps)?;
    let host = *c
        .world
        .finance
        .households
        .keys()
        .filter(|&&i| i != home)
        .max_by_key(|&&i| c.room(i).saturating_sub(c.family(i).0))
        .unwrap();
    let w = &mut c.world;
    let h = &mut w.society.population.housing;
    let g = &mut h.waiting[0];
    let n = g.members.len();
    let acct = w.finance.households.get_mut(&host).unwrap();
    w.finance.outside += acct.cash - 2000;
    acct.cash = 2000;
    let stock = w.economy.stock.get_mut(&host).unwrap();
    *stock += 20;
    w.economy.produced += 20;
    g.cash = Some(0);
    g.bills = 5;
    let before = w.finance.outside;
    w.society.relief = false;
    c.private_gift();
    assert_eq!(c.world.finance.outside, before);
    c.world.society.relief = true;
    c.private_gift();
    let w = &mut c.world;
    assert_eq!(w.finance.outside, before + 4);
    assert!(!w.society.waiting_gift(true, |_| false));
    assert!(w.society.waiting_gift(true, |_| true));
    let g = &w.society.population.housing.waiting[0];
    assert_eq!((g.bills, g.cash), (0, Some(1)));
    let offers = c.host_offers();
    assert!(
        offers.iter().any(|&(id, beds)| id == host && beds >= n),
        "{offers:?}, need {n}"
    );
    for _ in 0..14 {
        c.refuge_day();
    }
    let h = &c.world.society.population.housing;
    assert_eq!(h.hosted, 14 * n as u64);
    assert_eq!(h.waiting[0].guest_days, 14);
    assert!(c.valid_finance());
    c.restore(&c.encode()?)?;
    c.refuge_day();
    assert_eq!(c.world.society.population.housing.waiting[0].host, None);
    Ok(())
}

impl Housing {
    pub(super) fn capacity(&self) -> usize {
        12 + 6 * self.wings.iter().filter(|&&days| days > 0).count()
    }
}
pub(super) fn expand(wings: &mut [u8; 2], available: i64, people: usize) -> bool {
    // Leave a week of operating costs for the additional beds.
    if available < 36 + 6 * 7 + people as i64 {
        return false;
    }
    let Some(wing) = wings.iter_mut().find(|v| **v == 0) else {
        return false;
    };
    *wing = 30;
    true
}
#[test]
fn housing_relief_expansion_is_bounded_and_expires() {
    let mut h = Housing::default();
    assert!(!expand(&mut h.wings, 83, 6));
    assert_eq!(h.capacity(), 12);
    assert!(expand(&mut h.wings, 84, 6));
    assert_eq!(h.capacity(), 18);
    assert!(expand(&mut h.wings, 100, 6));
    assert!(!expand(&mut h.wings, 500, 1));
    assert_eq!(h.capacity(), 24);
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.society.population.housing = h;
    for _ in 0..30 {
        c.refuge_day();
    }
    assert_eq!(c.world.society.population.housing.capacity(), 12);
}

impl Society {
    pub(in crate::meadow) fn waiting_gift(
        &mut self,
        faith: bool,
        eligible: impl Fn(u8) -> bool,
    ) -> bool {
        let h = &mut self.population.housing;
        let amount = if faith { 2 } else { 4 };
        let Some(g) = h
            .waiting
            .iter_mut()
            .filter(|g| {
                g.disaster
                    && (g.bills > 0 || g.cash.unwrap_or(0) < 8 * g.members.len() as i64)
                    && eligible(g.roots.iter().fold(0, |mask, r| mask | r))
            })
            .max_by_key(|g| (g.outside_days, g.bills, g.days))
        else {
            return false;
        };
        let paid = g.bills.min(amount);
        g.bills -= paid;
        *g.cash.get_or_insert(0) += amount - paid;
        h.gifts[usize::from(faith)] += amount as u64;
        true
    }
}
impl City {
    pub(in crate::meadow) fn private_gift(&mut self) {
        let w = &self.world;
        if !w.society.relief || !w.society.awaiting() || w.finance.unlimited {
            return;
        }
        let donor = w
            .finance
            .households
            .iter()
            .filter_map(|(&id, a)| {
                let spare = a.cash - 100 * i64::from(self.family(id).0);
                (spare >= 4 && a.emergency_due == 0 && !self.hungry(id)).then_some((spare, id))
            })
            .max();
        let w = &mut self.world;
        let Some((_, id)) = donor else { return };
        if w.society.waiting_gift(false, |_| true) {
            w.finance.households.get_mut(&id).unwrap().cash -= 4;
            w.finance.outside += 4;
        }
    }
}

fn premium(demand: usize, construction: usize) -> i64 {
    if demand == 0 {
        0
    } else {
        1 + demand.saturating_sub(construction).min(2) as i64
    }
}
impl City {
    pub(in crate::meadow) fn shortage_premium(&self) -> i64 {
        let demand = self.world.society.population.housing.waiting.len();
        if demand == 0 {
            return i64::from(self.short_on_housing());
        }
        let mut construction = 0;
        for &id in self.world.plots.keys() {
            let lot = self.world.lots[&id];
            if lot.kind != Homes {
                continue;
            }
            if !lot.built() && self.disaster_work(id).is_none() && self.district(id).is_some() {
                construction += 1;
            }
        }
        premium(demand, construction)
    }
}
#[test]
fn housing_relief_quotes_ease_with_rebuilding() {
    assert_eq!(premium(12, 0), 3);
    assert_eq!(premium(2, 1), 2);
    assert_eq!(premium(2, 2), 1);
    assert_eq!(premium(0, 0), 0);
}

#[cfg(test)]
impl Society {
    pub(in crate::meadow) fn community_totals(&self) -> [u64; 4] {
        let h = &self.population.housing;
        [h.hosted, h.expansions, h.gifts[0], h.gifts[1]]
    }
}
