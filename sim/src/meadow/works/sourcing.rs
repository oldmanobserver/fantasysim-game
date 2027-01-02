//! Local collection is a construction shift. Larger routes use the regional fleet.
use super::*;
use crate::meadow::economy::production::Good;
impl Project {
    // Keep a real timber frame. Stone and fired tile can replace only the infill.
    fn requirement(&self, good: Good) -> u32 {
        let remaining = self.timber.saturating_sub(self.delivered);
        match good {
            Good::Boards => remaining,
            Good::RoofTile | Good::Stone => {
                remaining.min((self.timber / 2).saturating_sub(self.workshop_units))
            }
            _ => 0,
        }
    }
}
impl City {
    pub(super) fn collect_supplies(&mut self, p: &mut Project, site: Id) -> Option<i64> {
        if self.world.settlement_source.is_none()
            || self
                .world
                .economy
                .production
                .available_lots()
                .next()
                .is_none()
        {
            return None;
        }
        let net = self.district(site)?;
        let (cost, from, good, units) = self
            .world
            .economy
            .production
            .available_lots()
            .filter_map(|lot| {
                let need = p.requirement(lot.good);
                let from = lot.place;
                if need == 0
                    || lot.owner != from
                    || self.district(from) != Some(net)
                    || !self.world.finance.firms.contains_key(&from)
                    || self.premises(from).closed
                {
                    return None;
                }
                let haul =
                    (from % SIDE).abs_diff(site % SIDE) + (from / SIDE).abs_diff(site / SIDE);
                if haul > 12 {
                    return None;
                }
                let units = need
                    .min(u32::from(lot.units))
                    .min(if haul <= 6 { 4 } else { 2 }) as u16;
                let cost =
                    i64::from(units) * (1 + i64::from(lot.quality >= 75)) + i64::from(haul > 6);
                (units > 0 && cost <= self.world.finance.available().min(self.world.finance.cash))
                    .then_some((cost, from, lot.good, units))
            })
            .min_by_key(|&(cost, from, _, units)| (cost * 100 / i64::from(units), from))?;
        let f = &mut self.world.finance;
        let seller = f.firms.get_mut(&from)?;
        if seller.cash > finance::LIMIT - cost
            || !self.world.economy.production.take_goods(from, good, units)
        {
            return None;
        }
        seller.cash += cost;
        f.cash -= cost;
        let n = u32::from(units);
        p.delivered += n;
        p.workshop_units += n;
        p.last_supplier = Some(from);
        Some(cost)
    }
}
#[test]
fn phase398_stone_is_infill_not_a_frame() {
    let mut project = Project::plan(Homes, 3, None).unwrap();
    assert_eq!(project.requirement(Good::Stone), 3);
    project.workshop_units = 3;
    project.delivered = 3;
    assert_eq!(project.requirement(Good::RoofTile), 0);
    assert_eq!(project.requirement(Good::Boards), 3);
    assert_eq!(project.requirement(Good::Clay), 0);
}

impl Project {
    pub(super) fn trade(&self) -> usize {
        match self.stage() {
            _ if self.kind == Stone => 1,
            2 => 1, // masonry
            4 => 2, // roofing
            _ => 0, // carpentry
        }
    }
}
pub(super) fn trained(
    camp: &settlers::Camp,
    log: &BTreeMap<u64, [u16; 3]>,
    who: u64,
    trade: usize,
) -> bool {
    log.get(&who).is_some_and(|r| r[trade] >= 120)
        || (trade == 0
            && camp
                .people
                .get(&who)
                .map(|p| p.skill)
                .or_else(|| camp.home.memories.get(&who).map(|m| m.skill))
                == Some(settlers::Skill::Carpentry))
}
pub(super) fn teach(minutes: u32, learned: &mut u16) -> u32 {
    let lesson = minutes
        .min(10)
        .min(u32::from(120u16.saturating_sub(*learned)));
    *learned += lesson as u16;
    minutes - lesson
}
#[test]
fn phase399_training_charges_the_teacher_and_follows_the_worker() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let camp = settlers::Camp::new(settlers::Scenario::Homesteaders, &mut city, 4500, 1).unwrap();
    let mut log = BTreeMap::<u64, [u16; 3]>::new();
    let mut charged = 0;
    for _ in 0..12 {
        charged += 60 - teach(60, &mut log.entry(1).or_default()[2]);
    }
    assert_eq!(charged, 120);
    assert!(trained(&camp, &log, 1, 2));
    assert!(!trained(&camp, &log, 2, 2));
    assert!(!trained(&camp, &log, 1, 1));
    assert_eq!(teach(60, &mut log.get_mut(&1).unwrap()[2]), 60);
}

#[test]
fn phase404_cottage_supply_and_road_closure() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.begin_frontier(0)?;
    let shop = tile(43, 47).unwrap();
    let house = tile(48, 47).unwrap();
    let crossing = tile(45, 46).unwrap();
    assert_eq!(
        c.edit(tile(43, 46).unwrap(), tile(48, 46).unwrap(), Road),
        6
    );
    for l in c.world.lots.values_mut().filter(|l| l.kind == Road) {
        l.progress = 6;
    }
    c.connect();
    c.world.lots.insert(
        shop,
        Lot {
            kind: Industry,
            progress: 6,
        },
    );
    c.world.lots.insert(
        house,
        Lot {
            kind: Homes,
            progress: 1,
        },
    );
    c.world.finance.firms.entry(shop).or_default();
    let cash = c.world.finance.cash;
    let old = c.world.finance.firms[&shop].cash;
    let mut p = Project::plan(Homes, 3, None).unwrap();
    c.world.economy.production.deposit(shop, Good::Boards, 5, 1);
    let price = c.collect_supplies(&mut p, house).expect("nearby stock");
    assert_eq!(p.delivered, 4);
    assert_eq!(c.world.finance.cash, cash - price);
    assert_eq!(c.world.finance.firms[&shop].cash, old + price);
    c.world
        .works
        .as_mut()
        .unwrap()
        .sites
        .insert(house, p.clone());
    assert!(c.construction_status(house).unwrap().contains("Workshop"));
    c.world.lots.remove(&crossing);
    c.connect();
    assert!(c.collect_supplies(&mut p, house).is_none());
    assert!(c.construction_status(house).unwrap().contains("offline"));
    assert_eq!(c.world.economy.production.available(shop, Good::Boards), 1);
    assert!(c.world.economy.production.balanced());
    Ok(())
}
