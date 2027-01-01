//! Two daily sessions use the remaining physical stations in each civic hall.
//! District coverage and patronage stay independent of these individual trips.
use super::*;
use services::Kind::{self, *};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Guest {
    pub(super) site: Id,
    slot: u8,
    pub(super) arrived: bool,
    #[serde(default)]
    pub(super) meal: bool,
}

fn eligible(kind: Kind, roots: u8) -> bool {
    match kind {
        Forge => roots & 2 != 0,
        Grove => roots & 4 != 0,
        Library | Guild | Temple | TownHall | Hospital | University | Academy | Cathedral
        | Archive | Merchants => true,
        _ => false,
    }
}

// Two additional consultation places opposite the staff desks in
// full-crew institutions. Smaller halls share their unused staff places.
fn stations(kind: Kind) -> u8 {
    match kind {
        Hospital | University | Academy | Cathedral | Archive | Merchants => 6,
        _ => 4,
    }
}
fn tradition(kind: Kind) -> u8 {
    match kind {
        Guild => 1,
        Forge => 2,
        Grove => 4,
        Library => 8,
        _ => 0,
    }
}

fn pack_meal(stock: Option<&mut u32>, household: u32) -> bool {
    let Some(n) = stock.filter(|n| **n > household.saturating_mul(2)) else {
        return false;
    };
    *n -= 1;
    true
}
fn in_session(minute: u16) -> bool {
    (540..690).contains(&minute) || (780..930).contains(&minute)
}

