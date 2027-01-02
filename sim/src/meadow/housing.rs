//! Families between addresses wait outside the staffed street population.
use super::*;
#[path = "community.rs"]
mod community;
#[path = "integration.rs"]
mod integration;
use integration::{FollowUp, Outcomes};
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Housing {
    waiting: VecDeque<Displaced>,
    rehoused: u64,
    #[serde(default)]
    founded: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    identities: BTreeMap<u64, Passport>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    purses: BTreeMap<Id, (i64, i64)>,
    camp_closed: bool,
    cabin_days: u8,
    #[serde(default)]
    hosted: u64,
    #[serde(default)]
    wings: [u8; 2],
    #[serde(default)]
    expansions: u64,
    #[serde(default)]
    gifts: [u64; 2],
    costs: u64,
    sheltered: u64,
    exposed: u64,
    returns: u64,
    arrivals: u64,
    reentry: BTreeMap<Id, FollowUp>,
    outcomes: Outcomes,
    job_days: u64,
    tracked_days: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Displaced {
    #[serde(default)]
    cash: Option<i64>,
    #[serde(default)]
    arriving: bool,
    disaster: bool,
    days: u32,
    lodging: u8,
    host: Option<Id>,
    #[serde(default)]
    guest_days: u8,
    #[serde(default)]
    outside_days: u32,
    bills: i64,
    home: Id,
    members: Vec<(u64, u32)>,
    roots: Vec<u8>,
    training: Vec<Option<careers::Record>>,
    family: Option<kin::Family>,
}
impl Society {
    pub(in crate::meadow) fn displaced(
        &mut self,
        finance: &mut finance::Finance,
        training: &careers::Careers,
        e: &Economy,
        sites: &BTreeMap<Id, Use>,
        recovery: &disasters::Recovery,
    ) {
        let p = &mut self.population;
        let mut displaced = BTreeMap::<Id, Vec<_>>::new();
        for (&id, r) in &e.residents {
            if sites.get(&r.home) != Some(&Homes) {
                displaced
                    .entry(r.home)
                    .or_default()
                    .push((id, p.ages.get(&id).copied().unwrap_or(25 * YEAR)));
            }
        }
        for g in &mut p.housing.waiting {
            if g.host.is_some_and(|id| sites.get(&id) != Some(&Homes)) {
                g.host = None;
                g.lodging = 0;
            }
        }
        for (home, members) in displaced {
            if p.housing.reentry.remove(&home).is_some() {
                p.housing.outcomes.interrupted += 1;
                if let Some(f) = p.families.get_mut(&home) {
                    f.finish(None);
                }
            }
            let purse = p.housing.purses.remove(&home).or_else(|| {
                finance.households.get_mut(&home).map(|a| {
                    let n = std::mem::take(&mut a.cash);
                    finance.outside += n;
                    (n, std::mem::take(&mut a.emergency_due))
                })
            });
            p.housing.waiting.push_back(Displaced {
                arriving: false,
                cash: purse.map(|v| v.0),
                bills: purse.map_or(0, |v| v.1),
                disaster: recovery.sites.contains_key(&home),
                days: 0,
                lodging: 0,
                host: None,
                guest_days: 0,
                outside_days: 0,
                home,
                training: members
                    .iter()
                    .map(|(i, _)| training.records.get(i).cloned())
                    .collect(),
                roots: members
                    .iter()
                    .map(|(i, _)| e.residents[i].ancestry)
                    .collect(),
                members,
                family: p.families.remove(&home),
            });
        }
    }
    pub(in crate::meadow) fn awaiting(&self) -> bool {
        !self.population.housing.waiting.is_empty()
    }
    pub(in crate::meadow) fn resettle(
        &mut self,
        home: Id,
        rule: ZoneRule,
        spaces: u32,
        first: u64,
        roots: &mut BTreeMap<u64, u8>,
        training: &mut careers::Careers,
    ) -> bool {
        let p = &mut self.population;
        let matches = |g: &Displaced| g.roots.iter().any(|root| root & rule.mask != 0);
        // Respect zoning first. Within a preference band give exposed families
        // priority, retaining queue order for equally urgent requests.
        let index = p
            .housing
            .waiting
            .iter()
            .enumerate()
            .filter(|(_, g)| g.members.len() <= spaces as usize && (rule.mode != 2 || matches(g)))
            .min_by_key(|(_, g)| {
                (
                    rule.mode == 1 && !matches(g),
                    std::cmp::Reverse(g.outside_days),
                )
            })
            .map(|(i, _)| i);
        let Some(group) = index.and_then(|i| p.housing.waiting.remove(i)) else {
            return false;
        };
        if group.disaster {
            p.housing.reentry.insert(
                home,
                FollowUp {
                    arrival: group.arriving,
                    ..Default::default()
                },
            );
        }
        if group.disaster && !group.arriving {
            p.housing.returns += 1;
        }
        if let Some(n) = group.cash {
            p.housing.purses.insert(home, (n, group.bills));
        }
        p.sizes.insert(home, group.members.len() as u32);
        let mut map = BTreeMap::new();
        for (i, (old, age)) in group.members.into_iter().enumerate() {
            let id = first + i as u64;
            map.insert(old, id);
            let identity = p.housing.identities.remove(&old).unwrap_or(Passport {
                world: 0,
                map: 0,
                person: old,
            });
            p.housing.identities.insert(id, identity);
            roots.insert(id, group.roots[i]);
            if let Some(r) = &group.training[i] {
                training.records.insert(id, r.clone());
            }
            p.ages.insert(id, age);
        }
        if let Some(mut f) = group.family {
            if group.disaster {
                f.resettled(group.arriving, group.days, group.bills);
            }
            f.relocate(&map);
            p.families.insert(home, f);
        }
        p.housing.rehoused += 1;
        true
    }
}
impl City {
    /// Permanent berths and remaining emergency spaces, before a household
    /// purchases additional bedding. The ground floor of a multi-storey
    /// home is reserved for cooking and shared living. Cellars never count.
    pub fn sleeping_layout(&self, id: Id) -> (u32, u32) {
        if id >= SIZE {
            return (0, 0);
        }
        let h = self.root(id);
        let Some(plot) = self
            .world
            .plots
            .get(&h)
            .filter(|_| self.world.lots.get(&h).is_some_and(|l| l.kind == Homes))
        else {
            return (0, 0);
        };
        let floors = self.home_storeys(h).saturating_sub(1).max(1) as u32;
        let grade = self
            .world
            .finance
            .housing
            .as_ref()
            .map_or(0, |m| m.grade(h));
        self.planned_sleeping(*plot, grade, floors)
    }
    pub(in crate::meadow) fn planned_sleeping(
        &self,
        plot: Plot,
        grade: u8,
        floors: u32,
    ) -> (u32, u32) {
        let mut bays = plot.sleeping_bays(self.world.family_plots);
        // Renovations fit bunks in compact rooms and reclaim the alcove
        // left by the kitchen when the bedrooms move upstairs.
        if plot.width == 1 {
            // Three bunk columns fit across a narrow frontage. Each can
            // support a second sleeper, including temporary bedding.
            let bunks = 2 * (1 + u32::from(plot.depth.min(2)));
            bays += u32::from(grade).min(bunks.saturating_sub(bays));
            return (bays, bays.div_ceil(4).min(bunks - bays));
        } else if plot.width == 2 {
            bays += u32::from(grade).min(2 * u32::from(plot.width + 1) - bays);
        }
        let beds = bays * floors;
        (beds, beds.div_ceil(4))
    }
    pub fn sleeping_spaces(&self, id: Id) -> (u32, u32) {
        let (beds, reserve) = self.sleeping_layout(id);
        if reserve == 0 {
            return (beds, reserve);
        }
        let converted = self.extra_beds(self.root(id)).min(reserve);
        (beds + converted, reserve - converted)
    }
    pub fn household_limit(&self, id: Id) -> u32 {
        let (beds, reserve) = self.sleeping_layout(id);
        beds + reserve
    }
    pub(in crate::meadow) fn room(&self, h: Id) -> u32 {
        self.sleeping_spaces(h).0
    }
    pub(in crate::meadow) fn appeal(&self, h: Id) -> u32 {
        let Some(d) = self.district(h).and_then(|id| self.districts.get(&id)) else {
            return 0;
        };
        let neighborhood = self
            .world
            .finance
            .housing
            .as_ref()
            .map_or(0, |m| (i32::from(m.rating(h)) - 50) / 3);
        20u32.saturating_add_signed(neighborhood)
            + 5 * self.room(h)
            + [10, 15, 0, 10, 15]
                .into_iter()
                .zip(d.staffed)
                .filter(|(_, n)| *n > 0)
                .map(|(v, _)| v)
                .sum::<u32>()
    }
    pub fn independent_homes(&self) -> u64 {
        self.world.society.population.housing.founded
    }

    fn lease_candidate(
        &self,
        e: &Economy,
        id: u64,
        r: &Resident,
        buyer: Option<u64>,
        fee: i64,
    ) -> Option<(u32, i64, [u64; 2])> {
        let w = &self.world;
        let p = &w.society.population;
        let old = r.home;
        let f = p.families.get(&old)?;
        let parents = *f.parents.get(&id)?;
        let n = self.family(old).0;
        if n < 2
            || w.society.arrivals.get(&old) == Some(&id)
            || !f.mobile(id)
            || !self.can_work(id, r.ancestry)
            || r.job.is_none()
            || r.shopping
            || r.basket > 0
            || buyer == Some(id)
            || self.on_duty(id)
            || w.finance.councils.iter().any(|v| v.governor == Some(id))
            || e.stock.get(&old).copied().unwrap_or_default() < n
        {
            return None;
        }
        let account = w.finance.households.get(&old)?;
        let cash = (account.cash - account.emergency_due).max(0);
        let share = cash / i64::from(n);
        // Relatives who can keep an affluent reserve can cover moving costs.
        let share = if cash - share - fee >= 100 * i64::from(n - 1) {
            share + fee
        } else {
            share
        };
        if share < fee + 60 || cash - share < 90 {
            return None;
        }

        Some((n, share, parents))
    }

    // A three-square starter home costs 36 crowns to furnish.
    pub(in crate::meadow) fn lease_demand(&self) -> BTreeMap<Id, u8> {
        let mut districts = BTreeMap::new();
        let w = &self.world;
        if !w.society.has_births()
            || !w.enterprises.hiring
            || w.finance.market.is_none()
            || w.finance.unlimited
        {
            return districts;
        }
        let mut buyers = BTreeMap::new();
        for (&id, r) in &w.economy.residents {
            let buyer = buyers.entry(r.home).or_insert(id);
            if *buyer != id && (r.shopping || self.on_duty(*buyer)) && !self.on_duty(id) {
                *buyer = id;
            }
        }
        for (&id, r) in &w.economy.residents {
            if self
                .lease_candidate(&w.economy, id, r, buyers.get(&r.home).copied(), 36)
                .is_some()
            {
                if let Some(d) = self.district(r.home) {
                    *districts.entry(d).or_default() |= r.ancestry;
                }
            }
        }
        districts
    }

    // A first lease goes to a local adult child before external enrollment.
    // The economy is detached during the resident pass, so use its live roster.
    pub(in crate::meadow) fn first_lease(
        &mut self,
        dest: Id,
        e: &mut Economy,
        buyers: &BTreeMap<Id, u64>,
    ) -> Option<u64> {
        self.lease_from(dest, e, buyers, None)
    }
    fn lease_from(
        &mut self,
        dest: Id,
        e: &mut Economy,
        buyers: &BTreeMap<Id, u64>,
        source: Option<Id>,
    ) -> Option<u64> {
        let w = &self.world;
        let p = &w.society.population;
        if p.births == 0
            || !w.enterprises.hiring
            || w.finance.market.is_none()
            || w.finance.unlimited
            || w.society.awaiting()
            || w.finance.households.contains_key(&dest)
            || p.housing.purses.contains_key(&dest)
        {
            return None;
        }
        let district = self.district(dest)?;
        let rule = self.zone_rule(dest);
        let plot = &w.plots[&dest];
        let fee = 24 + 4 * i64::from(plot.depth) * i64::from(plot.width);
        let (id, old, n, share, parents) = e
            .residents
            .iter()
            .filter_map(|(&id, r)| {
                let old = r.home;
                if source.is_some_and(|h| h != old)
                    || self.district(old) != Some(district)
                    || (rule.mode == 2 && r.ancestry & rule.mask == 0)
                {
                    return None;
                }
                let (n, share, parents) =
                    self.lease_candidate(e, id, r, buyers.get(&old).copied(), fee)?;
                Some((id, old, n, share, parents))
            })
            .max_by_key(|&(id, h, n, _, _)| {
                (
                    rule.mode == 1 && e.residents[&id].ancestry & rule.mask != 0,
                    n.saturating_sub(self.room(h)),
                    p.ages[&id],
                    std::cmp::Reverse(id),
                )
            })?;
        let day = self.day();
        let w = &mut self.world;
        w.journals.moved(id, dest, day);
        let r = e.residents.get_mut(&id)?;
        r.home = dest;
        r.target = None;
        r.leisure = false;
        r.blocked = false;
        *e.stock.get_mut(&old).unwrap() -= 1;
        e.stock.insert(dest, 1);
        w.origins.insert(dest, peoples::local_style(r.ancestry));
        let p = &mut w.society.population;
        p.sizes.insert(
            old,
            n - 1 - u32::from(w.society.arrivals.contains_key(&old)),
        );
        p.sizes.insert(dest, 1);
        let mut branch = kin::Family::independent(id, parents, (w.ticks + 240) / 720);
        if let Some(f) = p.families.get(&old) {
            branch.inherit_record(f);
        }
        p.families.insert(dest, branch);
        p.families.get_mut(&dest).unwrap().background = w.wealth.background(old);
        w.finance.households.get_mut(&old).unwrap().cash -= share;
        w.finance.outside += share;
        p.housing.purses.insert(dest, (share - fee, 0));
        p.housing.founded += 1;

        Some(id)
    }

    pub(super) fn valid_housing(&self) -> bool {
        let e = &self.world.economy;
        let mut seen = std::collections::BTreeSet::new();
        let h = &self.world.society.population.housing;
        let (camp, cabins) = self.refuge_beds();
        let mut hosts = std::collections::BTreeSet::new();
        if h.waiting.iter().any(|g| {
            (g.lodging == 3) != g.host.is_some()
                || g.guest_days > 14
                || g.host.is_some_and(|id| {
                    !hosts.insert(id)
                        || !self
                            .world
                            .lots
                            .get(&id)
                            .is_some_and(|l| l.kind == Homes && l.built())
                })
        }) || camp > h.capacity()
            || h.wings.iter().any(|&v| v > 30)
            || cabins > 6
            || h.job_days > h.tracked_days
            || h.reentry
                .iter()
                .any(|(&id, review)| id >= SIZE || !review.valid())
            || !h.outcomes.valid()
            || h.cabin_days > 60
            || h.identities.iter().any(|(&id, p)| {
                id == 0 || id > e.next_id || p.person == 0 || (p.map == 0) != (p.world == 0)
            })
            || h.purses.iter().any(|(&id, &(n, b))| {
                id >= SIZE || !(0..=60).contains(&b) || !(0..=1_000_000_000_000_000).contains(&n)
            })
        {
            return false;
        }
        self.world
            .society
            .population
            .housing
            .waiting
            .iter()
            .all(|g| {
                g.home < SIZE
                    && g.lodging <= 3
                    && g.outside_days <= g.days
                    && (0..=60).contains(&g.bills)
                    && g.cash
                        .is_none_or(|n| (0..=1_000_000_000_000_000).contains(&n))
                    && (1..=usize::from(SIZE)).contains(&g.members.len())
                    && g.members.len() == g.roots.len()
                    && g.training.len() == g.members.len()
                    && g.training
                        .iter()
                        .flatten()
                        .all(|r| self.world.careers.valid_study(r))
                    && g.roots.iter().all(|r| *r != 0)
                    && g.members.iter().all(|&(id, a)| {
                        id > 0
                            && id <= e.next_id
                            && !e.residents.contains_key(&id)
                            && seen.insert(id)
                            && a < 10000 * YEAR
                    })
                    && g.family
                        .as_ref()
                        .is_none_or(|f| f.can_move(&g.members, &g.roots, e.next_id))
            })
    }
    pub fn short_on_housing(&self) -> bool {
        !self.world.society.population.housing.waiting.is_empty()
            || self.world.plots.keys().any(|&id| {
                let l = self.world.lots[&id];
                l.kind == Homes && l.built() && self.family(id).0 > self.room(id)
            })
    }
    pub fn housing_lines(&self, selected: Option<Id>) -> Vec<String> {
        let h = &self.world.society.population.housing;
        let mut crowded = 0;
        let mut excess = 0;
        let mut focus = None;
        let target = selected.filter(|&i| i < SIZE).map(|i| self.root(i));
        for &home in self
            .world
            .plots
            .keys()
            .filter(|i| self.world.lots[i].kind == Homes && self.world.lots[i].built())
        {
            let n = self.family(home).0.saturating_sub(self.room(home));
            if n > 0 {
                crowded += 1;
                excess += n;
            }
            if focus.is_none() || target == Some(home) || (focus != target && n > 0) {
                focus = Some(home);
            }
        }
        let people = h.waiting.iter().map(|g| g.members.len()).sum::<usize>();
        let mut lines = vec![
            format!("Homeless   {people} people"),
            format!("Waiting families   {}", h.waiting.len()),
            format!("Rehoused   {}", h.rehoused),
            format!("First leases   {}", h.founded),
            format!("Crowded homes   {crowded}"),
            format!("Extra beds needed   {excess}"),
            format!(
                "Waiting 30+ days   {}",
                h.waiting
                    .iter()
                    .filter(|g| g.disaster && g.days >= 30)
                    .count()
            ),
            format!(
                "Day 90 stable {}/{}",
                h.outcomes.stable, h.outcomes.completed
            ),
        ];
        let (camp, cabins) = self.refuge_beds();
        lines.push(format!("Camp {camp}/{}   Cabins {cabins}/6", h.capacity()));
        let guests: usize = h
            .waiting
            .iter()
            .filter(|g| g.host.is_some())
            .map(|g| g.members.len())
            .sum();
        lines.push(format!("Hosted {guests} / {} person-days", h.hosted));
        lines.push(format!(
            "Cabin {}d / lodging {} crowns",
            h.cabin_days, h.costs
        ));
        lines.push(format!(
            "Gifts {} / faith {} crowns",
            h.gifts[0], h.gifts[1]
        ));
        lines.push(format!("Local returns {}", h.returns));
        lines.push(format!(
            "Waiting bills {} crowns",
            self.refugee_bills().map(|(_, n)| n).sum::<i64>()
        ));
        lines.push(format!(
            "Back to work {}/{} home-days",
            h.job_days, h.tracked_days
        ));
        if let Some(g) = h.waiting.front() {
            lines.push(format!("Home {} waiting {} days", g.home, g.days));
        }
        if let Some(id) = focus {
            lines.push(format!("Home {id}   Appeal {}/100", self.appeal(id)));
            lines.push(format!(
                "{} residents   {} beds",
                self.family(id).0,
                self.room(id)
            ));
            lines.push("Markets and care raise appeal".into());
        }
        lines
    }
}
#[test]
fn displaced_family_takes_a_served_plot() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    while c.day() < 10 {
        c.step();
    }
    let id = *c.world.society.population.families.keys().next().unwrap();
    let n = c.family(id).0;
    let before = c.register();
    assert!(c.edit(id, id, Erase) > 0);
    assert!(c.world.society.awaiting());
    assert_eq!(before.present(), c.register().present());
    assert_eq!(c.register().waiting.len(), n as usize);
    let mut restored = c.clone();
    restored.restore(&c.encode().unwrap()).unwrap();
    for city in [&mut c, &mut restored] {
        city.edit(tile(8, 9).unwrap(), tile(14, 9).unwrap(), Road);
        city.edit(tile(8, 10).unwrap(), tile(8, 12).unwrap(), Homes);
        city.edit(tile(59, 46).unwrap(), tile(65, 46).unwrap(), Road);
        city.edit(tile(61, 47).unwrap(), tile(61, 49).unwrap(), Homes);
        for _ in 0..60 {
            city.step();
        }
        assert!(!city.world.society.awaiting());
        assert_eq!(city.world.society.population.housing.rehoused, 1);
        let preferred = tile(61, 47).unwrap();
        assert_eq!(
            city.world.society.population.sizes.get(&preferred),
            Some(&n),
            "{} vs {}, moved {:?}",
            city.appeal(preferred),
            city.appeal(tile(8, 10).unwrap()),
            city.world.society.population.sizes
        );
        assert!(!city.world.finance.unlimited && city.world.economy.conserved());
        city.restore(&city.encode().unwrap()).unwrap();
    }
    assert!(c.world == restored.world);
}

