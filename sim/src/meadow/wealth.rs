//! Class includes home equity. Poverty and cash inequality use liquid reserves only.
//! Property valuations and loans are shown separately in the treasury.
use super::*;
use std::cmp::Reverse;
const POVERTY: i64 = 8;
const AFFLUENT: i64 = 100;
const GIFT: i64 = 8;
const LABELS: [&str; 4] = ["Poor", "Working", "Middle", "Affluent"];

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    #[serde(default)]
    equity: i64,
    tenant: u64,
    cash: i64,
    people: u32,
    poor_days: u32,
    #[serde(default)]
    distressed: bool,
    #[serde(default)]
    secure_days: u8,
    change: i8,
    gift: i64,
}
impl Snapshot {
    fn review(&mut self, previous: Option<&Self>) {
        self.distressed = previous.is_some_and(|p| p.distressed);
        if self.per_head() < POVERTY {
            self.poor_days = previous.map_or(0, |p| p.poor_days).saturating_add(1);
            self.distressed |= self.poor_days >= 7;
        } else if self.distressed && self.per_head() >= 2 * POVERTY {
            self.secure_days = previous.map_or(0, |p| p.secure_days) + 1;
            if self.secure_days >= 14 {
                self.distressed = false;
                self.secure_days = 0;
            }
        }
    }
    fn per_head(&self) -> i64 {
        self.cash / i64::from(self.people)
    }
    fn class(&self) -> usize {
        let net = (self.cash + self.equity) / i64::from(self.people);
        [POVERTY, 30, AFFLUENT].partition_point(|&n| n <= net)
    }
}

#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wealth {
    day: u64,
    homes: BTreeMap<Id, Snapshot>,
    #[serde(default)]
    pub spells: u64,
    #[serde(default)]
    pub recoveries: u64,
    #[serde(default)]
    pub poor_home_days: u64,
    pub rises: u64,
    pub falls: u64,
}

