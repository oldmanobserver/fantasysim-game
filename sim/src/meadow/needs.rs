//! Read-only planning advice. Optional services are choices, never construction orders.
use super::*;
use services::Kind;
use Kind::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Zone(Use),
    Service(Kind),
    Castle(CastleKind),
}

#[derive(Debug)]
pub struct Need {
    pub category: &'static str,
    pub reason: String,
    pub detail: String,
    pub action: Plan,
    pub priority: Priority,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Shortage,
    Consider,
    Covered,
    Optional,
}
use Priority::*;

pub fn category(zone: Use) -> &'static str {
    match zone {
        Clinic => "Healthcare",
        School => "Education",
        _ => zone.label(),
    }
}

fn institution(k: Kind) -> &'static str {
    match k {
        TownHall => "Government",
        Bank | Mint | Vault => "Finance",
        Granary => category(Farms),
        Hospital => category(Clinic),
        University => category(School),
        Guild | Forge | GreatForge | Masons => category(Industry),
        Temple | Grove | Cathedral | SacredGrove | Ancestors | LifeTree => "Faith and culture",
        Watch => "Public safety",
        Fire => "Fire protection",
        Kitchen | Shelter => "Social welfare",
        Exchange | Merchants => category(Commerce),
        Moonwell | Druids => category(Clinic),
        Arena | Stadium | RaceTrack | RuneField | Archery | Pavilion => "Sports",
        Library | Academy | Archive | Runes | Engineering => "Research",
    }
}

#[derive(Default)]
pub struct PlanningTotals {
    pub tick: u64,
    pub missed: u32,
    pub first_short: Option<Id>,
    pub services: [ServiceTotals; 5],
    pub hungry: u32,
    pub beds: u32,
    pub extra: u32,
    pub building: u32,
}

#[derive(Default)]
pub struct ServiceTotals {
    /// Open sites and posted capacity differ from reachable, staffed places.
    pub open: u32,
    pub staffed: u32,
    pub queued: u32,
    pub nominal: u32,
    /// Residents covered locally, not visits or hospital admissions.
    pub covered: u32,
    pub demand: u32,
    pub capacity: u32,
    pub need: u32,
    pub gaps: u32,
    pub short: u32,
}

impl City {
    pub fn service_advice(&self, k: Kind) -> String {
        if let Some(sport) = sports::Sport::from_kind(k) {
            return if let Some(id) = self.next_sport(sport, None) {
                self.sport_status(id)
            } else {
                "Optional sport. Build beside a road.".into()
            };
        }
        let service = institution(k);
        let needs = self.city_needs();
        let row = needs
            .iter()
            .find(|r| r.category == service)
            .expect("category for each service");
        let status = if self
            .world
            .services
            .sites
            .values()
            .any(|s| s.kind == k && s.progress < 6)
        {
            "Under construction"
        } else if self
            .world
            .services
            .sites
            .values()
            .any(|s| s.kind == k && s.staff == 0 && s.demand > 0)
        {
            "Check staffing"
        } else if row.action == Plan::Service(k) && matches!(row.priority, Consider | Shortage) {
            "Recommended"
        } else if row.priority == Shortage {
            "Shortage in city"
        } else if self.staffed_count(k) > 0 {
            "Operating"
        } else {
            "Optional"
        };
        format!("{service}   {status}")
    }