/// Local resident numbers may repeat across settlements and change on rehousing.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct Passport {
    pub world: u64,
    pub map: u64,
    pub person: u64,
}
impl Society {
    pub(in crate::meadow) fn take_purse(&mut self, home: Id) -> Option<(i64, i64)> {
        self.population.housing.purses.remove(&home)
    }
    pub(in crate::meadow) fn register_founder(&mut self, id: u64, origin: Passport) {
        self.population.housing.identities.insert(id, origin);
    }
    pub fn passport(&self, world: u64, map: u64, id: u64) -> Passport {
        let mut p = self
            .population
            .housing
            .identities
            .get(&id)
            .copied()
            .unwrap_or(Passport {
                world,
                map,
                person: id,
            });
        if p.world == 0 {
            p.world = world;
            p.map = map;
        }
        p
    }
    pub fn parents_of(&self, home: Id, id: u64) -> Option<[u64; 2]> {
        self.population
            .families
            .get(&home)?
            .parents
            .get(&id)
            .copied()
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(in crate::meadow) struct Party {
    group: Displaced,
    pub identities: Vec<Passport>,
    #[serde(default)]
    pub kin: Vec<(Passport, [Passport; 2])>,
}
impl Party {
    pub(in crate::meadow) fn frontier_member(&self) -> (u64, u32, i64) {
        let (id, age) = self.group.members[0];
        (id, age, self.group.cash.unwrap_or_default())
    }
    #[cfg(test)]
    pub fn savings(&self) -> Option<i64> {
        self.group.cash
    }
    pub fn roots(&self) -> &[u8] {
        &self.group.roots
    }
    pub fn valid(&self) -> bool {
        let g = &self.group;
        let n = g.members.len();
        (1..=usize::from(SIZE)).contains(&n)
            && n == self.identities.len()
            && self
                .identities
                .iter()
                .all(|p| p.world > 0 && p.map > 0 && p.person > 0)
            && self
                .identities
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == n
            && g.members.windows(2).all(|pair| pair[0].0 < pair[1].0)
            && g.training.iter().flatten().all(|record| {
                let mut r = record.clone();
                careers::Careers::import(&mut r);
                careers::Careers::default().valid_study(&r)
            })
            && n == g.roots.len()
            && n == g.training.len()
            && g.home < SIZE
            && g.lodging == 0
            && g.host.is_none()
            && g.guest_days <= 14
            && g.outside_days <= g.days
            && (0..=60).contains(&g.bills)
            && g.cash
                .is_none_or(|c| (0..=1_000_000_000_000_000).contains(&c))
            && g.roots.iter().all(|r| *r != 0)
            && g.members.iter().all(|&(i, a)| i > 0 && a < 10000 * YEAR)
            && g.family
                .as_ref()
                .is_none_or(|f| f.can_move(&g.members, &g.roots, u64::MAX))
    }
}
impl Society {
    pub fn permits_migration(&self) -> bool {
        self.open_border && !self.embargo()
    }
    pub(in crate::meadow) fn rehiring(&self, home: Id) -> bool {
        self.population
            .housing
            .reentry
            .get(&home)
            .is_some_and(|r| r.days < 30)
    }
    #[cfg(test)]
    pub(in crate::meadow) fn refuge_totals(&self) -> [u64; 7] {
        let h = &self.population.housing;
        [
            h.sheltered,
            h.exposed,
            h.costs,
            h.returns,
            h.arrivals,
            h.job_days,
            h.tracked_days,
        ]
    }
    pub(in crate::meadow) fn camps_open(&self) -> bool {
        !self.population.housing.camp_closed
    }
    pub(in crate::meadow) fn toggle_camp(&mut self) -> &'static str {
        let h = &mut self.population.housing;
        h.camp_closed = !h.camp_closed;
        if h.camp_closed {
            "Camp funding paused. Paid cabin leases continue."
        } else {
            "Camp funding enabled."
        }
    }
    pub(in crate::meadow) fn waiting_people(&self) -> impl Iterator<Item = u64> + '_ {
        self.population
            .housing
            .waiting
            .iter()
            .flat_map(|g| g.members.iter().map(|&(id, _)| id))
    }
    pub fn waiting_families(&self) -> usize {
        self.population.housing.waiting.len()
    }
    pub(in crate::meadow) fn can_depart(&self) -> bool {
        self.departure_index().is_some()
    }
    fn departure_index(&self) -> Option<usize> {
        self.population
            .housing
            .waiting
            .iter()
            .enumerate()
            .filter(|(_, g)| !g.arriving && (g.lodging == 0 || g.days >= 30))
            .min_by_key(|(_, g)| !(g.disaster && g.outside_days >= 7))
            .map(|(i, _)| i)
    }
    pub(in crate::meadow) fn refugee_request(&self) -> Option<(usize, u8, u32, u32)> {
        let g = &self.population.housing.waiting[self.departure_index()?];
        g.disaster.then(|| {
            (
                g.members.len(),
                g.roots.iter().fold(0, |mask, r| mask | r),
                g.days,
                g.outside_days,
            )
        })
    }
    pub(in crate::meadow) fn depart(&mut self, world: u64, map: u64) -> Option<Party> {
        let index = self.departure_index()?;
        let h = &mut self.population.housing;
        let mut group = h.waiting.remove(index)?;
        group.lodging = 0;
        group.host = None;
        let identities = group
            .members
            .iter()
            .map(|&(id, _)| self.passport(world, map, id))
            .collect();
        let key = |id| self.passport(world, map, id);
        let kin = group
            .family
            .iter()
            .flat_map(|f| &f.parents)
            .map(|(&id, &parents)| (key(id), parents.map(key)))
            .collect();
        Some(Party {
            group,
            identities,
            kin,
        })
    }
}
impl City {
    fn employment(&self) -> u32 {
        let (workers, idle) = self.labour();
        100 * (workers - idle) / workers.max(1)
    }
    pub(in crate::meadow) fn lodging(&self) -> Option<(u32, Id)> {
        let w = &self.world;
        let work = self.employment();
        let openings = w.enterprises.hiring.then(|| self.vacancies());
        w.finance
            .households
            .keys()
            .filter_map(|&h| {
                let n = self.family(h).0;
                (n > 0
                    && !w
                        .society
                        .population
                        .housing
                        .waiting
                        .iter()
                        .any(|g| g.host == Some(h))
                    && n < self.room(h)
                    && !self.hungry(h)
                    && self.appeal(h) > 0
                    && w.society.arrival(h) == 0
                    && w.finance.households[&h].cash >= 0)
                    .then(|| {
                        let posts = openings
                            .as_ref()
                            .and_then(|nets| self.district(h).and_then(|net| nets.get(&net)))
                            .copied()
                            .unwrap_or(0);
                        (
                            work + self.appeal(h) + 5 * (self.room(h) - n) + posts.min(5) * 4,
                            h,
                        )
                    })
            })
            .max()
    }
    pub(in crate::meadow) fn volunteer(
        &mut self,
        world: u64,
        map: u64,
        score: u32,
    ) -> Option<Party> {
        self.invite_volunteer(world, map, score, None)
    }
    pub(in crate::meadow) fn invite_volunteer(
        &mut self,
        world: u64,
        map: u64,
        score: u32,
        invite: Option<u64>,
    ) -> Option<Party> {
        let eligible = self.willing_volunteers(score);
        let id = match invite {
            Some(id) if eligible.contains(&id) => id,
            Some(_) => return None,
            None => *eligible.first()?,
        };
        let w = &self.world;
        let r = &w.economy.residents[&id];
        let home = r.home;
        self.depart_volunteer(world, map, id, home)
    }
    pub(in crate::meadow) fn willing_volunteers(&self, score: u32) -> Vec<u64> {
        let w = &self.world;
        let p = &w.society.population;
        let staff = self.estate_workers();
        let work = self.employment();
        let dynamic = self.cycle().is_some_and(crisis::Cycle::dynamic);
        let rent = |id| w.finance.housing.as_ref().map_or(0, |m| m.pressure(id));
        let pressure = |h| {
            if dynamic {
                w.wealth.hardship_days(h).min(7)
            } else {
                0
            }
        };
        let eligible = w.economy.residents.iter().filter(|&(&id, r)| {
            let h = r.home;
            let n = self.family(h).0;
            let crowded = n > self.room(h);
            n > 1
                && w.society.arrival(h) == 0
                && p.families.get(&h).is_some_and(|f| f.mobile(id))
                && self.can_work(id, r.ancestry)
                && p.ages.contains_key(&id)
                && r.basket == 0
                && (r.job.is_none() || crowded)
                && !self.riding(id)
                && !self.on_duty(id)
                && self.institution_job(id).is_none()
                && !staff.contains(&id)
                && !w.finance.councils.iter().any(|c| c.governor == Some(id))
                && w.finance.households.get(&h).is_some_and(|a| a.cash >= 0)
                && score
                    + 3 * pressure(h)
                    + rent(h)
                    + if crowded { 20 } else { 0 }
                    + if self.hungry(h) { 15 } else { 0 }
                    > work + self.appeal(h) + 10
        });
        let mut ids: Vec<_> = eligible.map(|(&id, _)| id).collect();
        if dynamic || self.living_cost().is_some() {
            ids.sort_by_key(|id| {
                let home = w.economy.residents[id].home;
                (std::cmp::Reverse(3 * pressure(home) + rent(home)), *id)
            });
        }
        ids
    }
    fn depart_volunteer(&mut self, world: u64, map: u64, id: u64, home: Id) -> Option<Party> {
        let w = &self.world;
        let r = &w.economy.residents[&id];
        let p = &w.society.population;
        let n = self.family(home).0;
        let pass = |i| w.society.passport(world, map, i);
        let identity = pass(id);
        let kin = w
            .society
            .parents_of(home, id)
            .map(|a| (identity, a.map(pass)))
            .into_iter()
            .collect();
        let age = p.ages[&id];
        let root = r.ancestry;
        let w = &mut self.world;
        let account = w.finance.households.get_mut(&home)?;
        let cash = account.cash / i64::from(n);
        account.cash -= cash;
        w.finance.outside += cash;
        w.society.population.sizes.insert(home, n - 1);
        w.economy.residents.remove(&id);
        let training = w.careers.records.remove(&id);
        self.rebuild();
        Some(Party {
            identities: vec![identity],
            kin,
            group: Displaced {
                home,
                cash: Some(cash),
                disaster: false,
                days: 0,
                lodging: 0,
                host: None,
                guest_days: 0,
                outside_days: 0,
                bills: 0,
                arriving: false,
                members: vec![(id, age)],
                roots: vec![root],
                training: vec![training],
                family: None,
            },
        })
    }
    pub(in crate::meadow) fn host_migrant(&mut self, party: &Party) -> bool {
        let Some((_, home)) = self.lodging() else {
            return false;
        };
        let g = &party.group;
        if g.members.len() != 1 {
            return false;
        }
        let n = self.family(home).0;
        let id = self.settle(home, g.members[0].1);
        let w = &mut self.world;
        w.economy.residents.get_mut(&id).unwrap().ancestry = g.roots[0];
        w.society.population.sizes.insert(home, n + 1);
        w.society
            .population
            .housing
            .identities
            .insert(id, party.identities[0]);
        if let Some(mut r) = g.training[0].clone() {
            careers::Careers::import(&mut r);
            w.careers.records.insert(id, r);
        }
        let cash = g.cash.unwrap_or_default();
        w.finance.households.get_mut(&home).unwrap().cash += cash;
        w.finance.outside -= cash;
        self.rebuild();
        true
    }
    pub(in crate::meadow) fn receive(&mut self, party: Party) {
        let mut g = party.group;
        g.arriving = true;
        let w = &mut self.world;
        let h = &mut w.society.population.housing;
        let mut ids = BTreeMap::new();
        for ((old, _), p) in g.members.iter_mut().zip(party.identities) {
            w.economy.next_id += 1;
            ids.insert(*old, w.economy.next_id);
            *old = w.economy.next_id;
            h.identities.insert(*old, p);
        }
        if let Some(f) = &mut g.family {
            f.cross((w.ticks + 240) / 720, &ids);
        }
        for r in g.training.iter_mut().flatten() {
            careers::Careers::import(r);
        }
        if g.disaster {
            h.arrivals += g.members.len() as u64;
        }
        h.waiting.push_back(g);
    }
}

