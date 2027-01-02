//! Material and labor accounts for settlements with real founding parties.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Works {
    #[serde(default)]
    pub shift: Workforce,
    #[serde(default)]
    pub history: super::briefing::Incidents,
    pub sites: BTreeMap<Id, Project>,
    #[serde(default)]
    pub workshop_orders: u64,
    #[serde(default)]
    pub training: BTreeMap<u64, [u16; 3]>,
    #[serde(default)]
    pub workshop_cost: i64,
    // Exists only between development and enrollment within the same tick.
    #[serde(skip)]
    pub(super) handovers: BTreeMap<Id, u64>,
    #[serde(default)]
    pub wear_minutes: u32,
    #[serde(default)]
    pub written_off: u64,
    #[serde(skip)]
    pub(super) offers: BTreeMap<u64, Id>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    #[serde(default)]
    pub last_progress: Option<u64>,
    #[serde(default)]
    pub opened: Option<u64>,
    pub kind: Use,
    pub owner: Option<u64>,
    pub tiles: u16,
    pub minutes: u32,
    pub required: u32,
    pub timber: u32,
    pub delivered: u32,
    #[serde(default)]
    pub workshop_units: u32,
    #[serde(default)]
    pub last_supplier: Option<Id>,
    pub crew: u8,
    pub workers: Vec<u64>,
    #[serde(default)]
    pub paused: bool,
    #[serde(default)]
    pub priority: bool,
}

impl Project {
    /// Labor in person-minutes and construction timber in 5 kg bundles.
    pub fn plan(kind: Use, tiles: u16, owner: Option<u64>) -> Option<Self> {
        let (hours, timber, crew) = match kind {
            Road => (1, 0, 2),
            Stone => (4, 0, 3),
            Homes => (42, 6, 2),
            Farms => (48, 5, 2),
            Commerce => (84, 12, 3),
            Industry => (126, 18, 3),
            School => (450, 32, 4),
            Clinic => (600, 42, 4),
            _ => return None,
        };
        let extra = u32::from(tiles.saturating_sub(4));
        Some(Self {
            kind,
            owner,
            tiles,
            last_progress: None,
            minutes: 0,
            required: (hours + extra * 2) * 60,
            timber: timber + extra,
            delivered: 0,
            workshop_units: 0,
            last_supplier: None,
            crew,
            workers: Vec::new(),
            paused: false,
            priority: false,
            opened: None,
        })
    }
}
impl City {
    pub fn enable_works(&mut self) {
        self.world.works.get_or_insert_with(Works::default);
    }
    /// Painted land has no bill. Only claimed properties can become projects.
    pub fn construction_plan(&self, id: Id) -> Option<Project> {
        let lot = self.world.lots.get(&id)?;
        if lot.built() || lot.progress == 0 {
            return None;
        }
        let tiles = if lot.kind.road() {
            1
        } else {
            let p = self.world.plots.get(&id)?;
            u16::from(p.width) * u16::from(p.depth)
        };
        let owner = if lot.kind == Homes {
            self.world
                .camp
                .as_ref()
                .and_then(|c| c.people.values().next().map(|p| p.family))
        } else {
            None
        };
        let mut p = Project::plan(lot.kind, tiles, owner)?;
        if self.founding_phase() {
            // Quote the starter build once. Existing contracts keep their bill.
            let extra = u32::from(tiles.saturating_sub(4));
            match lot.kind {
                Road if !river_tile(id % PLANE) => {
                    p.required = 24;
                    p.crew = 1;
                }
                Homes | Farms | Commerce | Industry
                    if !self
                        .world
                        .lots
                        .values()
                        .any(|l| l.kind == lot.kind && l.built() && lot.kind != Homes) =>
                {
                    let (minutes, bundles) = match lot.kind {
                        Homes => (105, 2),
                        Farms => (120, 2),
                        Industry => (210, 4),
                        _ => (150, 3),
                    };
                    p.required = minutes + extra * 6;
                    p.timber = bundles + extra.div_ceil(4);
                }
                _ => {}
            }
        }
        Some(p)
    }

    pub fn founding_phase(&self) -> bool {
        self.world
            .settlement_source
            .as_ref()
            .is_some_and(|o| o.arrived <= 3)
            && self.world.economy.residents.len() <= 9
            && (self.total.people < 9 || self.total.staffed[..3].contains(&0))
    }
}

