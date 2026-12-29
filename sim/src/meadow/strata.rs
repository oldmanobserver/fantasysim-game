//! Player-built strata share road and property IDs with the surface.
//! A landing belongs to the non-surface plane. Its other end is id % PLANE.
use super::*;
use std::collections::BTreeSet;
use Build::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Dig,
    Deck,
    Loft,
    Support,
    Stairs,
    Lift,
    Tree,
    Protect,
    Remove,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strata {
    pub terrain: BTreeSet<Id>,
    pub trees: BTreeSet<Id>,
    pub protected: BTreeSet<Id>,
    pub names: BTreeMap<Id, String>,
    pub supports: BTreeSet<Id>,
    pub stairs: BTreeSet<Id>,
    pub lifts: BTreeSet<Id>,
    pub closed_stairs: BTreeSet<Id>,
    pub closed_lifts: BTreeSet<Id>,
    pub stone: u32,
    // Removing the floor does not replenish a mineral deposit.
    mined: BTreeSet<Id>,
    masonry: BTreeSet<Id>,
}

impl Strata {
    fn landing(&self, id: Id) -> bool {
        self.stairs.contains(&id) || self.lifts.contains(&id)
    }
    fn supported(&self, id: Id, except: Id) -> bool {
        let test = |n| n != except && self.supports.contains(&n);
        test(id) || adjacent(id).any(|n| test(n) || adjacent(n).any(test))
    }
    pub(super) fn insert(&mut self, id: Id, plant: bool) {
        if !self.terrain.insert(id) {
            return;
        }
        if floor(id) == 1 && self.mined.insert(id) {
            self.stone += 4;
        }
        // Timber and canopy posts are automatic, including on long drags.
        if floor(id) != 3 && !self.supported(id, SIZE) {
            self.supports.insert(id);
            if floor(id) == 2 && plant {
                self.trees.insert(id % PLANE);
            }
        }
    }
    fn toggle(&mut self, id: Id, tool: Build, restore: bool) {
        let (existing, closed) = if tool == Stairs {
            (&mut self.stairs, &mut self.closed_stairs)
        } else {
            (&mut self.lifts, &mut self.closed_lifts)
        };
        if existing.insert(id) || restore || closed.contains(&id) {
            closed.remove(&id);
        } else {
            closed.insert(id);
        }
    }
}
impl City {
    pub fn rename_tree(&mut self, id: Id, name: &str) -> bool {
        let name = name.trim();
        if !self.world.strata.trees.contains(&id)
            || name.is_empty()
            || name.len() > 18
            || !name.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
        {
            return false;
        }
        self.checkpoint();
        self.world.strata.names.insert(id, name.into());
        true
    }
    pub fn ready(&self, id: Id) -> bool {
        id < SIZE
            && (if floor(id) == 0 {
                !self.world.strata.trees.contains(&id)
            } else {
                self.world.strata.terrain.contains(&id)
            })
    }
    pub fn can_zone(&self, id: Id, k: Use) -> bool {
        self.zone_allowed(id, k, false)
    }
    // Existing paint and back gardens can share a tree. New construction cannot.
    fn zone_allowed(&self, id: Id, k: Use, existing: bool) -> bool {
        if id >= SIZE {
            return false;
        }
        if !existing
            && k.road()
            && floor(id) < 3
            && (0..3).any(|level| {
                let other = id % PLANE + level * PLANE;
                other != id
                    && (self.world.lots.get(&other).is_some_and(|l| !l.kind.road())
                        || self.service_at(other).is_some()
                        || self.castle_reserved(other)
                        || self.street_reserved(other))
            })
        {
            return false;
        }
        if matches!(k, Erase | Inspect) {
            return true;
        }
        if (!k.road() && river_tile(id))
            || !(self.ready(id) || existing && floor(id) == 0 && self.tree_space(id))
            || self.service_at(id).is_some()
            || (k != Road && self.pending_paving(id))
            || self.street_reserved(id)
            || self.castle_reserved(id) && !(k.road() && self.has_road(id))
        {
            return false;
        }
        let s = &self.world.strata;
        if !k.road()
            && (s.landing(id) || (floor(id) == 0 && (1..4).any(|i| s.landing(i * PLANE + id))))
        {
            return false;
        }
        if floor(id) == 3 {
            let base = id % PLANE;
            return self
                .world
                .lots
                .get(&self.root(base))
                .is_some_and(|l| l.built() && (k.road() || !l.kind.road()));
        }
        true
    }
    pub fn can_erase(&self, id: Id) -> bool {
        id < SIZE
            && !self.castle_reserved(id)
            && !self.street_protected(id)
            && !self.trade_protected(self.root(id))
            && (floor(id) != 0
                || self.property(id).iter().all(|i| {
                    !self.world.lots.contains_key(&(i + 3 * PLANE))
                        && self.service_at(i + 3 * PLANE).is_none()
                }))
    }
    fn has_road(&self, id: Id) -> bool {
        self.world.lots.get(&id).is_some_and(|l| l.kind.road())
    }
    pub fn links(&self, id: Id, freight: bool) -> Vec<Id> {
        let s = &self.world.strata;
        let (built, closed) = if freight {
            (&s.lifts, &s.closed_lifts)
        } else {
            (&s.stairs, &s.closed_stairs)
        };
        if id >= SIZE || built.is_empty() || !self.has_road(id) {
            return Vec::new();
        }
        let active = |n: &Id| {
            built.contains(n) && !closed.contains(n) && (!freight || self.utility_lift(*n))
        };
        if id < PLANE {
            (1..4)
                .map(|i| i * PLANE + id)
                .filter(active)
                .filter(|&n| self.has_road(n))
                .collect()
        } else if active(&id) && self.has_road(id % PLANE) {
            vec![id % PLANE]
        } else {
            Vec::new()
        }
    }