impl City {
    pub(in crate::meadow) fn refugee_bills(&self) -> impl Iterator<Item = (Id, i64)> + '_ {
        self.world
            .society
            .population
            .housing
            .waiting
            .iter()
            .map(|g| (g.home, g.bills))
    }
    pub fn refuge_beds(&self) -> (usize, usize) {
        let mut beds = [0; 3];
        for g in &self.world.society.population.housing.waiting {
            if let Some(count) = beds.get_mut(usize::from(g.lodging)) {
                *count += g.members.len();
            }
        }
        (beds[1], beds[2])
    }
    pub(in crate::meadow) fn refuge_day(&mut self) {
        let mut hosts = self.host_offers();
        let w = &mut self.world;
        let h = &mut w.society.population.housing;
        let f = &mut w.finance;
        if !h.reentry.is_empty() {
            let working: std::collections::BTreeSet<_> = w
                .economy
                .residents
                .values()
                .filter(|r| r.job.is_some())
                .map(|r| r.home)
                .collect();
            let families = &mut w.society.population.families;
            h.reentry.retain(|id, r| {
                let employed = working.contains(id);
                if r.days < 30 {
                    h.tracked_days += 1;
                    h.job_days += u64::from(employed);
                }
                let clear = f.households.get(id).is_some_and(|a| a.emergency_due == 0);
                let before = h.outcomes.stable;
                let pending = r.observe(employed, clear, &mut h.outcomes);
                if !pending {
                    if let Some(family) = families.get_mut(id) {
                        family.finish(Some(h.outcomes.stable > before));
                    }
                }
                pending
            });
        }
        h.cabin_days = h.cabin_days.saturating_sub(1);
        for wing in &mut h.wings {
            *wing = wing.saturating_sub(1);
        }
        let mut tents = h.capacity();
        let mut cabins = 6;
        for g in &mut h.waiting {
            if !g.disaster {
                continue;
            }
            g.days = g.days.saturating_add(1);
            let n = g.members.len();
            // Keep the next reconstruction shift affordable.
            let available = if f.arrears == 0 { f.available() - 4 } else { 0 };
            let lease = if h.cabin_days == 0 { 90 } else { 0 };
            g.host = None;
            let fee = if g.days >= 7
                && n <= cabins
                && (lease == 0 || (!h.camp_closed && available >= lease))
            {
                cabins -= n;
                if lease > 0 {
                    h.cabin_days = 60;
                }
                g.lodging = 2;
                lease
            } else if !h.camp_closed && n <= tents && available >= n as i64 {
                tents -= n;
                g.lodging = 1;
                n as i64
            } else {
                g.lodging = 0;
                0
            };
            if g.lodging == 0 && g.guest_days < 14 {
                if let Some(at) = hosts.iter().position(|&(_, beds)| beds >= n) {
                    let (id, _) = hosts.remove(at);
                    let host = f.households.get_mut(&id).unwrap();
                    host.cash -= n as i64;
                    f.outside += n as i64;
                    g.host = Some(id);
                    g.guest_days += 1;
                    g.lodging = 3;
                    h.hosted += n as u64;
                }
            }
            // Only expand when an intact family has already spent a night
            // outside and neither a cabin nor a host can take them.
            let mut fee = fee;
            if g.lodging == 0
                && n > tents
                && g.outside_days > 0
                && !h.camp_closed
                && community::expand(&mut h.wings, available, n)
            {
                h.expansions += 1;
                tents += 6;
                tents -= n;
                fee = 36 + n as i64;
                g.lodging = 1;
            }
            g.outside_days = if g.lodging == 0 {
                g.outside_days.saturating_add(1)
            } else {
                0
            };
            // Cabin leases already include meals. Camp rations offset provisioning.
            let fed = if g.lodging >= 2 {
                0
            } else {
                w.economy.ration(n as u32)
            };
            let fee = if g.lodging == 1 {
                fee - i64::from(fed / 2)
            } else {
                fee
            };
            if !f.unlimited {
                f.cash -= fee;
                f.outside += fee;
                h.costs += fee as u64;
            }
            if g.lodging == 0 {
                h.exposed += n as u64;
                // A displaced purse is already outside the local accounts.
                let cash = g.cash.get_or_insert(0);
                let expense = if fed == n as u32 { 1 } else { 2 } + i64::from(g.days >= 30);
                let paid = (*cash).min(expense);
                *cash -= paid;
                g.bills = (g.bills + expense - paid).min(60);
            } else {
                h.sheltered += n as u64;
            }
        }
        let prolonged = h
            .waiting
            .iter()
            .filter(|g| g.disaster && g.days >= 30)
            .count();
        let jobless = h.reentry.values().filter(|r| r.idle >= 14).count();
        h.outcomes.strain(prolonged, jobless);
    }
}

