//! A coach belongs to a town. Roads and border crossings share the same
//! address space, so changing the active district never restarts a trip.
use super::*;
#[path = "commute.rs"]
mod commute;
use std::{cmp::Reverse, collections::BinaryHeap};
pub(super) type Node = (u16, Id);
pub type Vehicle = (Id, Id, f32, &'static str, Option<u64>, u16);
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow::province) struct Traffic {
    pub(super) fleet: Vec<Rig>,
    #[serde(default)]
    pub(super) docks: Vec<water::DockCall>,
    #[serde(default)]
    pub(super) notes: BTreeMap<u16, (u16, i64, u64)>,
    #[serde(default)]
    pub(super) journal: std::collections::VecDeque<(Wagon, u64, Id, u64, u64)>,
    #[serde(default)]
    pub(super) receipts: BTreeMap<u16, (Wagon, u64, Id)>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Rig {
    pub(super) vehicle: Option<Conveyance>,
    pub(super) road: Vec<Node>,
    pub(super) index: usize,
    #[serde(default)]
    pub(super) teammates: Vec<u64>,
    pub(super) passenger: Option<u64>,
    pub(super) driver: Option<u64>,
    #[serde(default)]
    pub(super) sale: Option<horses::Sale>,
    #[serde(default)]
    pub(super) outing: passengers::Outing,
    #[serde(default)]
    pub(super) venue: Option<Id>,
    #[serde(default)]
    pub(super) tools: bool,
    pub(super) returning: bool,
    pub(super) wait: u16,
}
impl Rig {
    pub(super) fn helper(&self) -> Option<u64> {
        Some(self.vehicle.as_ref()?.rescue?.0)
    }
    pub(super) fn current(&self) -> Node {
        self.road[self.index]
    }
    pub(super) fn next(&self) -> Node {
        if self.wait > 0 {
            return self.current();
        }
        let i = if self.returning {
            self.index.saturating_sub(1)
        } else {
            self.index + 1
        };
        self.road.get(i).copied().unwrap_or_else(|| self.current())
    }
    pub(super) fn label(&self) -> &'static str {
        if matches!(self.outing, passengers::Outing::Barge) && river_tile(self.current().1) {
            if self.returning {
                "Empty barge"
            } else {
                "Barge"
            }
        } else if self.sale.is_some() {
            "Horse sale"
        } else if self.vehicle.as_ref().is_some_and(|v| v.private) {
            "Private carriage"
        } else if self.vehicle.as_ref().is_some_and(|v| v.covered) {
            if self.returning {
                "Empty covered wagon"
            } else {
                "Covered wagon"
            }
        } else if self.passenger.is_some() {
            "Coach"
        } else if self.returning {
            "Empty cart"
        } else if self.tools {
            "Tools"
        } else {
            "Wagon"
        }
    }
}
impl Rig {
    // Loading rules stay attached to the vehicle on its empty return.
    fn manifest(&self) -> String {
        if self.sale.is_some() {
            return "Trained horse".into();
        }
        let load = if self.returning {
            0
        } else if self.tools {
            specialty::CRATE
        } else {
            u64::from(LOAD)
        };
        if self.passenger.is_some() {
            if self.vehicle.as_ref().is_some_and(|v| v.private) {
                return format!("Private {}", self.outing.label());
            }
            let seats = self.vehicle.as_ref().map_or(0, Conveyance::seats);
            format!(
                "{} {}/{}",
                self.outing.label(),
                self.riders().count(),
                seats
            )
        } else if self.tools {
            format!(
                "{} {load}/{}",
                if self
                    .vehicle
                    .as_ref()
                    .is_some_and(|v| v.body == economy::production::Good::Cart)
                {
                    "Tool cart"
                } else {
                    "Tool van"
                },
                specialty::CRATE
            )
        } else if matches!(self.outing, passengers::Outing::Barge) {
            format!("River grain {load}/{LOAD}")
        } else if matches!(self.outing, passengers::Outing::Aid) {
            format!("Relief {load}/{LOAD}")
        } else {
            format!("Grain wagon {load}/{LOAD}")
        }
    }
}

