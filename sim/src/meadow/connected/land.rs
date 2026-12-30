use super::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Policy {
    Find,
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
}
impl Site {
    pub(super) fn valid(&self, map: u64, tick: u64) -> bool {
        self.survey <= 181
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
                self.supplied = self.access(c) && c.finance_charge(2);
            }
        }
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
            if let Some(site) = &mut m.frontier.site {
                site.advance(slot.as_mut().unwrap_or(live), self.book.tick);
            }
        }
    }
    pub fn policy(&mut self, c: &mut City, action: Policy) -> Result<(), String> {
        let m = &mut self.book.members[self.book.active];
        let f = &mut m.frontier;
        if action == Policy::Find {
            if f.site.as_ref().is_some_and(|s| s.owner.is_some()) {
                return Err("Release your existing claim first".into());
            }
            let previous = f.site.as_ref().map(|s| s.anchor);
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
                    };
                    if site.clear(c) {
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
            f.site = Some(next.clone());
            return Ok(());
        }
        let site = f.site.as_mut().ok_or("Find clear land first")?;
        match action {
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
                f.site = None;
            }
            Policy::Find => unreachable!(),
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
        assert_eq!(
            copy.book.members[0].frontier.site.as_ref().unwrap().owner,
            Some(1)
        );
        w.policy(&mut c, Policy::Outpost)?;
        assert!(w.policy(&mut c, Policy::Outpost).is_err());
        assert_eq!(cash - c.world.finance.cash, 300);
        w.stage(&c)?;
        w.policy(&mut c, Policy::Release)?;
        assert!(w.book.members[0].frontier.site.is_none());
        Ok(())
    }
}