#[test]
#[ignore = "Live first-winter comparison on the same street with monthly reloads"]
fn family_land_budget() -> Result<(), String> {
    for (fresh, expanded) in [(false, false), (true, false), (true, true)] {
        let mut city = trial::neighborhood(46, [36, 12, 16, 30, 24]);
        city.world.family_plots = fresh;
        if expanded {
            city.welcome_all_peoples();
        }
        city.start_residential_growth();
        for day in 1..=360 {
            for _ in 0..720 {
                city.step();
            }
            if day % 30 == 0 || day == 1 {
                let save = city.encode()?;
                city.restore(&save)?;
                let mut wide = 0;
                let mut land = 0;
                for (&id, p) in &city.world.plots {
                    if city.world.lots[&id].kind == Homes && city.world.lots[&id].built() {
                        land += u32::from(p.width) * u32::from(p.depth);
                        wide += usize::from(p.width >= 2 && p.depth >= 2);
                    }
                }
                let stuck = city
                    .world
                    .economy
                    .residents
                    .values()
                    .filter(|r| r.blocked)
                    .count();
                println!("family={fresh} expanded={expanded} day={day} people={} homes={} broad={} land={} staff={:?} food_gap={} blocked={} cash={} net={}",city.total.people,city.total.households,wide,land,city.total.staffed,city.total.food_gap,stuck,city.world.finance.cash,city.world.finance.net);
                assert!(city.total.people > 0 && city.total.households > 0);
            }
        }
    }
    Ok(())
}
#[test]
fn auto_family_frontage_and_compact_capacity_survive_reload() -> Result<(), String> {
    for fresh in [false, true] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.world.family_plots = fresh;
        let road = tile(36, 46).unwrap();
        city.edit(road, road + 19, Road);
        let rule = ZoneRule {
            habitat: 1,
            vertical: 2,
            ..Default::default()
        };
        city.edit_zone(road + SIDE, road + 3 * SIDE + 19, Homes, rule);
        city.edit_zone(road - SIDE, road - SIDE + 19, Homes, rule);
        for _ in 0..150 {
            city.step();
        }
        assert_eq!(
            city.world
                .plots
                .values()
                .any(|p| p.width >= 2 && p.depth >= 2),
            fresh
        );
        assert!(city
            .world
            .plots
            .values()
            .any(|p| p.width == 1 && p.depth == 1));
        for (&id, p) in &city.world.plots {
            if fresh && p.width == 1 && p.depth == 1 {
                assert_eq!(city.room(id), 2);
            }
            assert!(city.family(id).0 <= city.room(id));
        }
        let bytes = city.encode()?;
        let mut loaded = City::new_game(46, city.capacity);
        loaded.restore(&bytes)?;
        assert_eq!(loaded.world.family_plots, fresh);
        assert_eq!(loaded.encode()?, bytes);
    }
    Ok(())
}
#[test]
fn sleeping_spaces_follow_built_bedrooms_and_round_trip() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let estate = tile(43, 45).unwrap();
    let cottage = tile(33, 45).unwrap();
    assert_eq!(c.sleeping_layout(cottage), (3, 1));
    assert_eq!(c.sleeping_layout(estate), (30, 8));
    assert_eq!(c.sleeping_layout(estate + 1), c.sleeping_layout(estate));
    assert_eq!(c.household_limit(tile(43, 46).unwrap()), 0);
    let n = c.family(estate).0;
    for _ in n..10 {
        c.settle(estate, 28 * YEAR);
    }
    c.world
        .society
        .grown_family(estate, n.max(10) - c.world.society.arrival(estate));
    c.rebuild();
    for _ in 0..720 {
        c.step();
    }
    let save = c.encode()?;
    c.restore(&save)?;
    assert_eq!(c.family(estate).0, n.max(10));
    assert_eq!(c.encode()?, save);
    c.world
        .society
        .grown_family(estate, c.household_limit(estate) + 1);
    assert!(!c.valid_population());
    Ok(())
}
#[test]
fn new_households_fit_their_plot() {
    for seed in [1, 46, 127, 4096] {
        let mut city = City::new(seed, [36, 12, 16, 30, 24]);
        let road = tile(36, 46).unwrap();
        city.edit(road, road + 25, Road);
        city.edit(road + SIDE, road + SIDE + 25, Homes);
        city.edit(road - 3 * SIDE, road - SIDE + 25, Homes);
        for _ in 0..100 {
            city.step();
        }
        assert!(city.total.households > 10);
        for &id in city.world.plots.keys() {
            let count = city.family(id).0;
            assert!((1..=city.room(id)).contains(&count));
        }
        assert!(!city.short_on_housing());
    }
}