#[test]
fn freight_body_retains_capacity_on_return() -> Result<(), String> {
    let (mut c, _, _) = market::pair()?;
    c.clear_markets();
    let mut r = c.rigs()[0].clone();
    assert_eq!(r.manifest(), "Grain wagon 8/8");
    r.returning = true;
    assert_eq!(r.manifest(), "Grain wagon 0/8");
    Ok(())
}
impl Traffic {
    pub(super) fn valid(&self, s: &State) -> bool {
        if !self.notes.iter().all(|(&buyer, &(seller, amount, _))| {
            buyer != seller
                && s.epochs.contains_key(&buyer)
                && s.epochs.contains_key(&seller)
                && (1..=i64::from(LOAD)).contains(&amount)
        }) {
            return false;
        }
        let mut tickets = std::collections::BTreeSet::new();
        if !self.fleet.iter().all(|r| {
            !r.road.is_empty()
                && r.vehicle.as_ref().is_some_and(|v| {
                    v.sound()
                        && (if r.passenger.is_some() {
                            r.riders().count() <= v.seats()
                        } else if r.tools {
                            v.pieces(economy::production::Good::Iron) >= specialty::CRATE as u32
                        } else {
                            v.body == economy::production::Good::Wagon
                        })
                        && v.rescue
                            .is_none_or(|(_, pos, _)| pos <= r.index && v.remaining == 0)
                })
                && r.driver.is_some()
                && r.riders()
                    .chain(r.driver)
                    .chain(r.helper())
                    .all(|id| tickets.insert((r.road[0].0, id)))
                && r.sale.as_ref().is_none_or(|s| {
                    s.animal.ready() && !r.returning && !r.tools && r.passenger.is_none()
                })
                && (r.teammates.is_empty()
                    || (r.teammates.len() == 6
                        && r.riders().collect::<std::collections::BTreeSet<_>>().len() == 7))
                && r.index < r.road.len()
                && r.road.len() >= 2
                && r.road
                    .iter()
                    .all(|&(a, b)| s.epochs.contains_key(&a) && b < PLANE)
                && r.road.windows(2).all(|w| {
                    let position = |(a, b)| s.size.global(a, b).unwrap();
                    let (x, y, _) = position(w[0]);
                    let (u, v, _) = position(w[1]);
                    x.abs_diff(u) + y.abs_diff(v) == 1
                        || (matches!(r.outing, passengers::Outing::Barge)
                            && y.abs_diff(v) == 1
                            && w[0].0.abs_diff(w[1].0) == s.size.side()
                            && water::seam(w[0], w[1]))
                })
        }) {
            return false;
        }
        let mut assigned = std::collections::BTreeSet::new();
        self.docks.iter().all(|call| {
            self.fleet
                .iter()
                .any(|rig| call.matches(rig) && assigned.insert((rig.road[0].0, rig.driver)))
                && tickets.insert((call.town, call.hand))
        })
    }
}
pub(super) fn open(c: &City, i: Id) -> bool {
    c.world
        .lots
        .get(&i)
        .is_some_and(|l| l.kind.road() && l.built())
        && c.cart_open(i)
}
impl City {
    pub(super) fn route(&self, start: Node, end: Node) -> Option<Vec<Node>> {
        self.route_to_camp(start, end, false)
    }
    pub(super) fn route_to_camp(&self, start: Node, end: Node, relief: bool) -> Option<Vec<Node>> {
        let size = self.region_size()?;
        let origin = self.regional_city(start.0)?;
        if !(open(origin, start.1) || relief && start.0 == end.0 && aid::trail(origin, start.1)) {
            return None;
        }
        let mut pred = BTreeMap::from([(start, start)]);
        let mut best = BTreeMap::from([(start, 0u32)]);
        let mut q = BinaryHeap::from([Reverse((0u32, start))]);
        let mut congestion = BTreeMap::<Node, u32>::new();
        for rig in self.rigs() {
            *congestion.entry(rig.current()).or_default() += 16;
        }
        while let Some(Reverse((cost, n))) = q.pop() {
            if best[&n] != cost {
                continue;
            }
            if n == end {
                let mut path = vec![end];
                let mut at = end;
                while at != start {
                    at = pred[&at];
                    path.push(at);
                }
                path.reverse();
                return Some(path);
            }
            let (x, z, _) = size.global(n.0, n.1)?;
            for (a, b) in [
                (x + 1, z),
                (x.wrapping_sub(1), z),
                (x, z + 1),
                (x, z.wrapping_sub(1)),
            ] {
                let Some(next) = size.address(a, b, 0) else {
                    continue;
                };
                if best.get(&next).is_none_or(|&old| old > cost + 8)
                    && self.regional_city(next.0).is_some_and(|c| {
                        open(c, next.1) || (relief && next.0 == end.0 && aid::trail(c, next.1))
                    })
                {
                    let c = self.regional_city(next.0)?;
                    let rough = c.world.lots.get(&next.1).is_none_or(|l| l.kind == Road);
                    let wet = matches!(c.weather(), "Heavy rain" | "Storm" | "Snow");
                    let dark = !(360..1200).contains(&c.minute());
                    let grade = survey::scout(c, next.1, next.1, c.day() as u32)
                        .map_or(0, |s| u32::from(s.slope) / 12);
                    let candidate = cost
                        + 8
                        + grade
                        + if rough {
                            4 + 4 * u32::from(wet) + 2 * u32::from(dark)
                        } else {
                            0
                        }
                        + congestion.get(&next).copied().unwrap_or_default();
                    if best.get(&next).is_none_or(|&old| candidate < old) {
                        best.insert(next, candidate);
                        pred.insert(next, n);
                        q.push(Reverse((candidate, next)));
                    }
                }
            }
        }
        None
    }
    pub fn journey_path(&self, from: u16, to: u16) -> Option<Vec<Node>> {
        let gateway = |site, export| {
            let c = self.regional_city(site)?;
            let id = terminal(c, export)
                .and_then(|shop| c.door(shop))
                .or_else(|| {
                    c.world
                        .lots
                        .range(..PLANE)
                        .find_map(|(&i, _)| open(c, i).then_some(i))
                })?;
            Some((site, id))
        };
        self.route(gateway(from, true)?, gateway(to, false)?)
    }
    pub(super) fn rigs(&self) -> &[Rig] {
        self.province
            .as_ref()
            .map_or(&[], |p| &p.state.traffic.fleet)
    }
    pub fn regional_markers(&self) -> Vec<(f32, f32)> {
        let Some(size) = self.region_size() else {
            return vec![];
        };
        let width = f32::from(SIDE) * f32::from(size.side());
        self.rigs()
            .iter()
            .filter_map(|r| {
                let (site, i) = r.current();
                let (x, z, _) = size.global(site, i)?;
                Some(((x as f32 + 0.5) / width, (z as f32 + 0.5) / width))
            })
            .collect()
    }
    pub fn stable_duty(&self, home: u16, id: u64) -> Option<&'static str> {
        if self
            .dock_workers()
            .any(|(s, who, _, _)| s == home && who == id)
        {
            return Some("Working the landing");
        }
        let r = self
            .rigs()
            .iter()
            .find(|r| r.road[0].0 == home && r.driver == Some(id))?;
        Some(if self.approaching(r).is_some() {
            "Walking to stable"
        } else if r.index == 0 && r.returning {
            "Unhitching and watering"
        } else if r.at_bay() {
            "Tending team at stop"
        } else if r.index == 0 && r.wait > 0 {
            "Harnessing team"
        } else if r.vehicle.as_ref().is_some_and(|v| v.remaining == 0) {
            "Waiting for repairs"
        } else if r.wait > 0 {
            "Resting the team"
        } else if matches!(r.outing, passengers::Outing::Barge) && river_tile(r.current().1) {
            "Piloting barge"
        } else {
            "Driving"
        })
    }
    pub fn freight_journal(&self, site: u16) -> Vec<String> {
        let Some(p) = self.province.as_ref() else {
            return Vec::new();
        };
        let mut rows = vec![];
        for &w in self
            .wagons()
            .iter()
            .filter(|w| w.from == site || w.to == site)
        {
            let Some(r) = self.rigs().iter().find(|r| r.carrying(w)) else {
                continue;
            };
            let custodian = self
                .regional_city(w.from)
                .unwrap()
                .resident_name(r.driver.unwrap());
            let late = self.region_tick().saturating_sub(w.due) * 2;
            rows.push(format!(
                "#{}-{}-{} / {} / {} / {} min late",
                w.from + 1,
                w.to + 1,
                w.start,
                custodian,
                r.label(),
                late
            ));
        }
        for rig in self.rigs().iter().filter(|r| {
            r.road.first().is_some_and(|n| n.0 == site)
                || r.road.last().is_some_and(|n| n.0 == site)
        }) {
            if let Some(sale) = &rig.sale {
                rows.push(sale.invoice(self.region_tick()));
            }
            let Some(who) = rig.driver else { continue };
            let Some(home) = self.regional_city(rig.road[0].0) else {
                continue;
            };
            let Some(v) = &rig.vehicle else { continue };
            let phase = if v.remaining == 0 {
                "Axle repair"
            } else if rig.returning {
                "Returning"
            } else if rig.index == 0 {
                "Departing"
            } else {
                "In transit"
            };
            rows.push(format!(
                "{} / team {} / {} / {}/{}",
                home.resident_name(who),
                v.team.serial,
                phase,
                rig.index + 1,
                rig.road.len()
            ));
        }
        let mut recent = std::collections::BTreeSet::new();
        for &(w, tick, shop, driver, serial) in p
            .state
            .traffic
            .journal
            .iter()
            .filter(|(w, ..)| w.from == site || w.to == site)
        {
            let status = if recent.insert((w.from, serial))
                && self.rigs().iter().any(|r| {
                    r.returning
                        && r.road.last().unwrap().0 == w.to
                        && !r.tools
                        && r.passenger.is_none()
                        && r.road[0].0 == w.from
                        && r.driver == Some(driver)
                        && r.vehicle.as_ref().is_some_and(|v| v.team.serial == serial)
                }) {
                "returning"
            } else {
                "delivered"
            };
            rows.push(format!(
                "#{}-{}-{} / {} grain / lot {} / {} min / {status}",
                w.from + 1,
                w.to + 1,
                w.start,
                w.units,
                shop,
                (tick - w.start) * 2
            ));
        }
        rows
    }
    pub fn service_book(&self, site: u16) -> Vec<String> {
        self.rigs()
            .iter()
            .filter(|r| r.road[0].0 == site)
            .map(|r| {
                let legs = r.road.len() - 1;
                let cost = 1 + legs / 30;
                let charge = if r.passenger.is_some()
                    && r.teammates.is_empty()
                    && !matches!(r.outing, passengers::Outing::School)
                {
                    format!("Fare {cost}")
                } else if let Some(w) = self.wagons().iter().find(|&&w| r.carrying(w)) {
                    format!("Freight {}", w.price.saturating_sub(2 * w.units))
                } else {
                    "Charter".into()
                };
                format!(
                    "{} / round trip {} legs / wage {} / {}",
                    r.outing.label(),
                    legs * 2,
                    cost,
                    charge
                )
            })
            .collect()
    }
    pub fn crew_report(&self, site: u16) -> Option<[String; 2]> {
        let r = self
            .rigs()
            .iter()
            .find(|r| r.road[0].0 == site || r.current().0 == site)?;
        let v = r.vehicle.as_ref()?;
        let driver = self.regional_city(r.road[0].0)?.resident_name(r.driver?);
        let wear = v.remaining * 100 / 4096;
        Some([
            format!("{driver} / {} / {wear}% / yard {}", v.class(), v.owner),
            format!(
                "Built {} / horse from {} / wage {} / {}",
                v.title.as_ref().map_or_else(
                    || v.builder.to_string(),
                    |t| format!("{} #{}", v.builder, t.serial)
                ),
                v.team.origin,
                1 + (r.road.len() - 1) / 30,
                if v.seats() > 0 {
                    format!("{} seats", v.seats())
                } else {
                    format!("{}kg", v.rating().0)
                }
            ),
        ])
    }
    pub fn traffic_lines(&self) -> Vec<String> {
        self.rigs()
            .iter()
            .take(5)
            .map(|r| {
                let (s, i) = r.next();
                let status = if r.bank().is_some() {
                    "Transfer"
                } else if r
                    .vehicle
                    .as_ref()
                    .is_some_and(|v| v.care_due != 0 && v.care_due <= self.region_tick())
                {
                    "Need feed / water"
                } else if r.vehicle.as_ref().is_some_and(|v| v.recalled) {
                    "Returning parts"
                } else if r.helper().is_some() {
                    "Repair crew"
                } else if r.vehicle.as_ref().is_some_and(|v| v.remaining == 0) {
                    "Axle - need parts"
                } else if r.returning && r.index == 0 {
                    "Unhitch"
                } else if r.index == 0 && r.wait > 0 {
                    "Harness"
                } else if r.at_bay() && r.passenger.is_some() {
                    "Parked"
                } else if r.at_bay() {
                    "Bay"
                } else if !self.regional_city(s).is_some_and(|c| r.can_enter(c, i)) {
                    "Blocked"
                } else if r.wait > 0 {
                    "Rest"
                } else if r.returning {
                    "Return"
                } else {
                    ""
                };
                format!(
                    "{} {} > {}  {}/{} {status}",
                    if let Some(w) = self.wagons().iter().find(|&&w| r.carrying(w)) {
                        r.manifest()
                            .replace(&format!("{LOAD}/{LOAD}"), &format!("{}/{LOAD}", w.units))
                    } else {
                        r.manifest()
                    },
                    r.road[0].0 + 1,
                    r.road.last().unwrap().0 + 1,
                    r.index + 1,
                    r.road.len()
                )
            })
            .collect()
    }
    pub(super) fn coachman(&self, depot: Id, excluded: &[u64]) -> Option<u64> {
        let players = self.active_players();
        self.world
            .economy
            .residents
            .iter()
            .filter(|&(&id, r)| {
                !excluded.contains(&id)
                    && !players.contains_key(&id)
                    && self.castle_job(id).is_none()
                    && self.can_work(id, r.ancestry)
                    && !self.riding(id)
                    && !self.on_build_shift(id)
                    && !self.recovering(id)
                    && !r.shopping
                    && r.basket == 0
                    && !r.leisure
                    && !r.blocked
                    && !self.on_duty(id)
                    && !self.carrying_goods(id)
                    && self.institution_job(id).is_none()
                    && self.district(r.home) == Some(self.network[depot as usize])
                    && r.at < SIZE
                    && self.network[r.at as usize] == self.network[depot as usize]
            })
            .min_by_key(|&(&id, r)| {
                (
                    r.job.is_some(),
                    (r.at % SIDE).abs_diff(depot % SIDE) + (r.at / SIDE).abs_diff(depot / SIDE),
                    id,
                )
            })
            .map(|(&id, _)| id)
    }
    pub(in crate::meadow::province) fn crew_matches(&self) -> bool {
        if self.region_independent()
            && self
                .wagons()
                .iter()
                .any(|&w| self.rigs().iter().filter(|r| r.carrying(w)).count() != 1)
        {
            return false;
        }
        let mut teams = std::collections::BTreeSet::new();
        for site in self.province.as_ref().unwrap().state.epochs.keys() {
            let town = self.regional_city(*site).unwrap();
            for v in &town.world.creator.depot {
                if v.rescue.is_some()
                    || !v.sound()
                    || v.team.serial == 0
                    || !teams.insert((*site, v.team.serial))
                {
                    return false;
                }
            }
        }
        for r in self.rigs() {
            if let Some(v) = &r.vehicle {
                if v.team.serial == 0 || !teams.insert((r.road[0].0, v.team.serial)) {
                    return false;
                }
            }
        }
        let mut aboard = BTreeMap::<u16, std::collections::BTreeSet<u64>>::new();
        for call in &self.province.as_ref().unwrap().state.traffic.docks {
            aboard.entry(call.town).or_default().insert(call.hand);
        }
        for r in self.rigs() {
            aboard
                .entry(r.road[0].0)
                .or_default()
                .extend(r.riders().chain(r.driver).chain(r.helper()));
        }
        self.province
            .as_ref()
            .unwrap()
            .state
            .epochs
            .keys()
            .all(|&site| {
                let c = self.regional_city(site).unwrap();
                let seen = aboard.remove(&site).unwrap_or_default();
                c.world.passengers == seen
                    && seen
                        .iter()
                        .all(|id| c.world.economy.residents.contains_key(id))
            })
    }
    pub fn regional_mechanics(&self) -> Vec<(u16, u64, u16, Id)> {
        self.rigs()
            .iter()
            .filter_map(|r| {
                let (id, at, _) = r.vehicle.as_ref()?.rescue?;
                let (site, cell) = r.road[at];
                Some((r.road[0].0, id, site, cell))
            })
            .collect()
    }
    // A reserved resident is off the ordinary work roster while walking to the yard.
    fn approaching(&self, r: &Rig) -> Option<(u16, u64, u16, Id)> {
        let (site, gate) = r.road[0];
        let id = r.driver?;
        if r.returning || r.index != 0 {
            return None;
        }
        let person = self.regional_city(site)?.world.economy.residents.get(&id)?;
        (person.at != gate).then_some((site, id, site, person.at))
    }
    pub fn walking_drivers(&self) -> Vec<(u16, u64, u16, Id)> {
        self.rigs()
            .iter()
            .filter_map(|r| self.approaching(r))
            .chain(self.dock_workers())
            .collect()
    }
    pub fn regional_drivers(&self) -> Vec<(u16, u64, u16, Id)> {
        self.rigs()
            .iter()
            .filter_map(|r| {
                self.approaching(r)
                    .or(Some((r.road[0].0, r.driver?, r.current().0, r.current().1)))
            })
            .chain(self.dock_workers())
            .collect()
    }
    pub fn local_drivers(&self) -> Vec<Option<u64>> {
        self.rigs()
            .iter()
            .filter(|r| r.current().0 == self.district_number())
            .map(|r| {
                if self.approaching(r).is_some() {
                    None
                } else {
                    r.driver
                }
            })
            .collect()
    }
    pub fn regional_riders(&self) -> Vec<(u16, u64, u16, Id)> {
        self.rigs()
            .iter()
            .flat_map(|r| {
                let (site, cell) = r.current();
                r.riders().map(move |id| (r.road[0].0, id, site, cell))
            })
            .collect()
    }
    pub fn local_vehicles(&self) -> Vec<Vehicle> {
        self.local_vehicles_at(0.)
    }
    pub fn local_vehicles_at(&self, blend: f32) -> Vec<Vehicle> {
        let active = self.district_number();
        let mut lanes = std::collections::BTreeSet::new();
        let mut bays: std::collections::BTreeSet<_> = self
            .rigs()
            .iter()
            .filter(|r| r.at_bay() && r.current().0 == active)
            .map(Rig::current)
            .collect();
        self.rigs()
            .iter()
            .filter_map(|r| {
                let (site, i) = r.current();
                // A cross-border arrival can claim a local unloading bay
                // before a visible vehicle. Fully remote legs affect neither.
                if site != active && r.next().0 != active {
                    return None;
                }
                // Interpolation uses the same first-arrival order as the next simulation tick.
                let queued = (r.current() != r.next() && !lanes.insert(r.leg()))
                    || (r.requests_bay() && !bays.insert(r.next()));
                if site != active {
                    return None;
                }
                let (town, j) = r.next();

                let to = if r
                    .vehicle
                    .as_ref()
                    .is_none_or(|v| v.care_due == 0 || v.care_due > self.region_tick())
                    && self.approaching(r).is_none()
                    && r.vehicle.as_ref().is_none_or(|v| v.remaining > 0)
                    && site == town
                    && !queued
                    && r.can_enter(self, j)
                {
                    j
                } else {
                    i
                };
                Some((
                    i,
                    to,
                    blend.clamp(0., 1.),
                    r.label(),
                    r.passenger,
                    r.road[0].0,
                ))
            })
            .collect()
    }
}
#[test]
fn walk_to_harness() -> Result<(), String> {
    let (mut c, home, _) = market::pair()?;
    c.clear_markets();
    let r = &c.rigs()[0];
    let id = r.driver.unwrap();
    let gate = r.road[0].1;
    let t = c.province.as_mut().unwrap().others.get_mut(&home).unwrap();
    let start = adjacent(gate).find(|&i| open(t, i)).unwrap();
    let person = t.world.economy.residents.get_mut(&id).unwrap();
    person.at = start;
    person.next = start;
    assert_eq!(c.walking_drivers(), vec![(home, id, home, start)]);
    assert_eq!(c.stable_duty(home, id), Some("Walking to stable"));
    c.advance_fleet();
    assert!(c.walking_drivers().is_empty());
    assert_eq!(c.rigs()[0].index, 0);
    assert_eq!(c.stable_duty(home, id), Some("Harnessing team"));
    Ok(())
}
#[test]
fn crew_is_one_real_resident_per_route() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let crew = c.regional_drivers();
    assert_eq!(crew.len(), 1);
    let driver = crew[0].1;
    let home = c.regional_city(from).unwrap();
    assert!(home.world.economy.residents.contains_key(&driver) && home.riding(driver));
    c.restore(&c.encode()?)?;
    assert_eq!(c.regional_drivers(), crew);
    for _ in 0..105 {
        c.step();
    }
    assert!(
        !c.regional_city(from).unwrap().riding(driver)
            || c.regional_drivers()
                .iter()
                .any(|&(h, d, _, _)| h == from && d == driver)
    );
    Ok(())
}
#[test]
fn stone_detour_beats_long_dirt_track() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let s = c.district_number();
    for x in 50..=69 {
        for z in 21..=22 {
            c.world.lots.insert(
                tile(x, z).unwrap(),
                Lot {
                    kind: if z == 21 { Road } else { Stone },
                    progress: 6,
                },
            );
        }
    }
    let a = (s, tile(50, 21).unwrap());
    let b = (s, tile(69, 21).unwrap());
    let route = c.route(a, b).unwrap();
    assert!(route.contains(&(s, tile(59, 22).unwrap())));
    c.world.lots.remove(&tile(59, 22).unwrap());
    assert!(c.route(a, b).unwrap().contains(&(s, tile(59, 21).unwrap())));
    Ok(())
}
#[test]
fn border_routes_require_unbroken_roads() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = c.district_number();
    let b = a + 1;
    for i in [SIDE - 2, SIDE - 1] {
        c.world.lots.insert(
            i,
            Lot {
                kind: Road,
                progress: 6,
            },
        );
    }
    c.enter_district(b)?;
    for i in [0, 1] {
        c.world.lots.insert(
            i,
            Lot {
                kind: Road,
                progress: 6,
            },
        );
    }
    let path = c.journey_path(a, b).unwrap();
    assert_eq!(path, vec![(a, SIDE - 2), (a, SIDE - 1), (b, 0)]);
    c.province.as_mut().unwrap().state.traffic.fleet.push(Rig {
        vehicle: None,
        road: path,
        index: 2,
        teammates: Vec::new(),
        passenger: Some(1),
        driver: None,
        sale: None,
        venue: None,
        outing: Default::default(),
        tools: false,
        returning: true,
        wait: 5,
    });
    assert_eq!(c.local_vehicles()[0], (0, 0, 0., "Coach", Some(1), a));
    assert_eq!(c.regional_markers().len(), 1);
    c.world.lots.remove(&0);
    assert!(c.journey_path(a, b).is_none());
    Ok(())
}
impl Rig {
    pub(super) fn carrying(&self, w: Wagon) -> bool {
        !self.returning
            && !matches!(self.outing, passengers::Outing::Aid)
            && self.sale.is_none()
            && !self.tools
            && self.passenger.is_none()
            && self.road[0].0 == w.from
            && self.road.last().unwrap().0 == w.to
    }
}
impl Traffic {
    pub(super) fn valid_wagon(&self, w: Wagon, size: Extent) -> bool {
        let mut expected = quote(size, w.from, w.to, w.start);
        if !(1..=LOAD).contains(&w.units) {
            return false;
        }
        if self.fleet.iter().any(|r| r.carrying(w)) {
            // A detour changes the working route but never rewrites a promised arrival.
            let nodes = u64::from(w.booked_nodes);
            if nodes < 2 || nodes > u64::from(PLANE) * u64::from(size.side()).pow(2) {
                return false;
            }
            expected.booked_nodes = w.booked_nodes;
            let earliest = w.start + 5 + nodes;
            if !(earliest..=earliest + u64::from(SIZE / SIDE + SIDE) + 7 * (nodes / 8))
                .contains(&w.due)
            {
                return false;
            }
            expected.due = w.due;
            expected.units = w.units;
            expected.price -= 2 * (LOAD - w.units);
        }
        w == expected
    }
}
impl Rig {
    fn leg(&self) -> (Node, Node) {
        let (a, b) = (self.current(), self.next());
        // Bridge decks are single file in both directions.
        if (river_tile(a.1) || river_tile(b.1)) && a > b {
            (b, a)
        } else {
            (a, b)
        }
    }
    fn at_bay(&self) -> bool {
        self.index + 1 == self.road.len() && (!self.returning || self.wait > 0)
    }
    fn requests_bay(&self) -> bool {
        !self.returning && self.index + 2 == self.road.len() && self.wait == 0
    }
}
#[test]
fn duplicate_and_missing_drivers_fail_safe() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let good = c.encode()?;
    let mut loader = c.clone();
    let p = c.province.as_mut().unwrap();
    p.state.traffic.fleet.push(p.state.traffic.fleet[0].clone());
    assert!(loader.restore(&c.encode()?).is_err());
    let p = c.province.as_mut().unwrap();
    p.state.traffic.fleet.pop();
    p.others.get_mut(&from).unwrap().world.passengers.clear();
    assert!(loader.restore(&c.encode()?).is_err());
    assert_eq!(loader.encode()?, good);
    Ok(())
}
#[test]
fn driver_pay_comes_from_actual_departure_town() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let id = c.regional_drivers()[0].1;
    c.enter_district(from)?;
    let home = c.world.economy.residents[&id].home;
    let before = c.world.finance.households.get(&home).map_or(0, |a| a.cash);
    let balance = c.world.finance.cash;
    c.settle_driver(id, 61);
    assert_eq!(before + 3, c.world.finance.households[&home].cash);
    assert_eq!(balance - 3, c.world.finance.cash);
    c.restore(&c.encode()?)?;
    Ok(())
}
#[cfg(test)]
fn arrive_for_duty(c: &mut City) {
    for _ in 0..120 {
        if c.walking_drivers().is_empty() {
            return;
        }
        c.advance_fleet();
    }
    panic!("Assigned driver never reached stable");
}
#[test]
fn loaded_teams_on_one_lane_stagger_departure() -> Result<(), String> {
    let (mut c, _, _) = market::pair()?;
    c.clear_markets();
    arrive_for_duty(&mut c);
    let (home, gate) = c.rigs()[0].road[0];
    c.enter_district(home)?;
    let relief = c.coachman(gate, &[]).unwrap();
    c.world.passengers.insert(relief);
    let row = c.world.economy.residents.get_mut(&relief).unwrap();
    row.at = gate;
    row.next = gate;
    let fleet = &mut c.province.as_mut().unwrap().state.traffic.fleet;
    fleet[0].wait = 0;
    let mut b = fleet[0].clone();
    b.driver = Some(relief);
    fleet.push(b);
    c.enter_district(c.rigs()[0].current().0)?;
    let preview = c.local_vehicles_at(0.5);
    assert_ne!(preview[0].0, preview[0].1);
    assert_eq!(preview[1].0, preview[1].1);
    c.advance_fleet();
    assert_eq!((c.rigs()[0].index, c.rigs()[1].index), (1, 0));
    c.advance_fleet();
    assert_eq!((c.rigs()[0].index, c.rigs()[1].index), (2, 1));
    Ok(())
}
#[test]
fn two_wagons_cannot_unload_at_one_bay_together() -> Result<(), String> {
    let (mut c, _, _) = market::pair()?;
    c.clear_markets();
    let fleet = &mut c.province.as_mut().unwrap().state.traffic.fleet;
    let a = &mut fleet[0];
    a.index = a.road.len() - 2;
    a.wait = 0;
    let mut b = a.clone();
    b.driver = None;
    fleet.push(b);
    c.advance_fleet();
    assert!(c.rigs()[0].at_bay());
    assert!(c.rigs()[1].requests_bay());
    assert_eq!(c.local_vehicles_at(0.5)[1].0, c.local_vehicles_at(0.5)[1].1);
    Ok(())
}
impl City {
    fn service_axle(&mut self, vehicle: &mut Conveyance, path: &[Node], wait: &mut u16) {
        let (from, depot) = path[0];

        if let Some((id, pos, returning)) = vehicle.rescue {
            if returning && pos == 0 {
                let town = if from == self.district_number() {
                    self
                } else {
                    self.province
                        .as_mut()
                        .unwrap()
                        .others
                        .get_mut(&from)
                        .unwrap()
                };
                let wage = 1 + ((2 * path.len() - 1) / 30) as i64;
                if town.world.finance.available().min(town.world.finance.cash) < wage
                    || (vehicle.recalled && town.world.economy.spares >= 1000)
                {
                    return;
                }
                town.settle_driver(id, 2 * path.len());
                town.world.passengers.remove(&id);
                town.undo.clear();
                town.redo.clear();
                vehicle.rescue = None;
                if vehicle.recalled {
                    town.world.economy.spares += 1;
                    vehicle.recalled = false;
                    *wait = 30;
                } else {
                    vehicle.remaining = 4096;
                }
            } else if !returning && pos + 1 == path.len() {
                vehicle.rescue = Some((id, pos, true));
                *wait = 6;
            } else {
                let next = if returning { pos - 1 } else { pos + 1 };
                let (site, cell) = path[next];
                if self
                    .regional_city(site)
                    .is_some_and(|c| open(c, cell) || aid::trail(c, cell))
                {
                    vehicle.rescue = Some((id, next, returning));
                } else if !returning {
                    // Bring unused parts back. Never reset durability on a failed service.
                    vehicle.recalled = true;
                    vehicle.rescue = Some((id, pos, true));
                }
            }
            return;
        }
        let c = if from == self.district_number() {
            self
        } else {
            self.province
                .as_mut()
                .unwrap()
                .others
                .get_mut(&from)
                .unwrap()
        };
        if c.world.economy.spares == 0
            || c.world.finance.available().min(c.world.finance.cash)
                < 1 + ((2 * path.len() - 1) / 30) as i64
        {
            return;
        }
        if let Some(id) = c.coachman(depot, &[]) {
            c.world.passengers.insert(id);
            c.world.economy.spares -= 1;
            c.undo.clear();
            c.redo.clear();
            vehicle.rescue = Some((id, 0, false));
            *wait = 12;
        }
    }
    pub(super) fn settle_driver(&mut self, id: u64, nodes: usize) {
        let Some(row) = self.world.economy.residents.get(&id) else {
            return;
        };
        let payroll = 1 + (nodes.saturating_sub(1) / 30) as i64;
        let f = &mut self.world.finance;
        let wage = payroll.min(f.available()).min(f.cash).max(0);
        if wage > 0 {
            let a = f.households.entry(row.home).or_default();
            a.cash += wage;
            a.wages += wage;
            f.cash -= wage;
        }
    }
    pub(super) fn advance_fleet(&mut self) {
        if self.rigs().is_empty() {
            return;
        }
        let mut fleet = std::mem::take(&mut self.province.as_mut().unwrap().state.traffic.fleet);
        let mut bays: std::collections::BTreeSet<_> = fleet
            .iter()
            .filter(|r| r.at_bay())
            .map(Rig::current)
            .collect();
        // Each lane advances one team per segment. Opposing traffic uses the opposite lane.
        let mut lanes = std::collections::BTreeSet::new();
        fleet.retain_mut(|r| {
            if r.current() != r.next() && !lanes.insert(r.leg()) {
                return true;
            }
            if r.requests_bay() && !bays.insert(r.next()) {
                return true;
            }
            if let Some(id) = r.driver {
                if !self
                    .regional_city(r.road[0].0)
                    .is_some_and(|c| c.riding(id) && c.world.economy.residents.contains_key(&id))
                {
                    return true;
                }
            }
            if r.vehicle.is_some() && r.driver.is_none() {
                return true;
            }
            if !self.tend_rig(r) {
                return true;
            }
            if let Some((home, id, _, at)) = self.approaching(r) {
                let c = if home == self.district_number() {
                    &mut *self
                } else {
                    self.province
                        .as_mut()
                        .unwrap()
                        .others
                        .get_mut(&home)
                        .unwrap()
                };
                if let Some(next) = c.route_step(at, r.road[0].1, false) {
                    let person = c.world.economy.residents.get_mut(&id).unwrap();
                    person.at = next;
                    person.next = next;
                    // The driver cannot harness a team while still walking to the yard.
                }
                return true;
            }
            if r.wait > 0 {
                r.wait -= 1;
                if r.wait == 0
                    && r.returning
                    && r.index + 1 == r.road.len()
                    && matches!(r.outing, passengers::Outing::Harvest)
                {
                    self.finish_shift(r);
                }
                if r.wait == 0
                    && r.returning
                    && r.index + 1 == r.road.len()
                    && matches!(r.outing, passengers::Outing::School)
                {
                    self.release_desk(r);
                }
                return true;
            }
            let (site, i) = r.next();
            if !self.regional_city(site).is_some_and(|c| r.can_enter(c, i)) {
                self.bypass_closed_road(r);
                return true;
            }
            if !self.dock_transfer(r) {
                return true;
            }
            if r.next() != r.current()
                && (!matches!(r.outing, passengers::Outing::Barge)
                    || (!river_tile(r.current().1) && !river_tile(i)))
            {
                if let Some(v) = &mut r.vehicle {
                    if v.remaining == 0 {
                        self.service_axle(v, &r.road[..=r.index], &mut r.wait);
                        return true;
                    }
                    v.remaining -= 1;
                }
            }
            let heavy = r.passenger.is_none() && !r.returning;
            let town = self.regional_city(site).unwrap();
            let dirt = town.world.lots.get(&i).is_some_and(|l| l.kind == Road);
            if r.index > 0 && r.index.is_multiple_of(8) && !river_tile(i) && r.next() != r.current()
            {
                let slope = survey::scout(town, i, i, town.day() as u32).map_or(0, |s| s.slope);
                r.wait = rest_time(dirt, heavy, town.minute(), slope, r.index);
            }
            if r.returning {
                if r.index == 1 && r.vehicle.is_some() {
                    r.index = 0;
                    r.wait = 6;
                    return true;
                }
                r.index = r.index.saturating_sub(1);
                if r.index == 0 {
                    if let Some(mut v) = r.vehicle.take() {
                        v.rest_until = self.region_tick() + 15 + (r.road.len() as u64 / 6);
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
                        c.world.creator.depot.push(v);
                    }
                    for id in r.riders().chain(r.driver) {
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
                        if r.driver == Some(id) {
                            c.settle_driver(id, r.road.len());
                        }
                        c.world.passengers.remove(&id);
                        c.undo.clear();
                        c.redo.clear();
                    }
                }
                return r.index > 0;
            }
            if r.index + 1 < r.road.len() {
                r.index += 1;
            }
            if matches!(r.outing, passengers::Outing::Aid) && r.index + 1 == r.road.len() {
                self.deliver_relief(r);
                return true;
            }
            if r.sale.is_some() && r.index + 1 == r.road.len() {
                self.accept_horse(r);
                return true;
            }
            if r.passenger.is_some() && r.index + 1 == r.road.len() {
                if r.teammates.is_empty() {
                    self.spend_at_stop(r);
                } else {
                    r.returning = true;
                    r.wait = 391u16.saturating_sub((self.region_tick() % 720) as u16);
                }
            }
            if r.tools && r.index + 1 == r.road.len() {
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
                if c.world.economy.spares <= 1000 - specialty::CRATE {
                    c.world.economy.spares += specialty::CRATE;
                    c.undo.clear();
                    c.redo.clear();
                    r.returning = true;
                    r.wait = 3;
                }
            }
            true
        });
        self.province.as_mut().unwrap().state.traffic.fleet = fleet;
    }
}
#[test]
fn cart_waits_at_closed_border_and_returns() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = c.district_number();
    let b = a + 1;
    c.world.lots.insert(
        SIDE - 1,
        Lot {
            kind: Road,
            progress: 6,
        },
    );
    c.enter_district(b)?;
    c.province.as_mut().unwrap().state.traffic.fleet.push(Rig {
        vehicle: None,
        road: vec![(a, SIDE - 1), (b, 0)],
        index: 0,
        teammates: Vec::new(),
        passenger: None,
        driver: None,
        sale: None,
        venue: None,
        outing: Default::default(),
        tools: false,
        returning: false,
        wait: 0,
    });
    c.advance_fleet();
    assert_eq!(c.rigs()[0].current().0, a);
    c.world.lots.insert(
        0,
        Lot {
            kind: Road,
            progress: 6,
        },
    );
    c.advance_fleet();
    assert_eq!(c.rigs()[0].current().0, b);
    c.province.as_mut().unwrap().state.traffic.fleet[0].returning = true;
    c.advance_fleet();
    assert!(c.rigs().is_empty());
    Ok(())
}

