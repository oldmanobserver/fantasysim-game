use super::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Policy {
    Find,
    Next,
    NewSite,
    Delegate,
    Tax,
    Grant,
    Freedom,
    Charter,
    Survey,
    Outpost,
    Claim,
    Release,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Site {
    pub anchor: Id,
    pub owner: Option<u64>,
    pub claimed: Option<u64>,
    #[serde(default)]
    pub survey: u16,
    #[serde(default)]
    pub outpost: Option<u64>,
    #[serde(default)]
    pub supplied: bool,
    #[serde(default)]
    pub charter: bool,
    #[serde(default)]
    pub zoned: Option<u64>,
    #[serde(default)]
    pub founded: Option<u64>,
    #[serde(default)]
    pub founders: Vec<society::Passport>,
    #[serde(default)]
    pub reason: String,
}
impl Site {
    pub(super) fn overlaps(&self, other: &Self) -> bool {
        (self.anchor % SIDE).abs_diff(other.anchor % SIDE) < 15
            && (self.anchor / SIDE).abs_diff(other.anchor / SIDE) < 5
    }
    pub(super) fn valid(&self, map: u64, tick: u64) -> bool {
        (!self.charter || self.outpost.is_some())
            && self.founders.len() <= 450
            && self.reason.len() < 160
            && self
                .zoned
                .is_none_or(|z| self.outpost.is_some_and(|o| o <= z && z <= tick))
            && self.founded.is_none_or(|d| {
                self.zoned.is_some_and(|z| z <= d && d <= tick) && !self.founders.is_empty()
            })
            && self.survey <= 181
            && self
                .outpost
                .is_none_or(|d| self.claimed.is_some_and(|v| v <= d && d <= tick))
            && self.anchor < PLANE
            && self.anchor % SIDE <= SIDE - 15
            && self.anchor / SIDE <= SIDE - 5
            && match (self.owner, self.claimed) {
                (Some(id), Some(at)) => id == map && at <= tick,
                (None, None) => true,
                _ => false,
            }
    }
    pub fn contains(&self, i: Id) -> bool {
        i < PLANE
            && (self.anchor % SIDE..self.anchor % SIDE + 15).contains(&(i % SIDE))
            && (self.anchor / SIDE..self.anchor / SIDE + 5).contains(&(i / SIDE))
    }
    pub fn status(&self) -> &'static str {
        if self.founded.is_some() {
            return "Village";
        }
        if self.zoned.is_some() {
            return "Building";
        }
        if self.outpost.is_some() {
            return if self.supplied {
                "Outpost"
            } else {
                "Outpost cut off"
            };
        }
        if self.owner.is_none() && self.survey == 181 {
            return "Surveyed";
        }
        if self.owner.is_some() {
            "Claimed"
        } else {
            "Unclaimed"
        }
    }
    pub fn access(&self, c: &City) -> bool {
        [self.anchor, self.anchor + 14]
            .into_iter()
            .flat_map(adjacent)
            .any(|i| {
                !self.contains(i)
                    && c.world.lots.get(&i).is_some_and(|l| l.kind.road())
                    && c.cart_open(i)
            })
    }
    fn advance(&mut self, c: &mut City, t: u64) {
        if (1..181).contains(&self.survey) && self.access(c) && c.total.people > 0 {
            self.survey += 1;
        }
        if let Some(at) = self.outpost {
            if (t - at).is_multiple_of(DAY) {
                self.supplied = if self.founded.is_some() {
                    c.council_day(self)
                } else {
                    self.access(c) && c.finance_charge(2)
                };
            }
        }
    }
    pub fn population(&self, c: &City) -> usize {
        c.world
            .economy
            .residents
            .values()
            .filter(|r| self.contains(r.home))
            .count()
    }
    fn develop(&mut self, c: &mut City, t: u64, world: u64, map: u64) -> Result<(), &'static str> {
        if !self.charter || self.founded.is_some() {
            return Ok(());
        }
        if self.zoned.is_some() {
            let people = c
                .world
                .economy
                .residents
                .iter()
                .filter(|(_, r)| self.contains(r.home))
                .map(|(&id, _)| c.world.society.passport(world, map, id))
                .collect::<Vec<_>>();
            if people.is_empty() {
                return Err("Waiting for the first occupied home");
            }
            self.founders = people;
            self.founded = Some(t);
            c.world
                .finance
                .councils
                .push(Council::new(self.anchor, c.world.finance.tax));
            self.reason.clear();
            return Ok(());
        }
        if !self.supplied || !self.access(c) {
            return Err("Restore access and daily supply");
        }
        if c.total.people < 18 && !c.short_on_housing() {
            return Err("Needs housing pressure or 18 residents");
        }
        if !self.clear(c) {
            return Err("Survey land is occupied");
        }
        // Publish only a complete, paid layout. Ordinary construction still
        // decides when each property opens and which households move in.
        let mut candidate = c.clone();
        candidate.undo.clear();
        candidate.redo.clear();
        let a = self.anchor;
        for (x, z, u, v, kind) in [
            (0, 0, 14, 0, Road),
            (0, 1, 6, 2, Homes),
            (7, 1, 10, 4, Farms),
            (11, 1, 12, 2, Commerce),
            (13, 1, 14, 2, Industry),
        ] {
            let start = a + x + z * SIDE;
            let end = a + u + v * SIDE;
            if candidate.edit(start, end, kind) != area(start, end, kind).len() {
                return Err("Check zoning or funds for the road");
            }
            candidate.undo.clear();
        }
        *c = candidate;
        self.zoned = Some(t);
        self.reason = "Building the first homes".into();
        Ok(())
    }
    fn clear(&self, c: &City) -> bool {
        (0..5).all(|z| {
            (0..15).all(|x| {
                let i = self.anchor + x + z * SIDE;
                !c.world.lots.contains_key(&i)
                    && !river_tile(i)
                    && c.can_zone(i, if z == 0 { Road } else { Homes })
                    && c.permits_vertical(i, ZoneRule::default())
            })
        })
    }
}
impl Realm {
    pub(super) fn frontier_tick(&mut self, live: &mut City) {
        for (m, slot) in self.book.members.iter_mut().zip(&mut self.towns) {
            for site in &mut m.frontier.sites {
                let c = slot.as_mut().unwrap_or(live);
                site.advance(c, self.book.tick);
                if self.book.tick.is_multiple_of(60) && site.charter && site.founded.is_none() {
                    if let Err(reason) = site.develop(c, self.book.tick, self.book.world_id, m.id) {
                        site.reason = reason.into();
                    }
                }
            }
        }
    }
    pub fn policy(&mut self, c: &mut City, action: Policy) -> Result<(), String> {
        let m = &mut self.book.members[self.book.active];
        let f = &mut m.frontier;
        if action == Policy::Next {
            if f.sites.is_empty() {
                return Err("Find land first".into());
            }
            f.selected = (f.selected + 1) % f.sites.len();
            return Ok(());
        }
        if matches!(action, Policy::Find | Policy::NewSite) {
            let new = action == Policy::NewSite || f.sites.is_empty();
            if !new && f.site().is_some_and(|s| s.owner.is_some()) {
                return Err("Release your existing claim first".into());
            }
            let previous = f.site().map(|s| s.anchor);
            let mut options = Vec::new();
            for (&i, l) in &c.world.lots {
                if i >= PLANE || !l.kind.road() || !c.cart_open(i) {
                    continue;
                }
                let x = i32::from(i % SIDE);
                let z = i32::from(i / SIDE);
                for (u, v) in [(x + 1, z), (x - 15, z), (x, z + 1), (x - 14, z + 1)] {
                    if u < 0 || v < 0 || u + 15 > i32::from(SIDE) || v + 5 > i32::from(SIDE) {
                        continue;
                    }
                    let site = Site {
                        anchor: tile(u, v).unwrap(),
                        owner: None,
                        claimed: None,
                        survey: 0,
                        outpost: None,
                        supplied: false,
                        charter: false,
                        zoned: None,
                        founded: None,
                        founders: vec![],
                        reason: String::new(),
                    };
                    if site.clear(c) && !f.sites.iter().any(|s| s.overlaps(&site)) {
                        options.push(site);
                    }
                }
            }
            options.sort_by_key(|s| s.anchor);
            let next = options
                .iter()
                .find(|s| Some(s.anchor) > previous)
                .or_else(|| options.first())
                .ok_or("Extend a surface road into clear land")?;
            if new {
                f.selected = f.sites.len();
                f.sites.push(next.clone());
            } else {
                f.sites[f.selected] = next.clone();
            }
            return Ok(());
        }
        let site = f.sites.get_mut(f.selected).ok_or("Find clear land first")?;
        match action {
            Policy::Delegate | Policy::Grant | Policy::Tax | Policy::Freedom => {
                return c.govern(site, self.book.tick, action)
            }
            Policy::Charter => {
                if site.outpost.is_none() || site.zoned.is_some() {
                    return Err("Needs an undeveloped outpost".into());
                }
                site.charter = !site.charter;
                site.reason = if site.charter {
                    "Review every 60 ticks".into()
                } else {
                    String::new()
                };
            }
            Policy::Survey => {
                if site.survey != 0 || !site.clear(c) || !site.access(c) || c.total.people == 0 {
                    return Err("Survey needs residents and clear roadside land".into());
                }
                site.survey = 1;
            }
            Policy::Outpost => {
                if site.owner != Some(m.id)
                    || site.outpost.is_some()
                    || !site.clear(c)
                    || !site.access(c)
                {
                    return Err("Check claim, road and vacant land".into());
                }
                if !c.finance_charge(180) {
                    return Err("Outpost needs 180 crowns".into());
                }
                site.outpost = Some(self.book.tick);
                site.supplied = true;
            }
            Policy::Claim => {
                if site.survey != 181 || !site.access(c) {
                    return Err("Complete the survey and restore access first".into());
                }
                if site.owner.is_some() || !site.clear(c) {
                    return Err("Claim unavailable. Check land use.".into());
                }
                if !c.finance_charge(120) {
                    return Err("Claim needs 120 crowns".into());
                }
                site.owner = Some(m.id);
                site.claimed = Some(self.book.tick);
            }
            Policy::Release => {
                if site.zoned.is_some() {
                    return Err("Cannot abandon an established settlement".into());
                }
                f.sites.remove(f.selected);
                f.selected = f.selected.min(f.sites.len().saturating_sub(1));
            }
            Policy::Find | Policy::NewSite | Policy::Next => unreachable!(),
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Realm, City) {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a).unwrap();
        for _ in 0..64 {
            c.step();
        }
        let mut w = Realm::create(91);
        w.add(c, None).unwrap();
        w.activate(0).unwrap()
    }
    #[test]
    fn frontier_multiple() -> Result<(), String> {
        let (mut w, mut c) = setup();
        establish(&mut w, &mut c)?;
        w.policy(&mut c, Policy::Grant)?;
        c.edit(tile(70, 70).unwrap(), tile(75, 70).unwrap(), Road);
        w.policy(&mut c, Policy::NewSite)?;
        for action in [
            Policy::Survey,
            Policy::Claim,
            Policy::Outpost,
            Policy::Charter,
        ] {
            w.policy(&mut c, action)?;
            for _ in 0..240 {
                w.step(&mut c);
            }
        }
        assert_eq!(c.world.finance.councils.len(), 2);
        let before = c.world.finance.councils[0].cash;
        w.policy(&mut c, Policy::Grant)?;
        assert_eq!(c.world.finance.councils[0].cash, before);
        w.policy(&mut c, Policy::Next)?;
        let (w, c) = w.stage(&c)?.activate(0)?;
        assert_eq!(w.book.members[0].frontier.selected, 0);
        assert_eq!(c.world.finance.councils.len(), 2);
        Ok(())
    }
    #[test]
    fn frontier_government() -> Result<(), String> {
        let (mut w, mut c) = setup();
        establish(&mut w, &mut c)?;
        assert!(w.policy(&mut c, Policy::Freedom).is_err());
        w.policy(&mut c, Policy::Tax)?;
        let before = c.world.finance.cash;
        w.policy(&mut c, Policy::Grant)?;
        assert_eq!(c.world.finance.cash, before - 50);
        w.policy(&mut c, Policy::Delegate)?;
        assert!(w.policy(&mut c, Policy::Tax).is_err());
        w.policy(&mut c, Policy::Delegate)?;
        w.policy(&mut c, Policy::Delegate)?;
        w.policy(&mut c, Policy::Freedom)?;
        assert!(w.policy(&mut c, Policy::Delegate).is_err());
        assert!(w.policy(&mut c, Policy::Grant).is_err());
        for _ in 0..DAY * 2 {
            w.step(&mut c);
        }
        let gov = c.world.finance.councils.first().unwrap();
        assert!(gov.independent.is_some() && gov.governor.is_some());
        assert!(c.valid_finance());
        let (_, mut restored) = w.stage(&c)?.activate(0)?;
        assert_eq!(restored.world.finance.councils.first(), Some(gov));
        restored.consolidate_village();
        assert!(restored.valid_finance());
        Ok(())
    }
    #[test]
    fn frontier_village() -> Result<(), String> {
        let (mut w, mut c) = setup();
        establish(&mut w, &mut c)?;
        let site = w.book.members[0].frontier.site().unwrap();
        assert!(site.founded.is_some(), "{}", site.reason);
        assert!(site.population(&c) > 0);
        assert!(w.policy(&mut c, Policy::Release).is_err());
        w.stage(&c)?;
        Ok(())
    }
    fn establish(w: &mut Realm, c: &mut City) -> Result<(), String> {
        w.policy(c, Policy::Find)?;
        w.policy(c, Policy::Survey)?;
        for _ in 0..180 {
            w.step(c);
        }
        w.policy(c, Policy::Claim)?;
        w.policy(c, Policy::Outpost)?;
        w.policy(c, Policy::Charter)?;
        for _ in 0..240 {
            w.step(c);
        }
        Ok(())
    }
    #[test]
    fn frontier_claim() -> Result<(), String> {
        let (mut w, mut c) = setup();
        w.policy(&mut c, Policy::Find)?;
        assert!(w.policy(&mut c, Policy::Claim).is_err());
        w.policy(&mut c, Policy::Survey)?;
        for _ in 0..90 {
            w.step(&mut c);
        }
        (w, c) = w.stage(&c)?.activate(0)?;
        for _ in 0..90 {
            w.step(&mut c);
        }
        let cash = c.world.finance.cash;
        w.policy(&mut c, Policy::Claim)?;
        assert!(w.policy(&mut c, Policy::Claim).is_err());
        assert_eq!(cash - c.world.finance.cash, 120);
        let copy = w.stage(&c)?;
        assert_eq!(copy.book.members[0].frontier.site().unwrap().owner, Some(1));
        w.policy(&mut c, Policy::Outpost)?;
        assert!(w.policy(&mut c, Policy::Outpost).is_err());
        assert_eq!(cash - c.world.finance.cash, 300);
        w.stage(&c)?;
        w.policy(&mut c, Policy::Release)?;
        assert!(w.book.members[0].frontier.site().is_none());
        Ok(())
    }
}
