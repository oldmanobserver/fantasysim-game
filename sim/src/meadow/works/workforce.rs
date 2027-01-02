use super::*;

/// Snapshot of one completed daytime assignment, including camp duties.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Workforce {
    pub tick: u64,
    pub people: usize,
    pub adults: usize,
    pub employed: usize,
    pub farm_jobs: usize,
    pub candidates: usize,
    pub assigned: usize,
    pub slots: usize,
    pub projects: usize,
    pub disconnected: usize,
}
impl Workforce {
    pub fn gap(self) -> usize {
        self.slots.saturating_sub(self.assigned)
    }
}
impl Project {
    pub fn idle_ticks(&self, now: u64) -> u64 {
        now.saturating_sub(self.last_progress.or(self.opened).unwrap_or(now))
    }
    pub fn activity_age(&self, now: u64) -> String {
        let hours = self.idle_ticks(now) / 30;
        let label = if self.last_progress.is_some() {
            "Progress"
        } else {
            "Tracked"
        };
        if hours >= 24 {
            format!("{label} {}d ago", hours / 24)
        } else if hours > 0 {
            format!("{label} {hours}h ago")
        } else {
            format!("{label} this hour")
        }
    }
}
impl City {
    pub fn delayed_site(&self) -> Option<Id> {
        let now = self.world.ticks;
        self.world
            .works
            .as_ref()?
            .sites
            .iter()
            .filter(|(id, p)| {
                !p.paused
                    && p.minutes < p.required
                    && p.idle_ticks(now) >= 3 * 720
                    && self
                        .world
                        .lots
                        .get(id)
                        .is_some_and(|l| l.kind == p.kind && !l.built())
            })
            .max_by_key(|(_, p)| (!p.kind.road(), p.idle_ticks(now)))
            .map(|(&id, _)| id)
    }

