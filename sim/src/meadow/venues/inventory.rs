//! Keep simultaneous places separate from catchment or daily service throughput.
use super::*;
use places::{civic_height, program, Station, Station::*};
use services::{Kind, Kind::*, Site};

/// Count actual furnishings. Open-air gardens repeat each bank along the deep axis.
fn inventory(k: Kind, matches: &[Station]) -> u32 {
    let levels = civic_height(k);
    let rows = if levels == 1 && k.size() >= 3 { 2 } else { 1 };
    (0..levels)
        .flat_map(|level| (0..2).flat_map(move |wing| program(k, wing, level)))
        .filter(|item| matches.contains(item))
        .count() as u32
        * rows
}

/// Beds in the ground ward and upper dormitory, with a second sleeping
/// platform over the two beds in the smaller wing. Staff open spare bunks.
fn shelter_beds() -> u32 {
    inventory(Shelter, &[Bed]) + program(Shelter, 0, 1).iter().filter(|&&s| s == Bed).count() as u32
}
impl Site {
    fn shelter_bunks(&self, style: u8) -> u32 {
        if self.kind != Shelter {
            return 0;
        }
        self.capacity(style)
            .saturating_sub(inventory(Shelter, &[Bed]))
    }
    fn physical_places(&self, style: u8) -> Vec<(&'static str, u32)> {
        let k = self.kind;
        let count = |items: &[Station]| inventory(k, items);
        if k.is_sport() {
            let mut v = vec![
                ("Spectator seats", self.base_places()),
                ("Staffed seats", self.stadium_seats()),
            ];
            if k == Stadium {
                v.extend([("Concessions", 4), ("Horse ties", 4), ("Coach bays", 4)]);
            } else {
                v.push(("Coach bays", 1));
            }
            return v;
        }
        let first = match k {
            Shelter => ("Shelter beds", self.capacity(style)),
            Hospital => ("Ward beds", count(&[Bed])),
            Watch | Fire => ("Duty beds", count(&[Bed])),
            University | Library | Academy | Engineering | Archive | Guild | TownHall => {
                ("Desks", count(&[Desk]))
            }
            Kitchen => ("Meal stations", count(&[Places])),
            Granary => ("Grain stores", count(&[Grain])),
            Bank | Exchange | Merchants | Mint | Vault => ("Trade desks", count(&[Ledger, Scale])),
            Ancestors | Cathedral | Temple => ("Pews", count(&[Pew])),
            Forge | GreatForge | Masons | Runes => ("Workbenches", count(&[Anvil, Press, Tools])),
            Grove | SacredGrove | Moonwell | Druids | LifeTree => {
                ("Garden plots", count(&[Well, Tree, Herbs]))
            }
            Arena | RaceTrack | RuneField | Archery | Pavilion | Stadium => unreachable!(),
        };
        let mut rows = vec![first];
        if k == Hospital {
            rows.push(("Exam tables", count(&[Exam])));
        }
        rows.push(("Staff posts", u32::from(k.required())));
        rows.push(("Staff assigned", u32::from(self.staff)));
        rows.push(("People served", self.served));
        rows
    }
}
fn single_floor_seats(venue: &str) -> u32 {
    match venue {
        "Restaurant" => 1,
        "Banquet hall" | "Tea house" => 2,
        _ => 0,
    }
}
impl City {
    /// Two banks of two desks on every furnished classroom floor.
    pub fn classroom_desks(&self, id: Id) -> u8 {
        4 * self.workplace_storeys(id) as u8
    }

    pub fn shelter_bunks(&self, id: Id) -> u32 {
        self.world
            .services
            .sites
            .get(&id)
            .map_or(0, |s| s.shelter_bunks(self.world.civics.get(id).style))
    }