    pub fn planning_totals(&self, network: Option<Id>) -> PlanningTotals {
        let mut beds = 0;
        let mut extra = 0;
        let meals = self.meal_signal(network);
        let mut building = 0;
        let mut seats = BTreeMap::<Id, [u32; 2]>::new();
        let mut extra_space = BTreeMap::<Id, [u32; 2]>::new();
        for site in self.world.services.sites.values() {
            if let Some(net) = site
                .road
                .map(|r| self.network[r as usize])
                .filter(|&n| n != SIZE)
            {
                let base = site.kind.capacity();
                match site.kind {
                    Hospital => extra_space.entry(net).or_default()[0] += base,
                    University | Library | Guild | Academy => {
                        extra_space.entry(net).or_default()[1] += base
                    }
                    _ => {}
                }
            }
        }
        for &id in self.world.plots.keys() {
            if network.is_some() && self.district(id) != network {
                continue;
            }
            let lot = self.world.lots[&id];
            match lot.kind {
                Homes if lot.built() => {
                    let room = self.household_room(id);
                    beds += room;
                    extra += self.family(id).0.saturating_sub(room);
                }
                Homes => building += 1,
                Clinic | School if lot.built() => {
                    let net = self.district(id).unwrap_or(SIZE);
                    if lot.kind == School && self.classrooms(id) {
                        extra_space.entry(net).or_default()[1] += self.capacity[4];
                    }
                    if lot.kind == Clinic {
                        if self.clinic_wing(id) == Some(services::Wing::Ward) {
                            extra_space.entry(net).or_default()[0] += self.capacity[3] / 2;
                        }
                        seats.entry(net).or_default()[0] += self.civic_capacity(id);
                    }
                }
                _ => {}
            }
        }
        for (_, net, n) in self.hospital_allocations() {
            seats.entry(net).or_default()[0] += n;
        }
        for (net, places) in self.learning_places() {
            seats.entry(net).or_default()[1] = places.count();
        }
        let services = std::array::from_fn(|i| {
            let mut capacity = 0;
            let mut need = 0;
            let mut gaps = 0;
            let mut short = 0;
            let mut row = ServiceTotals::default();
            for (&net, local) in &self.districts {
                if network.is_some_and(|selected| net != selected) {
                    continue;
                }
                let available = if i < 3 {
                    local.staffed[i] * self.effective_capacity(i)
                } else {
                    seats.get(&net).map_or(0, |v| v[i - 3])
                };
                capacity += available;
                row.open += local.open[i];
                row.staffed += local.staffed[i];
                row.queued += local.pending[i];
                let demand = if i == 4 { local.pupils } else { local.people };
                row.demand += demand;
                row.covered += available.min(demand);
                row.nominal += if i < 3 {
                    local.open[i] * self.capacity[i]
                } else {
                    (local.open[i] * self.capacity[i]
                        + extra_space.get(&net).map_or(0, |v| v[i - 3]))
                    .max(available)
                };
                // A hospital or improved clinic can already cover the estimated shortfall.
                let additional = if i < 3 {
                    local.needs[i]
                } else {
                    let unit = self.capacity[i].max(1);
                    let demand = if i == 4 { local.pupils } else { local.people };
                    // Never recommend construction to replace temporarily lost seats.
                    let existing =
                        local.open[i] * unit + extra_space.get(&net).map_or(0, |v| v[i - 3]);
                    let physical = existing.max(available) + local.pending[i] * unit;
                    short += demand.saturating_sub(available);
                    local.needs[i].min(demand.saturating_sub(physical).div_ceil(unit))
                };
                need += additional;
                gaps += u32::from(additional > 0);
            }
            ServiceTotals {
                capacity,
                need,
                gaps,
                short,
                ..row
            }
        });
        PlanningTotals {
            tick: meals.tick,
            missed: meals.missed,
            first_short: meals.first,
            services,
            hungry: meals.short,
            beds,
            extra,
            building,
        }
    }

