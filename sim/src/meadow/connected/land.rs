use super::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Policy {
    Find,
    Next,
    NewSite,
    Pact,
    Expand,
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
    #[serde(default)]
    pub extra: Vec<Id>,
    #[serde(default)]
    pub expand: bool,
    pub owner: Option<u64>,
    pub claimed: Option<u64>,
    #[serde(default)]
    pub survey: u16,
    #[serde(default)]
    pub outpost: Option<u64>,
    #[serde(default)]
    pub supplied: bool,
    #[serde(default)]
    pub disrupted_until: u64,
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
    pub fn blocks(&self) -> impl Iterator<Item = Id> + '_ {
        std::iter::once(self.anchor).chain(self.extra.iter().copied())
    }
    pub(super) fn contiguous(a: Id, extra: &[Id]) -> bool {
        let (mut lo, mut hi) = (a, a);
        extra.len() <= 2
            && extra.iter().all(|&b| {
                if b / SIDE != a / SIDE || b % SIDE > SIDE - 15 {
                    return false;
                }
                if b + 15 == lo {
                    lo = b;
                    true
                } else if hi + 15 == b {
                    hi = b;
                    true
                } else {
                    false
                }
            })
    }
    pub(super) fn overlaps(&self, other: &Self) -> bool {
        (self.anchor / SIDE).abs_diff(other.anchor / SIDE) < 5
            && self
                .blocks()
                .any(|a| other.blocks().any(|b| (a % SIDE).abs_diff(b % SIDE) < 15))
    }
    pub(super) fn valid(&self, map: u64, tick: u64) -> bool {
        (self.founded.is_some() || (!self.expand && self.extra.is_empty()))
            && (!self.charter || self.outpost.is_some())
            && self.founders.len() <= 450
            && self.reason.len() < 160
            && self
                .zoned
                .is_none_or(|z| self.outpost.is_some_and(|o| o <= z && z <= tick))
            && self.founded.is_none_or(|d| {
                self.zoned.is_some_and(|z| z <= d && d <= tick) && !self.founders.is_empty()
            })
            && self.survey <= 181
            && (self.disrupted_until == 0
                || self.outpost.is_some()
                    && !self.supplied
                    && self.zoned.is_none()
                    && self.founded.is_none()
                    && self.disrupted_until <= tick.saturating_add(7 * DAY))
            && self
                .outpost
                .is_none_or(|d| self.claimed.is_some_and(|v| v <= d && d <= tick))
            && self.anchor < PLANE
            && Site::contiguous(self.anchor, &self.extra)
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
            && std::iter::once(&self.anchor).chain(&self.extra).any(|&a| {
                (a % SIDE..a % SIDE + 15).contains(&(i % SIDE))
                    && (a / SIDE..a / SIDE + 5).contains(&(i / SIDE))
            })
    }
    pub fn status(&self) -> &'static str {
        if self.disrupted_until > 0 {
            return "Contested outpost";
        }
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
        self.blocks()
            .flat_map(|a| [a, a + 14])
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
            if self.disrupted_until > t {
                return;
            }
            let rebuilding = self.disrupted_until != 0;
            self.disrupted_until = 0;
            if rebuilding || (t - at).is_multiple_of(DAY) {
                self.supplied = if self.founded.is_some() {
                    c.council_day(self, t)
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
        self.layout(c, None)?;
        self.zoned = Some(t);
        self.reason = "Building the first homes".into();
        Ok(())
    }
    fn layout(&self, c: &mut City, local: Option<Id>) -> Result<(), &'static str> {
        let mut candidate = c.clone();
        if let Some(anchor) = local {
            let f = &mut candidate.world.finance;
            if f.unlimited {
                return Err("Local growth needs a funded economy");
            }
            f.councils
                .iter_mut()
                .find(|v| v.anchor == anchor)
                .unwrap()
                .cash -= 30;
            f.cash += 30;
        }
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

        Ok(())
    }
    fn grow(&mut self, c: &mut City, others: &[Site]) -> Result<(), &'static str> {
        if self.extra.len() >= 2 {
            return Err("Reached three blocks");
        }
        if !self.supplied || !self.access(c) {
            return Err("Restore road access and supply");
        }
        if self.population(c) < 3 * (1 + self.extra.len()) && !c.short_on_housing() {
            return Err("Waiting for housing demand");
        }
        let i = c
            .world
            .finance
            .councils
            .iter()
            .position(|v| v.anchor == self.anchor)
            .ok_or("No council")?;
        if c.world.finance.councils[i].cash < 44 {
            return Err("Growth needs 30 crowns plus 14 in reserve");
        }
        let lo = self.blocks().min().unwrap();
        let hi = self.blocks().max().unwrap();
        for a in [Some(hi + 15), lo.checked_sub(15)].into_iter().flatten() {
            if a / SIDE != self.anchor / SIDE || a % SIDE > SIDE - 15 {
                continue;
            }
            let mut next = self.clone();
            next.anchor = a;
            next.extra.clear();
            if others.iter().any(|s| s.overlaps(&next)) || !next.clear(c) || !next.access(c) {
                continue;
            }
            next.layout(c, Some(self.anchor))?;
            self.extra.push(a);
            c.world.finance.councils[i].extra.push(a);
            return Ok(());
        }
        Err("No clear adjacent block on the village road")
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
            if self.book.tick.is_multiple_of(DAY) {
                m.frontier.plan.close_day(
                    slot.as_mut().unwrap_or(live),
                    m.government.enabled && m.government.elected.is_some(),
                );
            }
            if m.frontier.auto_homes && self.book.tick % DAY == DAY / 2 {
                m.frontier.review_housing(slot.as_mut().unwrap_or(live));
            }
            if self.book.tick.is_multiple_of(7 * DAY) {
                let c = slot.as_mut().unwrap_or(live);
                if m.frontier.plan.growth {
                    m.frontier.develop_town(c);
                }
                for i in 0..m.frontier.sites.len() {
                    let mut site = m.frontier.sites[i].clone();
                    if site.expand && site.founded.is_some() {
                        site.reason = site
                            .grow(c, &m.frontier.sites)
                            .err()
                            .unwrap_or("Added a block for 30 crowns")
                            .into();
                        m.frontier.sites[i] = site;
                    }
                }
            }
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
                        extra: vec![],
                        expand: false,
                        owner: None,
                        claimed: None,
                        survey: 0,
                        outpost: None,
                        supplied: false,
                        disrupted_until: 0,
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
            Policy::Expand => {
                if !c
                    .world
                    .finance
                    .councils
                    .iter()
                    .any(|v| v.anchor == site.anchor && v.independent.is_none())
                {
                    return Err("Requires a village under your rule".into());
                }
                site.expand = !site.expand;
                site.reason = if site.expand {
                    "Weekly review / Need 44 crowns".into()
                } else {
                    String::new()
                };
            }
            Policy::Pact | Policy::Delegate | Policy::Grant | Policy::Tax | Policy::Freedom => {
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
        two_sites().map(|_| ())
    }
    fn two_sites() -> Result<(Realm, City), String> {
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
        Ok((w, c))
    }
    #[test]
    fn frontier_growth() -> Result<(), String> {
        let (mut w, mut c) = setup();
        establish(&mut w, &mut c)?;
        w.policy(&mut c, Policy::Expand)?;
        w.policy(&mut c, Policy::Grant)?;
        let before = c.world.finance.cash;
        w.book.tick = 7 * DAY;
        w.frontier_tick(&mut c);
        let site = w.book.members[0].frontier.site().unwrap();
        assert_eq!(site.extra.len(), 1, "{}", site.reason);
        assert_eq!(before, c.world.finance.cash);
        assert!(c.valid_finance());
        assert!(c.world.finance.councils[0].contains(site.extra[0]));
        w.stage(&c)?.activate(0)?;
        Ok(())
    }
    #[test]
    fn frontier_politics() -> Result<(), String> {
        let (mut w, mut c) = setup();
        establish(&mut w, &mut c)?;
        for p in [
            Policy::Grant,
            Policy::Delegate,
            Policy::Freedom,
            Policy::Pact,
        ] {
            w.policy(&mut c, p)?;
        }
        let site = &mut w.book.members[0].frontier.sites[0];
        assert_eq!(c.edit(site.anchor, site.anchor, Erase), 0);
        let f = &mut c.world.finance;
        assert!(f.councils[0].pact);
        f.cash += f.councils[0].cash - 12;
        f.councils[0].cash = 12;
        w.book.tick += 30 * DAY;
        assert!(c.council_day(site, w.book.tick));
        assert_eq!(c.world.finance.councils[0].transfer, 2);
        assert_eq!(c.world.finance.councils[0].term, w.book.tick);
        assert!(c.valid_finance());
        w.stage(&c)?.activate(0)?;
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
    fn regional_trial(years: usize, crews: bool, markets: bool) -> Result<(), String> {
        let (mut w, mut live) = two_sites()?;
        for action in [
            Policy::Delegate,
            Policy::Freedom,
            Policy::Pact,
            Policy::Next,
            Policy::Expand,
        ] {
            w.policy(&mut live, action)?;
        }
        let mut a = trade::tests::village();
        let gate = tile(44, 46).unwrap();
        let corner = tile(123, 46).unwrap();
        a.edit(gate, corner, Road);
        a.edit(corner, a.east_exit(), Road);
        a.trade_action(gate, TradeAction::Gate)?;
        let mut b = a.clone();
        let h = b.world.economy.residents.values().next().unwrap().home;
        b.edit(h, h, Erase);
        // Displace a second household after the initial relief cycle.
        w.add(a, None)?;
        w.add(b, None)?;
        let k = Key {
            from: 2,
            to: 3,
            cargo: Cargo::Grain,
        };
        for i in [1, 2] {
            (w, live) = w.stage(&live)?.activate(i)?;
            w.book.adjust(k, 0, 10)?;
            w.book.members[i].frontier.migration = true;
            w.book.members[i].frontier.voluntary = true;
            w.book.members[i].frontier.auto_homes = true;
            w.book.adjust(k, 5, 0)?;
        }
        if markets {
            w.book.adjust(k, 1, 3)?;
            for c in w
                .towns
                .iter_mut()
                .flatten()
                .chain(std::iter::once(&mut live))
            {
                c.finance_action(finance::Action::Markets)?;
            }
        }
        if crews {
            live.finance_action(finance::Action::Hiring)?;
            for c in w.towns.iter_mut().flatten() {
                c.finance_action(finance::Action::Hiring)?;
            }
        }
        for m in &mut w.book.members {
            m.frontier.plan.dividend = true;
        }
        let mut grants = 0;
        let start = w.book.tick;
        let mut delivered = 0;
        let mut waiting_days = 0;
        let mut longest = 0;
        let mut streak = 0;
        let mut permits = 0;
        for year in 1..=years {
            let days = 360;
            let previous = delivered;
            for tick in 0..days * DAY {
                if year == 1 && tick == 14 * DAY {
                    let town = w.towns[2].as_mut().unwrap_or(&mut live);
                    let home = town.world.economy.residents.values().next().unwrap().home;
                    town.edit(home, home, Erase);
                }
                // First check the fully stocked market. Then simulate spoilage
                // before a review, recording the loss in the grain ledger.
                if year == 1 && tick == 1 {
                    assert!(w.book.lines[0].load.is_none());
                    assert_eq!(
                        w.book.lines[0].status,
                        "Grain covered locally or on the way"
                    );
                }
                if (DAY..2 * DAY).contains(&tick)
                    && w.book.lines[0].due <= w.book.tick + 1
                    && w.book.lines[0].load.is_none()
                {
                    let buyer = w.towns[2].as_mut().unwrap_or(&mut live);
                    let shop = trade::market(buyer).unwrap();
                    let e = &mut buyer.world.economy;
                    e.lost += u64::from(e.stock.insert(shop, 0).unwrap_or_default());
                }
                let cargo = w.book.lines[0].load.as_ref().map_or(0, |x| x.qty);
                w.step(&mut live);
                if w.book.tick % DAY == DAY / 2 {
                    grants += w
                        .book
                        .members
                        .iter()
                        .map(|m| m.frontier.plan.paid)
                        .sum::<i64>();
                    let count = (0..3)
                        .map(|i| w.town(&live, i).world.society.waiting_families())
                        .sum::<usize>();
                    permits += w
                        .book
                        .members
                        .iter()
                        .filter(|m| m.frontier.housing_note.starts_with("Home approved"))
                        .count();
                    if count > 0 {
                        waiting_days += 1;
                        streak += 1;
                        longest = longest.max(streak);
                    } else {
                        streak = 0;
                    }
                }
                if w.book.lines[0].load.is_none() {
                    delivered += cargo;
                }
            }
            assert_eq!(w.book.tick, start + year as u64 * days * DAY);
            (w, live) = w.stage(&live)?.activate(year % 3)?;
            let mut people = 0;
            let mut cash = 0;
            let mut waiting = 0;
            let mut net = 0;
            for (i, m) in w.book.members.iter().enumerate() {
                let c = w.town(&live, i);
                assert_eq!(c.world.ticks, m.initial_tick + w.book.tick - m.joined);
                assert!(c.valid_finance() && c.world.economy.conserved());
                assert_eq!(c.total.people as usize, c.world.economy.residents.len());
                people += c.total.people;
                waiting += c.world.society.waiting_families();
                net += m.frontier.left as i64 - m.frontier.arrived as i64;
                cash += c.world.finance.cash
                    + c.world.finance.councils.iter().map(|v| v.cash).sum::<i64>();
            }
            assert_eq!(
                net,
                w.book
                    .journeys
                    .iter()
                    .map(|j| j.roots().len() as i64)
                    .sum::<i64>()
            );
            assert!(w.book.members[1].frontier.arrived > 0);
            let blocks = w.book.members[0]
                .frontier
                .sites
                .iter()
                .map(|s| s.blocks().count())
                .sum::<usize>();
            println!("Period {year}: residents {people}, waiting families {waiting}, treasuries {cash}, blocks {blocks}, arrivals {}, grain {delivered}, permits {permits}, days waiting {waiting_days}, longest {longest}, surplus aid {grants}, trade events {}",w.book.members[1].frontier.arrived,w.book.events.len());
            assert_eq!(waiting, 0);
            assert!(permits > 0);
            assert!(grants > 0);
            assert!(longest <= 2);
            assert!(delivered > previous, "{}", w.book.lines[0].status);
        }
        Ok(())
    }
    #[test]
    fn frontier_region() -> Result<(), String> {
        regional_trial(1, false, false)
    }
    #[test]
    #[ignore = "Ten simulated years with yearly reloads"]
    fn frontier_endurance() -> Result<(), String> {
        regional_trial(10, false, false)
    }
    #[test]
    #[ignore = "Ten-year comparison with crew hiring"]
    fn labour_endurance() -> Result<(), String> {
        regional_trial(10, true, false)
    }
    #[test]
    #[ignore = "Regional market decade with annual reload"]
    fn market_endurance() -> Result<(), String> {
        regional_trial(10, true, true)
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
    fn muster_outpost_supply_recovers_after_defeat() -> Result<(), String> {
        let (mut w, mut c) = setup();
        w.policy(&mut c, Policy::Find)?;
        w.policy(&mut c, Policy::Survey)?;
        for _ in 0..180 {
            w.step(&mut c);
        }
        w.policy(&mut c, Policy::Claim)?;
        w.policy(&mut c, Policy::Outpost)?;
        let tick = w.book.tick;
        let m = &mut w.book.members[0];
        let anchor = m.frontier.site().unwrap().anchor;
        assert_eq!(m.disrupt(tick), Some(anchor));
        let (mut w, mut c) = w.stage(&c)?.activate(0)?;
        for _ in 1..7 * DAY {
            w.step(&mut c);
        }
        assert!(!w.book.members[0].frontier.site().unwrap().supplied);
        w.step(&mut c);
        let post = w.book.members[0].frontier.site().unwrap();
        assert!(post.supplied && post.owner == Some(1));
        w.stage(&c)?;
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
