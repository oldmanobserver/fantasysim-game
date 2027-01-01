use super::*;
impl City {
    pub fn founders_day(&self) -> bool {
        self.day() % 360 == 2
            && (960..1190).contains(&self.minute())
            && self
                .world
                .camp
                .as_ref()
                .is_some_and(|c| !c.home.memories.is_empty())
    }
    pub(in crate::meadow) fn feast_host(&self, e: &Economy, site: Id) -> bool {
        self.founders_day()
            && self.taproom(site).is_some()
            && self.world.society.open(site)
            && self.world.enterprises.open(site)
            && self.door(site).is_some_and(|gate| {
                e.residents.iter().any(|(&who, r)| {
                    r.job == Some(site)
                        && r.target == Some(site)
                        && r.at == gate
                        && r.next == gate
                        && !r.blocked
                        && !self.riding(who)
                        && !self.on_duty(who)
                })
            })
    }
    pub(in crate::meadow) fn invite_founders(&self, e: &mut Economy) {
        if !self.founders_day() || self.minute() >= 1080 || !self.minute().is_multiple_of(10) {
            return;
        }
        let mut venues = Vec::new();
        for (&site, &food) in &e.stock {
            if food <= 12 || !self.feast_host(e, site) {
                continue;
            }
            let booked = e
                .residents
                .values()
                .filter(|r| r.target == Some(site) && r.leisure)
                .count() as u32;
            let n = self
                .social_capacity(site)
                .min(food - 12)
                .saturating_sub(booked);
            if n > 0 {
                venues.push((site, n));
            }
        }
        let mut people = e.residents.keys().copied().collect::<Vec<_>>();
        let camp = self.world.camp.as_ref().unwrap();
        people.sort_by_key(|who| !camp.home.memories.contains_key(who));
        for who in people {
            let r = e.residents.get_mut(&who).unwrap();
            if r.target.is_some()
                || r.leisure
                || r.leisure_day == self.day()
                || r.shopping
                || r.basket != 0
                || r.blocked
                || r.at != r.next
                || self.door(r.home) != Some(r.at)
                || self.riding(who)
                || self.on_duty(who)
                || self.institution_job(who).is_some()
                || self.night_watch(who)
                || !self.can_work(who, r.ancestry)
                || e.production.carrying(who)
                || e.life.shipment(who).is_some()
            {
                continue;
            }
            if let Some((site, n)) = venues
                .iter_mut()
                .find(|(s, n)| *n > 0 && self.district(*s) == self.district(r.home))
            {
                r.target = Some(*site);
                r.leisure = true;
                *n -= 1;
            }
        }
    }
    pub(in crate::meadow) fn feast_arrival(&mut self, e: &mut Economy, who: u64, site: Id) {
        if !self.feast_host(e, site) {
            return;
        }
        if let Some(food) = e.stock.get_mut(&site).filter(|n| **n > 12) {
            *food -= 1;
            e.consumed += 1;
            e.life.ledgers.entry(site).or_default().meals += 1;
            let day = self.day();
            self.world.journals.feast(who, site, day);
        }
    }
}
