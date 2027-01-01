//! A resident keeps their home identity for the entire round trip.
use super::*;
#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub(super) enum Outing {
    #[default]
    Market,
    Tavern,
    Skyball,
    Festival,
}
impl Outing {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Market => "Market",
            Self::Tavern => "Tavern",
            Self::Skyball => "Skyball",
            Self::Festival => "Festival",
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
                (r.returning && r.wait > 0).then_some((
                    r.road[0].0,
                    r.passenger?,
                    site,
                    r.venue?,
                    r.outing.label(),
                ))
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
        });
        let Some((&id, r)) = rider else { return false };
        let Some(road) = self.route((from, r.at), (to, door)) else {
            return false;
        };
        // Book only an arrival before the last evening admission.
        if road.len() > 135 {
            return false;
        }
        let wait = 45usize.saturating_sub(road.len()) as u16;
        let mut p = self.province.take().unwrap();
        let c = if from == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&from).unwrap()
        };
        c.world.passengers.insert(id);
        c.undo.clear();
        c.redo.clear();
        p.state.traffic.fleet.push(Rig {
            road,
            index: 0,
            passenger: Some(id),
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
                if self.excursion(from, to) {
                    break;
                }
            }
        }
    }
    pub(super) fn spend_at_stop(&mut self, r: &mut Rig) {
        let home = r.road[0].0;
        let dest = r.current().0;
        let id = r.passenger.unwrap();
        let mut p = self.province.take().unwrap();
        let c = if home == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&home).unwrap()
        };
        let day = c.day();
        if let Some(rider) = c.world.economy.residents.get_mut(&id) {
            if rider.leisure_day != day {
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
        r.wait = match r.outing {
            Outing::Skyball | Outing::Festival => 60,
            _ => 20,
        };
    }
}
#[test]
fn coach_returns_its_named_passenger() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    let mut boarded = false;
    for _ in 0..220 {
        c.step();
        if c.excursion(from, to) {
            boarded = true;
            break;
        }
    }
    assert!(boarded);
    let id = c.regional_riders()[0].1;
    assert!(c.regional_city(from).unwrap().riding(id));
    c.restore(&c.encode()?)?;
    for _ in 0..160 {
        if !c.regional_visitors().is_empty() {
            break;
        }
        c.advance_fleet();
    }
    assert_eq!(c.regional_visitors()[0].2, to);
    for _ in 0..200 {
        c.advance_fleet();
    }
    assert!(!c.regional_city(from).unwrap().riding(id));
    assert!(c.regional_riders().is_empty());
    Ok(())
}
