//! A permanent improvement paid for by the household that owns the site.
//! Stored supplies reduce the cost of repair, never the underlying wear.
use super::*;

const STORE: u8 = 8;
const COST: i64 = 220;
impl HousingMarket {
    pub(in crate::meadow::finance::residential) fn has_storehouse(&self, id: Id) -> bool {
        self.features(id) & STORE != 0
    }
}
impl City {
    pub fn home_storehouse(&self, id: Id) -> bool {
        id < PLANE
            && self
                .world
                .finance
                .housing
                .as_ref()
                .is_some_and(|m| m.has_storehouse(self.root(id)))
    }

    pub(super) fn storehouse_quote(&self, id: Id) -> Result<(), String> {
        if id >= PLANE
            || !self
                .world
                .lots
                .get(&id)
                .is_some_and(|l| l.kind == Homes && l.built())
            || !self
                .world
                .plots
                .get(&id)
                .is_some_and(|p| p.width >= 2 && p.depth >= 3)
        {
            return Err(
                "Choose a completed surface home with a yard on a plot of at least 2×3.".into(),
            );
        }
        let f = &self.world.finance;
        let m = f.housing.as_ref().ok_or("Enable private housing first.")?;
        if m.has_storehouse(id) {
            return Err("This home already has a repair store.".into());
        }
        if !m.active
            || !m.development
            || m.grade(id) < 2
            || m.wear(id) > 0
            || m.projects.contains_key(&id)
            || m.orders.contains_key(&id)
            || !m.contracts.get(&id).is_some_and(|t| t.owned && t.debt == 0)
        {
            return Err(
                "An unencumbered family house in good repair with no other project is needed."
                    .into(),
            );
        }
        if !f
            .households
            .get(&id)
            .is_some_and(|a| a.cash >= COST + self.taste(id).garden_fund())
        {
            return Err("The owners need 220 crowns beyond household savings.".into());
        }
        Ok(())
    }

    pub(super) fn pay_storehouse(&mut self, id: Id) {
        let f = &mut self.world.finance;
        f.households.get_mut(&id).unwrap().cash -= COST;
        f.outside += COST;
        *f.housing.as_mut().unwrap().features.entry(id).or_default() |= STORE;
    }

    pub fn commission_storehouse(&mut self, id: Id) -> Result<(), String> {
        let id = if id < SIZE { self.root(id) } else { id };
        self.storehouse_quote(id)?;
        self.checkpoint();
        self.pay_storehouse(id);
        Ok(())
    }
}

#[test]
fn paid_repair_store_stays_at_the_address_and_saves_delivery() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let id = tile(48, 45).unwrap();
    let other = tile(50, 45).unwrap();
    let cash = c.world.finance.households[&id].cash;
    let outside = c.world.finance.outside;
    assert!(c.commission_storehouse(tile(33, 45).unwrap()).is_err());
    c.commission_storehouse(id + 1)?;
    assert!(c.home_storehouse(id));
    assert!(c.commission_storehouse(id).is_err());
    assert_eq!(c.world.finance.households[&id].cash, cash - COST);
    assert_eq!(c.world.finance.outside, outside + COST);
    c.restore(&c.encode()?)?;
    let initial = c.world.finance.households[&other].cash;
    let m = c.world.finance.housing.as_mut().unwrap();
    m.wear.insert(id, 1);
    m.wear.insert(other, 1);
    c.maintain_homes();
    assert_eq!(c.world.finance.households[&id].cash, cash - COST - 4);
    assert_eq!(c.world.finance.households[&other].cash, initial - 6);
    assert!(c.home_storehouse(id));
    assert_eq!(c.world.finance.housing.as_ref().unwrap().wear(id), 0);
    Ok(())
}

#[test]
fn private_review_builds_one_repair_store_and_preserves_the_reserve() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let home = tile(48, 45).unwrap();
    let reserve = c.taste(home).garden_fund();
    let cash = c.world.finance.households[&home].cash;
    let mut poor = c.clone();
    poor.world.finance.households.get_mut(&home).unwrap().cash = reserve + COST - 1;
    poor.commission_gardens();
    assert!(!poor.home_storehouse(home));
    c.commission_gardens();
    assert!(c.home_storehouse(home));
    assert_eq!(c.world.finance.households[&home].cash, cash - COST);
    c.restore(&c.encode()?)?;
    Ok(())
}