    fn tree_space(&self, id: Id) -> bool {
        self.world.lots.get(&id).is_none_or(|lot| {
            let root = self.root(id);
            if root != id {
                return lot.kind == Homes && self.world.lots[&root].built();
            }
            !lot.kind.road()
                && !lot.kind.special()
                && lot.progress == 0
                && !self.world.plots.contains_key(&id)
        })
    }

    pub fn layer_preview(&self, a: Id, b: Id, tool: Build) -> Result<Vec<Id>, String> {
        if a >= SIZE || b >= SIZE || floor(a) != floor(b) {
            return Err("Choose a single level".into());
        }
        if tool == Tree && a != b {
            let ids: Vec<_> = area(a, b, Inspect)
                .into_iter()
                .filter(|&id| self.layer_preview(id, id, Tree).is_ok())
                .collect();
            return if ids.is_empty() {
                Err("No open ground or back gardens here".into())
            } else {
                Ok(ids)
            };
        }
        let s = &self.world.strata;
        let under = a % PLANE;
        if matches!(tool, Tree | Stairs | Lift) && river_tile(under) {
            return Err("Keep the channel open. Choose a dry bank.".into());
        }
        if self.service_at(a).is_some()
            || matches!(tool, Stairs | Lift | Tree) && self.service_at(under).is_some()
        {
            return Err("Erase the civic property first".into());
        }
        if matches!(tool, Stairs | Lift | Tree)
            && (self.castle_reserved(under) || self.castle_reserved(a))
        {
            return Err("Reserved for the castle".into());
        }
        if matches!(tool, Stairs | Lift | Tree) && self.street_reserved(under) {
            return Err("Reserved for street frontage".into());
        }
        match tool {
            Dig | Deck | Loft => {
                if !matches!((tool, floor(a)), (Dig, 1) | (Deck, 2) | (Loft, 3)) {
                    return Err("Choose the matching level".into());
                }
                let ids = area(a, b, Inspect);
                if ids.iter().any(|&id| self.castle_reserved(id)) {
                    return Err("Castle floor reserved".into());
                }
                if tool != Dig
                    && !ids.iter().any(|&i| {
                        s.terrain.contains(&i) || adjacent(i).any(|n| s.terrain.contains(&n))
                    })
                {
                    return Err("Start with stairs, then extend from an existing floor".into());
                }
                if tool == Dig && ids.iter().any(|&i| s.protected.contains(&(i % PLANE))) {
                    return Err("Protected roots block this cut".into());
                }
                if tool == Loft
                    && ids.iter().any(|&i| {
                        !self
                            .world
                            .lots
                            .get(&self.root(i % PLANE))
                            .is_some_and(|l| l.built())
                    })
                {
                    return Err("Build the surface property and road below first".into());
                }
                let new: Vec<_> = ids
                    .into_iter()
                    .filter(|id| !s.terrain.contains(id))
                    .collect();
                if new.is_empty() {
                    return Err("Already prepared".into());
                }
                return Ok(new);
            }
            Stairs | Lift => {
                if floor(a) == 0 {
                    return Err("Place from the destination level".into());
                }
                if (1..3).any(|level| {
                    let other = under + level * PLANE;
                    other != a
                        && (self.world.lots.get(&other).is_some_and(|l| !l.kind.road())
                            || self.service_at(other).is_some()
                            || self.castle_reserved(other)
                            || self.street_reserved(other))
                }) {
                    return Err("Another property reserves this landing".into());
                }
                for id in [a, under] {
                    if self
                        .world
                        .lots
                        .get(&id)
                        .is_some_and(|l| !l.kind.road() && (l.progress > 0 || self.root(id) != id))
                        || s.trees.contains(&id)
                    {
                        return Err("Both landings need a road or unclaimed land".into());
                    }
                }
            }
            Support => {
                if floor(a) != 1 || !s.terrain.contains(&a) {
                    return Err("Select an excavated tile".into());
                }
                if s.masonry.contains(&a) {
                    return Err("Already reinforced".into());
                }
                if s.stone < 2 {
                    return Err("Need two stone".into());
                }
            }
            Tree => {
                if a >= PLANE
                    || s.trees.contains(&a)
                    || !self.tree_space(a)
                    || self.surface_owner(a).is_some()
                    || (1..4).any(|i| s.landing(i * PLANE + a))
                {
                    return Err("Choose open ground, a vacant zone or a back garden".into());
                }
            }
            Protect => {
                if !s.trees.contains(&a) {
                    return Err("Select a planted surface tree".into());
                }
                if s.terrain.contains(&(a + PLANE)) {
                    return Err("The roots have already been excavated".into());
                }
            }
            Remove => {
                if floor(a) == 0 {
                    if !s.trees.contains(&a) {
                        return Err("Select a planted tree".into());
                    }
                    if s.protected.contains(&a) {
                        return Err("Release protection first".into());
                    }
                    if s.supports.contains(&(a + 2 * PLANE)) {
                        return Err("Remove the supported deck first".into());
                    }
                } else if !s.landing(a) {
                    if !s.terrain.contains(&a) {
                        return Err("No floor here".into());
                    }
                    if self.world.lots.contains_key(&a) {
                        return Err("Erase roads and properties first".into());
                    }
                    if s.supports.contains(&a)
                        && s.terrain
                            .iter()
                            .any(|&i| i != a && floor(i) == floor(a) && !s.supported(i, a))
                    {
                        return Err("Remove dependent flooring or add support first".into());
                    }
                }
            }
        }
        Ok(vec![a])
    }

