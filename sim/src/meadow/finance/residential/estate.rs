use super::*;
#[path = "storehouse.rs"]
mod storehouse;
pub(super) const NAMES: [&str; 8] = [
    "Cottage",
    "Improved cottage",
    "Family house",
    "Prosperous home",
    "Manor",
    "Mansion",
    "Grand estate",
    "Family compound",
];
impl HousingMarket {
    pub fn residence(&self, id: Id) -> &'static str {
        if self.lodgings.contains(&id) {
            "Lodging house"
        } else {
            NAMES[self.grade(id) as usize]
        }
    }
    pub fn historic(&self, id: Id, day: u64) -> bool {
        self.building_log
            .get(&id)
            .and_then(|v| v.first())
            .is_some_and(|&(built, _)| day.saturating_sub(built) >= 25 * 360)
    }
}
pub(super) fn review_due(id: Id, g: u8, day: u64) -> bool {
    let period = if g < 2 { 14 } else { 90 };
    day % period == u64::from(id) % period
        && day >= [0, 0, 240, 540, 1080, 1800, 3600, u64::MAX][g as usize]
}
pub(super) fn budget(id: Id, g: u8, cash: i64, wages: i64, n: u32) -> Option<i64> {
    let cost = *[60, 100, 280, 650, 1450, 2850, 5600].get(g as usize)?;
    // More conservative households keep additional savings.
    let buffer = 80 + 30 * i64::from(n) + cost * i64::from(id % 3) / 4;
    (cash >= cost + buffer && (g < 2 || wages > 0 || cash >= cost * 3 + buffer)).then_some(cost)
}
#[test]
fn early_growth() {
    for id in 1..100 {
        assert!((1..=14).any(|day| review_due(id, 0, day)));
        assert!(budget(id, 0, 300, 4, 2).is_some());
        assert!(budget(id, 1, 100, 4, 2).is_none());
        assert!(!review_due(id, 2, 45));
    }
}

impl City {
    fn extend_plot(&mut self, id: Id, p: Plot) {
        // Changing frontage must never roll a new founding household.
        let base = self.family(id).0 - self.world.society.arrival(id);
        self.world.society.grown_family(id, base);
        self.extend_property(id, p, Homes);
    }
    pub(super) fn extension(&self, id: Id, g: u8) -> Option<Plot> {
        let (w, d) = [(1, 1), (1, 2), (2, 2), (3, 3), (4, 4), (5, 5), (5, 5)][g as usize];
        self.property_extension(
            id,
            Homes,
            (w, d),
            g >= 3,
            g >= 3 && self.world.society.awaiting(),
        )
    }
    pub(super) fn expand_home(&mut self, id: Id, g: u8, cost: i64) {
        if g == 6
            && self.world.plots[&id].width == 5
            && self.world.finance.households[&id].cash >= 2 * cost + 800
            && self.open_lodge(id)
        {
            let f = &mut self.world.finance;
            f.households.get_mut(&id).unwrap().cash -= cost;
            f.outside += cost;
            f.housing.as_mut().unwrap().improvements.insert(id, 7);
            return;
        }
        if g == 6 && self.estate_branches(id).is_empty() {
            return;
        }
        let old = self.world.plots[&id];
        // A dense two-bay frontage grows up before bidding for an estate.
        // Pay the normal improvement price and hire the normal crew, but
        // leave neighbouring plots, resident identities and the gate intact.
        let townhouse = self.townhouse_project(id, g);
        let plot = if townhouse {
            None
        } else if g == 6 && old.depth == 5 && old.width == 4 {
            Some(old)
        } else {
            self.extension(id, g)
        };
        if g >= 3 && plot.is_none() && !townhouse {
            self.commission_site(id, g, cost);
            return;
        }
        if let Some(p) = plot {
            // A wider frontage can replace a tall, narrow townhouse with
            // fewer sleeping floors before the project is handed over.
            let floors = if p.width == 2 {
                u32::from(g.clamp(2, 4) - 1)
            } else {
                u32::from(g.saturating_sub(3).clamp(1, 3))
            };
            let (beds, reserve) = self.planned_sleeping(p, g, floors);
            if self.family(id).0 > beds + reserve {
                return;
            }
            let land = p
                .cells(id)
                .iter()
                .filter(|i| !self.world.lots.contains_key(i))
                .count() as i64
                * 20;
            if land > 0 {
                let f = &mut self.world.finance;
                let a = f.households.get_mut(&id).unwrap();
                if a.cash < cost + land + 500 {
                    return;
                }
                a.cash -= land;
                f.outside += land;
            }
            self.extend_plot(id, p);
        }
        let end = self.day() + 3 + u64::from(g) * 5;
        let f = &mut self.world.finance;
        f.households.get_mut(&id).unwrap().cash -= cost;
        f.outside += cost;
        f.housing.as_mut().unwrap().projects.insert(id, end);
        if g >= 2 {
            self.estate_jobs(vec![(id, g + 1)]);
        }
    }
}
#[test]
fn adjoining_land() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(0, 5, Road);
    c.edit(124, 124, Homes);
    for _ in 0..720 {
        c.step();
    }
    assert!(c.extension(124, 1).is_none());
    c.restore(&c.encode().unwrap()).expect("baseline");
    c.edit(248, 248, Homes);
    let p = c.extension(124, 1).unwrap();
    let before = c.family(124);
    c.extend_plot(124, p);
    assert_eq!(before, c.family(124));
    assert_eq!(c.root(248), 124);
    assert!(c.extension(124, 3).is_some());
    c.edit(249, 249, Commerce);
    assert!(c.extension(124, 3).is_none());
    c.restore(&c.encode().unwrap()).unwrap();
    assert_eq!(c.root(248), 124);
}

