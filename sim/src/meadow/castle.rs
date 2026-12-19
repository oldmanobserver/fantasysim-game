//! Greywatch modular plans. Drafts reserve land. Approval commits recovered
//! stone first, then fills any shortfall with local Free Build supplies.
use super::*;
use std::collections::BTreeSet;
use CastleAction::{Build, Floor, Gate, Hall, Moat, Remove, Stair, Store, Toggle, Tower, Wall};
const LOFT: Id = 3 * PLANE;
const WORK: u8 = 4;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CastleAction {
    Wall,
    Tower,
    Gate,
    Moat,
    Floor,
    Hall,
    Store,
    Stair,
    Build,
    Toggle,
    Remove,
}
pub const CASTLE_ACTIONS: &[(CastleAction, &str)] = &[
    (Wall, "Wall"),
    (Tower, "Tower"),
    (Gate, "Gate on road"),
    (Moat, "Moat"),
    (Floor, "Floor"),
    (Hall, "Great hall"),
    (Store, "Store room"),
    (Stair, "Stairs"),
    (Build, "Build drafts"),
    (Toggle, "Open / close"),
    (Remove, "Remove"),
];
impl CastleAction {
    pub(super) fn cost(self) -> u32 {
        match self {
            Wall => 4,
            Tower => 8,
            Gate => 6,
            Moat => 0,
            Floor => 1,
            Hall | Store => 3,
            Stair => 2,
            _ => 0,
        }
    }
    fn interior(self) -> bool {
        matches!(self, Floor | Hall | Store | Stair)
    }
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Castle {
    pub estates: BTreeMap<Id, Estate>,
    pub parts: BTreeMap<Id, CastlePart>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CastlePart {
    pub kind: CastleAction,
    pub built: bool,
    pub closed: bool,
    pub approved: bool,
    pub progress: u8,
    pub vertical: bool,
    pub(super) recovered: u32,
}
impl CastlePart {
    pub(super) fn draft(kind: CastleAction, vertical: bool) -> Self {
        Self {
            kind,
            vertical,
            built: false,
            closed: false,
            approved: false,
            progress: 0,
            recovered: 0,
        }
    }
}
impl Castle {
    // Every upper floor must be supported directly and lead to stairs
    // through the upper plan. Draft cancellation cannot strand another room.
    fn supported(&self) -> bool {
        // A route must exist after each wave finishes, independently of
        // rooms which were approved later or still in draft.
        (0..=WORK + 1).all(|stage| self.accessible_by(stage))
    }
    fn accessible_by(&self, stage: u8) -> bool {
        let mut rooms = BTreeSet::new();
        let mut stairs = Vec::new();
        for (&id, p) in self.parts.range(LOFT..) {
            if p.progress + u8::from(p.approved) < stage {
                continue;
            }
            let Some(base) = self.parts.get(&(id - LOFT)) else {
                return false;
            };
            if !(base.built || base.approved && base.progress == p.progress)
                || !base.kind.interior()
            {
                return false;
            }
            rooms.insert(id);
            if base.kind == Stair {
                stairs.push(id);
            }
        }
        while let Some(id) = stairs.pop() {
            if rooms.remove(&id) {
                stairs.extend(adjacent(id).filter(|n| rooms.contains(n)));
            }
        }
        rooms.is_empty()
    }
}
impl City {
    pub fn castle_reserved(&self, id: Id) -> bool {
        self.world.castle.parts.contains_key(&id)
    }
    pub fn castle_blocked(&self, id: Id) -> bool {
        self.world
            .castle
            .parts
            .get(&id)
            .is_some_and(|p| p.kind == Gate && p.built && p.closed)
    }
    pub fn castle_stone(&self) -> u64 {
        self.world
            .castle
            .parts
            .values()
            .map(|p| u64::from(p.recovered))
            .sum()
    }
    fn castle_site(&self, id: Id, kind: CastleAction) -> bool {
        if id >= SIZE || matches!(kind, Build | Toggle | Remove) {
            return false;
        }
        let w = &self.world;
        if id >= LOFT {
            return matches!(kind, Floor | Hall | Store)
                && !w.strata.terrain.contains(&id)
                && !w.lots.contains_key(&id);
        }
        if id >= PLANE
            || !self.ready(id)
            || self.street_reserved(id)
            || (1..4).any(|k| {
                let peer = k * PLANE + id;
                w.strata.stairs.contains(&peer) || w.strata.lifts.contains(&peer)
            })
        {
            return false;
        }
        if kind == Gate && self.estate_at(id).is_none() {
            w.lots.get(&id).is_some_and(|l| l.kind.road())
                && !self.utility_node(id)
                && !self.street_status(id, self.minute()).designated
        } else {
            !w.lots.contains_key(&id)
        }
    }
    fn gate_busy(&self, id: Id) -> bool {
        let w = &self.world;
        w.defense.carriage == Some(id)
            || self.party_at() == Some(id)
            || w.trade.wagon == Some(id)
            || w.trade.porter == Some(id)
            || w.economy
                .residents
                .values()
                .any(|r| r.at == id || r.next == id)
            || w.economy
                .deliveries
                .values()
                .any(|r| r.at == id || r.next == id)
    }
    pub fn castle_preview(&self, a: Id, b: Id, k: CastleAction) -> Result<Vec<Id>, String> {
        if a >= SIZE || b >= SIZE || floor(a) != floor(b) {
            return Err("Choose a single level".into());
        }
        let castle = &self.world.castle;
        if k == Build {
            let ids: Vec<_> = castle
                .parts
                .iter()
                .filter_map(|(&id, p)| (!p.approved).then_some(id))
                .collect();
            if ids.is_empty() {
                return Err("Draw a castle plan first".into());
            }
            return Ok(ids);
        }
        if k == Toggle {
            if let Some(p) = castle.parts.get(&a).filter(|p| p.built && p.kind == Gate) {
                if !p.closed && self.gate_busy(a) {
                    return Err("Gate occupied. Wait for traffic to clear.".into());
                }
                return Ok(vec![a]);
            }
            return Err("Select a finished gate".into());
        }
        let mut ids = area(
            a,
            b,
            if matches!(k, Wall | Moat) {
                Road
            } else {
                Inspect
            },
        );
        if k == Remove {
            ids.retain(|id| castle.parts.contains_key(id));
            if ids.is_empty() {
                return Err("Select castle parts to remove".into());
            }
            let mut remaining = castle.clone();
            for id in &ids {
                remaining.parts.remove(id);
            }
            if !remaining.supported() {
                return Err("Remove upper rooms first. Keep a route to stairs.".into());
            }
            return Ok(ids);
        }
        if !matches!(floor(a), 0 | 3) {
            return Err("Build on Surface or Loft".into());
        }
        if a >= LOFT && !matches!(k, Hall | Store | Floor) {
            return Err("Upstairs accepts floors, halls and stores".into());
        }
        ids.retain(|id| !castle.parts.get(id).is_some_and(|p| p.kind == k));
        if ids.is_empty() {
            return Err("Already in the plan".into());
        }
        for &id in &ids {
            if castle.parts.contains_key(&id) {
                return Err("Remove the existing castle part first".into());
            }
            if !self.castle_site(id, k) {
                return Err(if k == Gate {
                    "Choose a plain surface road without links or utilities"
                } else {
                    "Choose clear ground away from streets, trees and links"
                }
                .into());
            }
        }
        if a >= LOFT {
            let mut plan = castle.clone();
            for &id in &ids {
                plan.parts.insert(id, CastlePart::draft(k, false));
            }
            if !plan.accessible_by(0) {
                return Err(
                    "Start above completed stairs. Extend over finished rooms or floors.".into(),
                );
            }
        }
        Ok(ids)
    }
    pub fn castle_action(&mut self, a: Id, b: Id, k: CastleAction) -> Result<(), String> {
        let ids = self.castle_preview(a, b, k)?;
        self.checkpoint();
        for id in ids {
            match k {
                Build => {
                    let p = self.world.castle.parts.get_mut(&id).unwrap();
                    p.approved = true;
                    p.recovered = p.kind.cost().min(self.world.strata.stone);
                    self.world.strata.stone -= p.recovered;
                }
                Remove => {
                    let p = self.world.castle.parts.remove(&id).unwrap();
                    self.world.strata.stone += p.recovered;
                }
                Toggle => {
                    let p = self.world.castle.parts.get_mut(&id).unwrap();
                    p.closed = !p.closed;
                }
                _ => {
                    let vertical = if k == Gate {
                        adjacent(id).any(|n| {
                            id.abs_diff(n) == SIDE
                                && self.world.lots.get(&n).is_some_and(|l| l.kind.road())
                        })
                    } else {
                        id / SIDE != a / SIDE || a % SIDE == b % SIDE
                    };
                    self.world
                        .castle
                        .parts
                        .insert(id, CastlePart::draft(k, vertical));
                }
            }
        }
        if matches!(k, Toggle | Remove) {
            self.rebuild()
        }
        Ok(())
    }
    pub fn castle_step(&mut self) -> bool {
        let wait = self.waiting_estates();
        let mut reconnect = false;
        for (_, p) in self
            .world
            .castle
            .parts
            .iter_mut()
            .filter(|(i, p)| p.approved && !p.built && !wait.contains(i))
        {
            p.progress += 1;
            p.built = p.progress == WORK;
            reconnect = true;
        }
        reconnect
    }
    pub fn valid_castle(&self) -> bool {
        let castle = &self.world.castle;
        self.valid_estates()
            && castle.parts.iter().all(|(&id, p)| {
                self.castle_site(id, p.kind)
                    && p.recovered <= p.kind.cost()
                    && (p.approved || p.progress == 0 && p.recovered == 0)
                    && p.progress <= WORK
                    && p.built == (p.progress == WORK)
                    && (!p.closed || p.built && p.kind == Gate)
            })
            && castle.supported()
    }
    pub fn castle_strength(&self) -> u32 {
        self.world
            .castle
            .parts
            .values()
            .filter(|p| p.built)
            .map(|p| match p.kind {
                Wall => 2,
                Tower => 6,
                Gate if p.closed => 5,
                Gate => 2,
                Moat => 1,
                _ => 0,
            })
            .sum()
    }
    fn castle_access(&self, district: Option<Id>) -> BTreeSet<Id> {
        let parts = &self.world.castle.parts;
        let mut reached = BTreeSet::new();
        let mut stack: Vec<_> = parts
            .keys()
            .copied()
            .filter(|&id| {
                id < PLANE
                    && adjacent(id).any(|i| {
                        self.network[i as usize] != SIZE
                            && district.is_none_or(|d| d == self.network[i as usize])
                    })
            })
            .collect();
        while let Some(id) = stack.pop() {
            if reached.contains(&id) {
                continue;
            }
            let Some(p) = parts.get(&id) else { continue };
            if !p.built || !p.kind.interior() && p.kind != Tower {
                continue;
            }
            reached.insert(id);
            if p.kind == Stair {
                stack.push(id + LOFT)
            }
            if p.kind != Tower {
                stack.extend(adjacent(id))
            }
        }
        reached
    }
    pub fn castle_shelter(&self) -> u32 {
        self.shelter_in(None)
    }
    pub(super) fn shelter_in(&self, district: Option<Id>) -> u32 {
        self.estate_beds(district)
            + self
                .castle_access(district)
                .iter()
                .filter(|&&id| self.estate_at(id).is_none())
                .map(|i| match self.world.castle.parts[i].kind {
                    Tower => 6,
                    Hall => 12,
                    _ => 0,
                })
                .sum::<u32>()
    }
    pub fn castle_info(&self, id: Id) -> Vec<String> {
        let parts = &self.world.castle.parts;
        let built = parts.values().filter(|p| p.built).count();
        let pending = parts.values().filter(|p| !p.approved);
        let cost: u32 = pending.clone().map(|p| p.kind.cost()).sum();
        let drafts = pending.count();
        let mut lines = vec![
            format!("Drafts {drafts} / finished {built}"),
            format!(
                "Draft stone {cost} / mined {}",
                cost.min(self.world.strata.stone)
            ),
            format!(
                "Local supply {}",
                cost.saturating_sub(self.world.strata.stone)
            ),
            format!("Recovered committed {}", self.castle_stone()),
            format!(
                "Strength {} / shelter {}",
                self.castle_strength(),
                self.castle_shelter()
            ),
        ];
        if let Some(p) = parts.get(&id) {
            let state = if !p.approved {
                "Draft"
            } else if !p.built {
                "Building"
            } else if p.closed {
                "Closed"
            } else if p.kind == Gate {
                "Open"
            } else {
                "Built"
            };
            lines.push(format!(
                "{:?}   {}   {}/{}",
                p.kind, state, p.progress, WORK
            ));
            if p.approved {
                lines.push(format!(
                    "Mined {} / local {}",
                    p.recovered,
                    p.kind.cost() - p.recovered
                ));
            }
            if p.built && p.kind.interior() {
                lines.push(
                    if self.castle_access(None).contains(&id) {
                        "Road access"
                    } else {
                        "Needs access to a road"
                    }
                    .into(),
                );
            }
        } else {
            lines.push("Approve plans with Build drafts.".into());
            lines.push("Draw on Loft above finished stairs.".into());
        }
        lines
    }
}

fn at(x: i32, z: i32) -> Id {
    tile(x, z).unwrap()
}
pub fn castle_fixture() -> City {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(at(48, 48), at(48, 62), Road);
    for (k, x, z, u, v) in [
        (Tower, 44, 42, 44, 42),
        (Tower, 52, 42, 52, 42),
        (Tower, 44, 50, 44, 50),
        (Tower, 52, 50, 52, 50),
        (Wall, 45, 42, 51, 42),
        (Wall, 44, 43, 44, 49),
        (Wall, 52, 43, 52, 49),
        (Wall, 45, 50, 47, 50),
        (Wall, 49, 50, 51, 50),
        (Gate, 48, 50, 48, 50),
        (Moat, 43, 41, 53, 41),
        (Moat, 43, 42, 43, 51),
        (Moat, 53, 42, 53, 51),
        (Moat, 44, 51, 47, 51),
        (Moat, 49, 51, 52, 51),
        (Hall, 47, 44, 49, 45),
        (Stair, 47, 46, 47, 46),
        (Floor, 48, 46, 48, 47),
        (Store, 49, 46, 49, 46),
    ] {
        c.castle_action(at(x, z), at(u, v), k).unwrap();
    }
    let stairs = at(47, 46);
    c.castle_action(stairs, stairs, Build).unwrap();
    for _ in 0..WORK {
        c.step();
    }
    c.castle_action(stairs + LOFT, at(49, 44) + LOFT, Hall)
        .unwrap();
    c.castle_action(stairs, stairs, Build).unwrap();
    for _ in 0..WORK {
        c.step();
    }
    c
}
pub fn castle_check() -> Result<serde_json::Value, String> {
    let mut c = castle_fixture();
    let gate = at(48, 50);
    let inside = at(48, 48);
    let outside = at(48, 55);
    if c.route_step(inside, outside, true).is_none() || c.castle_shelter() == 0 {
        return Err("No courtyard access".into());
    }
    c.castle_action(gate, gate, Toggle)?;
    if c.route_step(inside, outside, false).is_some()
        || c.route_step(inside, outside, true).is_some()
    {
        return Err("Closed gate leaked".into());
    }
    let mut after = City::new(c.world.seed, c.capacity);
    after.restore(&c.encode()?)?;
    if after.world != c.world || !after.castle_blocked(gate) {
        return Err("Gate replay".into());
    }
    c.castle_action(gate, gate, Toggle)?;
    let mine = inside + PLANE;
    c.build_layer(mine, mine, super::Build::Stairs)?;
    let wall = at(45, 46);
    let before = c.world.strata.stone;
    c.castle_action(wall, wall, Wall)?;
    if before != 4 || c.world.strata.stone != before {
        return Err("Draft spent stone".into());
    }
    c.castle_action(wall, wall, Build)?;
    c.step();
    after.restore(&c.encode()?)?;
    for _ in 1..WORK {
        c.step();
        after.step();
    }
    let p = c.world.castle.parts[&wall];
    if !p.built
        || p.recovered != before
        || c.world.strata.stone != 0
        || c.world != after.world
        || !c.valid_strata()
    {
        return Err("Wall recovery mismatch".into());
    }
    Ok(
        serde_json::json!({"parts":c.world.castle.parts.len(),"strength":c.castle_strength(),"shelter":c.castle_shelter(),"mine":mine,"recovered":before,"wall":wall,"installed":p.recovered,"gate_closed":true,"replay":true}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate_conflicts_and_invalid_materials_are_atomic() {
        let mut c = castle_fixture();
        let gate = at(48, 50);
        let before = c.world.clone();
        assert!(c
            .street_action(gate, gate, StreetAction::Designate)
            .is_err());
        assert!(c.utility_action(gate, UtilityAction::Source).is_err());
        assert_eq!(c.edit(gate, gate, Erase), 0);
        assert_eq!(c.world, before);
        let mut bad = c.clone();
        bad.world.castle.parts.get_mut(&gate).unwrap().recovered = 1;
        assert!(c.restore(&bad.encode().unwrap()).is_err());
        assert_eq!(c.world, before);
        let ordinary = at(48, 56);
        c.utility_action(ordinary, UtilityAction::Source).unwrap();
        assert!(c.castle_action(ordinary, ordinary, Gate).is_err());
        c.castle_action(gate, gate, Toggle).unwrap();
        c.restore(&c.encode().unwrap()).unwrap();
        assert!(c.castle_blocked(gate));
    }
    #[test]
    fn gates_and_stone() {
        castle_check().unwrap();
    }
    #[test]
    fn reserve_and_release() {
        let mut c = City::new(46, [8; 5]);
        let a = at(42, 30);
        c.build_layer(a + PLANE, a + PLANE, super::super::Build::Stairs)
            .unwrap();
        let w = a + 1;
        c.castle_action(w, w, Wall).unwrap();
        assert_eq!(c.edit(w, w, Road), 0);
        c.castle_action(w, w, Build).unwrap();
        assert_eq!(c.world.strata.stone, 0);
        c.castle_action(w, w, Remove).unwrap();
        assert_eq!(c.world.strata.stone, 4);
        assert!(c.undo(false) && c.world.strata.stone == 0 && c.valid_strata());
        assert!(c.undo(true) && c.valid_strata());
    }
    #[test]
    fn room_dependencies() {
        let mut c = castle_fixture();
        let stair = at(47, 46);
        assert!(c.castle_action(stair, stair, Remove).is_err());
        assert!(c.castle_action(stair + LOFT, stair + LOFT, Remove).is_err());
        c.castle_action(stair + LOFT, at(49, 44) + LOFT, Remove)
            .unwrap();
        c.castle_action(stair, stair, Remove).unwrap();
        assert!(c.valid_castle());
    }
}
