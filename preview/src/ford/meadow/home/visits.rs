use super::*;
use observer_sim::meadow::settlers::{Camp, Scenario};
pub(super) const HINTS: [&str; 16] = [
    "08:00   Check food and frost reserves",
    "20:50   Follow a guard on patrol",
    "08:00   Trace a market delivery",
    "16:00   Inspect the herd and hay",
    "08:00   Find a workshop supplier",
    "16:00   Ride with a coach driver",
    "12:00   Follow a family moving east",
    "16:26   Read a tavern guest's journal",
    "19:00   Watch both Skyball grounds",
    "08:30   Compare 15 housing stops",
    "13:50   Follow pupils and families",
    "08:30   Explore building styles",
    "16:00   Inspect trade between towns",
    "08:00   Review a month of family labour",
    "10:38   Trace an axle to a carriage",
    "08:00   Follow a city household",
];
pub(super) const NAMES: [&str; 8] = [
    "First Winter",
    "Night Watch",
    "The Storehouse",
    "Harvest and Foaling",
    "Workshop Row",
    "The Coach Yard",
    "Two Foundings",
    "Founders' Day",
];
pub(super) struct CityLoad {
    ticks: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    task: std::thread::JoinHandle<Result<City, String>>,
}
impl Meadow {
    pub(super) fn begin_city_visit(&mut self) {
        let ticks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let progress = ticks.clone();
        let task = std::thread::spawn(move || {
            let mut city = observer_sim::meadow::metro(19)?;
            for tick in 1..=1440 {
                if std::sync::Arc::strong_count(&progress) < 2 {
                    return Err("Cancelled".into());
                }
                city.step();
                progress.store(tick, std::sync::atomic::Ordering::Relaxed);
            }
            Ok(city)
        });
        self.menu.loading = Some(CityLoad { ticks, task });
        self.menu.note = "Growing The Great City / Esc cancels".into();
    }
    pub(in crate::ford::meadow) fn poll_city_visit(&mut self, wait: bool) {
        self.poll_save(wait);
        let Some(job) = &self.menu.loading else {
            return;
        };
        if !wait && !job.task.is_finished() {
            let pct = job.ticks.load(std::sync::atomic::Ordering::Relaxed) * 100 / 1440;
            let note = format!("Growing The Great City  {pct}% / Esc cancels");
            if self.menu.note != note {
                self.menu.note = note;
                self.hud = true;
            }
            return;
        }
        let result = self
            .menu
            .loading
            .take()
            .unwrap()
            .task
            .join()
            .unwrap_or_else(|_| Err("City preparation failed".into()));
        match result {
            Ok(city) => {
                let home = city
                    .world
                    .lots
                    .iter()
                    .find(|(i, l)| {
                        **i < PLANE && l.kind == Homes && l.built() && city.family(**i).0 > 0
                    })
                    .map(|(&id, _)| id);
                let Some(home) = home else {
                    self.menu.note = "No occupied city home".into();
                    return;
                };
                self.install_visit(city, Action::FieldTrip(10));
                self.paused = true;
                self.tool = Inspect;
                self.selected = Some(home);
                self.camera.target = point(home);
                self.camera.radius = 28.;
                self.zoom = 28.;
                self.message =
                    "The Great City / Select a family member and follow their journey to work."
                        .into();
                self.refresh();
            }
            Err(e) => self.menu.note = e,
        }
        self.hud = true;
    }
    pub(in crate::ford::meadow) fn field_trip(
        &self,
        n: usize,
    ) -> Result<(City, Id, &'static str), String> {
        let mut c = City::new(46, self.city.capacity);
        let at = |x, z| tile(x, z).unwrap();
        if n == 8 {
            c = City::new_game(46, c.capacity);
            let site = at(38, 48);
            c.world.camp = Some(Camp::new(Scenario::Wilderness, &mut c, site, 1)?);
            for _ in 0..30 * 720 {
                c.step();
            }
            return Ok((
                c,
                site,
                "The Homestead / Inspect the family shelter, tool wear and available stores.",
            ));
        }

        if n == 5 {
            let city = super::super::atlas::neighbour_visit(c.capacity)?;
            let i = city.local_vehicles().first().map_or(at(50, 50), |v| v.0);
            return Ok((
                city,
                i,
                "Select Follow coach and resume to ride across the border",
            ));
        }
        if n == 0 || n == 6 {
            c = City::new_game(46, c.capacity);
            let site = at(38, 48);
            if n == 6 {
                c.found_region(province::Extent::Village);
            }
            c.world.camp = Some(Camp::new(Scenario::Wilderness, &mut c, site, 1)?);
            if n == 6 {
                for _ in 0..120 {
                    c.step();
                }
                c.sponsor_colony(c.district_number() + 1)?;
                return Ok((
                    c,
                    site,
                    "Three settlers are travelling east. Resume and inspect their new map.",
                ));
            }
            for _ in 0..270 * 720 {
                c.step();
            }
            return Ok((
                c,
                site,
                "First frost / Inspect stores, fuel and seed. Follow the family into spring.",
            ));
        }
        if n == 1 {
            let road = at(48, 48);
            let keep = road - 2 * SIDE;
            c.edit(road, road + 9, Road);
            c.place_estate(keep, observer_sim::meadow::CastleKind::Keep)?;
            c.edit(road + 4 + SIDE, road + 9 + SIDE, Homes);
            for _ in 0..385 {
                c.step();
            }
            c.watch_worker(keep).ok_or("No watch worker")?;
            return Ok((
                c,
                keep,
                "Follow the guard through the night shift and home at dawn.",
            ));
        }
        if n == 9 {
            let (city, shop) = City::merchant_journey(c.capacity)?;
            return Ok((
                city,
                shop,
                "East road out. Trace the west axle and coach sale.",
            ));
        }
        if n == 7 || n == 3 {
            let site = at(38, 48);
            c.world.camp = Some(Camp::new(Scenario::Homesteaders, &mut c, site, 255)?);
            for _ in 0..240 {
                c.step();
            }
        }
        for (kind, x, z, x2, z2) in [
            (Road, 1, 5, 45, 5),
            (Homes, 1, 6, 12, 8),
            (Farms, 1, 1, 4, 4),
            (Commerce, 16, 3, 17, 4),
            (Industry, 36, 3, 37, 4),
            (Clinic, 40, 4, 40, 4),
            (School, 43, 4, 43, 4),
        ] {
            if n == 7 && kind == Commerce {
                continue;
            }
            c.edit(at(x, z), at(x2, z2), kind);
        }
        if n == 7 {
            c.edit(at(16, 3), at(29, 4), Commerce);
            c.edit(at(7, 1), at(14, 4), Farms);
            for _ in 0..1100 {
                c.step();
                if let Some(hall) = c.venue_ids().into_iter().find(|&i| {
                    c.founders_day()
                        && c.taproom(i).is_some()
                        && c.venue_attendance(i) > 0
                        && c.world.economy.residents.keys().any(|&id| {
                            c.resident_history(id)
                                .iter()
                                .any(|s| s.contains("Founders' Day"))
                        })
                }) {
                    return Ok((
                        c,
                        hall,
                        "Founders' Day / Inspect the pub, then read a guest's journal.",
                    ));
                }
            }
            return Err(format!(
                "No feast / {:?} / {:?} / {:?}",
                c.venue_ids()
                    .iter()
                    .map(|&i| (i % SIDE, i / SIDE, c.venue_kind(i), c.staffed(i)))
                    .collect::<Vec<_>>(),
                c.world.economy.stock,
                c.world.camp.as_ref().map(|c| c.home.memories.len())
            ));
        }
        for _ in 0..4 * 720 {
            c.step();
        }
        let (kind, tip) = match n {
            2 => (
                Commerce,
                "Inspect market stock. Follow deliveries back to local suppliers.",
            ),
            3 => (
                Farms,
                "Inspect pasture, draft horses and the winter feed reserve.",
            ),
            4 => (
                Industry,
                "Inspect workshop output and the residents who make it.",
            ),
            _ => (
                Homes,
                "Select a founder and read the family journal after the move into town.",
            ),
        };
        let root = c
            .world
            .lots
            .iter()
            .find(|(_, l)| l.kind == kind && l.built())
            .map(|(&id, _)| id)
            .ok_or("No occupied parcel for this visit")?;
        Ok((c, root, tip))
    }
}
#[test]
fn visits_round_trip() -> Result<(), String> {
    let g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    for (n, name) in NAMES.iter().enumerate() {
        let (mut c, at, _) = g.field_trip(n).map_err(|e| format!("{name} {e}"))?;
        assert!(at < PLANE);
        if n == 2 {
            assert_eq!(c.venue_kind(at), "Market");
            assert!(c.world.economy.stock.get(&at).is_some_and(|&q| q > 0));
        }
        if n == 7 {
            assert!(c.founders_day());
            assert!(c.world.economy.residents.keys().any(|&id| c
                .resident_history(id)
                .iter()
                .any(|s| s.contains("Founders' Day"))));
        }
        c.restore(&c.encode()?).map_err(|e| format!("{name} {e}"))?;
        c.step();
        if n == 7 {
            assert!(c.world.economy.residents.keys().any(|&id| c
                .resident_history(id)
                .iter()
                .any(|s| s.contains("Founders' Day"))));
        }
    }
    Ok(())
}

#[test]
fn responders_remain_selectable_residents_across_reload() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let (mut city, _, _) = g.field_trip(1)?;
    let road = tile(48, 48).unwrap();
    city.defense_action(road, DefenseAction::Rally)?;
    city.defense_action(road + 9, DefenseAction::Shelter)?;
    city.defense_action(0, DefenseAction::Start)?;
    city.step();
    let id = *city
        .world
        .economy
        .residents
        .keys()
        .find(|&&id| city.is_guard(id))
        .ok_or("missing guard")?;
    city.restore(&city.encode()?)?;
    g = Meadow::from_city(city);
    g.camera.target = point(road);
    g.camera.radius = 8.;
    for _ in 0..12 {
        assert!(g.city.is_guard(id));
        view::world_people(&mut g);
        assert_eq!(
            g.observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == id)
                .count(),
            1
        );
        g.city.step();
    }
    g.select_walker(id);
    assert_eq!(g.observation.selected, Some(id));
    g.city.defense_action(0, DefenseAction::Release)?;
    assert!(!g.city.is_guard(id));
    assert!(g.city.world.economy.residents.contains_key(&id));
    Ok(())
}
