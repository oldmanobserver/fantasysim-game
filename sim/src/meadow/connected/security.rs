//! Both directions and every cargo on a corridor share a wilderness camp.
use super::*;
#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Security {
    pub camps: Vec<Camp>,
    pub premiums: u64,
    pub claims: u64,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camp {
    pub towns: [u64; 2],
    pub strength: u8,
    pub last: u64,
    pub raids: u64,
    pub stolen: u64,
    pub repelled: u64,
}
impl Camp {
    pub fn faction(&self) -> &'static str {
        ["Ash Jackals", "Red Talons", "Mist Wolves"][self.kind()]
    }
    fn kind(&self) -> usize {
        ((self.towns[0].wrapping_mul(7) ^ self.towns[1]) % 3) as usize
    }
    pub fn risk(&self, tick: u64) -> u8 {
        self.strength
            .saturating_sub((tick.saturating_sub(self.last) / (7 * DAY)).min(10) as u8)
    }
}
impl Book {
    pub(super) fn valid_security(&self) -> bool {
        let mut seen = std::collections::BTreeSet::new();
        self.security.claims <= self.security.premiums
            && self.security.camps.iter().all(|c| {
                c.towns[0] < c.towns[1]
                    && seen.insert(c.towns)
                    && c.towns
                        .iter()
                        .all(|id| self.members.iter().any(|m| m.id == *id))
                    && c.last <= self.tick
                    && c.strength <= 10
                    && c.raids <= c.stolen
                    && c.stolen <= c.raids.saturating_mul(50)
            })
            && self.lines.iter().all(|l| {
                l.load.as_ref().is_none_or(|x| {
                    (x.premium == 0
                        || (x.exposed
                            && x.premium == x.cost.div_ceil(20)
                            && self.security.premiums >= u64::from(x.premium)))
                        && x.indemnity <= x.cost
                        && (x.indemnity == 0
                            || (x.premium > 0
                                && x.stolen > 0
                                && self.security.claims >= u64::from(x.indemnity)))
                        && x.stolen <= x.qty
                        && x.qty.saturating_add(x.stolen) <= 100
                        && (x.stolen == 0 || (x.elapsed >= 360 && x.exposed))
                        && (!x.exposed
                            || (!x.roads[0].is_empty()
                                && self.security.camps.iter().any(|c| c.towns == pair(l.key))))
                })
            })
    }
}
fn pair(k: Key) -> [u64; 2] {
    [k.from.min(k.to), k.from.max(k.to)]
}
impl Security {
    pub fn pool(&self) -> u64 {
        self.premiums.saturating_sub(self.claims)
    }
    pub(super) fn depart(&mut self, line: &mut Line, a: &City, b: &mut City, tick: u64) {
        let Some(x) = line.load.as_mut() else {
            return;
        };
        if x.roads[0].is_empty() || !a.threats_enabled() || !b.threats_enabled() {
            return;
        }
        x.exposed = true;
        // Premium is an optional treasury expense in addition to the freight order.
        let premium = x.cost.div_ceil(20);
        let f = &b.world.finance;
        if b.world.wilds.board.insure
            && f.arrears == 0
            && f.cash >= relief::RESERVE + i64::from(premium)
            && self.premiums.checked_add(u64::from(premium)).is_some()
        {
            x.premium = premium;
            trade::cash(b, -i64::from(premium));
            self.premiums += u64::from(premium);
        }
        let towns = pair(line.key);
        if !self.camps.iter().any(|c| c.towns == towns) {
            self.camps.push(Camp {
                towns,
                strength: 0,
                last: tick,
                raids: 0,
                stolen: 0,
                repelled: 0,
            });
        }
        let c = self.camps.iter_mut().find(|c| c.towns == towns).unwrap();
        let danger = a
            .world
            .wilds
            .board
            .danger()
            .max(b.world.wilds.board.danger());
        c.strength = (c.risk(tick) + 1 + u8::from(x.cost >= 60) + u8::from(danger >= 2)).min(10);
        c.last = tick;
    }
    pub(super) fn crossing(
        &mut self,
        l: &mut Line,
        a: &City,
        b: &mut City,
        tick: u64,
    ) -> Option<String> {
        let x = l.load.as_mut()?;
        if !x.exposed || x.elapsed != 360 || !a.threats_enabled() || !b.threats_enabled() {
            return None;
        }
        let pool = self.pool();
        let camp = self.camps.iter_mut().find(|c| c.towns == pair(l.key))?;
        let risk = camp.risk(tick);
        camp.last = tick;
        camp.strength = risk;
        if risk == 0 {
            return None;
        }
        let cover = [a, b]
            .iter()
            .any(|c| c.world.wilds.board.safe_until > c.world.ticks);
        if cover || x.rider.is_some() {
            camp.strength = risk.saturating_sub(3);
            camp.repelled = camp.repelled.saturating_add(1);
            return Some(format!("{} repelled / {} safe", camp.faction(), x.qty));
        }
        let bonus = match camp.kind() {
            0 => x.cost >= 60,
            1 => x.qty >= 20,
            _ => l.key.grain(),
        };
        if risk + u8::from(bonus) < 3 || x.qty < 2 {
            return None;
        }
        let loss = (x.qty * u32::from(risk + u8::from(bonus)))
            .div_ceil(22)
            .min(x.qty / 2);
        if x.premium > 0 {
            let value = loss * x.cost / x.qty;
            x.indemnity = u64::from(value).min(pool) as u32;
            self.claims += u64::from(x.indemnity);
            trade::cash(b, i64::from(x.indemnity));
        }
        x.qty -= loss;
        x.stolen = loss;
        camp.strength = (risk + 1).min(10);
        camp.raids = camp.raids.saturating_add(1);
        camp.stolen = camp.stolen.saturating_add(u64::from(loss));
        Some(format!(
            "{} stole {loss} {} / {} left / claim {} cr",
            camp.faction(),
            l.key.goods(),
            x.qty,
            x.indemnity
        ))
    }
}
