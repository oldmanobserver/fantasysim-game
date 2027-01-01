//! Half-hour samples of observed rest, and preferences learned on actual outings.
use super::*;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Habit {
    sampled: u8,
    slept: u8,
    last: Option<u8>,
    debt: u8,
    favorite: Option<Id>,
    loyalty: u8,
}

impl Habit {
    pub(super) fn tired(&self) -> bool {
        self.debt >= 3
    }

    pub(super) fn visit(&mut self, site: Id) {
        match self.favorite {
            Some(old) if old == site => self.loyalty = (self.loyalty + 1).min(6),
            Some(_) if self.loyalty > 1 => self.loyalty -= 1,
            _ => {
                self.favorite = Some(site);
                self.loyalty = 1;
            }
        }
    }

    fn sample(&mut self, asleep: bool) {
        self.sampled = (self.sampled + 1).min(30);
        if asleep {
            self.slept = (self.slept + 1).min(30);
        }
    }

    // A floor pallet becomes harder to rest on after the hosting grace period.
    // Work with measured sleep so an absence cannot be charged twice.
    fn interrupted_rest(&mut self, nights: u32) {
        let lost = match nights {
            0..=3 => 0,
            4..=7 => 1,
            8..=14 => 2,
            _ => 3,
        };
        self.slept = self.slept.saturating_sub(lost);
    }
    fn finish(&mut self) {
        // Don't charge a newcomer for sleep before they moved in.
        if self.sampled >= 14 {
            self.last = Some(self.slept);
            let missed = self.sampled - self.slept;
            self.debt = self
                .debt
                .saturating_add(missed)
                .saturating_sub(if missed == 0 { 6 } else { 0 })
                .min(12);
        }
        self.sampled = 0;
        self.slept = 0;
    }

    pub(super) fn retain_site(&mut self, sites: &BTreeMap<Id, Use>) {
        if self
            .favorite
            .is_some_and(|s| sites.get(&s) != Some(&Commerce))
        {
            self.favorite = None;
            self.loyalty = 0;
        }
    }
    pub(super) fn valid(&self) -> bool {
        self.slept <= self.sampled
            && self.sampled <= 30
            && self.last.is_none_or(|v| v <= 30)
            && self.debt <= 12
            && self.favorite.map_or(self.loyalty == 0, |s| {
                s < SIZE && (1..=6).contains(&self.loyalty)
            })
    }
}

pub(super) fn sleep_hours(
    young: bool,
    child: bool,
    early: bool,
    night: bool,
    tired: bool,
) -> (u16, u16) {
    if night {
        return (870, 390);
    }
    let wake = if early {
        300
    } else if child {
        390
    } else {
        360
    };
    let bed = if young {
        1140
    } else if child {
        1230
    } else if early {
        1260
    } else {
        1320
    };
    (wake, bed - if tired && !young { 60 } else { 0 })
}

pub(super) fn asleep(minute: u16, wake: u16, bed: u16) -> bool {
    if bed < wake {
        (bed..wake).contains(&minute)
    } else {
        minute >= bed || minute < wake
    }
}

fn taste(id: u64, seed: u32, child: bool) -> &'static str {
    let types = [
        "Bakery",
        "Tea house",
        "Restaurant",
        "Market",
        "Banquet hall",
        "Inn",
        "Pub",
        "Tavern",
        "Brewery",
    ];
    types[(id.wrapping_mul(17) ^ u64::from(seed)) as usize % if child { 5 } else { types.len() }]
}