#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Deed {
    pub(super) since: u64,
    pub(super) transfers: u32,
    pub(super) history: Vec<(u64, u64, u64)>,
}
impl HousingMarket {
    pub(in crate::meadow) fn pass_deed(&mut self, id: Id, day: u64, old: u64, new: u64) {
        if !self.owns(id) {
            return;
        }
        let deed = self.deeds.entry(id).or_insert_with(|| Deed {
            since: day,
            ..Default::default()
        });
        deed.transfers = deed.transfers.saturating_add(1);
        if deed.history.len() == 32 {
            deed.history.remove(0);
        }
        deed.history.push((day, old, new));
    }
}
#[test]
fn deed_keeps_mortgage() {
    let mut m = HousingMarket::default();
    m.contracts.insert(
        12,
        Tenure {
            owned: true,
            debt: 40,
            ..Default::default()
        },
    );
    m.pass_deed(12, 60, 2, 9);
    assert_eq!(m.contracts[&12].debt, 40);
    assert_eq!(m.deeds[&12].history, [(60, 2, 9)]);
    m.remove(12);
    assert!(m.deeds.is_empty());
}

pub(super) fn upkeep(grade: u8, a: &mut Account, outside: &mut i64) -> bool {
    let cost = i64::from(grade.saturating_sub(2)).pow(2) * 4;
    if a.cash < cost + 50 {
        return false;
    }
    a.cash -= cost;
    *outside += cost;
    true
}
#[test]
fn upkeep_preserves_food_money() {
    let mut a = Account {
        cash: 150,
        ..Default::default()
    };
    let mut outside = 0;
    assert!(upkeep(7, &mut a, &mut outside));
    assert!(!upkeep(7, &mut a, &mut outside));
    assert_eq!((a.cash, outside), (50, 100));
}

impl City {
    // Relatives can form a compound across nearby, independently titled addresses.
    pub fn estate_branches(&self, id: Id) -> Vec<Id> {
        if id >= SIZE || self.estranged(id) {
            return vec![];
        }
        let Some(net) = self.district(id) else {
            return vec![];
        };
        let residents = &self.world.economy.residents;
        let mut homes = std::collections::BTreeSet::new();
        for (&child, r) in residents {
            if let Some(pair) = self.world.society.parents_of(r.home, child) {
                for parent in pair {
                    if let Some(p) = residents.get(&parent) {
                        if r.home == id || p.home == id {
                            let other = if r.home == id { p.home } else { r.home };
                            if id != other
                                && !self.estranged(other)
                                && floor(id) == floor(other)
                                && (id % SIDE).abs_diff(other % SIDE)
                                    + (id / SIDE).abs_diff(other / SIDE)
                                    <= 12
                                && self.district(other) == Some(net)
                            {
                                homes.insert(other);
                            }
                        }
                    }
                }
            }
        }
        homes.into_iter().collect()
    }
    pub(super) fn share_estate(&mut self) {
        let m = self.world.finance.housing.as_ref().unwrap();
        let transfers: Vec<_> = m
            .improvements
            .iter()
            .filter(|&(&id, &g)| g == 7 && m.owns(id))
            .map(|(&id, _)| (id, self.estate_branches(id)))
            .collect();
        let accounts = &mut self.world.finance.households;
        for (id, branches) in transfers {
            for home in branches {
                if accounts.get(&home).is_some_and(|a| a.cash < 100) {
                    if let Some(a) = accounts.get_mut(&id).filter(|a| a.cash >= 520) {
                        a.cash -= 20;
                        accounts.get_mut(&home).unwrap().cash += 20;
                    }
                }
            }
        }
    }
}