#[test]
fn phase365_scope() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.enable_works();
    c.edit(248, 252, Homes);
    assert!(c.construction_plan(248).is_none());
    let quote = Project::plan(Homes, 3, Some(1)).unwrap();
    assert_eq!(quote.required, 42 * 60);
    assert!(Project::plan(Clinic, 6, None).unwrap().timber > quote.timber);
    assert!(Project::plan(Inspect, 1, None).is_none());
    c.restore(&c.encode().unwrap()).unwrap();
    assert!(c.world.works.unwrap().sites.is_empty());
}

impl City {
    // Follow planned streets from household entrances to the nearest food
    // and market frontage. Disconnected roads cannot supply a household.
    fn starter_route(&self, works: &Works, gates: &BTreeSet<Id>) -> BTreeSet<Id> {
        let mut queue = std::collections::VecDeque::new();
        let mut prev = BTreeMap::new();
        for id in
            gates
                .iter()
                .copied()
                .chain(self.world.plots.iter().filter_map(|(&id, p)| {
                    (self.world.lots[&id].kind == Homes).then_some(p.front % PLANE)
                }))
        {
            if prev.insert(id, id).is_none() {
                queue.push_back(id);
            }
        }
        let mut route = BTreeSet::new();
        let mut targets = vec![Farms, Commerce, Industry];
        targets.retain(|k| self.total.open[k.service().unwrap()] == 0);
        if targets.is_empty() {
            return route;
        }
        while let Some(id) = queue.pop_front() {
            for next in adjacent(id) {
                let Some(l) = self.world.lots.get(&next) else {
                    continue;
                };
                if l.kind.road()
                    && !works.sites.get(&next).is_some_and(|p| p.paused)
                    && !self.castle_blocked(next)
                {
                    if let std::collections::btree_map::Entry::Vacant(e) = prev.entry(next) {
                        e.insert(id);
                        queue.push_back(next);
                    }
                } else if targets.contains(&l.kind) {
                    targets.retain(|&k| k != l.kind);
                    let mut at = id;
                    while prev[&at] != at {
                        route.insert(at);
                        at = prev[&at];
                    }
                    if targets.is_empty() {
                        return route;
                    }
                }
            }
        }
        route
    }
    pub(super) fn assign_works(&mut self, camp: &settlers::Camp) {
        let Some(mut works) = self.world.works.take() else {
            return;
        };
        works.offers.clear();
        works.sites.retain(|id, p| {
            self.world
                .lots
                .get(id)
                .is_some_and(|l| l.kind == p.kind && !l.built())
        });
        let streets = self
            .world
            .lots
            .iter()
            .filter_map(|(&id, l)| (l.kind.road() && !l.built()).then_some(id));
        for id in self.world.plots.keys().copied().chain(streets) {
            if self.is_refit(id) {
                continue;
            }
            if let std::collections::btree_map::Entry::Vacant(entry) = works.sites.entry(id) {
                if let Some(project) = self.construction_plan(id) {
                    let mut project = project;
                    project.opened = Some(self.world.ticks);
                    entry.insert(project);
                }
            }
        }
        let opening = self.founding_phase();
        let shift = if opening { 7..21 } else { 8..18 };
        let workers = camp
            .people
            .iter()
            .filter_map(|(&id, p)| {
                (p.adult() && p.injured_until <= camp.hours && p.fatigue < 10).then_some(id)
            })
            .chain(self.world.economy.residents.iter().filter_map(|(&id, r)| {
                let hour = (self.minute() / 60 + 23) % 24;
                (shift.contains(&hour)
                    && (!opening || !self.resting_at(id, hour * 60))
                    && self.can_work(id, r.ancestry)
                    && !self.on_duty(id)
                    && !r.shopping
                    && !self.riding(id)
                    && !r.leisure
                    && !r.blocked
                    && r.target.is_none()
                    && !self
                        .working_hours(id)
                        .is_some_and(|s| s.contains(&(hour * 60))))
                .then_some(id)
            }));
        let mut candidates = workers.collect::<Vec<_>>();
        let daylight = shift.contains(&((self.minute() / 60 + 23) % 24));
        if daylight {
            let residents = &self.world.economy.residents;
            works.shift = Workforce {
                tick: self.world.ticks,
                people: camp.people.len() + residents.len(),
                adults: camp.people.values().filter(|p| p.adult()).count()
                    + residents
                        .iter()
                        .filter(|(id, r)| self.can_work(**id, r.ancestry))
                        .count(),
                employed: residents.values().filter(|r| r.job.is_some()).count(),
                farm_jobs: residents
                    .values()
                    .filter(|r| {
                        r.job.is_some_and(|j| {
                            self.world.lots.get(&j).is_some_and(|l| l.kind == Farms)
                        })
                    })
                    .count(),
                candidates: candidates.len(),
                ..Default::default()
            };
        }
        let owners = self.planned_families(camp);
        let gates = self.founding_gates(camp, &works, &owners);
        let route = if opening {
            self.starter_route(&works, &gates)
        } else {
            BTreeSet::new()
        };
        let mut order: Vec<_> = works.sites.keys().copied().collect();
        order.sort_by_key(|id| {
            let p = &works.sites[id];
            (
                // Shelter and its access cannot be displaced by a civic override.
                !((p.kind == Homes && owners.contains_key(id)) || gates.contains(id)),
                !p.priority,
                // After a day without a delivery or labor, the longest wait wins.
                std::cmp::Reverse(
                    if opening || p.kind.road() || p.idle_ticks(self.world.ticks) < 720 {
                        0
                    } else {
                        p.idle_ticks(self.world.ticks)
                    },
                ),
                match p.kind {
                    Homes if owners.contains_key(id) => 0,
                    Road | Stone if gates.contains(id) => 1,
                    Homes if opening => 8,
                    Homes => 2,
                    Farms if opening && self.total.open[0] == 0 => 2,
                    Industry if opening && self.total.open[2] == 0 => 4,
                    Farms if opening => 5,
                    Commerce if opening && self.total.open[1] == 0 => 3,
                    Commerce if opening => 5,
                    Road | Stone if route.contains(id) => 3,
                    Road | Stone if opening => 6,
                    _ if opening => 7,
                    Road | Stone => 3,
                    Farms => 4,
                    Commerce | Industry => 5,
                    _ => 6,
                },
                if opening {
                    0
                } else {
                    p.required.saturating_sub(p.minutes)
                },
                *id,
            )
        });

        let mut bids = Vec::new();
        for site in order {
            let p = works.sites.get_mut(&site).unwrap();
            if p.kind == Homes {
                p.owner = owners.get(&site).copied();
            }
            if opening
                && !p.priority
                && p.kind.road()
                && !gates.is_empty()
                && !gates.contains(&site)
            {
                p.workers.clear();
                continue;
            }
            if p.paused || p.minutes >= p.required {
                p.workers.clear();
                continue;
            }
            p.workers.clear();
            if !p.kind.road() && self.district(site).is_none() {
                if daylight {
                    works.shift.disconnected += 1;
                }
                continue;
            }
            if daylight {
                works.shift.projects += 1;
                works.shift.slots += usize::from(p.crew);
            }
            // Protect the opening sequence. Later, give each building a first
            // worker before filling extra slots.
            let protected = opening || p.priority || p.owner.is_some() || gates.contains(&site);
            for slot in 0..p.crew {
                bids.push((if protected { 0 } else { slot }, site));
            }
        }
        bids.sort_by_key(|&(slot, _)| slot);
        for (_, site) in bids {
            if candidates.is_empty() {
                break;
            }
            let p = &works.sites[&site];
            // Bid on urgent sites first. Qualified contractors and nearby workers
            // win ties, without double-booking a part-time resident.
            let trade = p.trade();
            let Some((index, &who)) = candidates.iter().enumerate().min_by_key(|&(_, id)| {
                let start = self
                    .world
                    .economy
                    .residents
                    .get(id)
                    .map_or(camp.site, |r| r.home);
                let travel =
                    (start % SIDE).abs_diff(site % SIDE) + (start / SIDE).abs_diff(site / SIDE);
                let fit = sourcing::trained(camp, &works.training, *id, trade);
                (u32::from(travel) + if fit { 0 } else { 12 }, *id)
            }) else {
                break;
            };
            candidates.swap_remove(index);
            works.offers.insert(who, site);
        }
        self.world.works = Some(works);
    }
    pub(super) fn staff_works(&mut self, camp: &mut settlers::Camp) {
        let Some(mut works) = self.world.works.take() else {
            return;
        };
        let mut shifts = std::mem::take(&mut works.offers)
            .into_iter()
            .filter(|(id, _)| {
                camp.people
                    .get(id)
                    .is_none_or(|p| p.duty == settlers::Duty::Build)
            })
            .collect::<Vec<_>>();
        // Workers are keyed by person, not project. A low worker ID must not
        // consume all the timber before a waiting family's carriers get a turn.
        let shelter = |p: &Project| p.kind == Homes && p.owner.is_some() && p.delivered < p.timber;
        shifts.sort_by_key(|&(_, id)| {
            let p = &works.sites[&id];
            (!shelter(p), !p.priority)
        });
        let mut reserve: u32 = shifts
            .iter()
            .map(|&(_, site)| site)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|id| &works.sites[&id])
            .filter(|p| shelter(p))
            .map(|p| p.timber - p.delivered)
            .sum();
        let mut teaching = BTreeMap::new();
        for (&site, p) in &works.sites {
            if p.delivered != p.timber || p.crew < 2 {
                continue;
            }
            let mut team = shifts.iter().filter(|(_, s)| *s == site).map(|(id, _)| *id);
            let trade = p.trade();
            let mentor = team
                .clone()
                .find(|&who| sourcing::trained(camp, &works.training, who, trade));
            let learner = team.find(|&who| !sourcing::trained(camp, &works.training, who, trade));
            if let (Some(m), Some(a)) = (mentor, learner) {
                teaching.insert(m, (a, trade));
            }
        }
        for (who, site) in shifts {
            if camp
                .people
                .get(&who)
                .is_some_and(|p| p.duty != settlers::Duty::Build)
            {
                continue;
            }
            let project = works.sites.get_mut(&site).unwrap();
            project.workers.push(who);
            if works.shift.tick == self.world.ticks {
                works.shift.assigned += 1;
            }
            let before = (project.minutes, project.delivered);
            if project.delivered == project.timber {
                let origin = self
                    .world
                    .economy
                    .residents
                    .get(&who)
                    .map_or(camp.site, |r| r.home);
                let skilled = sourcing::trained(camp, &works.training, who, project.trade());
                let slope = survey::scout(self, origin % PLANE, site % PLANE, camp.calendar_day())
                    .map_or(0, |s| s.slope);
                let travel = (origin % SIDE).abs_diff(site % SIDE)
                    + (origin % PLANE / SIDE).abs_diff(site % PLANE / SIDE);
                let equipped = camp.stores.tools > 0;
                let mut earned = work_minutes(skilled, equipped, self.weather(), slope, travel);
                let trade = project.trade();
                if !skilled && !teaching.values().any(|&(a, _)| a == who) && earned >= 30 {
                    // A full unaided practice shift teaches one tenth as much.
                    let n = &mut works.training.entry(who).or_default()[trade];
                    *n = n.saturating_add(1).min(120);
                }
                if let Some(&(learner, trade)) = teaching.get(&who) {
                    earned = sourcing::teach(
                        earned,
                        &mut works.training.entry(learner).or_default()[trade],
                    );
                }
                if equipped {
                    works.wear_minutes += earned;
                    if works.wear_minutes >= 7200 {
                        works.wear_minutes -= 7200;
                        camp.stores.tools -= 1;
                    }
                }
                project.minutes = project.minutes.saturating_add(earned).min(project.required);
            }
            if project.delivered < project.timber {
                let origin = self
                    .world
                    .economy
                    .residents
                    .get(&who)
                    .and_then(|r| self.world.plots.get(&r.home))
                    .map_or(camp.site, |p| p.front);
                let home = shelter(project);
                if let Some(cost) = self.collect_supplies(project, site) {
                    works.workshop_orders += 1;
                    works.workshop_cost += cost;
                } else {
                    project.deliver(self, camp, origin, if home { 0 } else { reserve });
                }
                if home {
                    reserve -= project.delivered - before.1;
                }
            }
            if before != (project.minutes, project.delivered) {
                project.last_progress = Some(self.world.ticks);
            }
        }
        self.world.works = Some(works);
    }
}
#[test]
fn phase366_real_shifts() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.enable_works();
    let mut camp =
        settlers::Camp::assemble(settlers::Scenario::Homesteaders, &mut c, 4500, 1, 2, false)
            .unwrap();
    for id in 4510..4520 {
        c.world.lots.insert(
            id,
            Lot {
                kind: Road,
                progress: 1,
            },
        );
        c.world
            .works
            .as_mut()
            .unwrap()
            .sites
            .insert(id, Project::plan(Road, 1, None).unwrap());
    }
    c.assign_works(&camp);
    let offers = &c.world.works.as_ref().unwrap().offers;
    assert_eq!(offers.len(), 4);
    assert!(offers.keys().all(|id| camp.people[id].adult()));
    camp.advance_hour(&c);
    c.staff_works(&mut camp);
    assert!(c
        .world
        .works
        .as_ref()
        .unwrap()
        .sites
        .values()
        .all(|p| p.workers.is_empty()));
}