#[test]
fn refuge_camp_lease_and_unfunded_bills() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 * 4 {
        c.step();
    }
    let home = *c.world.finance.households.keys().next().unwrap();
    c.world
        .finance
        .households
        .get_mut(&home)
        .unwrap()
        .emergency_due = 19;
    c.quake(home, false, false);
    let mut poor = c.clone();
    poor.world.finance.cash = 0;
    let g = poor
        .world
        .society
        .population
        .housing
        .waiting
        .front_mut()
        .unwrap();
    g.cash = Some(0);
    poor.refuge_day();
    assert_eq!(poor.world.society.population.housing.waiting[0].bills, 21);
    for _ in 0..720 {
        c.step();
    }
    assert!(c.refuge_beds().0 > 0);
    assert!(c.world.society.depart(1, 1).is_none());
    for _ in 0..720 * 6 {
        c.step();
    }
    assert!(c.refuge_beds().1 > 0);
    c.restore(&c.encode()?)?;
    for _ in 0..720 * 17 {
        c.step();
    }
    assert_eq!(c.world.society.population.housing.returns, 1);
    assert!(c.world.society.rehiring(home));
    assert!(c.world.finance.households[&home].emergency_due > 0);
    for _ in 0..720 * 31 {
        c.step();
    }
    assert!(!c.world.society.rehiring(home));
    assert_eq!(c.world.society.population.housing.tracked_days, 30);
    c.restore(&c.encode()?)?;
    for _ in 0..720 * 60 {
        c.step();
    }
    let totals = c.world.society.integration_totals();
    assert_eq!((totals[0], totals[5]), (1, 60));
    assert!(c.valid_finance());
    Ok(())
}

