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

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub road: Vec<Id>,
    pub count: u8,
    pub progress: u32,
    pub returning: bool,
    pub blocked: bool,
}
impl Column {
    pub fn end(&self) -> u32 {
        4 * self.road.len().saturating_sub(1) as u32
    }
    pub(super) fn valid(&self) -> bool {
        (1..=3).contains(&self.count)
            && !self.road.is_empty()
            && self.road.len() <= 2 * usize::from(PLANE)
            && self.road.iter().all(|&id| id < PLANE)
            && self
                .road
                .windows(2)
                .all(|p| adjacent(p[0]).any(|i| i == p[1]))
            && self.progress <= self.end()
    }
    fn advance(&mut self, c: &City) -> bool {
        if !c.threats_enabled()
            || !(c.world.wilds.militia.campaign
                || c.world.wilds.militia.contest && c.world.wilds.militia.claims)
            || c.world.wilds.militia.ready <= self.count
        {
            self.returning = true;
        }

        let next = if self.returning {
            self.progress.saturating_sub(1)
        } else {
            (self.progress + 1).min(self.end())
        };
        let i = self.progress.min(next) as usize / 4;
        let j = next.max(self.progress).div_ceil(4) as usize;
        self.blocked = (!self.returning && c.world.trade.closed)
            || ![self.road[i], self.road[j]]
                .iter()
                .all(|&id| c.cart_open(id) && c.freight_net[id as usize] != SIZE);
        if !self.blocked {
            self.progress = next;
        }
        self.returning && self.progress == 0
    }
}
impl Realm {
    pub(super) fn move_columns(&mut self, live: &City) {
        for camp in &mut self.book.security.camps {
            for (s, slot) in camp.border.columns.iter_mut().enumerate() {
                let Some(unit) = slot else { continue };
                let i = self
                    .book
                    .members
                    .iter()
                    .position(|m| m.id == camp.towns[s])
                    .unwrap();
                if unit.advance(self.towns[i].as_ref().unwrap_or(live)) {
                    *slot = None;
                }
            }
        }
    }
}
impl Border {
    pub(super) fn deploy(&mut self, s: usize, c: &mut City, n: u8) -> Result<u8, Shortage> {
        if c.world.trade.closed {
            return Err(Shortage::Road);
        }
        let slot = &mut self.columns[s];
        if let Some(unit) = slot {
            if unit.returning {
                return Ok(0);
            }
            if unit.blocked || !trade::clear(c, &unit.road) {
                return Err(Shortage::Road);
            }
            c.provision(unit.count, false)?;
            return Ok(if unit.progress == unit.end() {
                unit.count
            } else {
                0
            });
        }
        let road = trade::market(c)
            .and_then(|id| c.approach(id))
            .ok_or(Shortage::Road)?;
        c.provision(n, true)?;
        *slot = Some(Column {
            road,
            count: n,
            progress: 0,
            returning: false,
            blocked: false,
        });
        Ok(0)
    }
}
