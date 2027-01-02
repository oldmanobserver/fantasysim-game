//! Read-only council figures. Keep current deprivation separate from forecasts.
use super::*;
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MealSignal {
    pub tick: u64,
    pub short: u32,
    pub first: Option<Id>,
    pub missed: u32,
}
impl City {
    pub fn meal_signal(&self, network: Option<Id>) -> MealSignal {
        let e = &self.world.economy;
        let mut r = MealSignal {
            tick: self.world.ticks,
            ..Default::default()
        };
        for &id in self.world.plots.keys() {
            if network.is_some() && self.district(id) != network {
                continue;
            }
            let l = self.world.lots[&id];
            if l.kind == Homes && l.built() && self.hungry(id) {
                r.first.get_or_insert(id);
                r.short += 1;
            }
        }
        if e.relief.missed > 0 {
            r.missed = if network.is_none() {
                e.relief.missed
            } else {
                e.relief
                    .last_shortage
                    .iter()
                    .filter(|(h, _)| self.district(**h) == network)
                    .map(|(_, n)| *n)
                    .sum()
            };
        }
        r
    }
}
#[test]
fn phase413_seats_are_not_visits() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.total.people = 60;
    city.total.pupils = 21;
    city.total.open[3] = 2;
    city.total.pending[4] = 1;
    city.districts.insert(0, city.total.clone());
    let s = city.planning_totals(None);
    let care = &s.services[3];
    assert_eq!((care.nominal, care.covered, care.short), (60, 0, 60));
    assert_eq!((s.services[4].demand, s.services[4].queued), (21, 1));
    assert_eq!(s.tick, city.meal_signal(None).tick);
}

use needs::{Need, Plan, Priority};
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Urgency {
    Critical,
    Shortage,
    Emerging,
    Investment,
    Satisfied,
    Optional,
}
impl Urgency {
    pub fn label(self) -> &'static str {
        match self {
            Self::Critical => "Critical",
            Self::Shortage => "Shortage",
            Self::Emerging => "Emerging demand",
            Self::Investment => "Investment opportunity",
            Self::Satisfied => "Satisfied",
            Self::Optional => "Optional",
        }
    }
}
#[derive(Debug)]
pub struct Advice {
    pub row: Need,
    pub urgency: Urgency,
    pub remedy: Remedy,
    pub price: i64,
}
impl City {
    pub fn briefing(&self) -> Vec<Advice> {
        let totals = self.planning_totals(None);
        let missed = totals.missed;
        let hungry = totals.hungry;
        let care = totals.services[3].short;
        let pupils = totals.services[4].short;
        let housing = self.housing_pressure();
        let camp = self.world.camp.as_ref().filter(|c| !c.people.is_empty());
        let suffering = camp.is_some_and(|c| c.hungry > 0 || c.dry > 0 || c.winter.abandoned);
        let mut rows = Vec::new();
        for mut row in self.needs_from(totals) {
            use Urgency::*;
            let urgency = match row.action {
                Plan::Zone(Farms) if missed > 0 || suffering => {
                    row.reason = if missed > 0 {
                        format!("{missed} missed portions")
                    } else {
                        "Camp needs relief".into()
                    };
                    Critical
                }
                Plan::Zone(Farms) if hungry > 0 => {
                    row.reason = format!("{hungry} homes short next");
                    Shortage
                }
                Plan::Zone(Homes) if housing.unplaced() > 0 || housing.overcrowded_beds > 0 => {
                    Shortage
                }
                Plan::Zone(Clinic) if care > 0 && self.world.heritage.waiting > 0 => Shortage,
                Plan::Zone(School) if pupils > 0 => Shortage,
                Plan::Castle(_) => Optional,
                _ => match row.priority {
                    Priority::Covered => Satisfied,
                    Priority::Optional => Optional,
                    Priority::Shortage if row.action == Plan::Zone(Homes) => Shortage,
                    _ => Investment,
                },
            };
            let (remedy, price) = self.remedy_for(&row, urgency);
            let urgency = if urgency == Urgency::Investment && self.sustained(row.action) {
                Urgency::Emerging
            } else {
                urgency
            };
            rows.push(Advice {
                row,
                urgency,
                remedy,
                price,
            });
        }
        rows.sort_by_key(|a| a.urgency);
        rows
    }
}
#[test]
fn phase414_harm_beats_investment() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.economy.relief.missed = 3;
    let rows = c.briefing();
    assert_eq!(rows[0].urgency, Urgency::Critical);
    assert_eq!(rows[0].row.action, Plan::Zone(Farms));
    assert!(rows
        .iter()
        .filter(|a| matches!(a.row.action, Plan::Castle(_)))
        .all(|a| a.urgency == Urgency::Optional));
    c.world.economy.relief.missed = 0;
    assert!(c.briefing().iter().all(|a| a.urgency != Urgency::Critical));
}

