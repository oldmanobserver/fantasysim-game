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
