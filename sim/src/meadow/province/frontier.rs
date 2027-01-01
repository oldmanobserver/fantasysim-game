//! Player-created settlements use the region as their only foreign market.
use super::*;

impl City {
    pub fn found_region(&mut self, size: Extent) {
        self.world.independent = true;
        self.open_province(size);
    }
    pub fn region_independent(&self) -> bool {
        self.world.independent
    }
    /// Stable variation within a region, without changing the save seed.
    pub fn landscape_seed(&self) -> u32 {
        let town = self.district_number();
        if !self.region_independent() || town == self.capital_number() {
            return self.world.seed;
        }
        self.world.seed ^ u32::from(town + 1).wrapping_mul(0x9e3779b9).rotate_left(13)
    }
    pub fn regional_resource(&self, site: u16) -> Option<&'static str> {
        Some(match self.district_terrain(site)? {
            Landform::Ridges => "Ore",
            Landform::Lowlands => "Fish",
            Landform::Vale
                if (self.world.seed
                    ^ u32::from(
                        (site % self.region_size()?.side()) / 2
                            + 40 * ((site / self.region_size()?.side()) / 2),
                    ))
                .count_ones()
                .is_multiple_of(2) =>
            {
                "Timber"
            }
            Landform::Vale => "Grain",
        })
    }
    pub fn town_name(&self, site: u16) -> Option<String> {
        self.regional_city(site)?;
        Some(self.survey(self.settlement_root(site)?)?.name)
    }
    /// One entry per physical road crossing, west to east or north to south.
    pub fn regional_links(&self) -> Vec<(u16, Id, u16, Id)> {
        let Some(p) = &self.province else {
            return vec![];
        };
        let side = p.state.size.side();
        let mut links = Vec::new();
        for &site in p.state.epochs.keys() {
            let Some(a) = self.regional_city(site) else {
                continue;
            };
            for (other, stride, first) in
                [(site + 1, SIDE, SIDE - 1), (site + side, 1, PLANE - SIDE)]
            {
                if stride == SIDE && other.is_multiple_of(side) {
                    continue;
                }
                let Some(b) = self.regional_city(other) else {
                    continue;
                };
                for k in 0..SIDE {
                    let x = k * stride;
                    let y = x + first;
                    if a.world
                        .lots
                        .get(&y)
                        .is_some_and(|l| l.kind.road() && l.built())
                        && b.world
                            .lots
                            .get(&x)
                            .is_some_and(|l| l.kind.road() && l.built())
                    {
                        links.push((site, y, other, x));
                    }
                }
            }
        }
        links
    }
}

#[test]
fn player_settlements_start_alone_and_remain_independent() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 * 8 {
        c.step();
    }
    assert_eq!(c.region_totals().0, 1);
    assert!(c.settlement(true).families.is_empty() && c.settlement(false).families.is_empty());
    assert!(c
        .reaches()
        .iter()
        .all(|r| r.population == 0 && r.towns == 0));
    assert!(c.regional_links().is_empty());
    c.enter_district(2)?;
    assert!(c.world.lots.is_empty() && c.region_independent());
    let data = c.encode()?;
    let mut copy = City::new_game(46, c.capacity);
    copy.restore(&data)?;
    assert!(copy.region_independent());
    assert!(copy
        .regional_city(copy.capital_number())
        .unwrap()
        .region_independent());
    Ok(())
}