impl Project {
    fn deliver(&mut self, city: &City, camp: &mut settlers::Camp, origin: Id, reserved: u32) {
        let remaining = self.timber - self.delivered;
        if remaining == 0 {
            return;
        }
        let heat = if !camp.people.is_empty()
            && camp.stores.fuel < 8
            && (camp.calendar_day() - 1) % 360 >= 270
        {
            2
        } else {
            0
        };
        let available = camp
            .stores
            .timber
            .saturating_sub(heat)
            .saturating_sub(reserved);
        if available == 0 {
            camp.cut_for_works(city, origin);
            return;
        }
        let load = available.min(remaining).min(4);
        camp.stores.timber -= load;
        self.delivered += load;
    }
}
#[test]
fn phase367_no_double_booking() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut camp = settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap();
    camp.stores.timber = 5;
    let mut a = Project::plan(Homes, 3, None).unwrap();
    let mut b = a.clone();
    a.deliver(&c, &mut camp, 4500, 0);
    b.deliver(&c, &mut camp, 4500, 0);
    assert_eq!((a.delivered, b.delivered, camp.stores.timber), (4, 1, 0));
    let count = camp.cut_for_works(&c, 4500);
    assert_eq!(count, camp.stores.timber);
}

impl Project {
    pub fn stage(&self) -> u8 {
        if self.delivered < self.timber || self.required == 0 {
            return 1;
        }
        1 + (self.minutes.saturating_mul(5) / self.required).min(5) as u8
    }
}
impl City {
    pub(super) fn work_stage_ready(&self, id: Id, progress: u8) -> bool {
        self.is_refit(id)
            || self.world.works.as_ref().is_none_or(|w| {
                w.sites.get(&id).is_some_and(|p| {
                    !p.paused && p.stage() > progress
                        // Labor is booked hourly. Show the crew working through
                        // its shift before the road opens to traffic.
                        && (!p.kind.road() || p.workers.is_empty()
                            || self.world.ticks % 30 + 1 >= u64::from(progress) * 6)
                })
            })
    }
    pub fn construction_status(&self, id: Id) -> Option<String> {
        let w = self.world.works.as_ref()?;
        let l = self.world.lots.get(&id)?;
        if l.progress == 0 || l.built() {
            return None;
        }
        let Some(p) = w.sites.get(&id) else {
            return Some("Waiting for first crew".into());
        };
        if p.paused {
            return Some("Work suspended".into());
        }
        if p.delivered < p.timber {
            let route = if let Some(shop) = p.last_supplier {
                if self.district(shop) != self.district(id)
                    || self.district(shop).is_none()
                    || !self.world.finance.firms.contains_key(&shop)
                    || self.premises(shop).closed
                {
                    "Supplier offline / hand work".to_owned()
                } else {
                    format!("Workshop {shop} / {} units", p.workshop_units)
                }
            } else if p.workers.is_empty() {
                "Waiting for carriers".to_owned()
            } else {
                "Gathering locally".to_owned()
            };
            return Some(format!(
                "Materials {} / {}   {route}",
                p.delivered, p.timber
            ));
        }
        let names = match floor(id) {
            1 => ["Cut rock", "Footings", "Shoring", "Vaulting", "Finish"],
            2 => ["Survey", "Anchors", "Platform", "Roof", "Finish"],
            _ => ["Clear", "Footings", "Frame", "Roof", "Finish"],
        };
        let stage = names[usize::from(l.progress - 1)];
        Some(format!(
            "{stage}   {} h left   Crew {}",
            (p.required - p.minutes).div_ceil(60),
            p.workers.len()
        ))
    }
}
#[test]
fn phase368_stages_require_deliveries_and_effort() {
    let mut p = Project::plan(Homes, 3, None).unwrap();
    p.minutes = p.required;
    assert_eq!(p.stage(), 1);
    p.delivered = p.timber;
    for step in 0..=5 {
        p.minutes = p.required * step / 5;
        assert_eq!(p.stage(), step as u8 + 1);
    }
}