impl City {
    pub(super) fn sample_rest(&mut self) {
        self.observe_care();
        self.observe_practice();
        let minute = self.minute();
        if !minute.is_multiple_of(30) || (900..1140).contains(&minute) {
            return;
        }
        let night: BTreeSet<_> = self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.kind == services::Kind::Shelter && s.progress == 6 && s.staffing != 2)
            .flat_map(|s| s.crew().iter().copied())
            .chain(
                self.world
                    .castle
                    .estates
                    .keys()
                    .filter_map(|&root| self.watch_worker(root)),
            )
            .collect();
        let mut records = std::mem::take(&mut self.world.economy.habits);
        for (&id, r) in &self.world.economy.residents {
            let overnight = r.job.is_none() && night.contains(&id);
            if minute != 390 && overnight != (390..=870).contains(&minute) {
                continue;
            }
            let h = records.entry(id).or_default();
            let age = self.live_age(id).unwrap_or_default();
            let (wake, bed) = sleep_hours(
                age < 4 * lives::YEAR,
                age < lives::span(r.ancestry).grown,
                self.working_hours(id).is_some_and(|v| v.start <= 420),
                overnight,
                h.tired(),
            );
            if minute == wake {
                let nights = self.crowding(r.home).0;
                if nights > 3
                    && self.family(r.home).0 > self.room(r.home)
                    && self.sleep_report(id).0 == "Mat"
                {
                    h.interrupted_rest(nights);
                }
                h.finish();
            } else if asleep(minute, wake, bed) {
                h.sample(
                    r.target.is_none()
                        && !r.blocked
                        && r.at == r.next
                        && self.door(r.home) == Some(r.at)
                        && !self.on_duty(id),
                );
            }
        }
        self.world.economy.habits = records;
    }

    pub(super) fn outing_preference(
        &self,
        id: u64,
        r: &Resident,
        records: &BTreeMap<u64, Habit>,
        shops: &[Id],
        plans: &BTreeMap<u64, Id>,
    ) -> Option<Id> {
        let friend = self.world.journals.peer(id);
        if let Some(&place) = friend.and_then(|f| plans.get(&f)) {
            return Some(place);
        }
        // Take turns suggesting a familiar place. Frequent companions try
        // to meet more often, including when their shifts end at different times.
        if let Some(peer) = friend.filter(|&peer| (id < peer) == self.day().is_multiple_of(2)) {
            let shared = self.world.journals.meetings(id);
            if shared >= 3 || self.day().is_multiple_of(3) {
                if let Some(site) = records
                    .get(&peer)
                    .and_then(|h| h.favorite)
                    .filter(|s| shops.binary_search(s).is_ok())
                {
                    return Some(site);
                }
            }
        }
        let usual = records
            .get(&id)
            .and_then(|h| h.favorite)
            .filter(|s| shops.binary_search(s).is_ok());
        if !(self.day() ^ id).is_multiple_of(5) && usual.is_some() {
            return usual;
        }
        let child = self
            .live_age(id)
            .is_some_and(|age| age < lives::span(r.ancestry).grown);
        let likes = taste(id, self.world.seed, child);
        let start = id as usize % shops.len();
        shops[start..]
            .iter()
            .chain(&shops[..start])
            .copied()
            .take(24)
            .find(|&s| venues::kind(s) == likes)
            .or(usual)
    }

    pub fn rest_line(&self, id: u64) -> String {
        let Some(h) = self.world.economy.habits.get(&id) else {
            return "Sleep   Awaiting first night".into();
        };
        let Some(hours) = h.last else {
            return "Sleep   Awaiting first night".into();
        };
        let state = if h.tired() {
            "Tired, taking a quiet day"
        } else if h.debt > 0 {
            "A little short on sleep"
        } else {
            "Rested"
        };
        format!(
            "Last sleep   {}h {:02}m    {state}",
            hours / 2,
            hours % 2 * 30
        )
    }

    pub fn tastes_line(&self, id: u64) -> String {
        let e = &self.world.economy;
        let Some(r) = e.residents.get(&id) else {
            return String::new();
        };
        let child = self
            .live_age(id)
            .is_some_and(|age| age < lives::span(r.ancestry).grown);
        let likes = taste(id, self.world.seed, child);
        let mut line = format!("Prefers   {likes}");
        if let Some(site) = e.habits.get(&id).and_then(|h| h.favorite) {
            line.push_str(&format!(
                "    Favorite   {} at {}",
                self.venue_kind(site),
                self.street_address(site)
            ));
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Supply every pantry so emergency shopping cannot interrupt the test.
    fn provision(c: &mut City) {
        for (&site, stock) in &mut c.world.economy.stock {
            if c.world.lots[&site].kind == Homes {
                *stock += 24;
                c.world.economy.produced += 24;
            }
        }
    }

    #[test]
    fn pallets_aftermath() {
        let mut h = Habit::default();
        for nights in [3, 4, 5, 6] {
            for _ in 0..16 {
                h.sample(true);
            }
            h.interrupted_rest(nights);
            h.finish();
            assert_eq!(h.last, Some(if nights == 3 { 16 } else { 15 }));
        }
        assert!(h.tired());
        for _ in 0..16 {
            h.sample(true);
        }
        h.finish();
        assert!(!h.tired());
    }

    #[test]
    fn missed_sleep_changes_tomorrow_and_recovers() {
        let mut c = super::super::tests::town();
        while c.minute() != 1320 {
            c.step();
        }
        let id = *c
            .world
            .economy
            .residents
            .iter()
            .find(|(&id, r)| {
                r.target.is_none()
                    && c.door(r.home) == Some(r.at)
                    && c.working_hours(id).is_none_or(|v| v.start > 420)
            })
            .unwrap()
            .0;
        provision(&mut c);
        let mut rested = c.clone();
        // A blocked traveler at the gate is still trying to get home.
        for _ in 0..3 {
            let r = c.world.economy.residents.get_mut(&id).unwrap();
            r.blocked = true;
            r.target = Some(r.home);
            c.world.ticks += 15;
            rested.world.ticks += 15;
            c.sample_rest();
            rested.sample_rest();
        }
        let r = c.world.economy.residents.get_mut(&id).unwrap();
        r.blocked = false;
        r.target = None;
        while c.minute() != 360 {
            c.world.ticks += 15;
            rested.world.ticks += 15;
            c.sample_rest();
            rested.sample_rest();
        }
        assert!(
            c.rest_line(id).contains("6h 30m    Tired"),
            "{}",
            c.rest_line(id)
        );
        assert!(rested.rest_line(id).contains("8h 00m    Rested"));
        assert_eq!(c.daily_action_at(id, 1280), "Sleeping");
        assert_ne!(rested.daily_action_at(id, 1280), "Sleeping");
        while c.minute() != 1320 {
            c.step();
        }
        assert!(!c.world.economy.residents[&id].leisure);
        assert_ne!(c.world.economy.residents[&id].leisure_day, c.day());
        while c.minute() != 360 {
            c.step();
        }
        assert!(c.rest_line(id).contains("Rested"), "{}", c.rest_line(id));
    }

    #[test]
    fn venue_loyalty_survives_an_exception_and_expires_on_demolition() {
        let mut history = Habit::default();
        for site in [1, 1, 1, 2] {
            history.visit(site);
        }
        assert_eq!(history.favorite, Some(1));
        history.retain_site(&BTreeMap::from([(2, Commerce)]));
        assert_eq!(history.favorite, None);
        assert!(history.valid());
        assert!(asleep(480, 870, 390));
        assert!(!asleep(30, 870, 390));
    }

    #[test]
    fn friends_meet_in_person_and_keep_their_memories_across_saves() {
        let mut c = super::super::tests::town();
        while c.minute() != 1320 {
            c.step();
        }
        provision(&mut c);
        while c.day() < 2 || c.minute() < 1250 {
            c.step();
        }
        let (&a, _) = c
            .world
            .economy
            .residents
            .iter()
            .find(|(&id, _)| c.world.journals.meetings(id) > 0)
            .unwrap_or_else(|| {
                panic!(
                    "Expected friends sharing an outing: {:?}",
                    c.world
                        .economy
                        .residents
                        .iter()
                        .map(|(&i, r)| (
                            i,
                            c.journal_friend(i),
                            r.target,
                            r.leisure_day,
                            c.rest_line(i)
                        ))
                        .collect::<Vec<_>>()
                )
            });
        let b = c.journal_friend(a).unwrap();
        assert_eq!(c.world.journals.meetings(a), 1);
        assert_eq!(c.world.journals.meetings(b), 1);
        assert_eq!(
            c.world.economy.residents[&a].target,
            c.world.economy.residents[&b].target
        );
        assert!(c.tastes_line(a).contains("Favorite"));
        let mut copy = super::super::tests::town();
        copy.restore(&c.encode().unwrap()).unwrap();
        assert_eq!(copy.friendship_line(a), c.friendship_line(a));
        assert_eq!(copy.tastes_line(b), c.tastes_line(b));
        assert_eq!(copy.world, c.world);
    }
}