impl City {
    pub(in crate::meadow) fn exchange_families(&mut self, a: Id, b: Id) {
        let sizes = [self.family(a).0, self.family(b).0];
        let day = self.day();
        let w = &mut self.world;
        fn switch<T>(map: &mut BTreeMap<Id, T>, a: Id, b: Id) {
            let x = map.remove(&a);
            if let Some(y) = map.remove(&b) {
                map.insert(a, y);
            }
            if let Some(x) = x {
                map.insert(b, x);
            }
        }
        let s = &mut w.society;
        s.move_sleep_history(a, b);
        switch(&mut s.arrivals, a, b);
        let p = &mut s.population;
        switch(&mut p.families, a, b);
        switch(&mut p.housing.reentry, a, b);
        switch(&mut p.housing.purses, a, b);
        for (id, n) in [(a, sizes[1]), (b, sizes[0])] {
            p.sizes
                .insert(id, n - u32::from(s.arrivals.contains_key(&id)));
        }
        switch(&mut w.origins, a, b);
        switch(&mut w.economy.stock, a, b);
        for (&person, r) in &mut w.economy.residents {
            let dest = if r.home == a {
                b
            } else if r.home == b {
                a
            } else {
                continue;
            };
            if r.target == Some(r.home) {
                r.target = Some(dest);
            }
            r.home = dest;
            w.journals.moved(person, dest, day);
        }
    }
}