    pub fn city_needs(&self) -> Vec<Need> {
        self.needs_from(self.planning_totals(None))
    }
    pub(super) fn needs_from(&self, totals: PlanningTotals) -> Vec<Need> {
        let d = &self.total;
        let mut rows = Vec::with_capacity(14);
        let PlanningTotals {
            services,
            hungry,
            beds,
            extra,
            building,
            ..
        } = totals;
        let waiting = self.world.society.waiting_families();
        let population = d.people;
        let pressure = self
            .world
            .settlement_source
            .as_ref()
            .map(|_| self.housing_pressure());
        let (priority, reason) =
            if let Some(r) = pressure.filter(|r| r.campers > 0 || r.displaced > 0) {
                if r.unplaced() > 0 {
                    (
                        Shortage,
                        format!("Families needing plots   {}", r.unplaced()),
                    )
                } else {
                    (Consider, "Waiting for completion".into())
                }
            } else if waiting > 0 {
                (Shortage, format!("Families waiting   {waiting}"))
            } else if extra > 0 {
                (Shortage, format!("Extra beds needed   {extra}"))
            } else if population == 0 {
                (Consider, "Zone beside a road".into())
            } else if beds == population {
                (Consider, "All beds occupied".into())
            } else {
                (Covered, format!("{population} of {beds} beds used"))
            };
        rows.push(Need{category:category(Homes),priority,reason,detail:format!("Families waiting   {waiting}     Extra beds needed   {extra}     Under construction   {building}"),action:Plan::Zone(Homes)});

        if let Some(r) = pressure {
            rows[0].detail=format!("Camp {} / Exposed {} / Displaced {} / Pending {} / Extra beds {} / First lease districts {} / In transit {}",r.campers,r.exposed,r.displaced,r.pending,r.overcrowded_beds,r.independent_districts,r.traveling);
        }
        if self.world.works.is_some() {
            rows[0].detail = self.housing_balance(beds, extra, building);
        }
        for (i, kind) in SERVICES.into_iter().enumerate() {
            let ServiceTotals {
                capacity,
                need,
                gaps,
                short,
                ..
            } = services[i];
            let (priority, reason) = if need > 0 {
                (Shortage, format!("Extra sites needed   {need}"))
            } else if d.open[i] > d.staffed[i] {
                (
                    Consider,
                    format!("Sites without staff   {}", d.open[i] - d.staffed[i]),
                )
            } else if d.pending[i] > 0 {
                (Covered, format!("Under construction   {}", d.pending[i]))
            } else if short > 0 {
                let cause = if self.finance_budget() < 100 || self.world.budgets.civic(kind) < 100 {
                    "Review funding"
                } else {
                    "Check access and staff"
                };
                (Consider, format!("{cause}   {short} short"))
            } else if i == 4 && d.pupils == 0 {
                (Optional, "No pupils waiting".into())
            } else if i == 4 {
                (Covered, format!("{} pupils   {capacity} places", d.pupils))
            } else if population > 0 && capacity == population {
                (Consider, "At capacity".into())
            } else if capacity == 0 {
                (Optional, "No current demand".into())
            } else {
                (Covered, format!("Capacity   {capacity} residents"))
            };
            let detail = if i == 3 {
                let h = &self.world.heritage;
                format!("Coverage {capacity}   Staffed {} of {}   Injury care today {}   Waiting {}   Districts short {gaps}",d.staffed[i],d.open[i],h.treated,h.waiting)
            } else if i == 4 {
                {
                    let ages = self.children_by_origin();
                    let housed = ages.values().map(|a| a[0]).sum::<u32>();
                    let camp = ages.values().map(|a| a[2]).sum::<u32>();
                    format!("Children {housed} housed + {camp} camp   Pupils {}   Places {capacity}   Staffed {}/{}   Building {}   Gaps {gaps}",d.pupils,d.staffed[i],d.open[i],d.pending[i])
                }
            } else {
                format!("Capacity   {capacity}     Staffed sites   {} of {}     Under construction   {}     Districts short   {gaps}",d.staffed[i],d.open[i],d.pending[i])
            };
            let detail = if self.world.works.is_some() {
                self.service_balance(i, &services[i])
            } else {
                detail
            };
            rows.push(Need {
                category: category(kind),
                priority,
                reason,
                detail,
                action: Plan::Zone(kind),
            });
        }

        let s = &self.world.services;
        // Planning milestones guide optional investment. They do not create artificial
        // resident demand or affect staffing, safety ratings or simulation budgets.
        let mut option = |k: Kind, suggest: bool, context: String, why: &str| {
            let built = self.staffed_count(k);
            let sites = s.sites.values().filter(|site| site.kind == k);
            let building = sites.clone().filter(|site| site.progress < 6).count();
            let idle = sites
                .clone()
                .filter(|site| site.progress == 6 && site.staff == 0)
                .count();
            let workers: usize = sites.map(|site| usize::from(site.staff)).sum();
            let (priority, reason) = if building > 0 {
                (Covered, format!("Under construction   {building}"))
            } else if idle > 0 {
                (Consider, format!("Idle sites   {idle}"))
            } else if built > 0 {
                (Covered, format!("Staffed sites   {built}"))
            } else if suggest && population > 0 {
                (Consider, context)
            } else {
                (Optional, "Optional".into())
            };
            rows.push(Need {
                category: institution(k),
                priority,
                reason,
                action: Plan::Service(k),
                detail: format!("{why}     Staffed sites   {built}     Workers   {workers}"),
            });
        };
        option(
            Watch,
            population >= 24 && s.safety < 50,
            format!("Safety   {} of 100", s.safety),
            "Watch houses improve street safety.",
        );
        option(
            Fire,
            d.households >= 8,
            format!("Homes to protect   {}", d.households),
            "Fire stations protect nearby buildings from lightning.",
        );
        option(
            Temple,
            population >= 24 && s.culture < 50,
            format!("Culture   {} of 100", s.culture),
            "Temples improve culture and provide relief.",
        );
        let welfare = if hungry > 0 { Kitchen } else { Shelter };
        let need_food = match hungry {
            0 => "Housing pressure".to_owned(),
            1 => "1 household needs food".to_owned(),
            count => format!("{count} households need food"),
        };
        option(
            welfare,
            hungry > 0 || waiting > 0 || extra > 0,
            need_food,
            welfare.benefit(),
        );
        option(
            TownHall,
            d.households >= 12,
            format!("Households   {}", d.households),
            "A town hall supports trust and government.",
        );
        option(
            Library,
            d.staffed[4] > 0
                && self.staffed_count(University) == 0
                && self.staffed_count(Academy) == 0,
            format!("Research points   {}", s.research),
            "A library builds on local schooling.",
        );
        option(
            Bank,
            d.staffed[1] + d.staffed[2] >= 4,
            format!("Trade sites   {}", d.staffed[1] + d.staffed[2]),
            "Banks support credit and commerce.",
        );

        let defenses = &self.world.castle.estates;
        let shelter = self.castle_shelter();
        let ready = |k| {
            defenses
                .values()
                .any(|e| e.kind == k && e.staff == k.required())
        };
        let (kind, wanted, why) = if !ready(CastleKind::Keep) {
            (
                CastleKind::Keep,
                self.threats_enabled(),
                "A keep provides patrols and early warning.",
            )
        } else if shelter < population {
            (CastleKind::Refuge, true, "A refuge adds emergency shelter.")
        } else {
            (
                CastleKind::Citadel,
                self.world.defense.active,
                "A citadel supplies defensive operations.",
            )
        };
        let present = defenses.values().any(|e| e.kind == kind);
        let (priority, reason) = if !self.threats_enabled() {
            (Optional, "Threats disabled".into())
        } else if present && !ready(kind) {
            (Consider, "Check roads and staffing".into())
        } else if wanted && !present && population > 0 {
            (
                Consider,
                if kind == CastleKind::Refuge {
                    format!("Shelter for {shelter} of {population}")
                } else if self.world.defense.active {
                    "Active threat".into()
                } else {
                    "No patrol keep".into()
                },
            )
        } else {
            (Covered, "No further action".into())
        };
        rows.push(Need {
            category: "Defence",
            priority,
            reason,
            detail: format!("{why}     Shelter for {shelter} of {population} residents"),
            action: Plan::Castle(kind),
        });
        if self.world.settlement_source.is_some() {
            let h = self.total.households;
            let sheltered = self
                .world
                .camp
                .as_ref()
                .is_none_or(|c| c.hungry == 0 && c.dry == 0);
            let peaceful =
                !self.world.defense.active && self.world.wilds.militia.wounded.is_empty();
            if h == 0 && peaceful && sheltered {
                for row in &mut rows {
                    if matches!(
                        row.action,
                        Plan::Service(_) | Plan::Zone(School | Clinic) | Plan::Castle(_)
                    ) {
                        row.priority = Optional;
                        row.reason = "Informal care and watch".into();
                        row.detail =
                            "Use the camp roster to check duties before opening a public site."
                                .into();
                    }
                }
            }
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortfall_measures_physical_places_even_in_arrears() {
        let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
        c.total.people = 633;
        c.total.pupils = 142;
        c.total.needs = [0, 0, 0, 3, 2];
        c.districts.insert(0, c.total.clone());
        c.world.finance.arrears = 1331;
        assert_eq!(c.effective_capacity(4), 75);
        let t = c.planning_totals(None);
        assert_eq!((t.services[3].need, t.services[4].need), (3, 2));
        let d = c.districts.get_mut(&0).unwrap();
        d.open = [0, 0, 0, 3, 1];
        d.pending[4] = 1;
        let t = c.planning_totals(None);
        assert_eq!((t.services[3].need, t.services[4].need), (0, 0));
    }
    fn town() -> City {
        City::new_game(46, [36, 12, 16, 30, 24])
    }

    #[test]
    fn city_needs_includes_all_services_without_creating_mandates() {
        let city = town();
        let rows = city.city_needs();
        assert_eq!(rows.len(), 14);
        assert_eq!(rows[0].category, Homes.label());
        for row in rows.iter().skip(1) {
            assert_eq!(row.priority, Optional, "{}", row.category);
        }
        for k in services::ALL.into_iter().chain(services::SIGNATURES) {
            assert!(city.service_advice(k).starts_with(institution(k)));
        }
    }

    #[test]
    fn city_needs_uses_existing_demand_and_keeps_ratings_separate() {
        let mut city = town();
        city.total.people = 24;
        city.total.households = 6;
        city.total.needs = [0, 1, 2, 0, 0];
        city.districts.insert(0, city.total.clone());
        city.world.services.culture = 19;
        let rows = city.city_needs();
        let lookup = |kind| {
            rows.iter()
                .find(|row| row.action == Plan::Zone(kind))
                .unwrap()
        };
        assert_eq!(lookup(Commerce).reason, "Extra sites needed   1");
        assert_eq!(lookup(Industry).reason, "Extra sites needed   2");
        assert_eq!(lookup(Clinic).priority, Consider);
        assert!(city.service_advice(Temple).contains("Recommended"));
        city.world.services.culture = 85;
        assert!(city.service_advice(Temple).contains("Optional"));
        city.world.defense.threats = true;
        assert_eq!(city.city_needs().last().unwrap().priority, Consider);
        city.world.defense.threats = false;
        assert_eq!(city.city_needs().last().unwrap().priority, Optional);
    }
}