pub(super) fn rest_time(dirt: bool, heavy: bool, minute: u16, slope: u8, step: usize) -> u16 {
    let dark = !(300..1320).contains(&minute);
    u16::from(dirt && dark)
        + u16::from(heavy && dirt && slope >= 35)
        + u16::from(step.is_multiple_of(192)) * 5
}
#[test]
fn night_and_grade_slow_a_loaded_team_on_dirt() {
    assert_eq!(rest_time(true, true, 100, 40, 8), 2);
    assert_eq!(rest_time(false, true, 100, 40, 8), 0);
    assert_eq!(rest_time(true, false, 600, 40, 8), 0);
    assert_eq!(rest_time(true, false, 600, 40, 192), 5);
}

#[test]
fn failed_call_returns_unused_axle_and_pays_once() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.enter_district(from)?;
    let mut v = c.checkout(from, false, false).unwrap();
    v.remaining = 0;
    let gate = c.door(terminal(&c, true).unwrap()).unwrap();
    let blocked = (0..PLANE).find(|&i| river_tile(i) && !open(&c, i)).unwrap();
    let path = [(from, gate), (from, blocked)];
    c.world.economy.spares = 1;
    let funds = c.world.finance.cash;
    let mut wait = 0;
    c.service_axle(&mut v, &path, &mut wait);
    let id = v.rescue.unwrap().0;
    assert!(c.riding(id));
    assert_eq!(c.world.economy.spares, 0);
    c.service_axle(&mut v, &path, &mut wait);
    assert!(v.recalled);
    let mut v: Conveyance = serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap();
    c.service_axle(&mut v, &path, &mut wait);
    assert_eq!(c.world.finance.cash, funds - 1);
    assert_eq!(v.remaining, 0);
    assert!(!v.recalled);
    assert!(!c.riding(id));
    assert_eq!(c.world.economy.spares, 1);
    Ok(())
}
#[test]
fn broken_axle_keeps_its_load_and_driver_through_reload() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.clear_markets();
    arrive_for_duty(&mut c);
    let r = &mut c.province.as_mut().unwrap().state.traffic.fleet[0];
    r.wait = 0;
    r.vehicle.as_mut().unwrap().remaining = 1;
    c.enter_district(from)?;
    c.world.economy.spares = 0;
    c.advance_fleet();
    c.advance_fleet();
    assert_eq!(c.rigs()[0].index, 1);
    let driver = c.regional_drivers();
    c.restore(&c.encode()?)?;
    assert_eq!(driver, c.regional_drivers());
    assert_eq!(c.wagons().len(), 1);
    c.world.economy.spares = 1;
    c.advance_fleet();
    assert_eq!(c.world.economy.spares, 0);
    assert!(c.rigs()[0].wait >= 12);
    let worker = c.regional_mechanics()[0].1;
    assert_ne!(driver[0].1, worker);
    assert!(c.riding(worker));
    c.restore(&c.encode()?)?;
    assert_eq!(c.regional_mechanics()[0].1, worker);
    for _ in 0..130 {
        c.step();
    }
    assert_eq!(
        c.regional_city(to).unwrap().world.economy.realm_in,
        u64::from(LOAD)
    );
    Ok(())
}