/// Productive minutes at the standard rate. Longer walks displace work.
fn work_minutes(skilled: bool, tools: bool, weather: &str, slope: u8, travel: u16) -> u32 {
    let time = 60 - u32::from((travel / 2).min(50));
    let grade = 100 - u32::from(slope.min(60));
    let exposure = match weather {
        "Heavy rain" | "Storm" | "Hard frost" => 60,
        "Snow" | "Drought" => 80,
        _ => 100,
    };
    let skill = if skilled { 125 } else { 100 };
    let equipment = if tools { 100 } else { 55 };
    ((u64::from(time) * u64::from(grade) * exposure * skill * equipment / 100_000_000) as u32)
        .max(1)
}
#[test]
fn phase369_productive_time() {
    let base = work_minutes(false, true, "Sunny", 0, 0);
    assert_eq!(base, 60);
    assert!(work_minutes(false, false, "Sunny", 0, 0) < base);
    assert!(work_minutes(false, true, "Storm", 0, 0) < base);
    assert!(work_minutes(false, true, "Sunny", 40, 30) < base);
    assert!(work_minutes(true, true, "Sunny", 0, 0) > base);
}

impl City {
    pub fn direct_works(&mut self, id: Id, paused: bool, priority: bool) -> bool {
        let Some(p) = self.world.works.as_mut().and_then(|w| w.sites.get_mut(&id)) else {
            return false;
        };
        if p.minutes >= p.required {
            return false;
        }
        p.paused = paused;
        p.priority = priority;
        if paused {
            p.workers.clear();
        }
        true
    }
    pub(super) fn cancel_works(&mut self, id: Id) {
        let Some(w) = self.world.works.as_mut() else {
            return;
        };
        let Some(p) = w.sites.remove(&id) else { return };
        let used =
            (u64::from(p.minutes) * u64::from(p.timber)).div_ceil(u64::from(p.required.max(1)));
        let unused = u64::from(p.delivered).saturating_sub(used);
        if let Some(c) = self.world.camp.as_mut() {
            c.stores.timber += unused as u32;
        }
        w.written_off += u64::from(p.delivered) - unused;
    }
}
#[test]
fn phase370_cancel_once() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.enable_works();
    c.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap());
    let mut p = Project::plan(Homes, 3, None).unwrap();
    p.delivered = 6;
    p.minutes = p.required / 2;
    p.workers.push(1);
    c.world.works.as_mut().unwrap().sites.insert(4510, p);
    assert!(c.direct_works(4510, true, true));
    assert!(c.world.works.as_ref().unwrap().sites[&4510]
        .workers
        .is_empty());
    c.cancel_works(4510);
    c.cancel_works(4510);
    assert_eq!(c.world.camp.unwrap().stores.timber, 3);
    assert_eq!(c.world.works.unwrap().written_off, 3);
}