impl City {
    pub(super) fn service_balance(&self, i: usize, s: &needs::ServiceTotals) -> String {
        let first = format!(
            "Open {} / staffed {} / queued {} / extra sites {}",
            s.open, s.staffed, s.queued, s.need
        );
        let second = if i == 0 {
            let r = self.provision_audit();
            format!(
                "Short homes {} / missed {} / carts {} / baskets {}",
                r.short_homes, r.missed, r.freight, r.baskets
            )
        } else {
            let measure = if i == 4 { "Pupils" } else { "People" };
            format!(
                "{measure} {} / nominal {} / usable {} / local gap {}",
                s.demand,
                s.nominal,
                s.capacity,
                s.demand.saturating_sub(s.covered)
            )
        };
        format!("{first}\n{second}")
    }
    pub(super) fn housing_balance(&self, beds: u32, extra: u32, building: u32) -> String {
        let h = self.housing_pressure();
        let crowded = self
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| self.family(r.home).0 > self.household_room(r.home));
        let first = if let Some((&id, r)) = crowded {
            let n = self.family(r.home).0 - self.household_room(r.home);
            format!(
                "{} at {},{} / {n} beds short",
                self.resident_name(id),
                r.home % SIDE,
                r.home % PLANE / SIDE
            )
        } else if let Some(camp) = self.world.camp.as_ref().filter(|c| !c.people.is_empty()) {
            let reservations = self.planned_families(camp);
            let p = camp
                .people
                .values()
                .find(|p| !reservations.values().any(|f| *f == p.family))
                .unwrap_or_else(|| camp.people.values().next().unwrap());
            let claim = reservations
                .iter()
                .find(|(_, f)| **f == p.family)
                .map_or_else(
                    || "no plot reserved".into(),
                    |(&id, _)| format!("reserved {},{}", id % SIDE, id % PLANE / SIDE),
                );
            format!("{} / {claim} / {} waiting", p.name, h.unplaced())
        } else {
            format!("Beds {beds} / extra needed {extra} / building {building}")
        };
        let empty =
            beds.saturating_sub((self.world.economy.residents.len() as u32).saturating_sub(extra));
        format!(
            "{first}\nSpare beds {empty} / building {building} / reserved {} / unplaced {}",
            h.pending,
            h.unplaced()
        )
    }
}
#[test]
fn phase415_count_reserved_homes() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let camp = settlers::Camp::new(
        settlers::Scenario::Homesteaders,
        &mut c,
        tile(48, 43).unwrap(),
        1,
    )
    .unwrap();
    c.world.camp = Some(camp);
    c.begin_frontier(0).unwrap();
    let h = c.housing_balance(0, 0, 0);
    assert!(h.contains("Mira") && h.contains("unplaced 2"), "{h}");
    let s = needs::ServiceTotals {
        demand: 31,
        covered: 30,
        ..Default::default()
    };
    assert!(c.service_balance(3, &s).contains("gap 1"));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Remedy {
    Restock,
    Hire,
    Repair,
    Route,
    Prioritize,
    Relief,
    Funding,
    Develop,
    Monitor,
}
impl Remedy {
    pub fn label(self) -> &'static str {
        match self {
            Self::Restock => "Restock market",
            Self::Hire => "Find workers",
            Self::Repair => "Repair damage",
            Self::Route => "Restore route",
            Self::Prioritize => "Check queue",
            Self::Relief => "Food relief",
            Self::Funding => "Review funds",
            Self::Develop => "Build",
            Self::Monitor => "Review",
        }
    }
}
impl City {
    fn remedy_for(&self, row: &Need, urgency: Urgency) -> (Remedy, i64) {
        use Remedy::*;
        let cost = match row.action {
            Plan::Zone(k) => finance::cost(k),
            Plan::Service(k) => i64::from(self.service_price(k)),
            Plan::Castle(k) => k.price(),
        };
        let can_pay = self.world.finance.unlimited || self.world.finance.available() >= cost;
        let open = if cost > 0 && !can_pay {
            Funding
        } else {
            Develop
        };
        let Plan::Zone(k) = row.action else {
            return (
                if matches!(urgency, Urgency::Optional | Urgency::Satisfied) {
                    Monitor
                } else {
                    open
                },
                cost,
            );
        };
        if self
            .world
            .lots
            .iter()
            .any(|(&id, l)| l.kind == k && self.disaster_work(id).is_some())
        {
            return (Repair, cost);
        }
        if k == Farms && matches!(urgency, Urgency::Critical | Urgency::Shortage) {
            let e = &self.world.economy;
            let cut = e.deliveries.values().any(|d| d.blocked)
                || self
                    .short_homes()
                    .first()
                    .is_some_and(|&h| self.district(h).is_none() || self.unreachable_meals(h) > 0);
            return (
                if cut {
                    Route
                } else if urgency == Urgency::Critical {
                    Relief
                } else if self.total.open[1] > self.total.staffed[1] {
                    Hire
                } else {
                    Restock
                },
                cost,
            );
        }
        if let Some(i) = SERVICES.iter().position(|kind| *kind == k) {
            if self.total.open[i] > self.total.staffed[i] {
                return (Hire, cost);
            }
            if self.total.pending[i] > 0 {
                return (Prioritize, cost);
            }
            if i >= 3 && (self.finance_budget() < 100 || self.world.budgets.civic(k) < 100) {
                return (Funding, cost);
            }
        } else if k == Homes
            && self.housing_pressure().pending > 0
            && self.housing_pressure().unplaced() == 0
        {
            return (Prioritize, cost);
        }
        (
            if matches!(urgency, Urgency::Satisfied | Urgency::Optional) {
                Monitor
            } else {
                open
            },
            cost,
        )
    }
}
#[test]
fn phase416_idle_site_before_new_zoning() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.total.open[1] = 1;
    let a = c
        .briefing()
        .into_iter()
        .find(|a| a.row.action == Plan::Zone(Commerce))
        .unwrap();
    assert_eq!(a.remedy, Remedy::Hire);
    c.world.economy.relief.missed = 2;
    assert_eq!(c.briefing()[0].remedy, Remedy::Relief);
}

