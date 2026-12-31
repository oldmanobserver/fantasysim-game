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
    #[serde(default)]
    pub border: Border,
    pub towns: [u64; 2],
    pub strength: u8,
    pub last: u64,
    pub raids: u64,
    pub stolen: u64,
    pub repelled: u64,
    pub until: u64,
    pub patrols: u64,
    pub wins: [u64; 2],
    pub bids: [u8; 2],
}
pub const COMPANIES_ON_ROAD: [&str; 2] = ["Field Guard", "Iron Guard"];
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
                    && c.border.valid()
                    && c.border.peace.valid(self.tick, c.towns, c.border.battles)
                    && (c.border.peace.until <= self.tick || !c.border.contesting)
                    && c.border.truce_until <= self.tick.saturating_add(7 * DAY)
                    && c.border.campaign.valid(self.tick, c.towns)
                    && c.until <= self.tick.saturating_add(7 * DAY)
                    && (c.until == 0 || c.patrols > 0)
                    && c.bids.iter().all(|v| matches!(v, 0 | 2 | 3))
                    && c.raids <= c.stolen
                    && c.stolen <= c.raids.saturating_mul(50)
            })
            && self.lines.iter().all(|l| {
                l.load.as_ref().is_none_or(|x| {
                    x.company
                        .is_none_or(|n| n < 2 && x.rider.is_none() && x.exposed && x.delay == 0)
                        && (x.premium == 0
                            || (x.exposed
                                && x.premium == x.cost.div_ceil(20)
                                && self.security.premiums >= u64::from(x.premium)))
                        && u64::from(x.indemnity) * u64::from(x.qty.saturating_add(x.stolen))
                            <= u64::from(x.cost) * u64::from(x.stolen)
                        && (x.indemnity == 0
                            || (x.premium > 0
                                && x.stolen > 0
                                && self.security.claims >= u64::from(x.indemnity)))
                        && x.stolen <= x.qty
                        && (x.stolen == 0 || (x.rider.is_none() && x.company.is_none()))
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
    fn depart(&mut self, line: &mut Line, a: &City, b: &mut City, tick: u64) {
        let Some(x) = line.load.as_mut() else {
            return;
        };
        if x.roads[0].is_empty() || !a.threats_enabled() || !b.threats_enabled() {
            return;
        }
        x.exposed = true;
        let towns = pair(line.key);
        if !self.camps.iter().any(|c| c.towns == towns) {
            self.camps.push(Camp {
                border: Border::default(),
                towns,
                strength: 0,
                last: tick,
                raids: 0,
                stolen: 0,
                repelled: 0,
                until: 0,
                patrols: 0,
                wins: [0; 2],
                bids: [0; 2],
            });
        }
        let c = self.camps.iter_mut().find(|c| c.towns == towns).unwrap();
        if c.border.campaign.secured_until > tick {
            return;
        }
        let danger = a
            .world
            .wilds
            .board
            .danger()
            .max(b.world.wilds.board.danger());
        c.strength = (c.risk(tick) + 1 + u8::from(x.cost >= 60) + u8::from(danger >= 2)).min(10);
        c.last = tick;
    }
    pub(super) fn dispatch(
        &mut self,
        members: &mut [Member],
        l: &mut Line,
        a: &mut City,
        b: &mut City,
        tick: u64,
    ) {
        self.depart(l, a, b, tick);
        self.protect(members, l, a, b, tick);
        let Some(x) = l.load.as_mut() else {
            return;
        };
        if !x.exposed
            || x.rider.is_some()
            || x.company.is_some()
            || self.camps.iter().any(|c| {
                c.towns == pair(l.key) && c.until.max(c.border.campaign.secured_until) > tick
            })
            || [a as &City, b as &City]
                .iter()
                .any(|town| town.world.wilds.board.safe_until > town.world.ticks)
        {
            return;
        }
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
    }
    fn protect(
        &mut self,
        members: &mut [Member],
        l: &mut Line,
        a: &mut City,
        b: &mut City,
        tick: u64,
    ) {
        let key = l.key;
        let Some(x) = l.load.as_mut() else {
            return;
        };
        if !x.exposed {
            wardens::dispatch(members, l, a, tick);
            return;
        }
        let camp = self
            .camps
            .iter_mut()
            .find(|c| c.towns == pair(key))
            .unwrap();
        if camp.until.max(camp.border.campaign.secured_until) > tick {
            return;
        }
        let embargo = members.iter().any(|m| {
            (m.id == key.from && m.government.sanctions(key.to))
                || (m.id == key.to && m.government.sanctions(key.from))
        });
        if a.world.wilds.board.joint && b.world.wilds.board.joint && !embargo {
            if let (Some(i), Some(j)) = (a.world.associations.bid(2), b.world.associations.bid(2)) {
                a.world.associations.security_fee(i, 2);
                b.world.associations.security_fee(j, 2);
                camp.until = tick + 7 * DAY;
                camp.patrols = camp.patrols.saturating_add(1);
                camp.strength = camp.strength.saturating_sub(2);
                return;
            }
        }
        if a.world.wilds.board.enabled && a.world.wilds.board.safe_until <= a.world.ticks {
            // Specialist guards underbid the town warden after bandits establish a camp.
            let active = camp.strength >= 3 || camp.raids > 0;
            camp.bids = [
                3 - u8::from(active && key.grain()),
                3 - u8::from(active && !key.grain()),
            ];
            let i = usize::from((camp.bids[1], camp.wins[1]) < (camp.bids[0], camp.wins[0]));
            let price = camp.bids[i];
            if price < 3 || !members.iter().any(|m| m.station(tick) == Some(key.from)) {
                if let Some(sponsor) = a.world.associations.bid(u32::from(price)) {
                    a.world.associations.security_fee(sponsor, u32::from(price));
                    x.company = Some(i as u8);
                    camp.wins[i] = camp.wins[i].saturating_add(1);
                    return;
                }
            }
        }
        wardens::dispatch(members, l, a, tick);
    }
    pub(super) fn crossing(
        &mut self,
        l: &mut Line,
        a: &City,
        b: &mut City,
        tick: u64,
        members: &[Member],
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
        if cover || camp.until > tick || x.company.is_some() || x.rider.is_some() {
            camp.strength = risk.saturating_sub(3);
            camp.repelled = camp.repelled.saturating_add(1);
            return Some(format!("{} repelled / {} safe", camp.faction(), x.qty));
        }
        let risk = match camp.border.control {
            Control::Disputed => (risk + 1).min(10),
            Control::Open if !camp.border.pact => risk,
            _ => risk.saturating_sub(1),
        };
        let risk = if shared_watch(members, camp.towns) {
            risk.saturating_sub(1)
        } else {
            risk
        };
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
        camp.strength = (camp.strength + 1).min(10);
        camp.raids = camp.raids.saturating_add(1);
        camp.stolen = camp.stolen.saturating_add(u64::from(loss));
        Some(format!(
            "{} stole {loss} {} / {} left / claim {} crowns",
            camp.faction(),
            l.key.goods(),
            x.qty,
            x.indemnity
        ))
    }
}
