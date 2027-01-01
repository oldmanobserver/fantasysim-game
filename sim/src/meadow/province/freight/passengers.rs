//! A resident keeps their home identity for the entire round trip.
use super::*;
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub(super) enum Outing {
    #[default]
    Market,
    Tavern,
    Skyball,
    Festival,
    School,
    Barge,
    Aid,
    Harvest,
}
impl Outing {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Market => "Market",
            Self::Tavern => "Tavern",
            Self::Skyball => "Skyball",
            Self::Festival => "Festival",
            Self::School => "School",
            Self::Barge => "Barge",
            Self::Aid => "Relief",
            Self::Harvest => "Farm shift",
        }
    }
}
impl City {
    pub fn riding(&self, id: u64) -> bool {
        self.world.passengers.contains(&id)
    }
    pub fn regional_visitors(&self) -> Vec<(u16, u64, u16, Id, &'static str)> {
        self.rigs()
            .iter()
            .filter_map(|r| {
                let (site, _) = r.current();
                (r.teammates.is_empty() && r.returning && r.wait > 0 && r.index + 1 == r.road.len())
                    .then_some((r.road[0].0, r.passenger?, site, r.venue?, r.outing.label()))
            })
            .collect()
    }
    fn destination(&self) -> Option<(Id, Id, Outing)> {
        if let Some((venue, kind)) = self.visitor_event() {
            if let Some(door) = self.service_road(venue).or_else(|| self.door(venue)) {
                let purpose = if kind == "Skyball" {
                    Outing::Skyball
                } else {
                    Outing::Festival
                };
                return Some((venue, door, purpose));
            }
        }
        let pub_site = self.venue_ids().into_iter().find(|&v| {
            self.taproom(v)
                .is_some_and(|t| t.capacity() > self.venue_attendance(v) as usize)
                && self.staffed(v)
        });
        let venue = pub_site.or_else(|| terminal(self, false))?;
        Some((
            venue,
            self.door(venue)?,
            if pub_site.is_some() {
                Outing::Tavern
            } else {
                Outing::Market
            },
        ))
    }
    // The last occupied curb cell stays reserved until the coach leaves.
    // Keep unloading gates free for teams and prefer an earlier lay-by on this approach.
    fn park_near(&self, road: &mut Vec<Node>) -> Option<usize> {
        let dest = road.last()?.0;
        let town = self.regional_city(dest)?;
        let busy = |n| {
            self.rigs()
                .iter()
                .any(|r| (!r.returning || r.index + 1 == r.road.len()) && r.road.last() == Some(&n))
        };
        let walk = road
            .iter()
            .rev()
            .take(6)
            .take_while(|n| n.0 == dest)
            .position(|&n| {
                !busy(n)
                    && !river_tile(n.1)
                    && coaches::open(town, n.1)
                    && adjacent(n.1).filter(|&k| coaches::open(town, k)).count() <= 2
            })?;
        road.truncate(road.len() - walk);
        Some(walk)
    }
    pub(super) fn excursion(&mut self, from: u16, to: u16) -> bool {
        let home = self.regional_city(from).unwrap();
        let Some((venue, door, outing)) = self.regional_city(to).unwrap().destination() else {
            return false;
        };
        let rider = home.world.economy.residents.iter().find(|&(&id, r)| {
            r.at == r.next
                && home.door(r.home) == Some(r.at)
                && !r.shopping
                && r.basket == 0
                && !r.leisure
                && !r.blocked
                && !home.on_duty(id)
                && !home.recovering(id)
                && !home.riding(id)
                && !home.carrying_goods(id)
                && home.can_work(id, r.ancestry)
                && home.institution_job(id).is_none()
                && !home
                    .working_hours(id)
                    .is_some_and(|h| h.end > home.minute())
                && r.leisure_day != home.day()
                && home
                    .world
                    .finance
                    .households
                    .get(&r.home)
                    .is_some_and(|a| a.cash > a.emergency_due)
        });
        let Some((&id, r)) = rider else { return false };
        let Some(mut road) = self.route((from, r.at), (to, door)) else {
            return false;
        };
        let Some(walk) = self.park_near(&mut road) else {
            return false;
        };
        // Book only an arrival before the last evening admission.
        let minutes = 2 * (road.len().saturating_sub(1).max(44) + 2 * walk);
        let arrival = self.regional_city(to).unwrap().minute() as usize + minutes;
        if !(1020..=1230).contains(&arrival) {
            return false;
        }
        let wait = (45usize.saturating_sub(road.len()) + 2 * walk) as u16;
        let Some(driver) = home.coachman(r.at, &[id]) else {
            return false;
        };
        let Some(vehicle) = self.passenger_carriage(from, r.home, road.len() - 1) else {
            return false;
        };
        let mut p = self.province.take().unwrap();
        let c = if from == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&from).unwrap()
        };
        c.world.passengers.extend([id, driver]);
        c.undo.clear();
        c.redo.clear();
        p.state.traffic.fleet.push(Rig {
            vehicle: Some(vehicle),
            road,
            index: 0,
            teammates: Vec::new(),
            passenger: Some(id),
            driver: Some(driver),
            sale: None,
            tools: false,
            venue: Some(venue),
            outing,
            returning: false,
            wait,
        });
        self.province = Some(p);
        true
    }
    pub(super) fn book_outings(&mut self) {
        let mut destinations = BTreeMap::<u16, std::collections::BTreeSet<(bool, u16)>>::new();
        for (a, _, b, _) in self.regional_links() {
            for (from, to) in [(a, b), (b, a)] {
                let ordinary = self.regional_city(to).unwrap().visitor_event().is_none();
                destinations.entry(from).or_default().insert((ordinary, to));
            }
        }
        for (from, targets) in destinations {
            for (_, to) in targets {
                let school = self.region_tick().is_multiple_of(720);
                if if school {
                    self.exchange(from, to) || self.book_shift(from, to)
                } else {
                    self.excursion(from, to)
                } {
                    break;
                }
            }
        }
    }
    pub(super) fn spend_at_stop(&mut self, r: &mut Rig) {
        let home = r.road[0].0;
        let dest = r.current().0;
        let id = r.passenger.unwrap();
        let town = self.regional_city(dest).unwrap();
        let minute = town.minute();
        if matches!(r.outing, Outing::Harvest) {
            r.returning = true;
            r.wait =
                if minute <= 900 && r.venue.is_some_and(|j| town.door(j) == Some(r.current().1)) {
                    60
                } else {
                    0
                };
            return;
        }
        let study = matches!(r.outing, Outing::School);
        let close = if study { 900 } else { 1260 };
        let open = if study { 480 } else { 1020 };
        let valid = r.venue.is_some_and(|i| match r.outing {
            Outing::School => {
                town.staffed(i) && town.world.lots.get(&i).is_some_and(|l| l.kind == School)
            }
            Outing::Skyball | Outing::Festival => town.visitor_event().is_some_and(|(j, _)| j == i),
            _ => town
                .world
                .lots
                .get(&i)
                .is_some_and(|l| l.kind == Commerce && l.built()),
        });
        if !(open..close).contains(&minute) || !valid {
            if study {
                self.release_desk(r);
            }
            r.returning = true;
            return;
        }
        let mut p = self.province.take().unwrap();
        let c = if home == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&home).unwrap()
        };
        let day = c.day();
        if let Some(rider) = c.world.economy.residents.get_mut(&id) {
            if !study && rider.leisure_day != day {
                rider.leisure_day = day;
                rider.leisure_visits = rider.leisure_visits.saturating_add(1);
            }
            if c.world.finance.available().min(c.world.finance.cash) >= 2 {
                c.world.finance.cash -= 2;
                c.world.finance.outside += 2;
                let other = if dest == p.state.active {
                    &mut *self
                } else {
                    p.others.get_mut(&dest).unwrap()
                };
                other.world.finance.cash += 2;
                other.world.finance.outside -= 2;
                other.undo.clear();
                other.redo.clear();
            }
        }
        self.province = Some(p);
        r.returning = true;
        r.wait = ((close - minute) / 2).min(match r.outing {
            Outing::School => 210,
            Outing::Skyball | Outing::Festival => 60,
            _ => 20,
        });
    }
}
#[test]
fn occupied_gate_reserves_a_second_curb() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    let mut road = c.journey_path(from, to).unwrap();
    let Some(i) = road.iter().rposition(|&(s, i)| {
        s == to && !river_tile(i) && adjacent(i).filter(|&k| coaches::open(&c, k)).count() <= 2
    }) else {
        panic!("need a curb")
    };
    road.truncate(i + 1);
    let mut copy = road.clone();
    assert_eq!(c.park_near(&mut copy), Some(0));
    c.clear_markets();
    c.province.as_mut().unwrap().state.traffic.fleet[0].road = road.clone();
    assert_ne!(c.park_near(&mut copy), Some(0));
    c.province.as_mut().unwrap().state.traffic.fleet[0].returning = true;
    assert_eq!(c.park_near(&mut road), Some(0));
    Ok(())
}
#[test]
fn coach_returns_its_named_passenger() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    // A household must be able to pay its own fare.
    let home = c.province.as_mut().unwrap().others.get_mut(&from).unwrap();
    for person in home.world.economy.residents.values() {
        home.world
            .finance
            .households
            .entry(person.home)
            .or_default()
            .cash += 10;
        home.world.finance.cash -= 10;
    }
    let mut boarded = false;
    for _ in 0..220 {
        c.step();
        if c.regional_riders().iter().any(|x| x.0 == from) || c.excursion(from, to) {
            boarded = true;
            break;
        }
    }
    assert!(boarded);
    let id = c
        .regional_riders()
        .into_iter()
        .find(|x| x.0 == from)
        .unwrap()
        .1;
    assert!(c.regional_city(from).unwrap().riding(id));
    c.restore(&c.encode()?)?;
    for _ in 0..160 {
        if c.regional_visitors().iter().any(|v| v.2 == to) {
            break;
        }
        c.step();
    }
    assert!(c.regional_visitors().iter().any(|v| v.2 == to));
    for _ in 0..200 {
        c.advance_fleet();
    }
    assert!(!c.regional_city(from).unwrap().riding(id));
    assert!(c.regional_riders().is_empty());
    Ok(())
}
impl City {
    fn exchange(&mut self, from: u16, to: u16) -> bool {
        let home = self.regional_city(from).unwrap();
        let school = self.regional_city(to).unwrap();
        let Some((&id, r)) = home.world.economy.residents.iter().find(|&(&id, r)| {
            r.job.is_none()
                && r.at == r.next
                && home.door(r.home) == Some(r.at)
                && !home.can_work(id, r.ancestry)
                && home.live_age(id).is_some_and(|age| age >= 6 * lives::YEAR)
                && !home.riding(id)
                && !r.shopping
                && r.basket == 0
                && !home.recovering(id)
                && !home.world.lots.iter().any(|(&i, l)| {
                    l.kind == School
                        && home.staffed(i)
                        && home.district(i) == home.district(r.home)
                        && home.world.civics.get(i).permits(r.ancestry)
                })
        }) else {
            return false;
        };
        let Some(venue) = school.world.lots.iter().find_map(|(&i, l)| {
            if l.kind != School
                || !l.built()
                || !school.staffed(i)
                || !school.world.civics.get(i).permits(r.ancestry)
            {
                return None;
            }
            let e = &school.world.economy;
            let used = e
                .residents
                .values()
                .filter(|v| v.target == Some(i) && v.job != Some(i))
                .count()
                + usize::from(e.exchange_desks.get(&i).copied().unwrap_or(0));
            (used < usize::from(school.classroom_desks(i))).then_some(i)
        }) else {
            return false;
        };
        let Some(door) = school.door(venue) else {
            return false;
        };
        let Some(road) = self.route((from, r.at), (to, door)) else {
            return false;
        };
        let arrival = school.minute() as usize + road.len() * 2;
        if !(480..780).contains(&arrival) {
            return false;
        }
        let Some(driver) = home.coachman(r.at, &[id]) else {
            return false;
        };
        let Some(vehicle) = self.checkout(from, true, false) else {
            return false;
        };
        let mut p = self.province.take().unwrap();
        let c = if from == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&from).unwrap()
        };
        c.world.passengers.extend([id, driver]);
        c.undo.clear();
        c.redo.clear();
        let dest = if to == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&to).unwrap()
        };
        *dest.world.economy.exchange_desks.entry(venue).or_default() += 1;
        dest.undo.clear();
        dest.redo.clear();
        p.state.traffic.fleet.push(Rig {
            vehicle: Some(vehicle),
            road,
            index: 0,
            teammates: Vec::new(),
            passenger: Some(id),
            driver: Some(driver),
            sale: None,
            tools: false,
            outing: Outing::School,
            venue: Some(venue),
            returning: false,
            wait: 1,
        });
        self.province = Some(p);
        true
    }
    pub(super) fn release_desk(&mut self, r: &Rig) {
        let Some(venue) = r.venue else { return };
        let site = r.current().0;
        let c = if site == self.district_number() {
            &mut *self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&site)
                .unwrap()
        };
        let desks = &mut c.world.economy.exchange_desks;
        if let Some(n) = desks.get_mut(&venue) {
            *n = n.saturating_sub(1);
            if *n == 0 {
                desks.remove(&venue);
            }
        }
        c.undo.clear();
        c.redo.clear();
    }
}
#[test]
fn lessons_release_reserved_desks_at_dismissal() -> Result<(), String> {
    let (mut city, from, to) = market::pair()?;
    let i = tile(11, 45).unwrap();
    city.world.economy.exchange_desks.insert(i, 1);
    city.province
        .as_mut()
        .unwrap()
        .state
        .traffic
        .fleet
        .push(Rig {
            vehicle: None,
            road: vec![(from, 46 * SIDE + SIDE - 1), (to, 46 * SIDE)],
            index: 1,
            teammates: Vec::new(),
            passenger: Some(1),
            driver: None,
            sale: None,
            tools: false,
            outing: Outing::School,
            venue: Some(i),
            returning: true,
            wait: 1,
        });
    city.advance_fleet();
    assert!(city.world.economy.exchange_desks.is_empty());
    Ok(())
}
