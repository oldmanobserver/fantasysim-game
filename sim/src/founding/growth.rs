use super::*;
impl Kind {
    pub fn zone(self) -> &'static str {
        match self {
            Self::Home => "Homes",
            Self::Market => "Commerce",
            Self::Farm => "Farms",
            Self::Pave => "Paving",
        }
    }
}
pub fn brush(a: u8, b: u8) -> impl Iterator<Item = u8> {
    let (x, z) = pos(a);
    let (u, v) = pos(b);
    (0..CELLS).filter(move |&id| {
        let (i, j) = pos(id);
        allowed(id)
            && !matches!(id, CAMP | STORE | WELL)
            && (x.min(u)..=x.max(u)).contains(&i)
            && (z.min(v)..=z.max(v)).contains(&j)
    })
}
impl Town {
    pub(super) fn paint(&mut self, a: u8, b: u8, k: Option<Kind>) -> Result<(), String> {
        if !allowed(a) || !allowed(b) {
            return Err("Stay inside the meadow".into());
        }
        let mut count = 0;
        for id in brush(a, b) {
            if self.city.sites.contains_key(&id) {
                continue;
            }
            match k {
                Some(Kind::Pave) => {
                    if self.city_order(Order::Zone(id, Kind::Pave)).is_err() {
                        continue;
                    }
                    self.city
                        .due
                        .insert(id, self.tick + self.charter.phase_ticks);
                }
                Some(kind) => {
                    if self.roads.contains_key(&id) {
                        continue;
                    }
                    self.city.zones.insert(id, kind);
                }
                None => {
                    if self.city.zones.remove(&id).is_none() {
                        continue;
                    }
                }
            }
            count += 1;
        }
        if count == 0 {
            return Err(match k {
                Some(Kind::Pave) => "Select connected dirt with funds and timber available",
                None => "Select unused zoning to erase",
                _ => "Select vacant land",
            }
            .into());
        }
        Ok(())
    }
    pub fn demand(&self, k: Kind) -> usize {
        let n = self.city.families.len();
        let pop = self
            .city
            .families
            .iter()
            .map(|h| u32::from(h.members))
            .sum::<u32>();
        let target = match k {
            Kind::Home => n,
            Kind::Farm => usize::from(self.city.farm + self.city.stock < pop * 3),
            Kind::Market => usize::from(
                pop > 0
                    && self
                        .city
                        .families
                        .iter()
                        .enumerate()
                        .any(|(i, _)| self.open(self.city.entrance(i as u8))),
            ),
            Kind::Pave => 0,
        };
        target.saturating_sub(self.city.sites.values().filter(|s| s.kind == k).count())
    }
    pub fn reason(&self, id: u8, k: Kind) -> Option<&'static str> {
        if self.demand(k) == 0 {
            return Some("No current demand");
        }
        if !neighbors(id).any(|p| p != WELL && self.path(CAMP, p).is_some()) {
            return Some("Needs a road to camp");
        }
        if self.city.timber_used + self.city.sites.values().filter(|s| s.phase == 0).count() as u32
            >= 24
        {
            return Some("Waiting for timber");
        }
        None
    }
    pub(super) fn grow(&mut self) {
        if self.city.due.is_empty() && self.city.zones.is_empty() {
            return;
        }
        let ready: Vec<_> = self
            .city
            .due
            .iter()
            .filter_map(|(&id, &at)| (at <= self.tick).then_some(id))
            .collect();
        for id in ready {
            if self.city_order(Order::Approve(id)).is_ok() && self.city.due.contains_key(&id) {
                self.city
                    .due
                    .insert(id, self.tick + self.charter.phase_ticks);
            }
        }
        // Admit one project per tick, round robin across land uses. Waiting lots keep their permission.
        let kinds = [Kind::Home, Kind::Farm, Kind::Market];
        for n in 0..3 {
            let k = kinds[(self.tick as usize + n) % 3];
            if self.demand(k) == 0 {
                continue;
            }
            let ids: Vec<_> = self
                .city
                .zones
                .iter()
                .filter_map(|(&id, &kind)| {
                    (kind == k && !self.city.sites.contains_key(&id)).then_some(id)
                })
                .collect();
            for id in ids {
                if self.city_order(Order::Zone(id, k)).is_ok() {
                    self.city
                        .due
                        .insert(id, self.tick + self.charter.phase_ticks);
                    return;
                }
            }
        }
    }
}
pub fn growth_verify(seed: u32, f: &Founding) -> Result<serde_json::Value, String> {
    let mut t = Town::new(seed, f);
    let free = t.available();
    for o in [
        Order::Paint(40, 49, Some(Kind::Home)),
        Order::Paint(67, 68, Some(Kind::Farm)),
        Order::Paint(71, 73, Some(Kind::Market)),
    ] {
        t.queue(o)?
    }
    t.advance(10);
    if !t.city.sites.is_empty() {
        return Err("Built without roads".into());
    }
    t.queue(Order::Lay(CAMP, STORE, Surface::Dirt))?;
    t.step();
    t.queue(Order::Close(53))?;
    t.advance(10);
    if t.city.sites.values().any(|s| s.phase != 0) {
        return Err("Crew crossed a closure".into());
    }
    t.queue(Order::Close(53))?;
    let mut copy = Town::restore(&t.encode()?, seed, f)?;
    t.advance(120);
    for _ in 0..12 {
        copy.advance(10)
    }
    let homes = t.city.families.iter().filter(|h| h.home.is_some()).count();
    let meals: u32 = t.city.families.iter().map(|h| h.meals).sum();
    if t != copy
        || t.available() != free
        || homes != 8
        || meals != 24
        || t.city.harvest == 0
        || t.city.sites.len() != 10
    {
        return Err("Growth, replay or food mismatch".into());
    }
    t.queue(Order::Paint(55, 57, Some(Kind::Pave)))?;
    t.advance(1 + f.phase_ticks * 2);
    if !(55..=57).all(|i| t.roads[&i].material == Surface::Cobble)
        || t.available() + 3 * f.works[3] != free
    {
        return Err("Paving mismatch".into());
    }
    Ok(
        serde_json::json!({"homes":homes,"market_meals":meals,"private_paid":t.city.private_paid,"paved":3,"replayed":true}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn autonomous() {
        growth_verify(46, &Founding::default()).unwrap();
    }
    #[test]
    fn erase_and_cancel() {
        let mut t = Town::new(46, &Founding::default());
        for o in [
            Order::Paint(40, 44, Some(Kind::Home)),
            Order::Paint(41, 44, None),
            Order::Lay(CAMP, STORE, Surface::Dirt),
        ] {
            t.queue(o).unwrap()
        }
        assert_eq!(t.projected().city.zones.len(), 1);
        t.advance(4);
        assert_eq!(t.city.private_paid, 16);
        t.queue(Order::Cancel(40)).unwrap();
        t.advance(20);
        assert!(t.city.sites.is_empty());
        assert_eq!(t.available(), 400);
    }
}
