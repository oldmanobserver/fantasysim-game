use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DefenseAction {
    Threats,
    Rally,
    Shelter,
    Depot,
    Start,
    Evacuate,
    Hold,
    Reinforce,
    Withdraw,
    Supply,
    Release,
}
pub const DEFENSE_ACTIONS: &[(DefenseAction, &str)] = {
    use DefenseAction::*;
    &[
        (Threats, "Toggle threats"),
        (Rally, "Rally point"),
        (Shelter, "Refuge road"),
        (Depot, "Supply post"),
        (Start, "Start response"),
        (Evacuate, "Evacuate"),
        (Hold, "Hold position"),
        (Reinforce, "Call reserves"),
        (Withdraw, "Retreat"),
        (Supply, "Send cart"),
        (Release, "Stand down"),
    ]
};
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Order {
    #[default]
    Hold,
    Reinforce,
    Withdraw,
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Decision {
    #[default]
    Waiting,
    Assemble,
    Escort,
    Barricade,
    Recover,
    Retreat,
    Secured,
    Overrun,
}
#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Defense {
    pub rally: Option<Id>,
    pub shelter: Option<Id>,
    pub carriage: Option<Id>,
    pub threats: bool,
    pub active: bool,
    pub guards: u16,
    depot: Option<Id>,
    team: BTreeSet<u64>,
    civilians: BTreeSet<u64>,
    order: Order,
    decision: Decision,
    elapsed: u32,
    pressure: u16,
    blocked: u32,
    waiting: u32,
    arrived: u32,
    evacuation: bool,
    delivered: u32,
    used: u32,
    rounds: u32,
    victories: u32,
}
impl Defense {
    pub fn engaged(&self) -> bool {
        self.active && !self.resolved()
    }
    fn reserves(&self) -> u32 {
        12 + self.rounds * 6 + self.delivered - self.used
    }
    fn resolved(&self) -> bool {
        matches!(self.decision, Decision::Secured | Decision::Overrun)
    }
    fn goal(&self, id: u64) -> Option<Id> {
        if self.team.contains(&id) && self.order != Order::Withdraw {
            self.rally
        } else if self.team.contains(&id) || self.civilians.contains(&id) {
            self.shelter
        } else {
            None
        }
    }
}
impl City {
    pub fn is_guard(&self, id: u64) -> bool {
        self.world.defense.team.contains(&id)
    }
    pub fn threats_enabled(&self) -> bool {
        self.world.defense.threats
    }
    pub fn evacuating(&self, id: u64) -> bool {
        self.world.defense.evacuation && self.world.defense.civilians.contains(&id)
    }
    pub(super) fn on_duty(&self, id: u64) -> bool {
        let d = &self.world.defense;
        self.recovering(id)
            || self.helping_neighbor(id)
            || d.active && (d.team.contains(&id) || d.evacuation && d.civilians.contains(&id))
    }
    // A staffed district can organize its own drill. Explicit player orders take precedence.
    fn assemble_district(&self, d: &mut Defense, staff: &BTreeSet<u64>) {
        if d.rally.is_some() || d.shelter.is_some() {
            return;
        }
        let mut available = BTreeMap::<Id, usize>::new();
        for (&id, r) in &self.world.economy.residents {
            if staff.contains(&id) {
                continue;
            }
            if let Some(net) = self.district(r.home) {
                *available.entry(net).or_default() += 1;
            }
        }
        let sites: Vec<_> = self
            .world
            .castle
            .estates
            .iter()
            .filter(|(_, e)| e.staff > 0)
            .filter_map(|(&id, e)| self.estate_road(id).map(|road| (road, e.kind)))
            .collect();
        let Some(&(refuge, _)) = sites
            .iter()
            .filter(|(i, _)| {
                available
                    .get(&self.network[*i as usize])
                    .copied()
                    .unwrap_or(0)
                    >= 2
            })
            .max_by_key(|(_, kind)| *kind == CastleKind::Refuge)
        else {
            return;
        };
        let net = self.network[refuge as usize];
        let post = |kind| {
            sites
                .iter()
                .find(|(n, k)| *k == kind && *n != refuge && self.network[*n as usize] == net)
                .map(|s| s.0)
        };
        let rally = post(CastleKind::Keep)
            .or_else(|| adjacent(refuge).find(|i| self.network[*i as usize] == net));
        if let Some(r) = rally {
            d.shelter = Some(refuge);
            d.rally = Some(r);
            d.evacuation = true;
            d.depot = d
                .depot
                .or_else(|| post(CastleKind::Citadel))
                .or(Some(refuge));
        }
    }
    pub fn defense_action(&mut self, id: Id, action: DefenseAction) -> Result<(), String> {
        use DefenseAction::*;
        let mut d = self.world.defense.clone();
        let e = &self.world.economy;
        if id >= SIZE {
            return Err("Select a map tile".into());
        }
        match action {
            Threats => {
                if d.active && !d.threats {
                    return Err("Finish the drill before enabling threats".into());
                }
                d.threats = !d.threats;
                if !d.threats {
                    self.world.wilds.militia.ready = 0;
                    self.world.wilds.militia.training = 0;
                }
            }
            Rally | Shelter | Depot => {
                if self.network[id as usize] == SIZE {
                    return Err("Choose an open road".into());
                }
                if action == Rally && d.carriage.is_some() {
                    return Err("Wait for delivery before moving the rally point".into());
                }
                if action == Rally && d.active {
                    return Err("Stand down before moving the rally point".into());
                }
                match action {
                    Rally => d.rally = Some(id),
                    Shelter => d.shelter = Some(id),
                    _ => d.depot = Some(id),
                }
                if d.shelter == d.rally && d.shelter.is_some() {
                    return Err("Choose a separate refuge".into());
                }
            }
            Start => {
                if d.active {
                    return Err("Stand down before another response".into());
                }
                let staff = self.estate_workers();
                self.assemble_district(&mut d, &staff);
                let (Some(r), Some(s)) = (d.rally, d.shelter) else {
                    return Err("Mark rally and refuge roads first".into());
                };
                if self.route_step(r, s, false).is_none() {
                    return Err("Connect the refuge to the rally point".into());
                }
                let district = self.network[r as usize];
                let players = self.active_players();
                let mut roster: Vec<_> = e
                    .residents
                    .iter()
                    .filter(|(i, p)| {
                        self.working_age(**i)
                            && !players.contains_key(i)
                            && !self.riding(**i)
                            && !self.recovering(**i)
                            && !staff.contains(i)
                            && self.district(p.home) == Some(district)
                    })
                    .map(|(&i, p)| (p.job.is_some(), i))
                    .collect();
                roster.sort_unstable();
                if roster.len() < 2 {
                    return Err("Need two available residents beyond castle staff".into());
                }
                d.team = roster
                    .iter()
                    .take((roster.len() / 4).clamp(1, 4))
                    .map(|&(_, i)| i)
                    .collect();
                d.civilians = roster
                    .into_iter()
                    .map(|(_, i)| i)
                    .filter(|i| !d.team.contains(i))
                    .collect();
                d.active = true;
                d.order = Order::Hold;
                d.decision = Decision::Assemble;
                d.elapsed = 0;
                // Early warning shortens the opening response. A reinforced
                // refuge mitigates the initial burden of a disaster drill.
                let mut warning = self.estate_bonus_for(district, CastleKind::Keep, 3);
                if !d.threats {
                    warning = warning.max(self.estate_bonus_for(district, CastleKind::Refuge, 2));
                }
                d.pressure = (48 - 48 * warning / 100) as u16;
                d.arrived = 0;
                d.blocked = 0;
                d.waiting = 0;
            }
            Release => {
                if !d.active {
                    return Err("No response underway".into());
                }
                d.active = false;
                d.team.clear();
                d.civilians.clear();
                d.evacuation = false;
                d.arrived = 0;
                d.blocked = 0;
                d.waiting = 0;
                d.decision = Decision::Waiting;
            }
            Supply => {
                let (Some(from), Some(to)) = (d.depot, d.rally) else {
                    return Err("Set supply post and rally roads first".into());
                };
                if d.carriage.is_some() {
                    return Err("Supply cart already in transit".into());
                }
                if from == to || self.route_step(from, to, true).is_none() {
                    return Err("Connect a distinct cart route to the rally".into());
                }
                if d.delivered >= 12 + d.rounds * 6 {
                    return Err("Quartermaster stores exhausted".into());
                }
                d.carriage = Some(from);
            }
            _ => {
                if !d.active {
                    return Err("Start a response first".into());
                }
                match action {
                    Evacuate => d.evacuation = true,
                    Withdraw => {
                        d.order = Order::Withdraw;
                        d.evacuation = true;
                    }
                    Reinforce => {
                        let players = self.active_players();
                        let Some(&i) = d.civilians.iter().find(|&&who| {
                            !self.riding(who)
                                && !self.recovering(who)
                                && !players.contains_key(&who)
                        }) else {
                            return Err("No reserves available".into());
                        };
                        if d.team.len() >= 12 {
                            return Err("Reserve limit reached".into());
                        }
                        d.civilians.remove(&i);
                        d.team.insert(i);
                        d.order = Order::Reinforce;
                    }
                    _ => d.order = Order::Hold,
                }
            }
        }
        d.guards = d.team.len() as u16;
        self.checkpoint();
        self.world.defense = d;
        self.sync_economy();
        self.estate_staff();
        self.census();
        Ok(())
    }
    // Everyone heading to one destination shares a reverse BFS, independent of camera.
    fn response_routes(&self, dest: Id) -> Vec<Id> {
        let mut next = vec![SIZE; SIZE as usize];
        let district = self.network[dest as usize];
        if district == SIZE {
            return next;
        }
        next[dest as usize] = dest;
        let mut queue = VecDeque::from([dest]);
        while let Some(i) = queue.pop_front() {
            for n in adjacent(i).chain(self.links(i, false)) {
                if self.network[n as usize] == district && next[n as usize] == SIZE {
                    next[n as usize] = i;
                    queue.push_back(n);
                }
            }
        }
        next
    }
    fn refuge_capacity(&self, d: &Defense) -> u32 {
        let Some(id) = d.shelter else { return 0 };
        let district = self.network[id as usize];
        if district == SIZE {
            return 0;
        }
        8 + self.shelter_in(Some(district))
    }
    pub(super) fn defense_step(&mut self) {
        use self::Decision::*;
        let mut d = std::mem::take(&mut self.world.defense);
        let Some(rally) = d.rally else {
            self.world.defense = d;
            return;
        };
        let mut traffic = BTreeMap::<Id, u32>::new();
        d.blocked = 0;
        d.waiting = 0;
        d.arrived = 0;
        if d.active {
            let capacity = self.refuge_capacity(&d);
            let mut e = std::mem::take(&mut self.world.economy);
            d.team.retain(|i| e.residents.contains_key(i));
            d.civilians.retain(|i| e.residents.contains_key(i));
            d.guards = d.team.len() as u16;
            let mut deployed = 0;
            let to_rally = self.response_routes(rally);
            let to_refuge = self.response_routes(d.shelter.unwrap());
            let mut places = capacity;
            for &id in d.team.iter().chain(&d.civilians) {
                let civilian = d.civilians.contains(&id);
                if civilian && !d.evacuation {
                    continue;
                }
                let p = e.residents.get_mut(&id).unwrap();
                let dest = d.goal(id).unwrap();
                if civilian && places == 0 {
                    d.waiting += 1;
                    continue;
                }
                let next = if dest == rally {
                    to_rally[p.at as usize]
                } else {
                    to_refuge[p.at as usize]
                };
                if next == SIZE {
                    d.blocked += 1;
                    p.blocked = true;
                    continue;
                };
                if civilian {
                    places -= 1;
                }
                p.blocked = false;
                if dest == p.at {
                    if civilian {
                        d.arrived += 1;
                    } else {
                        deployed += 1;
                    }
                    continue;
                }
                let count = traffic.entry(next).or_default();
                if *count >= 2 {
                    d.waiting += 1;
                } else {
                    *count += 1;
                    p.next = next;
                }
            }
            self.world.economy = e;
            d.elapsed = d.elapsed.saturating_add(1);
            if !d.resolved() {
                if d.elapsed.is_multiple_of(4) && d.reserves() > 0 && !self.estate_supply(rally) {
                    d.used += 1;
                }
                let protected = if self.world.castle.parts.iter().any(|(&i, p)| {
                    p.built
                        && p.kind == CastleAction::Gate
                        && adjacent(i).any(|n| to_rally[n as usize] != SIZE)
                }) {
                    self.castle_strength().min(80) as u16
                } else {
                    0
                };
                let effective =
                    (deployed + protected / 20).saturating_add(self.estate_watch(rally));
                d.decision = if d.order == Order::Withdraw || d.guards == 0 || d.reserves() == 0 {
                    d.order = Order::Withdraw;
                    d.evacuation = true;
                    Retreat
                } else if deployed == 0 {
                    Assemble
                } else if d.evacuation && d.arrived < d.civilians.len() as u32 {
                    Escort
                } else if d.threats {
                    Barricade
                } else {
                    Recover
                };
                if matches!(d.decision, Escort | Barricade | Recover) {
                    let net = self.network[rally as usize];
                    let keep = self
                        .estate_bonus_for(net, CastleKind::Keep, 2)
                        .max(self.estate_bonus_for(net, CastleKind::Keep, 4));
                    let specialist = match d.decision {
                        Recover => self.estate_bonus_for(net, CastleKind::Refuge, 3),
                        Barricade => self.estate_bonus_for(net, CastleKind::Citadel, 3),
                        _ => 0,
                    };
                    let impact = if d.decision == Escort {
                        effective.div_ceil(2)
                    } else {
                        effective
                    };
                    // Distribute fractional effort over the response, even for one guard.
                    let extra = u64::from(impact) * u64::from((keep + specialist).min(35));
                    let t = u64::from(d.elapsed);
                    let gain = (t * extra / 100 - (t - 1) * extra / 100) as u16;
                    d.pressure = d.pressure.saturating_sub(impact.saturating_add(gain));
                }
                if d.pressure == 0 || d.elapsed >= 48 {
                    d.decision = if d.pressure == 0 {
                        d.victories += 1;
                        Secured
                    } else {
                        Overrun
                    };
                    d.rounds += 1;
                }
            }
        }
        if let Some(at) = d.carriage {
            match self.route_step(at, rally, true) {
                Some(_) if at == rally => {
                    d.carriage = None;
                    d.delivered += 6;
                }
                Some(next) if !traffic.contains_key(&next) => d.carriage = Some(next),
                Some(_) => d.waiting += 1,
                None => d.blocked += 1,
            }
        }
        self.world.defense = d;
    }
    pub(super) fn defense_success(&self) -> bool {
        let d = &self.world.defense;
        d.decision == Decision::Secured
            && d.delivered == 6
            && d.arrived > 0
            && d.arrived as usize == d.civilians.len()
    }
    pub fn defense_info(&self) -> Vec<String> {
        let d = &self.world.defense;
        let pos = |i: Option<Id>| {
            i.map_or_else(
                || "-".into(),
                |i| format!("{},{}", i % SIDE + 1, i % PLANE / SIDE + 1),
            )
        };
        vec![
            format!(
                "Threats {} / {}",
                if d.threats { "ON" } else { "OFF" },
                if d.active {
                    if d.threats {
                        "Raid"
                    } else {
                        "Rescue drill"
                    }
                } else {
                    "Standby"
                }
            ),
            format!("Rally {}   Refuge {}", pos(d.rally), pos(d.shelter)),
            format!("Post {}   Cart {}", pos(d.depot), pos(d.carriage)),
            format!(
                "Defense {}   Beds {}",
                self.castle_strength(),
                self.refuge_capacity(d)
            ),
            format!("Order {:?}   Guards {}", d.order, d.guards),
            format!("Commander   {:?}", d.decision),
            format!(
                "Safe {} / {}   Evacuation {}",
                d.arrived,
                d.civilians.len(),
                if d.evacuation { "on" } else { "off" }
            ),
            format!("Blocked {}   Waiting {}", d.blocked, d.waiting),
            format!("Stores {}   Received {}", d.reserves(), d.delivered),
            format!("Pressure {}   Tick {}", d.pressure, d.elapsed),
            format!("Completed {}   Secured {}", d.rounds, d.victories),
            if d.blocked > 0 {
                "Restore roads or open gates".into()
            } else if d.resolved() {
                "Stand down to resume civilian work".into()
            } else {
                "Each cart carries six supplies".into()
            },
        ]
    }
    pub(super) fn valid_defense(&self) -> bool {
        let d = &self.world.defense;
        [d.rally, d.depot, d.shelter, d.carriage]
            .into_iter()
            .flatten()
            .all(|i| i < SIZE)
            && (!d.active || d.rally.is_some() && d.shelter.is_some() && d.rally != d.shelter)
            && (d.carriage.is_none() || d.depot.is_some() && d.rally.is_some())
            && d.team.len() == d.guards as usize
            && d.guards <= 12
            && d.pressure <= 48
            && d.team.is_disjoint(&d.civilians)
            && d.team
                .iter()
                .chain(&d.civilians)
                .all(|&i| i > 0 && i <= self.world.economy.next_id)
            && (d.active || d.team.is_empty() && d.civilians.is_empty())
            && d.victories <= d.rounds
            && d.rounds <= 100_000_000
            && d.delivered <= 12 + d.rounds * 6
            && d.used <= 12 + d.rounds * 6 + d.delivered
    }
}

