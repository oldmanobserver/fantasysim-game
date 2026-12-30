use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shortage {
    #[default]
    None,
    Road,
    Grain,
    Tools,
}
impl City {
    pub(super) fn provision(&mut self, troops: u8, equip: bool) -> Result<(), Shortage> {
        let shop = trade::market(self).ok_or(Shortage::Road)?;
        let reserve = trade::grain_target(self, shop, false);
        let e = &mut self.world.economy;
        let held = e
            .residents
            .values()
            .filter(|r| r.shopping && r.target == Some(shop))
            .count() as u32
            * 12;
        let grain = u32::from(troops);
        let kits = if equip { u64::from(troops) } else { 0 };
        if e.spares < kits {
            return Err(Shortage::Tools);
        }
        let stock = e.stock.get_mut(&shop).ok_or(Shortage::Grain)?;
        if stock.saturating_sub(held.max(reserve)) < grain {
            return Err(Shortage::Grain);
        }
        *stock -= grain;
        e.consumed += u64::from(grain);
        e.spares -= kits;
        let m = &mut self.world.wilds.militia;
        m.rations = m.rations.saturating_add(u64::from(grain));
        m.equipment = m.equipment.saturating_add(kits);
        Ok(())
    }
}
#[test]
fn muster_supplies_atomic_and_training() {
    let mut c = trade::tests::village();
    c.defense_action(0, DefenseAction::Threats).unwrap();
    for _ in 0..2 {
        c.muster_policy(Muster::Budget);
    }
    c.muster_week();
    assert_eq!(c.world.wilds.militia.ready, 3);
    c.muster_week();
    assert!(c.world.wilds.militia.ready > 3);
    c.world.economy.spares = 0;
    let before = c.world.economy.stock.clone();
    assert_eq!(c.provision(2, true), Err(Shortage::Tools));
    assert_eq!(before, c.world.economy.stock);
    c.world.economy.spares = 4;
    c.provision(2, true).unwrap();
    c.provision(2, false).unwrap();
    assert_eq!(c.world.economy.spares, 2);
    assert_eq!(c.world.wilds.militia.rations, 4);
    let shop = trade::market(&c).unwrap();
    c.world.economy.stock.insert(shop, 1);
    assert_eq!(c.provision(2, true), Err(Shortage::Grain));
    assert_eq!(c.world.economy.spares, 2);
}