    pub fn build_layer(&mut self, a: Id, b: Id, tool: Build) -> Result<usize, String> {
        let ids = self.layer_preview(a, b, tool)?;
        self.checkpoint();
        let restore = !self.has_road(a) || !self.has_road(a % PLANE);
        let s = &mut self.world.strata;
        match tool {
            Dig | Deck | Loft => {
                for &id in &ids {
                    let base = id % PLANE;
                    let plant = !self.world.castle.parts.contains_key(&base)
                        && !self.world.lots.contains_key(&base)
                        && !(1..4).any(|i| s.landing(i * PLANE + base));
                    s.insert(id, plant);
                }
            }
            Stairs | Lift => {
                s.insert(a, false);
                for id in [a, a % PLANE] {
                    if !self.world.lots.get(&id).is_some_and(|l| l.kind.road()) {
                        self.world.zoning.remove(id);
                        self.world.lots.insert(
                            id,
                            Lot {
                                kind: Road,
                                progress: 6,
                            },
                        );
                    }
                }
                s.toggle(a, tool, restore);
            }
            Support => {
                s.supports.insert(a);
                s.masonry.insert(a);
                s.stone -= 2;
            }
            Tree => {
                s.trees.extend(ids.iter().copied());
            }
            Protect => {
                if !s.protected.insert(a) {
                    s.protected.remove(&a);
                }
            }
            Remove if a < PLANE => {
                s.trees.remove(&a);
                s.names.remove(&a);
            }
            Remove if s.landing(a) => {
                s.stairs.remove(&a);
                s.lifts.remove(&a);
                s.closed_stairs.remove(&a);
                s.closed_lifts.remove(&a);
            }
            Remove => {
                s.terrain.remove(&a);
                s.supports.remove(&a);
                if s.masonry.remove(&a) {
                    s.stone += 2;
                }
            }
        }
        self.rebuild();
        Ok(ids.len())
    }
    pub fn valid_strata(&self) -> bool {
        let s = &self.world.strata;
        s.terrain.iter().all(|&id| {
            (PLANE..SIZE).contains(&id)
                && (floor(id) == 3 || s.supported(id, SIZE))
                && (floor(id) != 1 || s.mined.contains(&id))
        }) && s.supports.is_subset(&s.terrain)
            && s.supports.iter().all(|&id| floor(id) != 3)
            && s.masonry.is_subset(&s.supports)
            && s.masonry.is_subset(&s.mined)
            && s.mined.iter().all(|&id| floor(id) == 1)
            && u64::from(s.stone)
                + self.committed_stone()
                + self.castle_stone()
                + 2 * s.masonry.len() as u64
                == 4 * s.mined.len() as u64 + u64::from(self.world.heritage.stone)
            && s.trees.iter().all(|&id| {
                id < PLANE
                    && !river_tile(id)
                    && self.tree_space(id)
                    && !(1..4).any(|i| s.landing(i * PLANE + id))
            })
            && s.names
                .iter()
                .all(|(id, name)| s.trees.contains(id) && name.len() <= 18 && name.is_ascii())
            && s.protected.is_subset(&s.trees)
            && s.protected
                .iter()
                .all(|&id| !s.terrain.contains(&(id + PLANE)))
            && s.stairs.is_subset(&s.terrain)
            && s.lifts.is_subset(&s.terrain)
            && s.closed_stairs.is_subset(&s.stairs)
            && s.closed_lifts.is_subset(&s.lifts)
            && self
                .world
                .lots
                .iter()
                .all(|(&id, l)| self.zone_allowed(id, l.kind, true))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn city() -> City {
        City::new(46, [36, 12, 16, 30, 24])
    }
    #[test]
    fn planting_keeps_zones_and_gardens() {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        let road = tile(52, 60).unwrap();
        let front = road + SIDE;
        let yard = front + SIDE;
        c.edit(road, road + 1, Road);
        c.edit(front, yard + 1, Homes);
        assert_eq!(c.layer_preview(road, front, Tree).unwrap(), [front]);
        assert_eq!(c.build_layer(road, front, Tree).unwrap(), 1);
        assert!(c.undo(false) && c.world.strata.trees.is_empty());
        assert!(c.undo(true));
        for _ in 0..12 {
            c.step();
        }
        assert_eq!(c.world.lots[&front].progress, 0);
        assert!(c.world.lots[&(front + 1)].built());
        assert!(c.build_layer(front + 1, front + 1, Tree).is_err());
        assert_eq!(c.build_layer(yard, yard + 1, Tree).unwrap(), 2);
        c.build_layer(yard + 1, yard + 1, Protect).unwrap();
        let mut loaded = city();
        loaded.restore(&c.encode().unwrap()).unwrap();
        assert_eq!(loaded.world, c.world);
        loaded.build_layer(front, front, Remove).unwrap();
        for _ in 0..12 {
            loaded.step();
        }
        assert!(loaded.world.lots[&front].built());
        assert!(loaded.valid_strata());
    }

    #[test]
    fn access_is_independent_and_round_trips() {
        let mut c = city();
        let id = PLANE + 300;
        c.build_layer(id, id, Stairs).unwrap();
        c.build_layer(id, id, Lift).unwrap();
        assert_eq!(c.links(300, false), [id]);
        assert_eq!(c.links(id, true), [300]);
        c.build_layer(id, id, Stairs).unwrap();
        assert!(c.links(id, false).is_empty());
        assert_eq!(c.links(id, true), [300]);
        let data = c.encode().unwrap();
        c.restore(&data).unwrap();
        assert_eq!(c.encode().unwrap(), data);
        assert_eq!(c.edit(300, 300, Erase), 1);
        assert!(c.links(id, true).is_empty());
        assert!(c.undo(false));
        assert_eq!(c.links(id, true), [300]);
        assert_eq!(c.world.ticks, 0);
    }
    #[test]
    fn no_duplicate_stone_and_no_partial_cuts() {
        let mut c = city();
        let id = PLANE + 300;
        c.build_layer(id, id, Stairs).unwrap();
        c.build_layer(302, 302, Tree).unwrap();
        c.build_layer(302, 302, Protect).unwrap();
        let before = c.world.clone();
        assert!(c.build_layer(id + 1, id + 3, Dig).is_err());
        assert_eq!(before, c.world);
        c.build_layer(id + 1, id + 1, Dig).unwrap();
        c.build_layer(id + 1, id + 1, Support).unwrap();
        c.build_layer(id + 1, id + 1, Remove).unwrap();
        c.build_layer(id + 1, id + 1, Dig).unwrap();
        assert_eq!(c.world.strata.stone, 8);
        assert!(c.valid_strata());
    }
    #[test]
    fn deck_keeps_surface_and_mine_independent() {
        let mut c = city();
        let id = 2 * PLANE + 301;
        c.build_layer(id, id, Stairs).unwrap();
        c.edit(302, 305, Homes);
        c.build_layer(id + 1, id + 6, Deck).unwrap();
        assert_eq!(c.world.lots[&302].kind, Homes);
        assert!(c.ready(id + 2));
        assert!(!c.ready(id + 2 - PLANE));
        assert!(c.valid_strata());
        assert!(c.undo(false));
        assert!(!c.ready(id + 2));
    }

    #[test]
    fn upstairs_keeps_its_foundation() {
        let mut c = city();
        c.edit(300, 304, Road);
        c.edit(300 + SIDE, 304 + 3 * SIDE, Homes);
        let stairs = 3 * PLANE + 300;
        c.build_layer(stairs, stairs, Stairs).unwrap();
        assert!(c.build_layer(stairs, stairs + SIDE, Loft).is_err());
        for _ in 0..12 {
            c.step();
        }
        c.build_layer(stairs, stairs + 3 * SIDE, Loft).unwrap();
        assert_eq!(c.edit(stairs + SIDE, stairs + 3 * SIDE, Homes), 3);
        assert_eq!(c.edit(300 + 3 * SIDE, 300 + 3 * SIDE, Erase), 0);
        for _ in 0..12 {
            c.step();
        }
        let bytes = c.encode().unwrap();
        c.restore(&bytes).unwrap();
        assert_eq!(c.edit(stairs + SIDE, stairs + SIDE, Erase), 3);
        assert_eq!(c.edit(300 + 3 * SIDE, 300 + 3 * SIDE, Erase), 3);
    }
    #[test]
    fn bad_strata_cannot_replace_live_world() {
        let mut c = city();
        c.build_layer(PLANE, PLANE, Stairs).unwrap();
        let before = c.world.clone();
        let mut bad = c.clone();
        bad.world.strata.stone += 1;
        assert!(c.restore(&bad.encode().unwrap()).is_err());
        let mut bad = c.clone();
        bad.world.strata.lifts.insert(SIZE);
        assert!(c.restore(&bad.encode().unwrap()).is_err());
        assert_eq!(c.world, before);
    }
}