#[test]
fn drill_cannot_muster_absent_residents() {
    use DefenseAction::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(40, 45).unwrap();
    c.edit(road, road + 20, Road);
    c.edit(road + SIDE, road + SIDE + 12, Homes);
    for _ in 0..48 {
        c.step();
    }
    c.defense_action(road, Rally).unwrap();
    c.defense_action(road + 20, Shelter).unwrap();
    c.world
        .passengers
        .extend(c.world.economy.residents.keys().copied());
    assert!(c.defense_action(0, Start).is_err());
    c.world.passengers.clear();
    c.defense_action(0, Start).unwrap();
    let guards = c.world.defense.guards;
    c.world
        .passengers
        .extend(c.world.defense.civilians.iter().copied());
    assert!(c.defense_action(0, Reinforce).is_err());
    assert_eq!(guards, c.world.defense.guards);
    c.world.passengers.clear();
    c.defense_action(0, Reinforce).unwrap();
    assert_eq!(guards + 1, c.world.defense.guards);
}

#[test]
fn drill_round_trip() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(48, 48).unwrap();
    c.edit(road, road + 9, Road);
    c.place_estate(road - 2 * SIDE, CastleKind::Keep)?;
    c.edit(road + 4 + SIDE, road + 9 + SIDE, Homes);
    for _ in 0..385 {
        c.step();
    }
    c.defense_action(road, DefenseAction::Rally)?;
    c.defense_action(road + 9, DefenseAction::Shelter)?;
    c.defense_action(0, DefenseAction::Start)?;
    for tick in 1..=48 {
        c.step();
        let bytes = c.encode()?;
        c.restore(&bytes)
            .map_err(|err| format!("drill step {tick} / {err}"))?;
        assert_eq!(bytes, c.encode()?);
    }
    Ok(())
}
