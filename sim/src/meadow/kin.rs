//! Stewardship of a live household account is distinct from archived regional titles.
use super::*;
#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Family {
    #[serde(default)]
    pub(super) background: Option<(u8, bool)>,
    #[serde(default)]
    founder: u64,
    #[serde(default)]
    inherited_firms: u32,
    #[serde(default)]
    settlement: Option<Settlement>,
    generation: u32,
    history: VecDeque<Recovery>,
    #[serde(default, skip_serializing_if = "VecDeque::is_empty")]
    successions: VecDeque<Succession>,
    head: u64,
    pub(super) last_birth: Option<u64>,
    since: u64,
    partner: Option<(u64, u64)>,
    pub(super) parents: BTreeMap<u64, [u64; 2]>,
    #[serde(default)]
    inherited_bills: i64,
    #[serde(default)]
    inherited_loan: i64,
    inheritance: Option<(u64, u64, i64)>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
enum Result90 {
    Pending,
    Stable,
    Struggling,
    Interrupted,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Recovery {
    generation: u32,
    away: bool,
    waiting: u32,
    bills: i64,
    result: Result90,
}
impl Society {
    pub(in crate::meadow) fn family_background(&self, h: Id) -> Option<(u8, bool)> {
        self.population.families.get(&h)?.background
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Succession {
    district: u16,
    day: u64,
    former: u64,
    successor: u64,
    firms: u32,
    obligations: i64,
}
impl Family {
    fn valid_history(&self) -> bool {
        self.successions.len() <= 32
            && self.successions.iter().all(|s| {
                s.former != 0
                    && s.successor != 0
                    && s.former != s.successor
                    && s.obligations >= 0
                    && s.firms <= u32::from(SIZE)
            })
            && self.history.len() <= 4
            && self.history.iter().enumerate().all(|(i, e)| {
                e.generation <= self.generation
                    && (0..=60).contains(&e.bills)
                    && (i == 0 || self.history[i - 1].generation <= e.generation)
                    && (e.result != Result90::Pending || i + 1 == self.history.len())
            })
    }
    pub(super) fn resettled(&mut self, away: bool, waiting: u32, bills: i64) {
        self.finish(None);
        if self.history.len() == 4 {
            self.history.pop_front();
        }
        self.history.push_back(Recovery {
            generation: self.generation,
            away,
            waiting,
            bills,
            result: Result90::Pending,
        });
    }
    pub(super) fn finish(&mut self, stable: Option<bool>) {
        if let Some(r) = self
            .history
            .back_mut()
            .filter(|r| r.result == Result90::Pending)
        {
            r.result = match stable {
                None => Result90::Interrupted,
                Some(true) => Result90::Stable,
                Some(false) => Result90::Struggling,
            };
        }
    }
    pub(super) fn inherit_record(&mut self, parent: &Self) {
        self.founder = if parent.founder > 0 {
            parent.founder
        } else {
            parent.head
        };
        self.generation = parent.generation.saturating_add(1);
        self.successions.clone_from(&parent.successions);
        self.history.clone_from(&parent.history);
        // The parent retains the live observation when a child takes a new lease.
        self.history.retain(|e| e.result != Result90::Pending);
    }
    pub(super) fn independent(head: u64, parents: [u64; 2], since: u64) -> Self {
        Self {
            head,
            since,
            parents: BTreeMap::from([(head, parents)]),
            ..Self::default()
        }
    }
    pub(super) fn mobile(&self, id: u64) -> bool {
        self.head != id && self.partner.is_none_or(|(i, _)| i != id)
    }

    pub(super) fn can_move(&self, members: &[(u64, u32)], roots: &[u8], max: u64) -> bool {
        let present = |id| {
            members
                .iter()
                .zip(roots)
                .any(|(&(i, a), &r)| i == id && a >= span(r).grown)
        };
        self.valid_history()
            && self.background.is_none_or(|(tier, _)| tier < 4)
            && present(self.head)
            && self.partner.is_none_or(|(i, _)| present(i))
            && self
                .parents
                .iter()
                .all(|(&c, &[a, b])| c <= max && a < c && b < c)
    }
    pub(super) fn cross(&mut self, day: u64, ids: &BTreeMap<u64, u64>) {
        self.since = day;
        self.last_birth = self.last_birth.map(|_| day);
        if let Some((_, date)) = &mut self.partner {
            *date = day;
        }
        self.inherited_loan = 0;
        self.inherited_bills = 0;
        self.inheritance = None;
        self.settlement = None;
        self.founder = ids.get(&self.founder).copied().unwrap_or(0);
        self.parents
            .retain(|_, p| p.iter().all(|i| ids.contains_key(i)));
        self.relocate(ids);
    }
    pub(super) fn relocate(&mut self, map: &BTreeMap<u64, u64>) {
        let new_id = |i| map.get(&i).copied().unwrap_or(i);
        self.head = new_id(self.head);
        if let Some((i, _)) = &mut self.partner {
            *i = new_id(*i);
        }
        self.parents = std::mem::take(&mut self.parents)
            .into_iter()
            .filter(|(i, _)| map.contains_key(i))
            .map(|(i, [a, b])| (new_id(i), [new_id(a), new_id(b)]))
            .collect();
    }

    fn kin(&self, a: u64, b: u64) -> bool {
        let pa = self.parents.get(&a);
        let pb = self.parents.get(&b);
        pa.is_some_and(|p| p.contains(&b))
            || pb.is_some_and(|p| p.contains(&a))
            || pa
                .zip(pb)
                .is_some_and(|(x, y)| x.iter().any(|i| y.contains(i)))
    }
}
impl City {
    pub(super) fn family_review(
        &mut self,
        home: Id,
        members: &[u64],
        day: u64,
    ) -> Option<[u64; 2]> {
        let district = self.district_number();
        let w = &mut self.world;
        let p = &mut w.society.population;
        let settlement = if p
            .families
            .get(&home)
            .is_some_and(|f| f.head != 0 && !members.contains(&f.head))
            && w.finance
                .housing
                .as_ref()
                .is_some_and(|m| m.active && m.development)
        {
            let heirs = claimants(&p.families, home);
            divide(w, home, day, &heirs)
        } else {
            None
        };
        let p = &mut w.society.population;
        let f = p.families.entry(home).or_default();
        let adult = |i: &&u64| p.ages[i] >= span(w.economy.residents[i].ancestry).grown;
        if !members.contains(&f.head) {
            let old = f.head;
            // Adult children first, then spouse, then other adult residents.
            f.head = *members
                .iter()
                .filter(adult)
                .min_by_key(|i| {
                    let child = f.parents.get(i).is_some_and(|pair| pair.contains(&old));
                    (!child, f.partner.is_none_or(|(s, _)| s != **i), **i)
                })
                .unwrap();
            if f.founder == 0 {
                f.founder = if old == 0 { f.head } else { old };
            }
            f.since = day;
            f.partner = None;
            if old != 0 {
                if f.parents
                    .get(&f.head)
                    .is_some_and(|parents| parents.contains(&old))
                {
                    f.generation = f.generation.saturating_add(1);
                }
                let cash = w.finance.households.get(&home).map_or(0, |a| a.cash);
                f.background = w.wealth.background(home);
                f.inherited_bills = w
                    .finance
                    .households
                    .get(&home)
                    .map_or(0, |a| a.emergency_due);
                f.inherited_loan = w.banking.household_debt(home);
                f.settlement = settlement;
                f.inheritance = Some((old, day, cash));
                f.inherited_firms = w.banking.portfolio(home).count() as u32;
                if let Some(m) = &mut w.finance.housing {
                    m.pass_deed(home, w.archive.through, old, f.head);
                }
                // Historical IDs are always paired with the original town.
                // Keep distant branches from resolving them as local residents.
                if f.successions.len() >= 32 {
                    f.successions.pop_front();
                }
                f.successions.push_back(Succession {
                    district,
                    day,
                    former: old,
                    successor: f.head,
                    firms: f.inherited_firms,
                    obligations: f.inherited_loan + f.inherited_bills,
                });
                p.successions += 1;
                w.lineage.succeed(w.archive.through, home, old, f.head);
            }
        }
        if f.partner.is_some_and(|(s, _)| !members.contains(&s)) {
            f.partner = None;
            f.since = day;
        }
        if f.partner.is_none() && day >= f.since + 7 {
            if let Some(&spouse) = members
                .iter()
                .filter(adult)
                .find(|&&i| i != f.head && !f.kin(f.head, i))
            {
                f.partner = Some((spouse, day));
                p.weddings += 1;
            }
        }
        let spouse = f.partner?.0;
        [f.head, spouse]
            .iter()
            .any(|id| p.ages[id] < span(w.economy.residents[id].ancestry).grown + 28 * YEAR)
            .then_some([f.head, spouse])
    }
    pub(in crate::meadow) fn valid_families(&self) -> bool {
        let w = &self.world;
        let p = &w.society.population;
        let now = (w.ticks + 240) / 720;
        p.families.iter().all(|(&h, f)| {
            let live = |id| {
                w.economy.residents.get(&id).is_some_and(|r| r.home == h) && self.working_age(id)
            };
            let known = |id| id > 0 && id <= w.economy.next_id;
            f.valid_history()
                && f.founder <= w.economy.next_id
                && f.settlement.as_ref().is_none_or(|s| {
                    s.branches > 0
                        && s.branches < SIZE
                        && s.paid >= 0
                        && s.firms <= SIZE
                        && s.dispute_until <= now + 360
                })
                && f.inherited_firms <= u32::from(SIZE)
                && (0..=112).contains(&f.inherited_loan)
                && (0..=60).contains(&f.inherited_bills)
                && f.background.is_none_or(|(tier, _)| tier < 4)
                && f.last_birth.is_none_or(|d| d <= now)
                && f.since <= now
                && live(f.head)
                && f.partner
                    .is_none_or(|(i, d)| i != f.head && live(i) && d <= now && !f.kin(f.head, i))
                && f.parents.iter().all(|(&i, &[a, b])| {
                    known(i) && known(a) && known(b) && a != b && a < i && b < i && {
                        let r = &w.economy.residents;
                        match (r.get(&i), r.get(&a), r.get(&b)) {
                            (Some(c), Some(x), Some(y)) => c.ancestry == (x.ancestry | y.ancestry),
                            _ => true,
                        }
                    }
                })
                && f.inheritance
                    .is_none_or(|(i, d, n)| known(i) && d <= now && n >= 0)
        })
    }
    pub fn home_partners(&self, home: Id) -> Option<[u64; 2]> {
        let family = self.world.society.population.families.get(&home)?;
        Some([family.head, family.partner?.0])
    }

    // Living Street opens on an established family. This never runs in free
    // play, where the population clock owns weddings, births and inheritance.
    pub(super) fn opening_family(&mut self, home: Id, members: &[u64]) {
        let &[a, b, ref rest @ ..] = members else {
            return;
        };
        let w = &mut self.world;
        let parents = [a, b];
        let p = &mut w.society.population;
        let f = p.families.entry(home).or_default();
        f.head = a;
        f.founder = a;
        f.partner = Some((b, 0));
        p.ages.insert(a, 38 * YEAR);
        p.ages.insert(b, 37 * YEAR);
        let roots = w.economy.residents[&a].ancestry | w.economy.residents[&b].ancestry;
        for &child in rest {
            if p.ages.get(&child).is_some_and(|age| *age < 16 * YEAR) {
                w.economy.residents.get_mut(&child).unwrap().ancestry = roots;
                f.parents.insert(child, parents);
            }
        }
    }
    pub(in crate::meadow) fn live_children(&self, parent: u64) -> Vec<u64> {
        // Records of deceased children and out-of-date household references
        // stay archived. Only report a living child at the matching address.
        let mut children = Vec::new();
        for (&home, family) in &self.world.society.population.families {
            for (&child, pair) in &family.parents {
                if pair.contains(&parent)
                    && self
                        .world
                        .economy
                        .residents
                        .get(&child)
                        .is_some_and(|r| r.home == home)
                {
                    children.push(child);
                }
            }
        }
        children.sort_unstable();
        children
    }
    pub(in crate::meadow) fn close_kin(
        &self,
        home: Id,
        id: u64,
    ) -> (Option<u64>, Option<[u64; 2]>, usize) {
        let Some(f) = self.world.society.population.families.get(&home) else {
            return (None, None, 0);
        };
        let spouse = f.partner.and_then(|(partner, _)| {
            if id == f.head {
                Some(partner)
            } else if id == partner {
                Some(f.head)
            } else {
                None
            }
        });
        (
            spouse,
            f.parents.get(&id).copied(),
            f.parents.values().filter(|pair| pair.contains(&id)).count(),
        )
    }
    pub(in crate::meadow) fn dynasty(&self, home: Id) -> Option<(u64, u64, u32, u32)> {
        let family = self.world.society.population.families.get(&home)?;
        Some((
            if family.founder == 0 {
                family.head
            } else {
                family.founder
            },
            family.head,
            family.generation,
            family.inherited_firms,
        ))
    }
    pub fn family_lines(&self, selected: Option<Id>) -> Vec<String> {
        let p = &self.world.society.population;
        let mut lines = vec![
            format!("Marriages {}   Transfers {}", p.weddings, p.successions),
            "Shared home and savings".into(),
        ];
        let Some((&h, f)) = selected
            .and_then(|h| p.families.get_key_value(&self.root(h)))
            .or_else(|| p.families.iter().next())
        else {
            lines.push("Awaiting live midnight".into());
            return lines;
        };
        lines.push(format!("Head   {}", self.resident_name(f.head)));
        lines.push(f.partner.map_or("No current spouse".into(), |(i, d)| {
            format!("Spouse {}   Day {d}", self.resident_name(i))
        }));
        if let Some((i, d, n)) = f.inheritance {
            lines.push(format!("Succeeded {} on day {d}", self.resident_name(i)));
            lines.push(format!("Inherited account {n} crowns"));
            if let Some(s) = &f.settlement {
                lines.push(format!(
                    "{} branches: {} cr, {} firms",
                    s.branches, s.paid, s.firms
                ));
                if s.dispute_until > (self.world.ticks + 240) / 720 {
                    lines.push(format!("Dispute until day {}", s.dispute_until));
                }
            }
            if f.inherited_loan > 0 {
                lines.push(format!(
                    "Loan at succession {} cr / now {} cr",
                    f.inherited_loan,
                    self.world.banking.household_debt(h)
                ));
            }
            if f.inherited_bills > 0 {
                lines.push(format!("Inherited bills {} crowns", f.inherited_bills));
            }
        }
        for event in f.successions.iter().rev() {
            lines.push(format!(
                "Map {} day {} / #{} to #{}",
                event.district, event.day, event.former, event.successor
            ));
            lines.push(format!(
                "{} firms / {} crowns owed",
                event.firms, event.obligations
            ));
        }
        if !f.history.is_empty() {
            lines.push(format!(
                "Recovery history / generation {}",
                u64::from(f.generation) + 1
            ));
            for r in f.history.iter().rev() {
                let place = if r.away { "Abroad" } else { "Local" };
                let state = match r.result {
                    Result90::Stable => "stable",
                    Result90::Struggling => "unsettled",
                    Result90::Interrupted => "moved again",
                    Result90::Pending => "in review",
                };
                lines.push(format!(
                    "G{} {place} {}d {}crowns {state}",
                    u64::from(r.generation) + 1,
                    r.waiting,
                    r.bills
                ));
            }
        }
        if let Some((&id, m)) = p
            .memorials
            .iter()
            .filter(|(_, m)| m.home == h)
            .max_by_key(|(_, m)| m.day)
        {
            let rite = match m.ancestry {
                1 => "Bell vigil",
                2 => "Rune stone",
                4 => "Memory tree",
                8 => "Chime vigil",
                16 => "Orchard wreath",
                32 => "Ember lantern",
                64 => "Stone circle",
                128 => "Memory ribbon",
                _ => "Shared vigil",
            };
            // Memorials retain ancestry and ID but not the journal's
            // inherited family key. Recover the given name only.
            let name = crate::meadow::journals::given_name(id, m.ancestry);
            lines.push(format!("{rite}   {name} #{id}   Day {}", m.day));
            let job = m
                .post
                .map_or_else(|| "No post".into(), |j| format!("Post {j}"));
            lines.push(format!("Old age   {}y   {job}", m.age / YEAR));
        }
        for (id, [a, b]) in f.parents.iter().rev().take(7) {
            lines.push(format!("Child   {}", self.resident_name(*id)));
            for parent in [a, b] {
                lines.push(format!("Parent   {}", self.resident_name(*parent)));
            }
            if let Some(r) = self.world.economy.residents.get(id) {
                lines.push(format!("Roots   {}", r.heritage()));
            }
        }
        lines.push("Adult child inherits first".into());
        lines
    }
}
#[cfg(test)]
fn family_with_child() -> (City, Id, u64) {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let home = tile(46, 8).unwrap();
    for (k, x, z, u, v) in [
        (Road, 39, 7, 52, 7),
        (Homes, 46, 8, 46, 10),
        (Farms, 39, 3, 42, 6),
        (Commerce, 43, 5, 44, 6),
    ] {
        c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
    }
    let due = (32..32 + u64::from(YEAR))
        .find(|d| (d + u64::from(home) * 17).is_multiple_of(u64::from(YEAR)))
        .unwrap();
    while c.day() <= due {
        c.step();
    }
    let p = &mut c.world.society.population;
    let f = &p.families[&home];
    let child = *f.parents.keys().next().unwrap();
    assert_eq!(f.parents[&child], [1, 2]);
    assert!(c.family_links(1).contains(&("Child", child)));
    (c, home, child)
}
#[test]
fn independent_estate_lodge() -> Result<(), String> {
    let (mut c, home, child) = family_with_child();
    c.finance_action(finance::Action::Markets)?;
    c.finance_action(finance::Action::Hiring)?;
    c.world.society.population.ages.insert(child, 25 * YEAR);
    let n = c.family(home).0;
    c.edit(home + 1, home + 4 + 4 * SIDE, Homes);
    c.edit(home + 3 * SIDE, home + 4 * SIDE, Homes);
    let p = Plot {
        front: home - SIDE,
        width: 5,
        depth: 5,
        reverse: false,
    };
    c.claim(home, p);
    c.world
        .society
        .grown_family(home, n - c.world.society.arrival(home));
    let e = &mut c.world.economy;
    *e.stock.get_mut(&home).unwrap() += n;
    e.starter += u64::from(n);
    e.residents.get_mut(&child).unwrap().job = Some(tile(39, 3).unwrap());
    let f = &mut c.world.finance;
    let a = f.households.get_mut(&home).unwrap();
    f.outside += a.cash - 30000;
    a.cash = 30000;
    assert!(c.open_lodge(home));
    assert_eq!(c.property(home).len(), 20);
    assert_eq!(c.property(home + 4).len(), 5);
    assert_eq!(c.world.economy.residents[&child].home, home + 4);
    for _ in 0..720 {
        c.step();
    }
    assert!(c.world.finance.households.contains_key(&(home + 4)));
    assert!(c.world.economy.conserved());
    for id in [home, home + 4] {
        assert_eq!(
            c.family(id).0 as usize,
            c.world
                .economy
                .residents
                .values()
                .filter(|r| r.home == id)
                .count()
        );
    }
    c.restore(&c.encode()?)?;
    // Follow the independent child through the next live succession.
    c.start_residential_growth();
    let firms: Vec<_> = c.world.finance.firms.keys().copied().take(2).collect();
    assert_eq!(firms.len(), 2);
    for &firm in &firms {
        c.world.banking.grant_test_firm(home, firm);
    }
    c.world.society.population.ages.insert(1, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    let settlement = c.world.society.population.families[&home]
        .settlement
        .as_ref()
        .unwrap();
    assert_eq!(settlement.branches, 1);
    assert!(settlement.paid > 0);
    assert_eq!(c.world.banking.portfolio(home + 4).next(), Some(firms[1]));
    c.restore(&c.encode()?)?;
    Ok(())
}
#[test]
fn first_lease_requires_savings_and_moves_existing_resident() -> Result<(), String> {
    let (mut c, home, child) = family_with_child();
    c.finance_action(finance::Action::Markets)?;
    c.finance_action(finance::Action::Hiring)?;
    c.world.society.population.ages.insert(child, 25 * YEAR);
    let dest = home + 3;
    c.edit(dest, dest + 2 * SIDE, Homes);
    let plot = Plot {
        front: dest - SIDE,
        width: 1,
        depth: 3,
        reverse: false,
    };
    c.claim(dest, plot);
    c.world.lots.get_mut(&dest).unwrap().progress = 6;
    let n = c.family(home).0;
    let e = &mut c.world.economy;
    let current = e.stock[&home];
    e.stock.insert(home, current + n);
    e.starter += u64::from(n);
    let r = e.residents.get_mut(&child).unwrap();
    r.job = Some(tile(39, 3).unwrap());
    let old = e.residents.len();
    let mut poor = c.clone();
    for (town, cash) in [(&mut poor, 20), (&mut c, 3000)] {
        let f = &mut town.world.finance;
        let a = f.households.get_mut(&home).unwrap();
        f.outside += a.cash - cash;
        a.cash = cash;
        assert_eq!(town.lease_demand().is_empty(), cash == 20);
        town.rebuild();
    }
    assert_eq!(poor.independent_homes(), 0);
    assert_eq!(c.independent_homes(), 1);
    assert_eq!(
        c.world.finance.households[&home].cash,
        3000 - 3000 / i64::from(n) - 36
    );
    assert_eq!(c.world.economy.residents.len(), old);
    assert_eq!(c.world.economy.residents[&child].home, dest);
    assert_eq!(c.world.society.parents_of(dest, child), Some([1, 2]));
    assert!(c.estate_branches(home).contains(&dest));
    assert!(c.estate_branches(dest).contains(&home));
    assert_eq!(c.family(home).0, n - 1);
    assert_eq!(
        c.world.society.family_background(dest),
        c.world.wealth.background(home)
    );
    assert!(c.world.economy.conserved() && c.valid_finance());
    assert!(c.valid_journals());
    assert!(c.valid_society());
    assert!(c.validate_economy());
    c.restore(&c.encode()?)?;
    assert_eq!(c.independent_homes(), 1);
    Ok(())
}

#[test]
fn enterprise_succession() -> Result<(), String> {
    let (mut c, home, child) = family_with_child();
    c.start_residential_growth();
    let f = &mut c.world.finance;
    let a = f.households.get_mut(&home).unwrap();
    f.outside += a.cash - 20000;
    a.cash = 20000;
    c.housing_day();
    let firm = *c.world.finance.firms.keys().next().unwrap();
    c.world.banking.grant_test_firm(home, firm);
    let p = &mut c.world.society.population;
    p.ages.insert(child, 18 * YEAR - 1);
    p.ages.insert(1, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.dynasty(home), Some((1, child, 1, 1)));
    assert_eq!(c.world.banking.portfolio(home).next(), Some(firm));
    c.restore(&c.encode()?)?;
    assert!(c
        .estate_history(Some(home))
        .iter()
        .any(|s| s.contains("inherited 1")));
    Ok(())
}
#[test]
fn child_inherits_shared_savings() {
    let (mut c, home, child) = family_with_child();
    let p = &mut c.world.society.population;
    c.world
        .finance
        .households
        .get_mut(&home)
        .unwrap()
        .emergency_due = 20;
    let family = p.families.get_mut(&home).unwrap();
    family.resettled(true, 44, 20);
    family.finish(Some(false));
    p.ages.insert(child, 18 * YEAR - 1);
    p.ages.insert(1, 80 * YEAR - 1);
    for _ in 0..720 {
        c.step();
    }
    let f = &c.world.society.population.families[&home];
    assert_eq!(f.head, child);
    let last = f.successions.back().unwrap();
    assert_eq!(
        (last.former, last.successor, last.obligations),
        (1, child, f.inherited_bills + f.inherited_loan)
    );
    let mut branch = Family::default();
    branch.inherit_record(f);
    branch.cross(1, &BTreeMap::new());
    assert_eq!(branch.successions, f.successions);
    assert_eq!(f.generation, 1);
    assert_eq!(f.history[0].result, Result90::Struggling);
    assert!((18..=20).contains(&f.inherited_bills));
    assert_eq!(
        f.inherited_bills,
        c.world.finance.households[&home].emergency_due
    );
    assert_eq!(c.world.lineage.owner(home), Some(child));
    assert_eq!(
        f.inheritance.unwrap().2,
        c.world.finance.households[&home].cash
    );
    assert!(!c.world.finance.unlimited);
    c.restore(&c.encode().unwrap()).unwrap();
}

#[test]
fn mixed_loft_child_keeps_both_roots_when_rehoused() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(90, 25).unwrap();
    let h = a + 3 * PLANE;
    c.edit(a - SIDE - 8, a - SIDE + 7, Road);
    c.edit(a, a + 2 * SIDE, Homes);
    c.edit(a - 5 * SIDE - 7, a - 2 * SIDE - 4, Farms);
    c.edit(a - 3 * SIDE - 3, a - 2 * SIDE - 2, Commerce);
    for _ in 0..30 {
        c.step();
    }
    c.build_layer(h - SIDE, h - SIDE, Build::Stairs)?;
    c.build_layer(h - SIDE, h + 2 * SIDE, Build::Loft)?;
    c.edit(h - SIDE, h - SIDE, Road);
    c.edit(h, h + 2 * SIDE, Homes);
    while c.day() < 36 {
        c.step();
    }
    let f = &c.world.society.population.families[&h];
    let (&child, &[x, y]) = f
        .parents
        .iter()
        .next()
        .unwrap_or_else(|| panic!("no birth {f:?} {:?}", c.population_lines(Some(h))));
    let residents = &c.world.economy.residents;
    assert_ne!(residents[&x].ancestry, residents[&y].ancestry);
    assert_eq!(residents[&child].heritage(), "Human/Dwarf");
    assert!(c.edit(h, h, Erase) > 0);
    let mut restored = c.clone();
    restored.restore(&c.encode()?)?;
    for city in [&mut c, &mut restored] {
        let new = a + 3;
        city.edit(new, new + 2 * SIDE, Homes);
        for _ in 0..60 {
            city.step();
        }
        assert!(city
            .population_lines(Some(new))
            .iter()
            .any(|l| l.contains("Human/Dwarf")));
        assert!(city.valid_finance() && !city.world.finance.unlimited);
        city.restore(&city.encode()?)?;
    }
    assert!(c.world == restored.world);
    Ok(())
}

#[test]
fn integration_family_history_survives_branching() {
    let mut parent = Family::default();
    for i in 0..6 {
        parent.resettled(i % 2 == 1, 31 + i, 12);
        parent.finish(Some(i % 2 == 0));
        let mut child = Family::default();
        child.inherit_record(&parent);
        parent = child;
    }
    let saved = serde_json::to_vec(&parent).unwrap();
    let restored: Family = serde_json::from_slice(&saved).unwrap();
    assert!(restored.valid_history());
    assert_eq!(restored.history.len(), 4);
    assert_eq!(restored.history[0].generation, 2);
    assert_eq!(restored.history[3].generation, 5);
    assert_eq!(restored.generation, 6);
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settlement {
    branches: Id,
    paid: i64,
    firms: Id,
    dispute_until: u64,
}
// Independent children share first. Distant branches qualify only in their absence.
fn claimants(families: &BTreeMap<Id, Family>, home: Id) -> Vec<Id> {
    let f = &families[&home];
    let mut children = vec![];
    let mut kin = vec![];
    for (&id, other) in families {
        if id == home {
            continue;
        }
        if other
            .parents
            .get(&other.head)
            .is_some_and(|p| p.contains(&f.head))
        {
            children.push(id);
        } else if f.founder != 0 && other.founder == f.founder {
            kin.push(id);
        }
    }
    if children.is_empty() && !f.parents.values().any(|p| p.contains(&f.head)) {
        kin
    } else {
        children
    }
}
fn divide(w: &mut World, home: Id, day: u64, heirs: &[Id]) -> Option<Settlement> {
    let accounts = &mut w.finance.households;
    let heirs: Vec<_> = heirs
        .iter()
        .copied()
        .filter(|i| accounts.contains_key(i))
        .collect();
    if heirs.is_empty() {
        return None;
    }
    // The resident branch keeps its home and first firm. Cash buys out
    // off-site interests, leaving a living reserve and unpaid bills intact.
    let a = accounts.get(&home)?;
    // Existing loans stay attached to the house. Reserve the debt before
    // paying remote claimants. No creditor receives an early payment here.
    let available = (a.cash - 300 - a.emergency_due - w.banking.household_debt(home)).max(0);
    // A branch with a full account must not veto its siblings' payments.
    // Leave its unpaid share at the estate and flag the contested balance.
    let share = available / (heirs.len() as i64 + 1);
    let mut paid = 0;
    for id in &heirs {
        let account = accounts.get_mut(id)?;
        let payment = share.min((finance::LIMIT - account.cash).max(0));
        account.cash += payment;
        paid += payment;
    }
    accounts.get_mut(&home)?.cash -= paid;
    let firms: Vec<_> = w.banking.portfolio(home).skip(1).collect();
    for (&firm, &to) in firms.iter().zip(heirs.iter().cycle()) {
        w.banking.bequeath(firm, to);
    }
    Some(Settlement {
        branches: heirs.len() as Id,
        paid,
        firms: firms.len() as Id,
        dispute_until: if paid < share * heirs.len() as i64
            || (share < 60 && firms.len() < heirs.len())
        {
            day + 360
        } else {
            0
        },
    })
}
impl City {
    pub(in crate::meadow) fn estranged(&self, home: Id) -> bool {
        self.world
            .society
            .population
            .families
            .get(&home)
            .and_then(|f| f.settlement.as_ref())
            .is_some_and(|s| s.dispute_until > (self.world.ticks + 240) / 720)
    }
}
#[test]
fn inheritance_reserves_only_the_unpayable_share() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let w = &mut c.world;
    for (h, cash) in [(1, 1200), (2, finance::LIMIT - 10), (3, 0)] {
        w.finance.households.entry(h).or_default().cash = cash;
    }
    assert!(divide(w, 1, 12, &[]).is_none());
    assert_eq!(w.finance.households[&1].cash, 1200);
    let settlement = divide(w, 1, 12, &[2, 3]).unwrap();
    assert_eq!(settlement.paid, 310);
    assert_eq!(settlement.dispute_until, 372);
    assert_eq!(w.finance.households[&1].cash, 890);
    assert_eq!(w.finance.households[&2].cash, finance::LIMIT);
    assert_eq!(w.finance.households[&3].cash, 300);
}
#[test]
fn sibling_buyout_and_distant_claims() {
    let f = Family {
        founder: 1,
        head: 2,
        ..Default::default()
    };
    let cousin = Family {
        founder: 1,
        head: 6,
        ..Default::default()
    };
    let mut families = BTreeMap::from([(1, f), (4, cousin)]);
    assert_eq!(claimants(&families, 1), [4]);
    families.insert(2, Family::independent(4, [2, 3], 0));
    families.insert(3, Family::independent(5, [2, 3], 0));
    let heirs = claimants(&families, 1);
    assert_eq!(heirs, [2, 3]);
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let w = &mut c.world;
    for i in 1..=3 {
        w.finance.households.entry(i).or_default().cash = if i == 1 { 1200 } else { 0 };
        w.banking.grant_test_firm(1, i + 6);
    }
    let s = divide(w, 1, 77, &heirs).unwrap();
    assert_eq!((s.paid, s.firms, s.dispute_until), (600, 2, 0));
    assert_eq!(w.finance.households[&1].cash, 600);
    assert_eq!(w.finance.households[&2].cash, 300);
    assert_eq!(w.banking.portfolio(3).next(), Some(9));
    w.banking.grant_test_note(1);
    w.finance.households.get_mut(&1).unwrap().cash = 502;
    let next = divide(w, 1, 79, &heirs).unwrap();
    assert_eq!(next.paid, 60);
    assert_eq!(w.finance.households[&1].cash, 442);
    assert_eq!(w.banking.household_debt(1), 112);
    w.finance.households.get_mut(&1).unwrap().cash = 301;
    assert_eq!(divide(w, 1, 80, &heirs).unwrap().dispute_until, 440);
}

#[test]
fn extended_stages_agree_with_life_profiles_and_memorials() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.edit(a, a + 8, Road);
    c.edit(a + SIDE, a + SIDE + 1, Homes);
    for _ in 0..490 {
        c.step();
    }
    let id = c.journal_id(None, 0).unwrap();
    let home = c.world.economy.residents[&id].home;
    for roots in 1..=u8::MAX {
        c.world.economy.residents.get_mut(&id).unwrap().ancestry = roots;
        let span = span(roots);
        for (age, stage) in [
            (span.grown - 1, "Child"),
            (span.grown, "Adult"),
            (span.elder - 1, "Adult"),
            (span.elder, "Elder"),
        ] {
            c.world.society.population.ages.insert(id, age);
            assert_eq!(c.resident_stage(id), stage);
            assert!(c.resident_profile(id).unwrap()[0].contains(stage));
        }
    }
    for (ancestry, rite) in [
        (8, "Chime vigil"),
        (16, "Orchard wreath"),
        (32, "Ember lantern"),
        (64, "Stone circle"),
        (128, "Memory ribbon"),
        (136, "Shared vigil"),
    ] {
        c.world.society.population.memorials.insert(
            99,
            Memorial {
                day: 1,
                home,
                age: span(ancestry).end,
                ancestry,
                post: None,
            },
        );
        let name = crate::meadow::journals::given_name(99, ancestry);
        assert!(c
            .family_lines(Some(home))
            .iter()
            .any(|line| line.contains(rite) && line.contains(name)));
    }
}
