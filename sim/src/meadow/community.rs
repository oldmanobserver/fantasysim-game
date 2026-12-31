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