impl City {
    // Redirect half the prepaid maintenance budget to a local day worker.
    pub(super) fn estate_jobs(&mut self, jobs: Vec<(Id, u8)>) {
        let mut hired = std::collections::BTreeSet::new();
        for (home, grade) in jobs {
            let Some(net) = self.district(home) else {
                continue;
            };
            let candidate = self
                .world
                .economy
                .residents
                .iter()
                .filter(|&(&i, r)| {
                    r.home != home
                        && r.job.is_none()
                        && !hired.contains(&i)
                        && self.working_age(i)
                        && self.district(r.home) == Some(net)
                        && self.world.finance.households.contains_key(&r.home)
                })
                .min_by_key(|&(&i, r)| (self.world.finance.households[&r.home].cash, i));
            if let Some((&i, r)) = candidate {
                hired.insert(i);
                let f = &mut self.world.finance;
                let pay = 2 * i64::from(grade.saturating_sub(2)).pow(2);
                f.households.get_mut(&r.home).unwrap().cash += pay;
                f.outside -= pay;
                let m = f.housing.as_mut().unwrap();
                m.commissions = m.commissions.saturating_add(1);
            }
        }
    }
}

#[test]
fn restored_manor() {
    let mut m = HousingMarket::default();
    m.improvements.insert(10, 4);
    m.building_log.insert(10, vec![(15, 4)]);
    m.turnover.insert(10, 100);
    m.wear.insert(10, 6);
    m.reopen(10, true);
    assert_eq!(m.residence(10), "Lodging house");
    assert!(m.historic(10, 9015));
    assert_eq!(m.grade(10), 4);
    m.demolish(10);
    assert!(!m.historic(10, 9015));
    assert!(m.lodgings.is_empty());
}

impl HousingMarket {
    pub fn prestige(&self, id: Id) -> u32 {
        if self.wear(id) >= 2 || !self.owns(id) {
            return 0;
        }
        let history = self.deeds.get(&id).map_or(0, |d| d.transfers);
        history
            .min(u32::from(self.grade(id).saturating_sub(2)))
            .min(4)
    }
}
#[test]
fn prestige_requires_a_maintained_inheritance() {
    let mut m = HousingMarket::default();
    m.contracts.insert(
        7,
        Tenure {
            owned: true,
            ..Default::default()
        },
    );
    m.improvements.insert(7, 6);
    assert_eq!(m.prestige(7), 0);
    for i in 1..40 {
        m.pass_deed(7, i, i, i + 1);
    }
    assert_eq!(m.prestige(7), 4);
    assert_eq!(m.deeds[&7].history.len(), 32);
    m.wear.insert(7, 2);
    assert_eq!(m.prestige(7), 0);
}