    pub fn dining_seats(&self, id: Id) -> u32 {
        if let Some(t) = self.taproom(id) {
            // The last social place is the stage or darts line.
            return t.capacity() as u32 - 1;
        }
        let venue = kind(id);
        if self.workplace_storeys(id) > 1 {
            match venue {
                "Restaurant" | "Tea house" | "Banquet hall" => 4,
                "Inn" => 2,
                _ => 0,
            }
        } else {
            single_floor_seats(venue)
        }
    }
    pub fn free_guest_beds(&self, id: Id) -> u32 {
        let beds = self.guest_beds(id);
        let booked = self
            .world
            .finance
            .firms
            .get(&id)
            .map_or(0, |a| a.guest_count.clamp(0, i64::from(beds)) as u32);
        beds - booked
    }
    pub fn guest_beds(&self, id: Id) -> u32 {
        if kind(id) != "Inn"
            || !self
                .world
                .lots
                .get(&id)
                .is_some_and(|l| l.kind == Commerce && l.built())
        {
            return 0;
        }
        // A single guest room beyond the common table plus two per private floor.
        1 + 2 * self.workplace_storeys(id).saturating_sub(2) as u32
    }
    /// Inspector inventory for a root or any other tile in its deed.
    pub fn building_places(&self, cell: Id) -> Vec<(&'static str, u32)> {
        if cell >= SIZE {
            return vec![];
        }
        if let Some(root) = self.service_at(cell) {
            let site = &self.world.services.sites[&root];
            return if site.progress == 6 {
                let mut rows = site.physical_places(self.world.civics.get(root).style);
                if !site.kind.is_sport() {
                    let available = self.open_places(root);
                    let label = if self.service_road(root).is_none() {
                        "Closed / no access"
                    } else if site.staffing == 2 {
                        "Closed by order"
                    } else if self.world.budgets.service(site.kind) == 0 {
                        "Closed / unfunded"
                    } else if available == 0 {
                        "No live service"
                    } else {
                        "Open capacity now"
                    };
                    rows.push((label, available));
                }
                rows
            } else {
                vec![]
            };
        }
        if let Some(root) = self.estate_at(cell) {
            if !self
                .world
                .castle
                .parts
                .get(&root)
                .is_some_and(|part| part.built)
            {
                return vec![];
            }
            let e = &self.world.castle.estates[&root];
            let mut v = vec![("Guard posts", u32::from(e.kind.required()))];
            match e.kind {
                CastleKind::Refuge => v.insert(0, ("Refuge places", self.refuge_places(root))),
                CastleKind::Citadel => {
                    v.insert(0, ("Supply crates", u32::from(self.store_limit(root))))
                }
                CastleKind::Keep => {}
            }
            return v;
        }
        let id = self.root(cell);
        let Some(lot) = self.world.lots.get(&id).filter(|l| l.built()) else {
            return vec![];
        };
        let on_shift = || {
            let Some(door) = self.door(id) else { return 0 };
            self.world
                .economy
                .residents
                .iter()
                .filter(|&(&who, r)| {
                    r.job == Some(id)
                        && r.target == Some(id)
                        && r.at == door
                        && r.next == door
                        && !r.blocked
                        && !r.shopping
                        && !r.leisure
                        && !self.recovering(who)
                        && self
                            .working_hours(who)
                            .is_some_and(|h| h.contains(&self.minute()))
                })
                .count() as u32
        };
        match lot.kind {
            School => vec![
                ("Teachers on site", on_shift()),
                ("Pupil desks", u32::from(self.classroom_desks(id))),
            ],
            Clinic => vec![
                ("Clinicians on site", on_shift()),
                (
                    "Patient beds",
                    1 + u32::from(self.clinic_wing(id) == Some(services::Wing::Ward)),
                ),
                (
                    "Exam tables",
                    u32::from(self.clinic_wing(id).is_some())
                        + u32::from(self.clinic_wing(id) == Some(services::Wing::Trauma)),
                ),
            ],
            Farms | Commerce | Industry => {
                let mut rows = vec![];
                if lot.kind == Commerce {
                    let beds = self.guest_beds(id);
                    if beds > 0 {
                        rows.push(("Guest beds", beds));
                        let booked = beds - self.free_guest_beds(id);
                        rows.push(("Booked beds", booked));
                    }
                    if let Some(t) = self.taproom(id) {
                        rows.push(("Dining seats", self.dining_seats(id)));
                        rows.push(("Incl. patio", 2 * t.patio_pairs() as u32));
                    } else if self.dining_seats(id) > 0 {
                        rows.push(("Dining seats", self.dining_seats(id)));
                    } else {
                        rows.push(("Guest places", self.social_capacity(id)));
                    }
                }
                let p = &self.world.economy.production;
                if let Some(f) = p.farms.get(&id).filter(|_| lot.kind == Farms) {
                    rows.push((
                        "Crop and garden tiles",
                        u32::from(f.fields + f.garden + f.orchard),
                    ));
                    rows.push(("Pasture tiles", u32::from(f.pasture)));
                    rows.push((
                        "Animals on holding",
                        p.herds.get(&id).map_or(0, |v| v.len() as u32),
                    ));
                    if let Some(days) = p.feed_days(id) {
                        rows.push(("Feed days", days));
                    }
                } else if lot.kind == Industry {
                    let [received, made, reserved, external] = p.floor_stock(id);
                    rows.extend([
                        ("Delivered units on site", received),
                        ("Local units on site", made),
                        ("Of which reserved", reserved),
                        ("Held for others", external),
                    ]);
                }
                rows.push(("Work posts", self.work_posts(id) as u32));
                rows.push(("Funded posts", self.job_limit(id) as u32));
                rows
            }
            _ => vec![],
        }
    }
}
/// A station can serve multiple households over a day. These are balancing
/// rates per fitted position, before funding, staffing or cultural modifiers.
/// Spectator and shelter space stays reserved for an entire event or night.
pub(in crate::meadow) fn daily_places(k: Kind) -> u32 {
    let count = |items: &[Station]| inventory(k, items);
    match k {
        Shelter => shelter_beds(),
        Hospital => 8 * count(&[Bed]) + 12 * count(&[Exam]),
        Kitchen => (4 * count(&[Places])).min(16 * count(&[Hearth])),
        Granary => 2 * count(&[Grain, Rations]),
        University | Library | Archive => 12 * count(&[Desk]),
        Academy => 9 * count(&[Crystal, Lectern]),
        TownHall | Guild | Engineering => 12 * count(&[Desk, Ledger]),
        Bank | Exchange | Merchants | Mint | Vault => 15 * count(&[Ledger, Scale]),
        Temple | Ancestors | Cathedral => 18 * count(&[Pew]),
        Fire | Watch => 25 * count(&[Chart]),
        Forge | GreatForge | Masons | Runes => 10 * count(&[Anvil, Press, Tools, Rune]),
        Grove | SacredGrove | Moonwell | Druids | LifeTree => 6 * count(&[Tree, Herbs, Well]),
        Stadium => 12 * 4 * 5,
        Arena | RuneField => 2 * 32,
        RaceTrack => 3 * 32,
        Archery => 2 * 20,
        Pavilion => 2 * 24,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_institutions_have_real_furnishings_and_staffed_capacity() {
        for k in services::ALL
            .into_iter()
            .chain(services::SIGNATURES)
            .chain(services::SPORTS)
            .chain([Stadium])
        {
            let site = Site {
                kind: k,
                staff: k.required(),
                progress: 6,
                staffing: 0,
                grandstand: false,
                served: 0,
                demand: 0,
                bonus: 0,
                total: 0,
                road: None,
                workers: vec![],
            };
            let rows = site.physical_places(1);
            assert!(rows[0].1 > 0, "{k:?} {rows:?}");
            assert!(site.capacity(1) > 0, "{k:?}");
            if k.is_sport() {
                assert_eq!(rows[0].1, site.stadium_seats());
            }
        }
        assert_eq!(inventory(Hospital, &[Bed]), 10);
        assert_eq!(inventory(Hospital, &[Exam]), 3);
        assert_eq!(inventory(Shelter, &[Bed]), 10);
        assert_eq!(shelter_beds(), 12);
    }
    #[test]
    fn bookings_respect_dining_and_sleeping_floors() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        for label in [
            "Market",
            "Pub",
            "Tavern",
            "Inn",
            "Bakery",
            "Restaurant",
            "Tea house",
            "Banquet hall",
            "Brewery",
        ] {
            let id = (0..40)
                .map(|x| tile(20 + x, 45).unwrap())
                .find(|&i| kind(i) == label)
                .unwrap();
            c.world.plots.insert(
                id,
                Plot {
                    front: id + SIDE,
                    width: 1,
                    depth: 1,
                    reverse: false,
                },
            );
            c.world.lots.insert(
                id,
                Lot {
                    kind: Commerce,
                    progress: 6,
                },
            );
            let before = c.social_capacity(id);
            c.world.plots.get_mut(&id).unwrap().depth = 2;
            let after = c.social_capacity(id);
            match label {
                "Restaurant" | "Tea house" | "Banquet hall" => {
                    assert!(after > before && after == 4)
                }
                "Inn" => assert_eq!((c.guest_beds(id), after), (1, 2)),
                "Pub" | "Tavern" => assert!(after > before),
                _ => assert_eq!(after, 1),
            }
            let life = StreetLife::default();
            let mut booked = BTreeMap::new();
            for i in 0..=after {
                assert_eq!(
                    life.choose(u64::from(i), &[id], &mut booked, &c, None)
                        .is_some(),
                    i < after,
                    "{label}"
                );
            }
            c.world.lots.get_mut(&id).unwrap().progress = 0;
            assert_eq!(c.guest_beds(id), 0);
        }
    }
}