#[test]
fn driver_remains_assigned_until_the_team_is_unhitched() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let id = c.regional_drivers()[0].1;
    arrive_for_duty(&mut c);
    assert_eq!(c.stable_duty(from, id), Some("Harnessing team"));
    for _ in 0..150 {
        c.step();
        if c.stable_duty(from, id) == Some("Unhitching and watering") {
            break;
        }
    }
    assert_eq!(c.stable_duty(from, id), Some("Unhitching and watering"));
    assert!(c.regional_city(from).unwrap().riding(id));
    c.restore(&c.encode()?)?;
    for _ in 0..7 {
        c.step();
    }
    assert!(!c.regional_city(from).unwrap().riding(id));
    Ok(())
}

#[test]
fn driver_must_reach_the_stable_before_harnessing() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let rig = &c.rigs()[0];
    let id = rig.driver.unwrap();
    let wait = rig.wait;
    let gate = rig.road[0].1;
    let town = c.province.as_mut().unwrap().others.get_mut(&from).unwrap();
    let start = adjacent(gate).find(|&i| open(town, i)).unwrap();
    let r = town.world.economy.residents.get_mut(&id).unwrap();
    r.at = start;
    r.next = start;
    c.advance_fleet();
    assert!(c.walking_drivers().is_empty());
    assert_eq!(c.rigs()[0].wait, wait);
    c.restore(&c.encode()?)?;
    for _ in 0..wait {
        c.advance_fleet();
    }
    assert_eq!(c.rigs()[0].index, 0);
    c.advance_fleet();
    assert_eq!(c.rigs()[0].index, 1);
    Ok(())
}

impl City {
    fn on_build_shift(&self, id: u64) -> bool {
        self.world.works.as_ref().is_some_and(|w| {
            w.offers.contains_key(&id)
                || w.sites
                    .values()
                    .any(|p| !p.paused && p.workers.contains(&id))
        })
    }
}
#[test]
fn phase401_driver_has_one_assignment() -> Result<(), String> {
    let (mut c, from, to) = market::pair()?;
    c.clear_markets();
    let r = &c.rigs()[0];
    let id = r.driver.unwrap();
    let serial = r.vehicle.as_ref().unwrap().team.serial;
    for endpoint in [from, to] {
        assert!(c
            .freight_journal(endpoint)
            .iter()
            .any(|s| s.contains(&format!("team {serial} /"))));
    }
    c.enable_works();
    c.world.works.as_mut().unwrap().offers.insert(id, 23);
    assert!(c.on_build_shift(id));
    c.world.works.as_mut().unwrap().offers.clear();
    assert!(!c.on_build_shift(id));
    Ok(())
}

#[test]
fn phase404_closure_and_parked_axle() -> Result<(), String> {
    cart_waits_at_closed_border_and_returns()?;
    broken_axle_keeps_its_load_and_driver_through_reload()
}