impl City {
    pub fn estate_notice(&self) -> Option<String> {
        let m = self.world.finance.housing.as_ref()?;
        if let Some(news) = m.family_news(self.day()) {
            return Some(news);
        }
        let (&id, log) = m
            .building_log
            .iter()
            .filter(|(_, log)| log.last().is_some_and(|&(d, g)| d == self.day() && g >= 2))
            .max_by_key(|(_, log)| log.last().map(|x| x.1))?;
        Some(format!(
            "Estate news · Day {} · Home {id} completed a {}",
            self.day(),
            NAMES[log.last()?.1 as usize]
        ))
    }
    pub fn estate_badge(&self, id: Id, mode: u8) -> String {
        let f = &self.world.finance;
        let Some(m) = &f.housing else {
            return String::new();
        };
        match mode {
            1 => m
                .contracts
                .get(&id)
                .map_or_else(|| "—".into(), |t| format!("{} cr", t.price)),
            2 => f
                .households
                .get(&id)
                .map_or_else(|| "—".into(), |a| format!("{} cr", a.cash)),
            3 => format!("Wear {}/6", m.wear(id)),
            4 => {
                if m.owns(id) {
                    "Owner".into()
                } else if m.invested(id) {
                    "Local rent".into()
                } else {
                    "Tenant".into()
                }
            }
            _ => {
                if m.historic(id, self.day()) {
                    "Historic".into()
                } else {
                    format!("Home {id}")
                }
            }
        }
    }
    pub fn heraldry(&self, id: Id) -> u32 {
        self.dynasty(id)
            .map_or(u32::from(id), |(founder, ..)| founder as u32)
    }
    pub fn estate_history(&self, selected: Option<Id>) -> Vec<String> {
        let Some(m) = &self.world.finance.housing else {
            return vec!["Start the home market.".into()];
        };
        let target = selected
            .filter(|&id| id < SIZE)
            .map(|i| self.root(i))
            .filter(|i| m.contracts.contains_key(i));
        let mut lines = vec![];
        if let Some(id) = target {
            lines.push(format!("Home {id} · {}", self.home_name(id)));
            if let Some((_, who, generation, firms)) = self.dynasty(id) {
                lines.push(format!(
                    "{} · generation {}",
                    self.resident_name(who),
                    generation.saturating_add(1)
                ));
                lines.push(format!(
                    "Firms {} · inherited {firms}",
                    self.world.banking.portfolio(id).count()
                ));
            }
            if let Some((founder, ..)) = self.dynasty(id) {
                lines.extend(m.family_dates(founder).take(4));
            }
            if let Some(&(end, site, ..)) = m.orders.get(&id) {
                lines.push(format!("New home {site} due day {end}"));
            }
            let extras = ["Banner", "Pond", "Arbour", "Repair store"]
                .iter()
                .enumerate()
                .filter_map(|(bit, name)| (m.features(id) & (1 << bit) != 0).then_some(*name))
                .collect::<Vec<_>>();
            if !extras.is_empty() {
                lines.push(extras.join(" · "));
            }
            lines.push(format!(
                "Value {} · Cash {}",
                self.estate_badge(id, 1),
                self.estate_badge(id, 2)
            ));
            lines.push(format!(
                "{} · {}",
                self.estate_badge(id, 4),
                self.estate_badge(id, 3)
            ));
            if let Some(d) = m.deeds.get(&id) {
                lines.push(format!("Deed acquired on day {}", d.since));
                for &(day, old, new) in d.history.iter().rev().take(3) {
                    lines.push(format!("Day {day} · #{new} inherited from #{old}"));
                }
            }
            for other in self.estate_branches(id).into_iter().take(2) {
                lines.push(format!("Family at home {other}"));
            }
        } else {
            lines.push("Recent construction across town".into());
        }
        let mut entries: Vec<_> = m
            .building_log
            .iter()
            .filter(|&(&id, _)| target.is_none_or(|i| i == id))
            .flat_map(|(&id, v)| v.iter().map(move |&(day, g)| (day, id, g)))
            .collect();
        entries.sort_unstable();
        for (day, id, g) in entries
            .into_iter()
            .rev()
            .take(18usize.saturating_sub(lines.len()))
        {
            lines.push(format!("Day {day} · {id} · {}", NAMES[g as usize]));
        }
        lines
    }
}

impl HousingMarket {
    pub fn features(&self, id: Id) -> u8 {
        self.features.get(&id).copied().unwrap_or_default()
    }
}
impl City {
    pub(super) fn commission_gardens(&mut self) {
        let month = self.day() / 30;
        // The first month each quarter reserves one project slot for a
        // roofed supply store. No second charge for garden work that month.
        let stores = self
            .world
            .finance
            .housing
            .as_ref()
            .unwrap()
            .improvements
            .keys()
            .copied()
            .filter(|&id| {
                (month + u64::from(id)).is_multiple_of(4) && self.storehouse_quote(id).is_ok()
            })
            .collect::<std::collections::BTreeSet<_>>();
        for &id in &stores {
            self.pay_storehouse(id);
        }
        let funds: BTreeMap<_, _> = self
            .world
            .finance
            .housing
            .as_ref()
            .unwrap()
            .improvements
            .keys()
            .map(|&id| (id, self.taste(id).garden_fund()))
            .collect();
        let w = &mut self.world;
        let f = &mut w.finance;
        let m = f.housing.as_mut().unwrap();
        for (&i, &g) in &m.improvements {
            if g < 2
                || stores.contains(&i)
                || m.wear(i) > 0
                || m.projects.contains_key(&i)
                || !m.contracts.get(&i).is_some_and(|t| t.owned && t.debt == 0)
            {
                continue;
            }
            let p = w.plots[&i];
            let feature = (month + u64::from(i)) % 3;
            if feature != 0 && (p.width < 3 || p.depth < 3) {
                continue;
            }
            let cost = [45, 110, 175][feature as usize];
            let Some(a) = f.households.get_mut(&i) else {
                continue;
            };
            if m.features(i) & (1 << feature) == 0 && a.cash >= cost + funds[&i] {
                a.cash -= cost;
                f.outside += cost;
                *m.features.entry(i).or_default() |= 1 << feature;
            }
        }
    }
}
