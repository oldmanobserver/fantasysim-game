//! Families between addresses wait outside the staffed street population.
use super::*;
#[derive(Default, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Housing {
    waiting: VecDeque<Displaced>,
    rehoused: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    identities: BTreeMap<u64, Passport>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    purses: BTreeMap<Id, i64>,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Displaced {
    #[serde(default)]
    cash: Option<i64>,
    #[serde(default)]
    arriving: bool,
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
        for (home, members) in displaced {
            let cash = p.housing.purses.remove(&home).or_else(|| {
                finance.households.get_mut(&home).map(|a| {
                    let n = std::mem::take(&mut a.cash);
                    finance.outside += n;
                    n
                })
            });
            p.housing.waiting.push_back(Displaced {
                arriving: false,
                cash,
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
        first: u64,
        roots: &mut BTreeMap<u64, u8>,
        training: &mut careers::Careers,
    ) -> bool {
        let p = &mut self.population;
        let matches = |g: &Displaced| g.roots.iter().any(|root| root & rule.mask != 0);
        let index = match rule.mode {
            2 => p.housing.waiting.iter().position(matches),
            1 => Some(p.housing.waiting.iter().position(matches).unwrap_or(0)),
            _ => Some(0),
        };
        let Some(group) = index.and_then(|i| p.housing.waiting.remove(i)) else {
            return false;
        };
        if let Some(n) = group.cash {
            p.housing.purses.insert(home, n);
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
            f.relocate(&map);
            p.families.insert(home, f);
        }
        p.housing.rehoused += 1;
        true
    }
}
impl City {
    pub(in crate::meadow) fn room(&self, h: Id) -> u32 {
        self.world
            .plots
            .get(&h)
            .map_or(0, |p| (1 + u32::from(p.depth) + u32::from(p.width)).min(6))
    }
    pub(in crate::meadow) fn appeal(&self, h: Id) -> u32 {
        let Some(d) = self.district(h).and_then(|id| self.districts.get(&id)) else {
            return 0;
        };
        20 + 5 * self.room(h)
            + [10, 15, 0, 10, 15]
                .into_iter()
                .zip(d.staffed)
                .filter(|(_, n)| *n > 0)
                .map(|(v, _)| v)
                .sum::<u32>()
    }
    pub(super) fn valid_housing(&self) -> bool {
        let e = &self.world.economy;
        let mut seen = std::collections::BTreeSet::new();
        let h = &self.world.society.population.housing;
        if h.identities.iter().any(|(&id, p)| {
            id == 0 || id > e.next_id || p.person == 0 || (p.map == 0) != (p.world == 0)
        }) || h
            .purses
            .iter()
            .any(|(&id, &n)| id >= SIZE || !(0..=1_000_000_000_000_000).contains(&n))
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
                    && g.cash
                        .is_none_or(|n| (0..=1_000_000_000_000_000).contains(&n))
                    && (1..=6).contains(&g.members.len())
                    && g.members.len() == g.roots.len()
                    && g.training.len() == g.members.len()
                    && g.training
                        .iter()
                        .flatten()
                        .all(|r| self.world.careers.valid_study(r))
                    && g.roots.iter().all(|r| (1..=7).contains(r))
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
            format!("Crowded homes   {crowded}"),
            format!("Extra beds needed   {excess}"),
            "Zone homes beside a road".into(),
            "Waiting families move first".into(),
        ];
        if let Some(g) = h.waiting.front() {
            lines.push(format!("First in line from home {}", g.home));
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
    assert!(c.edit(id, id, Erase) > 0);
    assert!(c.world.society.awaiting());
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
    pub(in crate::meadow) fn take_purse(&mut self, home: Id) -> Option<i64> {
        self.population.housing.purses.remove(&home)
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
        (1..=6).contains(&n)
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
            && g.cash
                .is_none_or(|c| (0..=1_000_000_000_000_000).contains(&c))
            && g.roots.iter().all(|r| (1..=7).contains(r))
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
    pub fn waiting_families(&self) -> usize {
        self.population.housing.waiting.len()
    }
    pub(in crate::meadow) fn depart(&mut self, world: u64, map: u64) -> Option<Party> {
        let h = &mut self.population.housing;
        let index = h.waiting.iter().position(|g| !g.arriving)?;
        let group = h.waiting.remove(index)?;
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
        h.waiting.push_back(g);
    }
}