/// Sample at actual serving times. The simulation owns incident identity so
/// reopening the same save or pausing cannot turn one gap into many notices.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Incidents {
    pub start: Option<u64>,
    pub last: u64,
    pub recovered: Option<u64>,
    pub peak_missed: u32,
    pub count: u64,
    trends: [u8; 5],
}
impl Incidents {
    fn observe(&mut self, s: MealSignal, needs: [u32; 5]) {
        if s.tick <= self.last {
            return;
        }
        self.last = s.tick;
        for (n, value) in self.trends.iter_mut().zip(needs) {
            *n = if value == 0 { 0 } else { n.saturating_add(1) };
        }
        if s.missed > 0 || s.short > 0 {
            if self.start.is_none() {
                self.start = Some(s.tick);
                self.count = self.count.saturating_add(1);
                self.peak_missed = 0;
                self.recovered = None;
            }
            self.peak_missed = self.peak_missed.max(s.missed);
        } else if self.start.take().is_some() {
            self.recovered = Some(s.tick);
        }
    }
}
impl City {
    pub(super) fn record_supply(&mut self) {
        let meals = self.meal_signal(None);
        if let Some(works) = self.world.works.as_mut() {
            works.history.observe(meals, self.total.needs);
        }
    }
    fn sustained(&self, action: Plan) -> bool {
        let Plan::Zone(kind) = action else {
            return false;
        };
        SERVICES.iter().position(|k| *k == kind).is_some_and(|i| {
            self.total.needs[i] > 0
                && self
                    .world
                    .works
                    .as_ref()
                    .is_some_and(|w| w.history.trends[i] >= 8)
        })
    }
    pub fn food_history(&self) -> Option<String> {
        let h = &self.world.works.as_ref()?.history;
        let tick = h.start.or(h.recovered)?;
        let state = if h.start.is_some() {
            "since"
        } else {
            "cleared"
        };
        Some(format!(
            "Food #{} {state} day {} / peak missed {}",
            h.count,
            (tick + 240) / 720 + 1,
            h.peak_missed
        ))
    }
}
#[test]
fn phase417_interrupt_once() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.begin_frontier(0).unwrap();
    for _ in 0..96 {
        c.step();
    }
    let mut h = Incidents::default();
    for t in 1..=8 {
        let sample = MealSignal {
            tick: t * 96,
            missed: if t == 1 { 4 } else { 1 },
            ..Default::default()
        };
        h.observe(sample, [1; 5]);
        h.observe(sample, [1; 5]);
        h = serde_json::from_slice(&serde_json::to_vec(&h).unwrap()).unwrap();
    }
    assert_eq!((h.count, h.peak_missed, h.trends[0]), (1, 4, 8));
    h.observe(
        MealSignal {
            tick: 9 * 96,
            ..Default::default()
        },
        [0; 5],
    );
    assert_eq!((h.start, h.recovered, h.trends[0]), (None, Some(9 * 96), 0));
    let bytes = c.encode().unwrap();
    c.restore(&bytes).unwrap();
    assert_eq!(c.world.works.unwrap().history.last, 96);
}

