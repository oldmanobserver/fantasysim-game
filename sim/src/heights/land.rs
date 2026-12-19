//! Three Neighborhoods. Ground ownership, excavation and leases use the same
//! horizontal tile IDs. Each layer owns its own permission and occupancy.
use super::Layer;
use crate::meadow::{adjacent, Id, PLANE as SIZE, SIDE};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const STACK: Id = 48 * SIDE + 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Species {
    Human,
    Dwarf,
    Elf,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Policy {
    #[default]
    Open,
    Preferred,
    Strict,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandAction {
    Dig,
    Support,
    Platform,
    Name,
    Protect,
    Formalize,
    Policy,
    Settle,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Citizen {
    pub id: u32,
    pub home: Id,
    pub at: Id,
    pub walks: u64,
    pub layer: Layer,
    pub species: Species,
    pub household: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tree {
    pub name: String,
    pub protected: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Land {
    pub stone: u32,
    pub tunnels: BTreeSet<Id>,
    pub supports: BTreeSet<Id>,
    pub platforms: BTreeSet<Id>,
    pub roads: BTreeSet<Id>,
    pub trees: BTreeMap<Id, Tree>,
    pub wear: BTreeMap<Id, u8>,
    pub residents: Vec<Citizen>,
    policies: BTreeMap<Layer, Policy>,
    decay: u8,
}

fn distance(a: Id, b: Id) -> Id {
    (a % SIDE).abs_diff(b % SIDE) + (a / SIDE).abs_diff(b / SIDE)
}

impl Land {
    pub fn demo(large: bool) -> Self {
        use Layer::*;
        use Species::*;
        let mut land = Self {
            stone: 12,
            ..Self::default()
        };
        land.roads.extend(49 * SIDE..50 * SIDE);
        for i in STACK - 8..=STACK + 8 {
            land.tunnels.insert(i);
            land.platforms.insert(i);

            if i.is_multiple_of(4) {
                land.supports.insert(i);
                land.trees.insert(
                    i - SIDE,
                    Tree {
                        name: if i == STACK - 4 {
                            "Old Rowan".into()
                        } else {
                            String::new()
                        },
                        protected: i == STACK - 4,
                    },
                );
            }
        }
        for (layer, id, family) in [
            (Upstairs, STACK, [Human, Dwarf, Human, Dwarf]),
            (Mine, STACK - 7, [Dwarf; 4]),
            (Canopy, STACK + 7, [Elf; 4]),
            (Surface, STACK + 2 * SIDE - 4, [Human; 4]),
            (Surface, STACK + 2 * SIDE + 4, [Human; 4]),
            (Canopy, STACK - 6, [Elf; 4]),
        ] {
            land.lease(id, layer, &family);
        }
        if large {
            // Connect each residential lane to the central district.

            land.roads.extend((50..=65).map(|z| z * SIDE + 23));
            for row in 0..5 {
                let road = (53 + row * 3) * SIDE + 24;
                for x in 0..49 {
                    if land.residents.len() >= 1000 {
                        break;
                    }
                    let id = road + x;
                    land.roads.insert(id);
                    land.lease(
                        id + SIDE,
                        Surface,
                        &[[Human, Dwarf, Elf][(x % 3) as usize]; 4],
                    );
                }
            }
        }
        land
    }
    fn lease(&mut self, home: Id, layer: Layer, members: &[Species]) {
        let household = self.residents.last().map_or(1, |r| r.household + 1);
        for &species in members {
            self.residents.push(Citizen {
                id: self.residents.len() as u32 + 1,
                household,
                species,
                home,
                at: home,
                walks: 0,
                layer,
            });
        }
    }
    pub fn authority(&self, id: Id, layer: Layer) -> &'static str {
        match layer {
            Layer::Mine if self.tunnels.contains(&id) => "Miners guild",
            Layer::Surface if id == STACK => "Forge guild",
            Layer::Upstairs if id == STACK => "Tenant lease",
            Layer::Canopy if self.platforms.contains(&id) => "Canopy wardens",
            Layer::Surface if self.trees.contains_key(&id) => "Tree wardens",
            Layer::Surface if self.roads.contains(&id) => "Public street",
            _ if self
                .residents
                .iter()
                .any(|r| r.home == id && r.layer == layer) =>
            {
                "Tenant lease"
            }
            _ => "Unclaimed",
        }
    }
    pub fn policy(&self, layer: Layer) -> Policy {
        self.policies.get(&layer).copied().unwrap_or_default()
    }

    // Never split a family. Preferred only breaks a tie between eligible bids.
    fn choose(&self, layer: Layer) -> Option<[Species; 2]> {
        use Species::*;
        let native = match layer {
            Layer::Mine => Dwarf,
            Layer::Canopy => Elf,
            _ => Human,
        };
        let candidates = [[Human, Human], [Human, Dwarf]];
        let best = candidates
            .iter()
            .find(|family| family.contains(&native))
            .copied();
        match self.policy(layer) {
            Policy::Open => Some(candidates[0]),
            Policy::Preferred => best.or(Some(candidates[0])),
            Policy::Strict => best,
        }
    }
    fn settle(&mut self, id: Id, layer: Layer) -> Result<(), String> {
        if id / SIDE == 48
            && match layer {
                Layer::Surface => (44..=52).contains(&(id % SIDE)),
                Layer::Mine => matches!(id % SIDE, 44 | 46 | 48),
                Layer::Canopy => id % SIDE == 52,
                Layer::Upstairs => false,
            }
        {
            return Err("Keep transfer landings and the forge route clear".into());
        }
        if self
            .residents
            .iter()
            .any(|r| r.home == id && r.layer == layer)
        {
            return Err("Home already leased".into());
        }
        let habitat = match layer {
            Layer::Surface => {
                id != STACK
                    && !self.trees.contains_key(&id)
                    && !self.roads.contains(&id)
                    && !self.wear.contains_key(&id)
                    && adjacent(id).any(|n| self.roads.contains(&n))
            }
            Layer::Mine => {
                self.tunnels.contains(&id) && self.supports.iter().any(|&n| distance(id, n) <= 2)
            }
            Layer::Canopy => self.platforms.contains(&id),
            Layer::Upstairs => id == STACK,
        };
        if !habitat {
            return Err("Needs a street, supported tunnel or deck".into());
        }
        let family = self
            .choose(layer)
            .ok_or("No eligible family. Relax strict policy.")?;
        self.lease(id, layer, &family);
        Ok(())
    }

    pub fn apply(&mut self, id: Id, layer: Layer, action: LandAction) -> Result<(), String> {
        use Layer::*;
        if id >= SIZE {
            return Err("Outside district".into());
        }
        match (action, layer) {
            (LandAction::Policy, _) => {
                self.policies.insert(
                    layer,
                    match self.policy(layer) {
                        Policy::Open => Policy::Preferred,
                        Policy::Preferred => Policy::Strict,
                        Policy::Strict => Policy::Open,
                    },
                );
            }
            (LandAction::Settle, _) => return self.settle(id, layer),
            (LandAction::Dig, Mine) => {
                if self.tunnels.contains(&id) {
                    return Err("Already dug".into());
                }
                if self.trees.get(&id).is_some_and(|t| t.protected) {
                    return Err("Protected roots. Choose another cut.".into());
                }
                if !adjacent(id).any(|n| self.tunnels.contains(&n)) {
                    return Err("Extend an existing tunnel".into());
                }
                if !self.supports.iter().any(|&n| distance(n, id) <= 2) {
                    return Err("Build a support within two tiles".into());
                }
                self.tunnels.insert(id);
                self.stone += 4;
            }
            (LandAction::Support, Mine) => {
                if !self.tunnels.contains(&id) {
                    return Err("Support a tunnel tile".into());
                }
                if self.stone < 2 {
                    return Err("Need two stone".into());
                }
                if !self.supports.insert(id) {
                    return Err("Already supported".into());
                }
                self.stone -= 2;
            }
            (LandAction::Platform, Canopy) => {
                if !adjacent(id).any(|n| self.platforms.contains(&n))
                    || !self.trees.keys().any(|&n| distance(n, id) <= 3)
                {
                    return Err("Extend a deck near a tree".into());
                }
                if !self.platforms.insert(id) {
                    return Err("Already decked".into());
                }
            }
            (LandAction::Name | LandAction::Protect, Surface) => {
                let tree = self.trees.get_mut(&id).ok_or("Select a tree")?;
                if action == LandAction::Name {
                    tree.name = if tree.name.starts_with("Silver") {
                        format!("Ember Ash {id}")
                    } else {
                        format!("Silver Oak {id}")
                    };
                } else {
                    if !tree.protected && self.tunnels.contains(&id) {
                        return Err("Roots already excavated".into());
                    }
                    tree.protected = !tree.protected;
                }
            }
            (LandAction::Formalize, Surface) => {
                if self.wear.get(&id).copied().unwrap_or_default() < 3 {
                    return Err("Needs repeated foot traffic".into());
                }
                if !adjacent(id).any(|n| self.roads.contains(&n)) {
                    return Err("Extend a public street".into());
                }
                self.wear.remove(&id);
                self.roads.insert(id);
            }
            _ => return Err("Switch to the matching layer".into()),
        }
        Ok(())
    }
    fn walkable(&self, id: Id) -> bool {
        id < SIZE
            && id != STACK
            && !self.roads.contains(&id)
            && !self.trees.contains_key(&id)
            && !self
                .residents
                .iter()
                .any(|r| r.home == id && r.layer == Layer::Surface)
    }
    pub fn traffic(&mut self, id: Id) {
        if self.walkable(id) {
            let value = self.wear.entry(id).or_default();
            *value = value.saturating_add(2).min(12);
        }
    }
    pub fn step(&mut self) {
        // Stagger local errands. Each walker visits a public street and a
        // neighboring street tile before retracing the route to their own door.
        for r in &mut self.residents {
            if r.layer != Layer::Surface {
                continue;
            }
            let phase = (u32::from(self.decay) + r.id) % 12;
            if phase > 3 {
                continue;
            }
            let Some(door) = adjacent(r.home).find(|i| self.roads.contains(i)) else {
                continue;
            };
            match phase {
                0 => r.at = door,
                1 if r.at == door => {
                    let mut choices = adjacent(door).filter(|n| self.roads.contains(n));
                    r.at = if r.id.is_multiple_of(2) {
                        choices.next()
                    } else {
                        choices.last()
                    }
                    .unwrap_or(door);
                }
                2 if r.at != r.home => r.at = door,
                3 if r.at == door => {
                    r.at = r.home;
                    r.walks = r.walks.saturating_add(1);
                }
                _ => {}
            }
        }
        self.decay += 1;
        if self.decay == 48 {
            self.decay = 0;
            self.wear.retain(|_, v| {
                *v = v.saturating_sub(1);
                *v > 0
            });
        }
    }
    pub fn valid(&self) -> bool {
        if self.decay >= 48
            || self.residents.len() < 24
            || self.residents.len() > SIZE as usize * 16
            || self.tunnels.len() < 17
            || self.supports.len() < 5
            || self.stone as u64 + 2 * (self.supports.len() as u64 - 5)
                != 12 + 4 * (self.tunnels.len() as u64 - 17)
            || !self.supports.is_subset(&self.tunnels)
            || self
                .roads
                .iter()
                .chain(&self.tunnels)
                .chain(&self.platforms)
                .any(|&i| i >= SIZE)
            || self.trees.iter().any(|(&id, t)| {
                id >= SIZE || t.name.len() > 64 || (t.protected && self.tunnels.contains(&id))
            })
            || self
                .wear
                .iter()
                .any(|(&id, &v)| !(1..=12).contains(&v) || !self.walkable(id))
            || !(STACK - 8..=STACK + 8).all(|id| {
                self.tunnels.contains(&id)
                    && self.platforms.contains(&id)
                    && self.roads.contains(&(id + SIDE))
            })
        {
            return false;
        }
        let mut tenants = BTreeSet::new();
        let mut previous = (0, STACK, Layer::Upstairs);
        for (n, r) in self.residents.iter().enumerate() {
            if r.id != n as u32 + 1
                || r.home >= SIZE
                || (r.at != r.home
                    && (r.layer != Layer::Surface
                        || !self.roads.contains(&r.at)
                        || distance(r.at, r.home) > 2))
            {
                return false;
            }
            if r.household == previous.0 + 1 {
                if !tenants.insert((r.home, r.layer)) {
                    return false;
                }
                previous = (r.household, r.home, r.layer);
            }
            if previous != (r.household, r.home, r.layer) {
                return false;
            }
            let ok = match r.layer {
                Layer::Surface => {
                    r.home != STACK
                        && !self.trees.contains_key(&r.home)
                        && !self.roads.contains(&r.home)
                        && adjacent(r.home).any(|n| self.roads.contains(&n))
                }
                Layer::Mine => self.tunnels.contains(&r.home),
                Layer::Canopy => self.platforms.contains(&r.home),
                Layer::Upstairs => r.home == STACK,
            };
            if !ok {
                return false;
            }
        }
        self.residents[0].layer == Layer::Upstairs
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use Layer::*;
    #[test]
    fn transfer_landings_remain_clear() {
        let mut l = Land::demo(false);
        let before = l.clone();
        for (id, layer) in [(STACK - 4, Surface), (STACK - 2, Mine), (STACK + 4, Canopy)] {
            assert!(l.apply(id, layer, LandAction::Settle).is_err());
        }
        assert_eq!(l, before);
    }
    #[test]
    fn roots_and_stone() {
        let mut l = Land::demo(false);
        assert!(l.valid());
        assert!(l.apply(STACK - 4 - SIDE, Mine, LandAction::Dig).is_err());
        l.apply(STACK - 3, Mine, LandAction::Support).unwrap();
        l.apply(STACK - 3 - SIDE, Mine, LandAction::Dig).unwrap();
        assert!(l.apply(STACK - 3 - SIDE, Mine, LandAction::Dig).is_err());
        assert_eq!(l.stone, 14);
        l.apply(STACK + 4 - SIDE, Surface, LandAction::Name)
            .unwrap();
        l.apply(STACK + 4 - SIDE, Surface, LandAction::Protect)
            .unwrap();
        l.apply(STACK + 3 - SIDE, Canopy, LandAction::Platform)
            .unwrap();
        assert!(l.valid());
    }
    #[test]
    fn mixed_eligibility() {
        let mut l = Land::demo(true);
        assert_eq!(l.residents.len(), 1000);
        for _ in 0..24 {
            l.step();
        }
        assert!(l
            .residents
            .iter()
            .filter(|r| r.layer == Layer::Surface)
            .all(|r| r.walks > 0));
        assert!(l.valid());
        assert_eq!(l.choose(Mine), Some([Species::Human; 2]));
        for layer in [Mine, Canopy] {
            l.apply(STACK, layer, LandAction::Policy).unwrap();
            assert!(l.choose(layer).is_some());
            l.apply(STACK, layer, LandAction::Policy).unwrap();
        }
        assert!(l.apply(STACK - 1, Canopy, LandAction::Settle).is_err());
        l.apply(STACK - 1, Mine, LandAction::Settle).unwrap();
        assert_eq!(l.residents.last().unwrap().species, Species::Dwarf);
        assert!(l.valid());
    }
    #[test]
    fn informal_path_recovers_without_frontage() {
        let mut l = Land::demo(false);
        let path = STACK - 1;
        for _ in 0..2 {
            l.traffic(path);
            l.traffic(STACK + 1);
        }
        assert!(l.apply(path - SIDE, Surface, LandAction::Settle).is_err());
        l.apply(path, Surface, LandAction::Formalize).unwrap();
        l.apply(path - SIDE, Surface, LandAction::Settle).unwrap();
        for _ in 0..200 {
            l.step();
        }
        assert!(l.wear.is_empty());
        assert!(l.roads.contains(&path));
        assert!(l.valid());
    }
}