impl Wealth {
    pub(in crate::meadow) fn background(&self, id: Id) -> Option<(u8, bool)> {
        self.homes.get(&id).map(|h| (h.class() as u8, h.distressed))
    }
    pub(super) fn needs_work(&self, id: Id) -> bool {
        self.homes.get(&id).is_some_and(|h| h.distressed)
    }
    pub(super) fn hardship_days(&self, home: Id) -> u32 {
        self.homes.get(&home).map_or(0, |h| h.poor_days)
    }
    /// Percent of households in poverty and Gini (0..100) across homes,
    /// using each home's liquid crowns per resident at last midnight.
    pub fn inequality(&self) -> Option<(u32, u32)> {
        if self.homes.is_empty() {
            return None;
        }
        let mut values: Vec<_> = self.homes.values().map(Snapshot::per_head).collect();
        values.sort_unstable();
        let n = values.len() as i128;
        let poor = values.partition_point(|v| *v < POVERTY);
        let mut weighted = 0;
        let mut total = 0;
        for (i, v) in values.into_iter().enumerate() {
            weighted += (2 * i as i128 + 1 - n) * i128::from(v);
            total += i128::from(v);
        }
        Some((
            (100 * poor as i128 / n) as u32,
            (100 * weighted).checked_div(n * total).unwrap_or(0) as u32,
        ))
    }
}
impl City {
    // Count homes that either have a sustained poverty spell or lack
    // wage income and have less than 30 liquid crowns per resident.
    pub(in crate::meadow) fn vulnerable_home(&self, home: Id) -> bool {
        self.world.wealth.needs_work(home)
            || self.world.finance.households.get(&home).is_some_and(|a| {
                a.wages == 0 && a.cash - a.emergency_due < 30 * i64::from(self.family(home).0)
            })
    }
    pub(in crate::meadow) fn district_pressure(&self) -> BTreeMap<Id, (u32, u32)> {
        let mut map = BTreeMap::new();
        for &home in self.world.finance.households.keys() {
            if let Some(net) = self.district(home) {
                let (low, all) = map.entry(net).or_insert((0, 0));
                *all += 1;
                *low += u32::from(self.vulnerable_home(home));
            }
        }
        map
    }
    pub(super) fn wealth_day(&mut self) {
        let day = self.day();
        if self.world.wealth.day >= day {
            return;
        }
        let w = &mut self.world;
        let roll = &mut w.wealth;
        roll.day = day;
        let accounts = &mut w.finance.households;
        let mut now = BTreeMap::new();
        for (&tenant, resident) in &w.economy.residents {
            let id = resident.home;
            if let Some(a) = accounts.get(&id) {
                now.entry(id)
                    .or_insert(Snapshot {
                        equity: w.finance.housing.as_ref().map_or(0, |m| m.equity(id)),
                        tenant,
                        cash: a.cash,
                        people: 0,
                        poor_days: 0,
                        distressed: false,
                        secure_days: 0,
                        change: 0,
                        gift: 0,
                    })
                    .people += 1;
            }
        }
        // Each willing affluent household supports at most one family a day.
        // Longest hardship first, then smallest reserves per person.
        if w.society.relief {
            let mut donors = Vec::new();
            let mut recipients = Vec::new();
            for (&id, h) in &now {
                let surplus = h.cash - AFFLUENT * i64::from(h.people);
                let days = roll
                    .homes
                    .get(&id)
                    .filter(|old| old.tenant == h.tenant)
                    .map_or(0, |old| old.poor_days);
                if surplus > 0 {
                    donors.push((Reverse(surplus), id));
                } else if days >= 2 && h.per_head() < POVERTY {
                    recipients.push((Reverse(days), h.per_head(), id));
                }
            }
            donors.sort_unstable();
            recipients.sort_unstable();
            for ((Reverse(spare), donor), (_, _, recipient)) in donors.into_iter().zip(recipients) {
                let need = POVERTY * i64::from(now[&recipient].people) - now[&recipient].cash;
                let amount = GIFT.min(spare).min(need);
                for (home, delta) in [(donor, -amount), (recipient, amount)] {
                    accounts.get_mut(&home).unwrap().cash += delta;
                    let row = now.get_mut(&home).unwrap();
                    row.cash += delta;
                    row.gift = delta;
                }
            }
        }
        for (&id, h) in &mut now {
            let old = roll.homes.get(&id).filter(|old| old.tenant == h.tenant);
            h.review(old);
            roll.poor_home_days = roll
                .poor_home_days
                .saturating_add(u64::from(h.poor_days > 0));
            if h.distressed && !old.is_some_and(|a| a.distressed) {
                roll.spells = roll.spells.saturating_add(1);
            } else if !h.distressed && old.is_some_and(|a| a.distressed) {
                roll.recoveries = roll.recoveries.saturating_add(1);
            }
            if let Some(previous) = old {
                h.change = h.class() as i8 - previous.class() as i8;
                if h.change > 0 {
                    roll.rises = roll.rises.saturating_add(1);
                }
                if h.change < 0 {
                    roll.falls = roll.falls.saturating_add(1);
                }
            }
        }
        roll.homes = now;
    }

    pub(super) fn valid_wealth(&self) -> bool {
        let r = &self.world.wealth;
        r.day <= self.day()
            && (r.day != 0 || *r == Wealth::default())
            && r.recoveries <= r.spells
            && r.spells <= r.poor_home_days / 7
            && r.homes.values().map(|a| i128::from(a.gift)).sum::<i128>() == 0
            && r.homes.iter().all(|(&id, h)| {
                id < SIZE
                    && (0..=1_000_000_000_000_000).contains(&h.equity)
                    && h.tenant > 0
                    && h.tenant <= self.world.economy.next_id
                    && (1..=u32::from(SIZE)).contains(&h.people)
                    && (0..=1_000_000_000_000_000).contains(&h.cash)
                    && (-GIFT..=GIFT).contains(&h.gift)
                    && (0..=3).contains(&(h.class() as i16 - i16::from(h.change)))
                    && (-3..=3).contains(&h.change)
                    && (h.poor_days > 0) == (h.per_head() < POVERTY)
                    && h.secure_days < 14
                    && (h.secure_days == 0 || h.distressed && h.per_head() >= 2 * POVERTY)
                    && (h.poor_days < 7 || h.distressed)
                    && u64::from(h.poor_days) <= r.day
            })
    }

