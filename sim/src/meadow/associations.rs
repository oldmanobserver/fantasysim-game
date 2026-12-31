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
    #[serde(default)]
    quests: u64,
    #[serde(default)]
    commissions: u64,
    #[serde(default)]
    hunts: u64,
    #[serde(default)]
    escorts: u64,
    #[serde(default)]
    security: u64,
    feasts: u64,
    relief: u64,
    days_left: u8,
}
impl Associations {
    pub(super) fn fund_hunt(&mut self, i: usize) {
        let g = &mut self.groups[i];
        g.hunts += 1;
        g.spent += 4;
        g.fund -= 4;
    }
    pub(super) fn hunts(&self) -> u64 {
        self.groups[0].hunts.saturating_add(self.groups[1].hunts)
    }
    pub fn escorts(&self) -> u64 {
        self.groups[0]
            .escorts
            .saturating_add(self.groups[1].escorts)
    }
    pub(super) fn security_fee(&mut self, sponsor: usize, price: u32) {
        let g = &mut self.groups[sponsor];
        g.security += u64::from(price);
        g.spent += u64::from(price);
        g.fund -= price;
    }
    pub(super) fn hire_guard(&mut self) -> bool {
        let Some(i) = self.bid(3) else {
            return false;
        };
        let g = &mut self.groups[i];
        g.escorts += 1;
        g.spent += 3;
        g.fund -= 3;
        true
    }
    pub fn guild_fund(&self) -> u32 {
        self.groups[0].fund
    }
    pub fn artisan_fund(&self) -> u32 {
        self.groups[1].fund
    }
    pub(super) fn quest_count(&self) -> u64 {
        self.groups[0].quests.saturating_add(self.groups[1].quests)
    }
    pub(super) fn bid(&self, cost: u32) -> Option<usize> {
        (0..2)
            .filter(|&i| {
                let g = &self.groups[i];
                g.members > 0 && g.influence >= 10 && g.fund >= cost
            })
            .max_by_key(|&i| {
                let g = &self.groups[i];
                (std::cmp::Reverse(g.quests), g.influence, g.fund)
            })
    }
    pub(super) fn post_quest(&mut self, i: usize, cost: u32) {
        let g = &mut self.groups[i];
        g.quests += 1;
        g.commissions += u64::from(cost);
        g.spent += u64::from(cost);
        g.fund -= cost;
    }
    pub(super) fn balanced_quests(&self, sites: &[Ruin]) -> bool {
        self.groups.iter().enumerate().all(|(i, g)| {
            let mut count = 0;
            let mut spent = 0;
            for r in sites
                .iter()
                .filter(|r| r.contract && usize::from(r.artisan) == i)
            {
                count += 1;
                spent += u64::from(r.job.cost());
            }
            (count, spent) == (g.quests, g.commissions)
        })
    }
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.award.map_or_else(
            || "No grant this week".into(),
            |i| format!("12 crowns grant / {}", NAMES[i]),
        )];
        let festivals = [
            "Market fair",
            "Craft parade",
            "Bloom feast",
            "Lantern supper",
        ];
        for (i, g) in self.groups.iter().enumerate() {
            lines.push(format!(
                "{}   {} homes   {} crowns",
                NAMES[i], g.members, g.fund
            ));
            lines.push(format!("Influence {}   Awards {}", g.influence, g.awards));
            lines.push(format!(
                "Built {} crowns   Festivals {}",
                g.sponsored, g.feasts
            ));
        }
        lines.push(format!("Hearth relief   {} crowns", self.groups[3].relief));
        if let Some((i, g)) = self
            .groups
            .iter()
            .enumerate()
            .find(|(_, g)| g.days_left > 0)
        {
            lines.push(format!("{}   {} days", festivals[i], g.days_left));
        } else {
            lines.push("Monthly festival costs 8 crowns".into());
        }
        let established = self.traditions();
        lines.push(format!(
            "Active traditions   {} / 4",
            established.count_ones()
        ));
        lines.push("Dues   1 crown per working home".into());
        lines.push("Keep 50 crowns after dues".into());
        lines
    }
    pub(super) fn valid(&self, ticks: u64) -> bool {
        let day = ticks.saturating_add(240) / 720;
        let weeks = day / 7;
        if self
            .groups
            .iter()
            .map(|g| u128::from(g.feasts))
            .sum::<u128>()
            > u128::from(day / 30)
            || self.groups.iter().filter(|g| g.days_left > 0).count() > 1
            || self.groups[..3].iter().any(|g| g.relief != 0)
        {
            return false;
        }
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
                    && g.feasts <= weeks
                    && g.days_left <= 7
                    && (g.days_left == 0 || g.feasts > 0)
                    && g.relief <= weeks * 2
                    && u128::from(g.sponsored)
                        + u128::from(g.feasts) * 8
                        + u128::from(g.relief)
                        + u128::from(g.commissions)
                        + u128::from(g.hunts) * 4
                        + u128::from(g.escorts) * 3
                        + u128::from(g.security)
                        == u128::from(g.spent)
                    && g.awards <= weeks
                    && g.raised <= weeks * u64::from(CAP)
                    && g.raised + g.awards * u64::from(GRANT)
                        == g.spent.saturating_add(u64::from(g.fund))
            })
    }
    fn mask(cultures: &cultures::Cultures, rites: &rites::Rites, id: Id) -> u8 {
        cultures.participation(id) & 7 | (u8::from(rites.attending(id)) << 3)
    }
    pub(super) fn festival_joy(
        &self,
        cultures: &cultures::Cultures,
        rites: &rites::Rites,
        id: Id,
    ) -> u32 {
        let mask = Self::mask(cultures, rites, id);
        self.groups
            .iter()
            .enumerate()
            .find(|(i, g)| g.days_left > 0 && mask & (1 << i) != 0)
            .map_or(0, |(_, g)| 4 + g.feasts.min(6) as u32)
    }
    pub fn celebrating(&self, kind: services::Kind) -> bool {
        use services::Kind::*;
        let i = match kind {
            Guild => 0,
            Forge => 1,
            Grove => 2,
            Temple => 3,
            _ => return false,
        };
        self.groups[i].days_left > 0
    }
    pub(super) fn traditions(&self) -> u8 {
        self.groups.iter().enumerate().fold(0, |mask, (i, g)| {
            if g.feasts >= 3 && g.members > 0 {
                mask | (1 << i)
            } else {
                mask
            }
        })
    }
    fn celebrate(&mut self, day: u64) {
        // One town festival at a time. Favor the least celebrated eligible group.
        let host = self
            .groups
            .iter_mut()
            .enumerate()
            .filter(|(_, g)| g.members > 0 && g.influence >= 15 && g.fund >= 8)
            .max_by_key(|(i, g)| {
                (
                    std::cmp::Reverse(g.feasts),
                    g.influence,
                    (*i + day as usize / 30) % 4,
                )
            });
        if let Some((_, g)) = host {
            g.fund -= 8;
            g.spent += 8;
            g.feasts += 1;
            g.days_left = 7;
        }
    }
    fn charity(&mut self, f: &mut finance::Finance) {
        let hearth = &mut self.groups[3];
        if hearth.members == 0 || hearth.fund < 10 || f.unlimited {
            return;
        }
        if let Some((_, home)) = f
            .households
            .iter_mut()
            .filter(|(_, h)| h.cash < 8)
            .min_by_key(|(id, h)| (h.cash, **id))
        {
            hearth.fund -= 2;
            hearth.spent += 2;
            hearth.relief += 2;
            home.cash += 2;
            f.outside -= 2;
        }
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
        Some(format!("{} pledge {n} crowns", NAMES[i]))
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
        let day = (self.world.ticks + 240) / 720;
        if day.is_multiple_of(7) {
            self.private_gift();
        }
        let w = &mut self.world;
        let a = &mut w.associations;
        let f = &mut w.finance;
        for g in &mut a.groups {
            g.members = 0;
        }
        let week = day / 7;
        for (&id, h) in &mut f.households {
            let mask = Associations::mask(&w.cultures, &w.rites, id);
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
            g.days_left = g.days_left.saturating_sub(1);
            if g.members == 0 {
                g.influence = g.influence.saturating_sub(3);
            } else {
                let bonus = u8::from(i < 3 && w.cultures.benefit(i));
                g.influence = (g.influence + g.members.min(3) as u8 + bonus).min(100);
            }
        }
        if day.is_multiple_of(7) {
            a.compete(f, w.politics.guild_chair(), week);
            let hearth = &mut a.groups[3];
            // The association fund and displaced purses are both outside local accounts.
            if !f.unlimited
                && hearth.members > 0
                && hearth.fund >= 10
                && w.society.waiting_gift(true, |roots| {
                    w.services.sites.iter().any(|(&id, s)| {
                        matches!(s.kind, services::Kind::Temple | services::Kind::Cathedral)
                            && s.served > 0
                            && w.civics.get(id).permits(roots)
                    })
                })
            {
                hearth.fund -= 2;
                hearth.spent += 2;
                hearth.relief += 2;
            } else {
                a.charity(f);
            }
        }
        if day.is_multiple_of(30) && !f.unlimited {
            a.celebrate(day);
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
    fn rival_bids_follow_local_politics() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let f = &mut c.world.finance;
        f.cash = 1000;
        let mut a = Associations {
            grants: true,
            ..Default::default()
        };
        for g in &mut a.groups {
            g.members = 1;
        }
        a.compete(f, true, 1);
        assert!(a.award.unwrap() < 2);
        a.compete(f, false, 2);
        assert!(a.award.unwrap() >= 2);
        assert_eq!(f.cash, 976);
        assert!(a.valid(14 * 720));
    }
    #[test]
    fn housing_relief_hearth_redirects_one_weekly_gift() -> Result<(), String> {
        let mut c = congregation()?;
        for _ in 0..91 * 720 {
            c.step();
        }
        // Isolate the next distribution from dues, public awards and private gifts.
        let w = &mut c.world;
        w.associations.grants = false;
        w.associations.dues = false;
        w.society.relief = false;
        let hearth = &mut w.associations.groups[3];
        let previous = hearth.relief;
        hearth.fund = 10;
        let (&home, account) = w.finance.households.iter_mut().next().unwrap();
        w.finance.outside += std::mem::take(&mut account.cash);
        c.quake(home, false, false);
        let outside = c.world.finance.outside;
        c.association_day();
        let hearth = &c.world.associations.groups[3];
        assert_eq!(c.world.society.community_totals()[3], 2);
        assert_eq!((hearth.fund, hearth.relief), (8, previous + 2));
        assert_eq!(outside, c.world.finance.outside);
        Ok(())
    }
    #[test]
    fn festivals_and_charity() -> Result<(), String> {
        let mut c = congregation()?;
        for _ in 0..90 * 720 {
            c.step();
        }
        let a = &c.world.associations;
        assert_eq!(a.groups[3].feasts, 3);
        assert!(a.celebrating(services::Kind::Temple));
        assert_eq!(a.traditions(), 8);
        assert!(c.world.finance.households.keys().any(|&id| a.festival_joy(
            &c.world.cultures,
            &c.world.rites,
            id
        ) == 7));
        let mut copy = congregation()?;
        copy.restore(&c.encode()?)?;
        for city in [&mut c, &mut copy] {
            for _ in 0..7 * 720 {
                city.step();
            }
            assert!(!city.world.associations.celebrating(services::Kind::Temple));
            assert!(city.valid_finance());
        }
        assert!(c.world == copy.world);
        let a = &mut c.world.associations;
        let f = &mut c.world.finance;
        let id = *f.households.keys().next().unwrap();
        f.households.get_mut(&id).unwrap().cash = 0;
        let before = (f.outside, a.groups[3].fund);
        a.charity(f);
        assert_eq!(f.households[&id].cash, 2);
        assert_eq!((f.outside, a.groups[3].fund), (before.0 - 2, before.1 - 2));
        Ok(())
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