impl City {
    // Give a branch a separate front door on the outer strip of a five-square estate.
    pub(in crate::meadow) fn open_lodge(&mut self, home: Id) -> bool {
        let plot = self.world.plots[&home];
        if (plot.width, plot.depth) != (5, 5) {
            return false;
        }
        let main = Plot { width: 4, ..plot };
        // One adult takes the new lease. Everyone else needs a real bed
        // in the narrower main house, including any current guest.
        let (beds, spare) = self.planned_sleeping(main, 7, 3);
        if self.family(home).0.saturating_sub(1) > beds + self.extra_beds(home).min(spare) {
            return false;
        }
        let inside = main.cells(home);
        let strip: Vec<_> = plot
            .cells(home)
            .into_iter()
            .filter(|i| !inside.contains(i))
            .collect();
        let Some(net) = self.district(home) else {
            return false;
        };
        let Some((door, lodge)) = strip.iter().find_map(|&id| {
            adjacent(id).find_map(|front| {
                let p = Plot {
                    front,
                    width: 1,
                    depth: 5,
                    reverse: false,
                };
                (self.network[front as usize] == net && p.cells(id) == strip).then_some((id, p))
            })
        }) else {
            return false;
        };
        let mut roster = std::mem::take(&mut self.world.economy);
        let mut buyers = BTreeMap::new();
        for (&id, r) in &roster.residents {
            if r.home == home {
                buyers.entry(home).or_insert(id);
            }
        }
        self.world.plots.insert(door, lodge);
        let moved = self.lease_from(door, &mut roster, &buyers, Some(home));
        self.world.economy = roster;
        if moved.is_none() {
            self.world.plots.remove(&door);
            return false;
        }
        self.claim(home, main);
        self.claim(door, lodge);
        self.world.lots.get_mut(&door).unwrap().progress = 6;
        self.rebuild();
        true
    }
}

impl Society {
    pub(in crate::meadow) fn displaced_fit(&self, rule: ZoneRule, beds: u32) -> bool {
        self.population
            .housing
            .waiting
            .iter()
            .any(|g| g.members.len() <= beds as usize && g.roots.iter().all(|&r| rule.eligible(r)))
    }
}