impl City {
    fn is_refit(&self, id: Id) -> bool {
        self.world
            .finance
            .housing
            .as_ref()
            .and_then(|m| m.vacancy(id, self.world.ticks))
            .is_some()
    }
}
#[test]
fn phase371_road_waits_for_labor() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.enable_works();
    c.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Homesteaders, &mut c, 4500, 1).unwrap());
    let id = tile(43, 46).unwrap();
    assert_eq!(c.edit(id, id, Road), 1);
    assert!(!c.world.lots[&id].built());
    assert_eq!(c.network[id as usize], SIZE);
    c.restore(&c.encode().unwrap()).unwrap();
    for _ in 0..1440 {
        c.step();
        if c.world.lots[&id].built() {
            break;
        }
    }
    assert!(c.world.lots[&id].built());
    assert_eq!(c.network[id as usize], id);
}

#[test]
fn phase372_founders_build_first_street() -> Result<(), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.world.family_plots = true;
    city.begin_frontier(0)?;
    assert!(city.world.works.is_some());
    let front = tile(43, 46).unwrap();
    assert_eq!(city.edit(front, tile(58, 46).unwrap(), Road), 16);
    assert_eq!(
        city.edit(tile(43, 47).unwrap(), tile(44, 49).unwrap(), Homes),
        6
    );
    assert!(city.world.camp.is_none());
    city.step();
    let ids = city
        .world
        .camp
        .as_ref()
        .unwrap()
        .people
        .keys()
        .copied()
        .collect::<Vec<_>>();
    assert_eq!(ids.len(), 6);
    let mut stages = std::collections::BTreeSet::new();
    let mut arrivals = Vec::new();
    let mut moved = 0;
    for i in 2..=7 * 720 {
        city.step();
        if i == 720 {
            assert_eq!(city.total.households, 2);
        }
        for lot in city
            .world
            .lots
            .values()
            .filter(|l| l.kind == Homes && l.progress > 0)
        {
            stages.insert(lot.progress);
        }
        if i % 30 == 0 {
            let mut working = std::collections::BTreeSet::new();
            for p in city.world.works.as_ref().unwrap().sites.values() {
                assert!(p.workers.iter().all(|id| working.insert(*id)));
            }
            let now = city.world.camp.as_ref().unwrap().home.moved.len();
            if now != moved {
                arrivals.push((i, now));
                moved = now;
            }
        }
        if i == 720 || i == 2160 {
            let save = city.encode()?;
            city.restore(&save)?;
        }
    }
    eprintln!("founder moves {arrivals:?}, stages {stages:?}");
    assert!(city.world.lots[&front].built());
    assert!(stages.len() >= 4);
    eprintln!(
        "plots {:?} sites {:?} cargo {:?} loan {:?}",
        city.world.plots,
        city.world.works,
        city.world.camp.as_ref().unwrap().cargo,
        city.world.camp.as_ref().unwrap().village.loan
    );
    assert!(ids
        .iter()
        .all(|id| city.world.economy.residents.contains_key(id)));
    assert_eq!(city.total.households, 2);
    let [joined, returned] = city.world.society.haven_traffic;
    assert_eq!(u64::from(city.total.people) + returned, 6 + joined);
    assert_eq!(city.world.settlement_source.as_ref().unwrap().arrived, 0);
    Ok(())
}
#[test]
fn phase372_scenarios_short_of_tools() -> Result<(), String> {
    for scenario in [
        settlers::Scenario::Merchants,
        settlers::Scenario::Wilderness,
    ] {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        let mut camp =
            settlers::Camp::assemble(scenario, &mut c, tile(48, 43).unwrap(), 1, 2, false)?;
        camp.cargo.tools = 0;
        c.world.camp = Some(camp);
        c.begin_frontier(0)?;
        let front = tile(43, 46).unwrap();
        c.edit(front, tile(45, 46).unwrap(), Road);
        c.edit(tile(43, 47).unwrap(), tile(44, 49).unwrap(), Homes);
        for _ in 0..7 * 720 {
            c.step();
        }
        assert!(c.world.lots[&front].built(), "{scenario:?}");
        let save = c.encode()?;
        c.restore(&save)?;
        eprintln!(
            "{scenario:?} households {}, stock {:?}, work {:?}",
            c.total.households,
            c.world.camp.as_ref().unwrap().stores,
            c.world.works.as_ref().unwrap().sites
        );
    }
    Ok(())
}

mod sourcing;
mod workforce;
pub use workforce::Workforce;

#[test]
fn founding_builders_open_home_gates_before_remote_roads() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.family_plots = true;
    c.start_frontier()?;
    let remote = tile(15, 44).unwrap();
    let front = tile(43, 46).unwrap();
    assert_eq!(c.edit(remote, remote + 12, Road), 13);
    assert_eq!(c.edit(front, front + 1, Road), 2);
    assert_eq!(c.edit(front + SIDE, front + 1 + 3 * SIDE, Homes), 6);
    let mut started = false;
    for _ in 0..720 * 8 {
        c.step();
        if c.total.households > 0 {
            break;
        }
        if !started {
            assert!(!c.world.lots[&remote].built());
            started = c
                .world
                .plots
                .keys()
                .any(|id| c.world.lots[id].kind == Homes);
        }
    }
    assert!(started && c.total.households > 0);
    assert!(c.world.lots[&front].built() && c.world.lots[&(front + 1)].built());
    Ok(())
}