    pub fn work_blocker(&self, id: Id, p: &Project) -> &'static str {
        if p.paused {
            "Work paused"
        } else if !p.kind.road() && self.district(id).is_none() {
            "Connect a finished road"
        } else if p.delivered < p.timber && !p.workers.is_empty() {
            "Gathering timber"
        } else if !p.workers.is_empty() {
            "Crew working"
        } else if !(if self.founding_phase() { 7..21 } else { 8..18 })
            .contains(&((self.minute() / 60 + 23) % 24))
        {
            "Off shift"
        } else if p.delivered < p.timber {
            "Waiting for carriers"
        } else {
            "Waiting for a crew"
        }
    }

    pub fn workforce_advice(&self) -> String {
        let Some(works) = &self.world.works else {
            return String::new();
        };
        let report = works.shift;
        if let Some(id) = self.delayed_site() {
            let p = &works.sites[&id];
            if !p.kind.road() && self.district(id).is_none() {
                return "Connect the delayed site to a finished road.".into();
            }
            if p.delivered < p.timber && !p.workers.is_empty() {
                return "Check timber stores and the route to the workshop.".into();
            }
        }
        if report.disconnected > 0 && report.slots == 0 {
            return "Finish road access to reach the waiting sites.".into();
        }
        if report.tick == 0 {
            return "The first daytime shift will show crew demand.".into();
        }
        if report.slots == 0 {
            return "No active construction on the last daytime shift.".into();
        }
        if report.gap() == 0 {
            return "All requested crew places filled on that shift.".into();
        }
        if self.world.economy.relief.missed > 0 {
            return "Restore meals before inviting more workers.".into();
        }
        if works
            .sites
            .values()
            .any(|p| p.kind == Homes && !p.paused && p.minutes < p.required)
        {
            return "Housing is underway. Let crews finish homes before expanding.".into();
        }
        if works.sites.values().any(|p| p.kind == Homes && p.paused) {
            return "A housing project is paused. Review it before zoning more.".into();
        }
        let occupied: BTreeSet<_> = self
            .world
            .economy
            .residents
            .values()
            .map(|r| r.home)
            .collect();
        if self.world.plots.keys().any(|&id| {
            self.world.lots[&id].kind == Homes
                && self.world.lots[&id].built()
                && !occupied.contains(&id)
        }) {
            return "Homes stand vacant. Check access and arrival conditions.".into();
        }
        if self
            .world
            .settlement_source
            .as_ref()
            .is_some_and(|o| o.traveling() > 0)
        {
            return "A family is traveling. Keep its home site accessible.".into();
        }
        match self.migration_outlook() {
            Err("No suitable roadside plot" | "Settle waiting families first") => {
                if self
                    .world
                    .lots
                    .iter()
                    .any(|(&id, l)| l.kind == Homes && l.progress == 0 && self.root(id) == id)
                {
                    "Check home frontage, plot size and zoning rules first.".into()
                } else {
                    "Zone homes along a finished road for incoming workers.".into()
                }
            }
            Err("More farm capacity needed for arrivals") => {
                "Expand farm capacity before inviting more families.".into()
            }
            Err("No regional roster" | "No families left at origin") => {
                "Focus crews on a priority site or wait for work to finish.".into()
            }
            Err(e) => format!("Arrivals on hold. {e}."),
            Ok(_) => "Housing land is available. Prioritize a site or wait for arrivals.".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn family_materials_survive_competing_priority_orders() {
        let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
        c.enable_works();
        let mut camp =
            settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap();
        camp.stores.timber = 5;
        let w = c.world.works.as_mut().unwrap();
        let mut home = Project::plan(Homes, 3, Some(1)).unwrap();
        home.timber = 6;
        let mut clinic = Project::plan(Clinic, 4, None).unwrap();
        clinic.priority = true;
        w.sites.insert(4510, home);
        w.sites.insert(4511, clinic);
        w.offers.insert(500, 4511);
        w.offers.insert(501, 4510);
        c.staff_works(&mut camp);
        let sites = &c.world.works.as_ref().unwrap().sites;
        assert_eq!(sites[&4510].delivered, 4);
        assert_eq!(sites[&4511].delivered, 0);
        assert!(camp.stores.timber >= 1);
    }

    #[test]
    fn stall_clock_counts_deliveries_and_excludes_pauses() {
        let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
        c.enable_works();
        let id = 5381;
        c.world.lots.insert(
            id,
            Lot {
                kind: Clinic,
                progress: 1,
            },
        );
        let mut p = Project::plan(Clinic, 4, None).unwrap();
        p.opened = Some(0);
        p.last_progress = Some(90);
        c.world.works.as_mut().unwrap().sites.insert(id, p);
        c.world.ticks = 90 + 3 * 720 - 1;
        assert_eq!(c.delayed_site(), None);
        c.world.ticks += 1;
        assert_eq!(c.delayed_site(), Some(id));
        assert!(c.direct_works(id, true, false));
        assert!(c.delayed_site().is_none());
        assert!(c.direct_works(id, false, true));
        assert_eq!(c.world.works.as_ref().unwrap().sites[&id].required, 36000);
    }

    #[test]
    fn constrained_crews_keep_work_accounted_and_reload() -> Result<(), String> {
        let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
        c.world.family_plots = true;
        c.start_frontier()?;
        for (x, y, a, b, k) in [
            (43, 46, 64, 46, Road),
            (43, 47, 58, 49, Homes),
            (43, 45, 48, 43, Farms),
            (49, 45, 52, 43, Commerce),
            (53, 45, 58, 43, Industry),
            (59, 45, 59, 45, Clinic),
            (62, 45, 62, 45, School),
        ] {
            assert!(c.edit(tile(x, y).unwrap(), tile(a, b).unwrap(), k) > 0);
        }
        let mut shared = false;
        for _ in 0..720 * 15 {
            c.step();
            if !c.world.ticks.is_multiple_of(30) {
                continue;
            }
            let w = c.world.works.as_ref().unwrap();
            let s = w.shift;
            let mut seen = BTreeSet::new();
            for p in w.sites.values() {
                assert!(p.workers.iter().all(|id| seen.insert(*id)));
                assert!(p.workers.len() <= usize::from(p.crew));
                assert!(p.minutes <= p.required && p.delivered <= p.timber);
                if p.minutes > 0 || p.delivered > 0 {
                    assert!(p.last_progress.is_some());
                }
            }
            assert!(s.assigned <= s.candidates && s.assigned <= s.slots);
            shared |=
                s.gap() > 0 && w.sites.values().filter(|p| !p.workers.is_empty()).count() >= 2;
        }
        assert!(shared);
        assert!(c.total.households >= 2);
        let before = c.world.works.clone();
        c.restore(&c.encode()?)?;
        assert_eq!(before, c.world.works);
        Ok(())
    }
}
