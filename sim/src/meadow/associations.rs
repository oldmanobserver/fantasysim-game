//! Voluntary associations use actual service attendance at local midnight.
//! Funds are earmarked in outside accounts until spent on civic contracts.
use super::*;

pub const NAMES: [&str; 4] = ["Merchants", "Artisans", "Grove circle", "Hearth"];
const CAP: u32 = 150;
const GRANT: u32 = 12;
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Associations {
    pub dues: bool,
    pub grants: bool,
    groups: [Group; 4],
    award: Option<usize>,
}
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    members: u32,
    influence: u8,
    fund: u32,
    raised: u64,
    awards: u64,
    spent: u64,
    sponsored: u64,
}
impl Associations {
    pub(super) fn valid(&self, ticks: u64) -> bool {
        let weeks = (ticks.saturating_add(240) / 720) / 7;
        if self
            .groups
            .iter()
            .map(|g| u128::from(g.awards))
            .sum::<u128>()
            > u128::from(weeks)
        {
            return false;
        }
        self.award.is_none_or(|i| i < 4)
            && self.groups.iter().all(|g| {
                g.members <= u32::from(SIZE)
                    && g.influence <= 100
                    && g.fund <= CAP
                    && g.sponsored <= g.spent
                    && g.awards <= weeks
                    && g.raised <= weeks * u64::from(CAP)
                    && g.raised + g.awards * u64::from(GRANT)
                        == g.spent.saturating_add(u64::from(g.fund))
            })
    }
    fn compete(&mut self, f: &mut finance::Finance, guild: bool, week: u64) {
        self.award = None;
        if !self.grants
            || f.unlimited
            || f.arrears != 0
            || f.cash - f.debt < (30 * f.spending).max(500) + i64::from(GRANT)
        {
            return;
        }
        let winner = (0..4)
            .filter(|&i| {
                let g = &self.groups[i];
                g.members > 0 && g.fund <= CAP - GRANT
            })
            .max_by_key(|&i| {
                let g = &self.groups[i];
                let backing = if (i < 2) == guild { 10 } else { 0 };
                let priority = u32::from(g.influence) + backing + (CAP - g.fund) / 3;
                (
                    priority,
                    std::cmp::Reverse(g.awards),
                    (i + week as usize) % 4,
                )
            });
        if let Some(i) = winner {
            self.award = winner;
            let g = &mut self.groups[i];
            g.awards += 1;
            g.fund += GRANT;
            f.cash -= i64::from(GRANT);
            f.outside += i64::from(GRANT);
        }
    }
}
impl City {
    fn backer(&self, kind: services::Kind) -> Option<(usize, u32)> {
        use services::Kind::*;
        if self.world.finance.unlimited {
            return None;
        }
        let i = match kind {
            Guild | Exchange | Merchants | Bank | Mint => 0,
            Forge | GreatForge | Engineering | Masons | Academy => 1,
            Grove | SacredGrove | Druids | LifeTree | Granary => 2,
            Temple | Cathedral | Ancestors | Shelter | Kitchen | Hospital => 3,
            Library => {
                self.world
                    .associations
                    .groups
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| g.members > 0 && g.fund > 0 && g.influence >= 10)
                    .max_by_key(|(_, g)| (g.influence, g.fund))?
                    .0
            }
            _ => return None,
        };
        let g = &self.world.associations.groups[i];
        let amount = g.fund.min(kind.cost() / 4);
        (g.members > 0 && g.influence >= 10 && amount > 0).then_some((i, amount))
    }
    pub fn service_price(&self, kind: services::Kind) -> u32 {
        kind.cost() - self.backer(kind).map_or(0, |(_, amount)| amount)
    }
    pub fn sponsorship(&self, kind: services::Kind) -> Option<String> {
        let (i, n) = self.backer(kind)?;
        Some(format!("{} pledge {n} cr", NAMES[i]))
    }
    pub(super) fn fund_service(&mut self, kind: services::Kind) -> bool {
        let pledge = self.backer(kind);
        if !self.finance_charge(i64::from(self.service_price(kind))) {
            return false;
        }
        if let Some((i, amount)) = pledge {
            let g = &mut self.world.associations.groups[i];
            g.fund -= amount;
            g.spent += u64::from(amount);
            g.sponsored += u64::from(amount);
        }
        true
    }
    pub fn association_policy(&mut self, public: bool) -> &'static str {
        self.checkpoint();
        let a = &mut self.world.associations;
        if public {
            a.grants = !a.grants;
            if a.grants {
                "Weekly grants authorized"
            } else {
                "Public grants paused"
            }
        } else {
            a.dues = !a.dues;
            if a.dues {
                "Voluntary dues authorized"
            } else {
                "Dues paused"
            }
        }
    }
    pub(super) fn association_day(&mut self) {
        let w = &mut self.world;
        let day = (w.ticks + 240) / 720;
        let a = &mut w.associations;
        let f = &mut w.finance;
        for g in &mut a.groups {
            g.members = 0;
        }
        let week = day / 7;
        for (&id, h) in &mut f.households {
            let mask = w.cultures.participation(id) & 7 | (u8::from(w.rites.attending(id)) << 3);
            if mask == 0 {
                continue;
            }
            let mut paid = false;
            for offset in 0..4 {
                let i = (week as usize + offset + usize::from(id)) % 4;
                if mask & (1 << i) == 0 {
                    continue;
                }
                let g = &mut a.groups[i];
                g.members += 1;
                if day.is_multiple_of(7)
                    && a.dues
                    && !f.unlimited
                    && !paid
                    && h.cash > 50
                    && h.wages > 0
                    && g.fund < CAP
                {
                    h.cash -= 1;
                    f.outside += 1;
                    g.fund += 1;
                    g.raised += 1;
                    paid = true;
                }
            }
        }
        for (i, g) in a.groups.iter_mut().enumerate() {
            if g.members == 0 {
                g.influence = g.influence.saturating_sub(3);
            } else {
                let bonus = u8::from(i < 3 && w.cultures.benefit(i));
                g.influence = (g.influence + g.members.min(3) as u8 + bonus).min(100);
            }
        }
        if day.is_multiple_of(7) {
            a.compete(f, w.politics.guild_chair(), week);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn congregation() -> Result<City, String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.place_service(a - 2 * SIDE, services::Kind::Temple)?;
        c.association_policy(false);
        c.association_policy(true);
        Ok(c)
    }
    #[test]
    fn sponsorship_follows_placement() -> Result<(), String> {
        let mut c = congregation()?;
        for _ in 0..21 * 720 {
            c.step();
        }
        let kind = services::Kind::Kitchen;
        let before = c.world.clone();
        let price = c.service_price(kind);
        assert!(price < kind.cost());
        assert!(c.place_service(tile(44, 46).unwrap(), kind).is_err());
        assert!(c.world == before);
        let id = (0..PLANE)
            .find(|&i| c.service_preview(i, kind).is_ok())
            .unwrap();
        c.place_service(id, kind)?;
        assert_eq!(c.world.finance.cash, before.finance.cash - i64::from(price));
        assert_eq!(
            c.world.associations.groups[3].sponsored,
            u64::from(kind.cost() - price)
        );
        assert!(c.valid_finance());
        let mut copy = congregation()?;
        copy.restore(&c.encode()?)?;
        assert!(copy.world == c.world);
        assert!(c.undo(false));
        assert!(
            c.world.associations == before.associations
                && c.world.finance.cash == before.finance.cash
        );
        Ok(())
    }
    #[test]
    fn dues_and_grants() -> Result<(), String> {
        let mut c = congregation()?;
        for _ in 0..7 * 720 {
            c.step();
        }
        assert!(c.world.associations.groups[3].members > 0);
        assert!(c.world.associations.groups[3].influence > 0);
        assert!(c.valid_finance());
        let mut copy = congregation()?;
        copy.restore(&c.encode()?)?;
        for city in [&mut c, &mut copy] {
            for _ in 0..7 * 720 {
                city.step();
            }
        }
        assert!(c.world == copy.world);
        let a = &mut c.world.associations;
        let f = &mut c.world.finance;
        let before = f.cash;
        let fund = a.groups[3].fund;
        f.cash = 500;
        a.compete(f, false, 3);
        assert_eq!(f.cash, 500);
        f.cash = before.max(1000);
        f.spending = 0;
        f.arrears = 0;
        f.debt = 0;
        a.compete(f, false, 4);
        assert_eq!(a.groups[3].fund, fund + GRANT);
        a.groups[3].fund += 1;
        assert!(!a.valid(28 * 720));
        Ok(())
    }
}