/// A settlement can grow across the atlas without invalidating local tile ids.
/// Ward accounts are local. Totals roll up across the settlement.
impl State {
    pub(super) fn root(&self, site: u16) -> u16 {
        self.wards.get(&site).copied().unwrap_or(site)
    }
    fn adjacent(&self, a: u16, b: u16) -> bool {
        let n = self.size.side();
        (a % n).abs_diff(b % n) + (a / n).abs_diff(b / n) == 1
    }
    pub(super) fn valid_wards(&self) -> bool {
        let mut reached = std::collections::BTreeSet::new();
        let mut queue = Vec::new();
        for (&member, &root) in &self.wards {
            if !self.epochs.contains_key(&member)
                || !self.epochs.contains_key(&root)
                || self.wards.contains_key(&root)
            {
                return false;
            }
            if reached.insert(root) {
                queue.push(root);
            }
        }
        let roots = queue.len();
        let n = self.size.side();
        while let Some(i) = queue.pop() {
            for next in [i.wrapping_sub(n), i + n, i.wrapping_sub(1), i + 1] {
                if next < n * n
                    && self.adjacent(i, next)
                    && self.wards.get(&next) == Some(&self.root(i))
                    && reached.insert(next)
                {
                    queue.push(next);
                }
            }
        }
        reached.len() == roots + self.wards.len()
    }
}
impl City {
    pub fn settlement_root(&self, site: u16) -> Option<u16> {
        self.regional_city(site)?;
        Some(self.province.as_ref()?.state.root(site))
    }
    pub fn can_extend(&self, site: u16) -> bool {
        let Some(p) = &self.province else {
            return false;
        };
        let s = &p.state;
        self.world.independent
            && site < s.size.side().pow(2)
            && !s.epochs.contains_key(&site)
            && s.epochs
                .keys()
                .any(|&i| s.adjacent(i, site) && s.root(i) == s.root(s.active))
    }
    pub fn extend_town(&mut self, site: u16) -> Result<(), String> {
        if !self.can_extend(site) {
            return Err("Select unclaimed land adjoining your town".into());
        }
        let root = self.settlement_root(self.district_number()).unwrap();
        self.enter_district(site)?;
        self.province
            .as_mut()
            .unwrap()
            .state
            .wards
            .insert(site, root);
        Ok(())
    }
    pub fn settlement_totals(&self, site: u16) -> Option<(usize, u64, i64)> {
        let root = self.settlement_root(site)?;
        let s = &self.province.as_ref()?.state;
        let mut result = (0usize, 0u64, 0i64);
        for &i in s.epochs.keys().filter(|&&i| s.root(i) == root) {
            let c = self.regional_city(i)?;
            result.0 += 1;
            result.1 += u64::from(c.total.people);
            result.2 = result.2.saturating_add(c.world.finance.cash);
        }
        Some(result)
    }
}
#[test]
fn adjacent_wards_grow_across_boundaries() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let capital = c.district_number();
    assert!(c.extend_town(0).is_err());
    c.extend_town(capital + 1)?;
    c.extend_town(capital + 2)?;
    assert!(!c.can_extend(capital + 3)); // wrap at east edge
    assert!(!c.can_extend(capital + 1)); // occupied
    assert_eq!(c.town_name(capital), c.town_name(capital + 2));
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..800 {
        c.step();
    }
    c.enter_district(0)?;
    assert_eq!(c.settlement_totals(0).unwrap().0, 1);
    let data = c.encode()?;
    c.restore(&data)?;
    let (wards, people, _) = c.settlement_totals(capital).unwrap();
    assert_eq!((wards, people), (3, c.region_totals().1));
    assert!(people > 0);
    c.province
        .as_mut()
        .unwrap()
        .state
        .wards
        .remove(&(capital + 1));
    assert!(c.restore(&c.encode()?).is_err());
    Ok(())
}

#[test]
fn survey_persists_across_foundings() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Kingdom);
    let survey = |city: &City| {
        (0..400)
            .map(|i| (city.survey(i).unwrap(), city.regional_resource(i).unwrap()))
            .collect::<Vec<_>>()
    };
    let before = survey(&c);
    for kind in ["Ore", "Timber", "Fish", "Grain"] {
        let i = before
            .iter()
            .position(|(_, resource)| *resource == kind)
            .unwrap() as u16;
        c.enter_district(i)?;
        let seed = c.landscape_seed();
        c.enter_district(c.capital_number())?;
        c.restore(&c.encode()?)?;
        c.enter_district(i)?;
        assert_eq!(seed, c.landscape_seed());
        assert_eq!(survey(&c), before);
    }
    assert_eq!(c.regional_resource(400), None);
    Ok(())
}