    pub fn wealth_lines(&self, selected: Option<Id>) -> Vec<String> {
        let w = &self.world.wealth;
        if w.homes.is_empty() {
            return vec!["Homes report at live midnight".into()];
        }
        let mut groups = [0u32; 4];
        let mut cash = Vec::new();
        let mut gifts = 0;
        for h in w.homes.values() {
            groups[h.class()] += 1;
            cash.push(i128::from(h.cash));
            gifts += h.gift.max(0);
        }
        cash.sort_unstable();
        let total: i128 = cash.iter().sum();
        let top: i128 = cash.iter().rev().take(cash.len().div_ceil(5)).sum();
        let share = (top * 100).checked_div(total).unwrap_or(0);
        let (id, h) = selected
            .filter(|&x| x < SIZE)
            .and_then(|x| w.homes.get_key_value(&self.root(x)))
            .unwrap_or_else(|| w.homes.iter().min_by_key(|(_, a)| a.per_head()).unwrap());
        let aid = if self.world.society.relief {
            "on"
        } else {
            "off"
        };
        let basis = if self.world.finance.housing.is_some() {
            "Cash + home per head"
        } else {
            "Cash per person"
        };
        let mut lines = vec![
            format!("Day {}   {basis}", w.day),
            format!("Poor {}   Working {}", groups[0], groups[1]),
            format!("Middle {}   Affluent {}", groups[2], groups[3]),
            format!("Top fifth owns {share}% of cash"),
            format!("Moves up {}   Down {}", w.rises, w.falls),
            format!("Mutual aid {aid}   {gifts} crowns given"),
            format!("Home {id}   {}   {:+} tiers", LABELS[h.class()], h.change),
            format!("{} crowns each   Aid {:+}", h.per_head(), h.gift),
            format!("Days below 8 crowns cash   {}", h.poor_days),
        ];
        if let Some(a) = self
            .world
            .finance
            .households
            .get(id)
            .filter(|a| a.emergency_due > 0)
        {
            lines.push(format!("Emergency bills {} crowns", a.emergency_due));
        }
        if self.world.enterprises.hiring
            && self.world.finance.market.is_some()
            && !self.world.finance.unlimited
        {
            if let Some((low, all)) = self
                .district(*id)
                .and_then(|net| self.district_pressure().get(&net).copied())
            {
                lines.push(format!("District at risk {low}/{all} homes"));
            }
        }
        if h.distressed {
            lines.push(format!("Poverty / secure days {}/14", h.secure_days));
        }
        if let Some((tier, poor)) = self.world.society.family_background(*id) {
            lines.push(format!(
                "Prior generation {}{}",
                LABELS[usize::from(tier)],
                if poor { " / hardship" } else { "" }
            ));
        }
        if self.world.finance.housing.is_some() {
            lines.push(format!("Home equity {} crowns", h.equity));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poverty_and_recovery_on_a_street_without_jobs() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(tile(1, 5).unwrap(), tile(20, 5).unwrap(), Road);
        c.edit(tile(1, 6).unwrap(), tile(6, 8).unwrap(), Homes);
        c.finance_action(finance::Action::Hiring)?;
        c.finance_action(finance::Action::Markets)?;
        if c.world.finance.exports {
            c.finance_action(finance::Action::Trade)?;
        }
        for _ in 0..30 * 720 {
            c.step();
        }
        assert!(c.world.wealth.spells > 0 && c.world.wealth.poor_home_days > 0);
        assert_eq!(c.world.wealth.recoveries, 0);
        let pressure = |city: &City| *city.district_pressure().values().next().unwrap();
        let (low, all) = pressure(&c);
        assert!(low > 0 && low == all);
        c.restore(&c.encode()?)?;
        c.finance_action(finance::Action::Trade)?;
        c.edit(tile(1, 3).unwrap(), tile(12, 4).unwrap(), Industry);
        c.edit(tile(13, 3).unwrap(), tile(18, 4).unwrap(), Commerce);
        for _ in 0..60 * 720 {
            c.step();
        }
        assert!(c.world.wealth.recoveries > 0);
        assert!(pressure(&c).0 < low);
        assert!(c.valid_finance() && c.valid_wealth());
        // A recovered neighborhood can fall behind again if its employers leave.
        let prior = c.world.wealth.clone();
        c.finance_action(finance::Action::Trade)?;
        c.edit(tile(1, 3).unwrap(), tile(18, 4).unwrap(), Erase);
        for _ in 0..240 * 720 {
            c.step();
            if c.world.wealth.spells > prior.spells {
                break;
            }
        }
        assert!(pressure(&c).0 > 0);
        assert!(c.world.wealth.falls > prior.falls && c.world.wealth.spells > prior.spells);
        assert!(c.valid_finance() && c.valid_wealth());
        c.restore(&c.encode()?)?;
        Ok(())
    }

    #[test]
    fn recovery_needs_two_unbroken_weeks() {
        let mut old = None;
        for (day, cash) in (0..7)
            .map(|_| 0)
            .chain([16; 13])
            .chain([15])
            .chain([16; 14])
            .enumerate()
        {
            let mut h = Snapshot {
                tenant: 1,
                cash,
                people: 1,
                equity: 0,
                change: 0,
                gift: 0,
                poor_days: 0,
                distressed: false,
                secure_days: 0,
            };
            h.review(old.as_ref());
            assert_eq!(h.distressed, (6..34).contains(&day));
            old = Some(h);
        }
    }
    #[test]
    fn housing_market_equity() {
        let mut h = Snapshot {
            tenant: 1,
            people: 2,
            cash: 6,
            equity: 0,
            change: 0,
            gift: 0,
            poor_days: 1,
            distressed: false,
            secure_days: 0,
        };
        assert_eq!(h.class(), 0);
        h.equity = 200;
        assert_eq!(h.class(), 3);
        assert_eq!(h.per_head(), 3);
    }
    #[test]
    fn dynamic_inequality() {
        let mut w = Wealth::default();
        assert_eq!(w.inequality(), None);
        for i in 1..=2 {
            w.homes.insert(
                i,
                Snapshot {
                    equity: 0,
                    cash: 0,
                    people: 2,
                    tenant: i.into(),
                    gift: 0,
                    change: 0,
                    poor_days: 1,
                    distressed: false,
                    secure_days: 0,
                },
            );
        }
        assert_eq!(w.inequality(), Some((100, 0)));
        w.homes.get_mut(&1).unwrap().cash = 16;
        assert_eq!(w.inequality(), Some((50, 50)));
        w.homes.get_mut(&2).unwrap().cash = 16;
        assert_eq!(w.inequality(), Some((0, 0)));
    }
    #[test]
    fn private_aid_conserves_cash_and_tracks_mobility() {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let x = tile(10, 48).unwrap();
        city.edit(x, x + 25, Road);
        city.edit(x + SIDE, x + SIDE * 3 + 14, Homes);
        while city.day() < 2 {
            city.step();
        }
        assert!(!city.world.finance.unlimited);
        // Concentrate existing private cash in one home without changing
        // either public cash or the outside balance.
        let donor = *city
            .world
            .wealth
            .homes
            .iter()
            .min_by_key(|(_, h)| h.people)
            .unwrap()
            .0;
        let accounts = &mut city.world.finance.households;
        let sum: i64 = accounts.values().map(|a| a.cash).sum();
        for a in accounts.values_mut() {
            a.cash = 0;
        }
        accounts.get_mut(&donor).unwrap().cash = sum;
        assert!(city.valid_finance());
        let mut paused = city.clone();
        paused.society_action(society::Action::Relief).unwrap();
        while city.day() < 4 {
            city.step();
            paused.step();
        }
        let save = city.encode().unwrap();
        let mut replay = city.clone();
        replay.restore(&save).unwrap();
        while city.day() < 5 {
            city.step();
            replay.step();
            paused.step();
        }
        assert_eq!(city.world.wealth, replay.world.wealth);
        assert!(city.valid_wealth() && city.valid_finance());
        assert!(city.world.wealth.rises > 0 && city.world.wealth.falls > 0);
        assert_eq!(city.world.wealth.homes[&donor].gift, -GIFT);
        assert!(city.world.wealth.homes.values().any(|h| h.gift == GIFT));
        assert!(paused.world.wealth.homes.values().all(|h| h.gift == 0));
        assert_eq!(city.world.finance.cash, paused.world.finance.cash);
        let cash = |c: &City| {
            c.world
                .finance
                .households
                .values()
                .map(|a| a.cash)
                .sum::<i64>()
        };
        assert_eq!(cash(&city), cash(&paused));
        assert_eq!(
            city.world.finance.households[&donor].cash + GIFT,
            paused.world.finance.households[&donor].cash
        );
        assert_eq!(city.wealth_lines(Some(donor)).len(), 9);
        city.world.wealth.homes.get_mut(&donor).unwrap().people = 0;
        assert!(!city.valid_wealth());
    }
}