impl City {
    // Interests vary within a family. Choose among inherited traditions on
    // different days and leave the ordinary programme open to everybody.
    pub(in crate::meadow) fn craft_session(
        id: u64,
        roots: u8,
        day: u64,
    ) -> Option<(&'static str, &'static str)> {
        if roots == 0 || day < 2 || (id.wrapping_mul(13) ^ day) % 5 >= 2 {
            return None;
        }
        let pick = (day.wrapping_add(id / 5) % u64::from(roots.count_ones())) as usize;
        let index = (0..8).filter(|&bit| roots & (1 << bit) != 0).nth(pick)?;
        Some(
            [
                ("Sketching a town map", "Joined a mapmaking circle"),
                ("Tracing stone inlays", "Studied stone inlay patterns"),
                ("Pressing leaves", "Pressed leaves for a herbarium"),
                ("Drawing clockwork", "Sketched clockwork mechanisms"),
                ("Exchanging recipes", "Shared family recipes"),
                ("Charting constellations", "Made a star chart"),
                ("Drawing knot patterns", "Practiced decorative knotwork"),
                ("Folding paper lanterns", "Made paper lanterns"),
            ][index],
        )
    }
    pub fn civic_guests(&self, site: Id) -> impl Iterator<Item = (u64, usize)> + '_ {
        self.world
            .economy
            .guests
            .iter()
            .filter_map(move |(&who, g)| (g.site == site).then_some((who, usize::from(g.slot))))
    }

    pub fn civic_guest(&self, id: u64, site: Id) -> bool {
        self.world
            .economy
            .guests
            .get(&id)
            .is_some_and(|g| g.site == site)
    }

    pub(super) fn guest_task(&self, id: u64, kind: Kind) -> &'static str {
        if self
            .world
            .economy
            .guests
            .get(&id)
            .is_some_and(|g| g.arrived && g.meal)
        {
            return "Sharing a festival meal";
        }
        let learned = self
            .world
            .economy
            .learned_crafts
            .get(&id)
            .copied()
            .unwrap_or_default();
        if kind == Forge && learned & 2 != 0 {
            return "Practicing a neighbour's smithing technique";
        }
        if kind == Grove && learned & 4 != 0 {
            return "Tending a neighbour's seedlings";
        }
        let later = self.minute() % 240 >= 135;
        if matches!(kind, Library | Guild) {
            let person = &self.world.economy.residents[&id];
            if let Some((activity, _)) = Self::craft_session(id, person.ancestry, self.day()) {
                return if later {
                    "Showing a finished project"
                } else {
                    activity
                };
            }
        }
        match kind {
            Hospital if !later => "Checking in for an examination",
            Hospital => "Receiving a checkup",
            University | Academy if !later => "Attending a lecture",
            University | Academy => "Practicing a lesson",
            Cathedral if !later => "Joining the congregation",
            Cathedral => "Sharing a prayer",
            Archive if !later => "Requesting a record",
            Archive => "Consulting the archives",
            Merchants if !later => "Registering a business",
            Merchants => "Reviewing a trading permit",
            Library if !later => "Reading local histories",
            Library if self.world.economy.residents[&id].ancestry.count_ones() > 1 => {
                "Sharing family stories"
            }
            Library => "Discussing local stories",
            Guild if !later => "Browsing the guild fair",
            Guild => "Comparing craft techniques",
            Forge if !later => "Watching a forge demonstration",
            Forge => "Practicing hammer strokes",
            Grove if !later => "Learning about seedlings",
            Grove => "Tending the grove",
            TownHall if !later => "Presenting a petition",
            TownHall => "Listening to petitions",
            Temple if !later => "Joining a vigil",
            Temple => "Remembering loved ones",
            _ => "Visiting",
        }
    }

    fn host(&self, site: Id, e: &Economy) -> Option<(Id, Kind)> {
        let s = self.world.services.sites.get(&site)?;
        if s.progress != 6 || s.staffing == 2 || s.served == 0 {
            return None;
        }
        let gate = self.service_road(site)?;
        s.crew()
            .iter()
            .any(|id| {
                e.residents.get(id).is_some_and(|r| {
                    r.target == Some(site) && r.at == gate && r.next == gate && !r.blocked
                })
            })
            .then_some((gate, s.kind))
    }

    pub(super) fn plan_sessions(
        &self,
        e: &mut Economy,
        advance: bool,
        heads: &BTreeMap<Id, u64>,
        staff: &BTreeSet<u64>,
    ) {
        let minute = self.minute();
        if e.guests.is_empty() && !(advance && matches!(minute, 540 | 780)) {
            return;
        }
        let free = |id: u64, r: &Resident| {
            r.job.is_none()
                && !r.shopping
                && !r.leisure
                && r.basket == 0
                && !self.on_duty(id)
                && !staff.contains(&id)
                && (heads.get(&r.home) != Some(&id)
                    || e.stock.get(&r.home).copied().unwrap_or_default() > self.family(r.home).0)
        };
        let mut guests = std::mem::take(&mut e.guests);
        let packed = guests.values().filter(|g| g.meal && !g.arrived).count();
        guests.retain(|&id, g| {
            let Some(r) = e.residents.get(&id) else {
                return false;
            };
            in_session(minute)
                && r.target == Some(g.site)
                && free(id, r)
                && self.host(g.site, e).is_some_and(|(gate, kind)| {
                    self.district(r.home) == Some(self.network[gate as usize])
                        && eligible(kind, e.practices(id, r.ancestry))
                        && self.world.civics.get(g.site).permits(r.ancestry)
                })
        });
        // A canceled outing spoils its undelivered perishable portion.
        e.lost += (packed - guests.values().filter(|g| g.meal && !g.arrived).count()) as u64;
        if advance && matches!(minute, 540 | 780) {
            let mut seats = BTreeMap::<Id, Vec<(Id, Kind, u8)>>::new();
            for (&site, s) in &self.world.services.sites {
                if !eligible(s.kind, u8::MAX) {
                    continue;
                }
                let Some((gate, kind)) = self.host(site, e) else {
                    continue;
                };
                let count = (stations(kind) - kind.required()).min(s.served.min(2) as u8);
                for slot in kind.required()..kind.required() + count {
                    seats
                        .entry(self.network[gate as usize])
                        .or_default()
                        .push((site, kind, slot));
                }
            }
            if !seats.is_empty() {
                let employed: BTreeSet<u64> = self
                    .world
                    .services
                    .sites
                    .values()
                    .flat_map(|s| s.crew().iter().copied())
                    .collect();
                // Rotate admission order to keep the oldest IDs from monopolising every session.
                let start =
                    self.day().wrapping_mul(37).wrapping_add(u64::from(minute)) % e.next_id.max(1);
                for (&id, r) in e.residents.range(start..).chain(e.residents.range(..start)) {
                    if seats.is_empty() {
                        break;
                    }
                    if r.target.is_some()
                        || r.blocked
                        || !free(id, r)
                        || !self.can_work(id, r.ancestry)
                        || e.habits.get(&id).is_some_and(habits::Habit::tired)
                        || employed.contains(&id)
                        || self.door(r.home) != Some(r.at)
                    {
                        continue;
                    }
                    let Some(net) = self.district(r.home) else {
                        continue;
                    };
                    let Some(list) = seats.get_mut(&net) else {
                        continue;
                    };
                    let local = self.world.cultures.participation(r.home);
                    let craft = Self::craft_session(id, r.ancestry, self.day()).is_some();
                    let Some(index) = list
                        .iter()
                        .enumerate()
                        .filter(|(_, &(site, kind, _))| {
                            eligible(kind, e.practices(id, r.ancestry))
                                && self.world.civics.get(site).permits(r.ancestry)
                        })
                        .min_by_key(|(_, &(site, kind, _))| {
                            (
                                craft && !matches!(kind, Library | Guild),
                                local & tradition(kind) == 0,
                                (u64::from(site) ^ id ^ self.day()) % 31,
                            )
                        })
                        .map(|(i, _)| i)
                    else {
                        continue;
                    };
                    let (site, _, slot) = list.swap_remove(index);
                    guests.insert(
                        id,
                        Guest {
                            site,
                            slot,
                            arrived: false,
                            meal: false,
                        },
                    );
                    if list.is_empty() {
                        seats.remove(&net);
                    }
                }
            }
        }
        // Only pack provisions at home, after a staffed seat has been granted.
        if advance && minute == 780 && self.day().is_multiple_of(90) {
            for (&id, guest) in &mut guests {
                let r = &e.residents[&id];
                if !guest.meal
                    && self.door(r.home) == Some(r.at)
                    && matches!(
                        self.world.services.sites[&guest.site].kind,
                        Guild | Grove | Temple
                    )
                {
                    guest.meal = pack_meal(e.stock.get_mut(&r.home), self.family(r.home).0);
                }
            }
        }
        e.guests = guests;
    }

    pub(super) fn valid_guests(&self) -> bool {
        let e = &self.world.economy;
        let mut places = BTreeSet::new();
        e.guests.iter().all(|(&id, g)| {
            in_session(self.minute())
                && places.insert((g.site, g.slot))
                && e.residents.get(&id).is_some_and(|r| {
                    r.target == Some(g.site)
                        && !r.leisure
                        && !r.shopping
                        && self.world.services.sites.get(&g.site).is_some_and(|s| {
                            (s.kind.required()..stations(s.kind)).contains(&g.slot)
                                && eligible(s.kind, e.practices(id, r.ancestry))
                                && self.world.civics.get(g.site).permits(r.ancestry)
                        })
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civic_visits_use_real_hosts_seats_and_return_trips() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let library = tile(48, 46).unwrap();
        let road = library + 2 * SIDE;
        c.edit(road, road + 20, Road);
        c.edit(road + SIDE, road + SIDE + 20, Homes);
        c.place_service(library, Library)?;
        while c.minute() < 836 {
            c.step();
        }
        let guests = c.civic_guests(library).collect::<Vec<_>>();
        assert_eq!(guests.len(), 2);
        let (id, slot) = guests[0];
        assert_ne!(slot, guests[1].1);
        assert!(!c.world.services.sites[&library].crew().contains(&id));
        assert_eq!(c.daily_action(id), "Reading local histories");
        assert_eq!(
            c.service_road(library),
            Some(c.world.economy.residents[&id].at)
        );
        let mut loaded = c.clone();
        loaded.restore(&c.encode()?)?;
        while c.minute() < 882 {
            c.step();
            loaded.step();
        }
        assert_eq!(c.daily_action(id), "Discussing local stories");
        assert_eq!(c.world, loaded.world);
        loaded.cycle_staffing(library)?;
        loaded.cycle_staffing(library)?;
        loaded.step();
        assert_eq!(loaded.civic_guests(library).count(), 0);
        while c.minute() < 940 {
            c.step();
        }
        assert!(c.civic_guests(library).next().is_none());
        assert_ne!(c.world.economy.residents[&id].target, Some(library));
        Ok(())
    }

    #[test]
    fn urban_consultations_use_guest_places_and_survive_reload() -> Result<(), String> {
        for kind in [Hospital, University, Academy, Temple, TownHall] {
            let mut c = City::new(46, [36, 12, 16, 30, 24]);
            let site = tile(48, 46).unwrap();
            let road = site + kind.size() * SIDE;
            c.edit(road, road + 20, Road);
            c.edit(road + SIDE, road + SIDE + 20, Homes);
            c.place_service(site, kind)?;
            while c.minute() < 836 {
                c.step();
            }
            let (id, slot) = c
                .civic_guests(site)
                .next()
                .ok_or_else(|| format!("No guests at {kind:?}"))?;
            assert!(slot >= usize::from(kind.required()) && slot < usize::from(stations(kind)));
            let opening = c.daily_action(id);
            let bytes = c.encode()?;
            c.restore(&bytes)?;
            while c.minute() < 882 {
                c.step();
            }
            assert_ne!(opening, c.daily_action(id));
        }
        Ok(())
    }
    #[test]
    fn urban_workshops_follow_individual_interests_and_mixed_inheritance() {
        let mut activities = BTreeSet::new();
        let mut memories = BTreeSet::new();
        for bit in 0..8 {
            let (act, memory) = (2..32)
                .find_map(|day| City::craft_session(19, 1 << bit, day))
                .unwrap();
            activities.insert(act);
            memories.insert(memory);
        }
        let mixed = (2..256)
            .filter_map(|day| City::craft_session(19, 255, day).map(|s| s.0))
            .collect::<BTreeSet<_>>();
        assert_eq!(activities.len(), 8);
        assert_eq!(memories.len(), 8);
        assert_eq!(mixed, activities);
        assert!((2..32).any(|day| City::craft_session(19, 255, day).is_none()));
    }

    #[test]
    fn admissions_follow_public_access_and_shared_traditions() {
        for roots in 1..=u8::MAX {
            assert!(
                eligible(Library, roots)
                    && eligible(Guild, roots)
                    && eligible(TownHall, roots)
                    && eligible(Temple, roots)
            );
            assert_eq!(eligible(Forge, roots), roots & 2 != 0);
            assert_eq!(eligible(Grove, roots), roots & 4 != 0);
        }
    }
}

#[test]
fn festival_meals_travel_with_guests_and_protect_household_reserves() {
    let mut e = Economy {
        starter: 7,
        ..Default::default()
    };
    e.stock.insert(1, 7);
    assert!(pack_meal(e.stock.get_mut(&1), 3));
    assert!(!pack_meal(e.stock.get_mut(&1), 3));
    e.guests.insert(
        1,
        Guest {
            site: 2,
            slot: 1,
            meal: true,
            arrived: false,
        },
    );
    assert!(e.conserved());
    e.guests.get_mut(&1).unwrap().arrived = true;
    assert!(!e.conserved());
    e.consumed += 1;
    assert!(e.conserved());
}

impl Economy {
    fn practices(&self, id: u64, roots: u8) -> u8 {
        roots | self.learned_crafts.get(&id).copied().unwrap_or_default()
    }
    // A shared lesson changes interests but never lineage or civic access rules.
    pub(super) fn exchange_skills(&mut self, id: u64, kind: Kind) {
        if !matches!(kind, Library | Guild) {
            return;
        }
        let Some(g) = self.guests.get(&id).filter(|g| g.arrived) else {
            return;
        };
        let Some(visitor) = self.residents.get(&id) else {
            return;
        };
        for (&other, a) in &self.guests {
            if !a.arrived || a.site != g.site || id == other {
                continue;
            }
            let Some(peer) = self.residents.get(&other) else {
                continue;
            };
            for (student, new) in [
                (id, peer.ancestry & !visitor.ancestry),
                (other, visitor.ancestry & !peer.ancestry),
            ] {
                if new != 0 {
                    *self.learned_crafts.entry(student).or_default() |= new;
                }
            }
        }
    }
}
#[test]
fn mixed_workshops_respect_all_zone_masks_and_pairs() {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let e = &mut c.world.economy;
    let ids = e.residents.keys().copied().take(2).collect::<Vec<_>>();
    let (a, b) = (ids[0], ids[1]);
    e.guests.clear();
    for (who, slot) in [(a, 1), (b, 2)] {
        e.guests.insert(
            who,
            Guest {
                site: 2,
                slot,
                meal: false,
                arrived: true,
            },
        );
    }
    let mut pairs = 0;
    for i in 0..8 {
        for j in i + 1..8 {
            pairs += 1;
            let left = 1u8 << i;
            let right = 1u8 << j;
            e.learned_crafts.clear();
            e.residents.get_mut(&a).unwrap().ancestry = left;
            e.residents.get_mut(&b).unwrap().ancestry = right;
            e.guests.get_mut(&b).unwrap().arrived = false;
            e.exchange_skills(a, Library);
            assert!(e.learned_crafts.is_empty());
            e.guests.get_mut(&b).unwrap().arrived = true;
            e.exchange_skills(b, Library);
            assert_eq!(e.practices(a, left), left | right);
            assert_eq!(e.practices(b, right), left | right);
            for mask in 1..=255 {
                let rule = ZoneRule {
                    mode: 2,
                    mask,
                    ..Default::default()
                };
                assert_eq!(rule.eligible(e.residents[&a].ancestry), mask & left != 0);
                assert_eq!(rule.eligible(left | right), mask & (left | right) != 0);
            }
        }
    }
    assert_eq!(pairs, 28);
}