pub(super) fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 22
        && name.bytes().any(|b| b.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b" -'".contains(&b))
}
impl City {
    pub fn rename_settlement(&mut self, site: u16, name: &str) -> bool {
        let name = name.trim();
        let Some(root) = self.settlement_root(site) else {
            return false;
        };
        if !self.region_independent() || !valid_name(name) {
            return false;
        }
        self.province
            .as_mut()
            .unwrap()
            .state
            .names
            .insert(root, name.to_string());
        true
    }
}
#[test]
fn ward_names_follow_their_town_and_clock() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    c.extend_town(13)?;
    assert!(c.rename_settlement(13, "Brook's Bend"));
    for _ in 0..734 {
        c.step();
    }
    assert!(!c.rename_settlement(12, "    "));
    assert!(!c.rename_settlement(0, "Unfounded"));
    c.enter_district(0)?;
    assert!(c.rename_settlement(0, "North Mill"));
    assert_eq!(c.region_tick(), 734);
    c.restore(&c.encode()?)?;
    c.enter_district(12)?;
    assert_eq!(c.region_tick(), 734);
    assert_eq!(c.town_name(12).as_deref(), Some("Brook's Bend"));
    assert_eq!(c.town_name(0).as_deref(), Some("North Mill"));
    Ok(())
}

impl City {
    /// Incoming border roads and whether this side already meets them.
    /// Derived from saved lots so demolition and undo cannot leave stale links.
    pub fn border_roads(&self, site: u16) -> Vec<(u16, Id, bool)> {
        let Some(size) = self.region_size() else {
            return vec![];
        };
        let n = size.side();
        if site >= n * n {
            return vec![];
        }
        let mut roads = Vec::new();
        let built = |c: &City, i: Id| {
            c.world
                .lots
                .get(&i)
                .is_some_and(|l| l.kind.road() && l.built())
        };
        for (other, local, far, stride) in [
            (site.wrapping_sub(n), 0, PLANE - SIDE, 1),
            (site + n, PLANE - SIDE, 0, 1),
            (site.wrapping_sub(1), 0, SIDE - 1, SIDE),
            (site + 1, SIDE - 1, 0, SIDE),
        ] {
            if stride == SIDE && site / n != other / n {
                continue;
            }
            let Some(town) = self.regional_city(other) else {
                continue;
            };
            for offset in 0..SIDE {
                if built(town, far + offset * stride) {
                    let i = local + offset * stride;
                    roads.push((
                        other,
                        i,
                        self.regional_city(site).is_some_and(|c| built(c, i)),
                    ));
                }
            }
        }
        roads
    }
}
#[test]
fn paired_roads_persist_disconnect_and_reconnect() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let edge = SIDE * 41 - 1;
    let paired = SIDE * 40;
    assert_eq!(c.edit(edge, edge, Road), 1);
    assert_eq!(c.border_roads(13), vec![(12, paired, false)]);
    c.enter_district(13)?;
    c.edit(paired + SIDE, paired + SIDE, Road);
    assert!(c.regional_links().is_empty());
    c.edit(paired, paired, Road);
    let links = vec![(12, edge, 13, paired)];
    assert_eq!(c.regional_links(), links);
    c.restore(&c.encode()?)?;
    assert_eq!(c.regional_links(), links);
    c.edit(paired, paired, Erase);
    assert!(c.regional_links().is_empty());
    c.edit(paired, paired, Road);
    assert_eq!(c.regional_links(), links);
    c.enter_district(14)?;
    c.edit(edge, edge, Road);
    c.enter_district(15)?;
    c.edit(paired, paired, Road);
    assert!(c.border_roads(15).is_empty());
    assert_eq!(c.regional_links(), links);
    Ok(())
}