impl City {
    pub fn project_timeline(&self, id: Id) -> Option<String> {
        let p = self.world.works.as_ref()?.sites.get(&id)?;
        let elapsed = p.opened.map_or_else(
            || "Earlier".into(),
            |t| format!("{}h elapsed", self.world.ticks.saturating_sub(t) / 30),
        );
        let name = p.workers.first().copied().or(p.owner).map_or_else(
            || "Unassigned".into(),
            |id| {
                self.world
                    .camp
                    .as_ref()
                    .and_then(|c| c.people.get(&id))
                    .map_or_else(|| self.resident_name(id), |p| p.name.clone())
            },
        );
        let state = if p.paused {
            "paused".into()
        } else if p.delivered < p.timber {
            self.construction_status(id)
                .unwrap_or_else(|| format!("need {} materials", p.timber - p.delivered))
        } else if p.workers.is_empty() {
            "awaiting crew".into()
        } else {
            format!(
                "{} worker-hours left",
                p.required.saturating_sub(p.minutes).div_ceil(60)
            )
        };
        Some(format!("{name} / {elapsed} / {state}"))
    }
}
#[test]
fn phase418_no_false_finish_date() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.begin_frontier(1).unwrap();
    let mut p = works::Project::plan(Homes, 3, None).unwrap();
    p.opened = Some(0);
    c.world.ticks = 300;
    c.world.works.as_mut().unwrap().sites.insert(3, p);
    let line = c.project_timeline(3).unwrap();
    assert!(line.contains("10h elapsed") && line.contains("materials"));
    assert!(c.arrival_timeline().unwrap().contains("regional"));
}

#[test]
fn phase419_briefing_quotes_civic_costs() {
    let c = City::new_game(46, [36, 12, 16, 30, 24]);
    let rows = c.briefing();
    assert!(rows.windows(2).all(|w| w[0].urgency <= w[1].urgency));
    assert_eq!(
        rows.iter()
            .find(|a| a.row.action == Plan::Zone(Clinic))
            .unwrap()
            .price,
        finance::cost(Clinic)
    );
}
