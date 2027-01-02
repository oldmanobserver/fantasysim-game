//! New residents can sponsor a small extension off their own surface street.
//! Historical permits prevent endless rebuilding after demolition.
use super::*;
use std::collections::BTreeSet;

const RESERVE: i64 = 500;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    pub enabled: bool,
    landings: [Vec<Id>; 2],
    waiting: [bool; 2],
}

pub(super) struct FamilySite {
    landing: Id,
    plot: Plot,
    id: Id,
    rule: ZoneRule,
    pub(super) cells: Vec<Id>,
}
impl City {
    pub fn toggle_growth(&mut self) -> &'static str {
        self.checkpoint();
        let g = &mut self.world.organic;
        g.enabled = !g.enabled;
        if g.enabled {
            "Family access costs 2 crowns per road tile."
        } else {
            "New family projects paused. Existing homes remain."
        }
    }

    // Permits are permanent. Keep a damaged site discoverable for repair
    // while homes or a connection remain, but retire cleared sites from the UI.
    fn family_site_present(&self, id: Id) -> bool {
        let s = &self.world.strata;
        s.terrain.contains(&id)
            && (s.stairs.contains(&id)
                || s.lifts.contains(&id)
                || adjacent(id).any(|h| self.world.lots.get(&h).is_some_and(|l| l.kind == Homes)))
    }

    pub fn organic_focus(&self, level: Id) -> Option<Id> {
        let sites = self
            .world
            .organic
            .landings
            .get(usize::from(level.checked_sub(1)?))?;
        sites
            .iter()
            .rev()
            .copied()
            .find(|&i| self.family_site_present(i))
    }

    pub fn organic_status(&self, level: Id) -> String {
        let g = &self.world.organic;
        if let Some(id) = self.organic_focus(level) {
            let s = &self.world.strata;
            let repair = if !s.stairs.contains(&id) {
                "Rebuild stairs"
            } else if s.closed_stairs.contains(&id) {
                "Stairs closed"
            } else if self.links(id, false).is_empty() {
                "Restore roads"
            } else if !s.lifts.contains(&id) {
                "Rebuild lift"
            } else if self.links(id, true).is_empty() {
                "Lift offline"
            } else {
                ""
            };
            if !repair.is_empty() {
                return format!("{} {},{}", repair, id % SIDE, id % PLANE / SIDE);
            }
        }
        if !g.enabled {
            return "Family growth paused".into();
        }
        if !matches!(level, 1 | 2) {
            let count = |sites: &[Id]| {
                sites
                    .iter()
                    .filter(|&&id| self.family_site_present(id))
                    .count()
            };
            return format!(
                "Dwarf digs {} / Elf groves {}",
                count(&g.landings[0]),
                count(&g.landings[1])
            );
        }
        let i = usize::from(level - 1);
        let name = if level == 1 { "dwarf" } else { "elf" };
        if g.waiting[i] {
            if !self.can_fund_access() {
                return "Need 502 crowns and no arrears".into();
            }
            return if level == 1 {
                "Need 2x2 dwarf frontage"
            } else {
                "Need 2x3 elf frontage"
            }
            .into();
        }
        if let Some(id) = self.organic_focus(level) {
            return format!("Latest {} stairs {},{}", name, id % SIDE, id % PLANE / SIDE);
        }
        if !g.landings[i].is_empty() {
            return format!("Find fresh {} frontage", name);
        }
        format!("Awaiting {} families", name)
    }

    /// Explain the current saved paint using the same reservation pass as the builder.
    /// Only requested for an inspected vacant surface lot.
    pub fn family_project_hint(&self, id: Id) -> &'static str {
        if id >= PLANE
            || !self
                .world
                .lots
                .get(&id)
                .is_some_and(|l| l.kind == Homes && l.progress == 0)
        {
            return "Style affects surface homes.";
        }
        let rule = self.zone_rule(id);
        if rule.habitat == 1 {
            return "Surface only. No family project.";
        }
        if !self.world.organic.enabled {
            return "Family projects paused.";
        }
        if rule.mode == 2 && rule.mask == 1 {
            return "Human homes stay on surface.";
        }
        if let Some(site) = self.family_plans().iter().find(|p| p.cells.contains(&id)) {
            return if !self.can_fund_access() {
                "Need 502 crowns and no arrears"
            } else if floor(site.landing) == 1 {
                "Hall reserved. Await next build."
            } else {
                "Tree reserved. Await next build."
            };
        }
        let Some(road) = self.door(id) else {
            return "Needs clear road frontage.";
        };
        if self.world.strata.trees.contains(&id) {
            return "Trees occupy project ground.";
        }
        if (1..4).any(|n| {
            self.world.strata.stairs.contains(&(road + n * PLANE))
                || self.world.strata.lifts.contains(&(road + n * PLANE))
        }) {
            return "Access already on this road tile.";
        }
        match (rule.density, rule.mask) {
            (3, _) => "Need free 4x4 + landing.",
            (2, _) => "Need free 3x3 + landing.",
            (_, 4) => "Check 2x3 land, demand and road.",
            _ => "Check lots, demand and access.",
        }
    }

    pub(super) fn organic_origin(&self, id: Id, pick: u8) -> u8 {
        let g = &self.world.organic;
        let layer = floor(id);
        if matches!(layer, 1 | 2)
            && adjacent(id).any(|n| {
                self.world.lots.get(&n).is_some_and(|l| l.kind.road())
                    && g.landings[usize::from(layer - 1)].iter().any(|&landing| {
                        self.world.strata.stairs.contains(&landing)
                            && (n == landing || adjacent(n).any(|road| road == landing))
                    })
            })
        {
            return layer as u8;
        }
        if layer == 0
            && g.enabled
            && self.world.policies[0] == 0
            && (u32::from(id % SIDE) + 3 * u32::from(id / SIDE) + self.world.seed % 4)
                .is_multiple_of(4)
        {
            return 2;
        }
        pick
    }

    pub(super) fn valid_organic(&self) -> bool {
        self.world
            .organic
            .landings
            .iter()
            .enumerate()
            .all(|(i, v)| {
                let mut seen = BTreeSet::new();
                v.len() <= usize::from(PLANE)
                    && v.iter()
                        .all(|&id| usize::from(floor(id)) == i + 1 && seen.insert(id))
            })
    }

    fn can_fund_access(&self) -> bool {
        self.world.finance.arrears == 0 && self.world.finance.cash >= RESERVE + finance::cost(Road)
    }

    // Reserve whole vacant lots before surface developers choose their yards.
    // Compute from current paint, so cancel, rezone and undo need no stale queue.
    pub(super) fn family_plans(&self) -> Vec<FamilySite> {
        let mut plans = Vec::new();
        if !self.world.organic.enabled {
            return plans;
        }
        let mut reserved = BTreeSet::new();
        let mut networks = BTreeSet::new();
        for layer in [1, 2] {
            if self.world.settlement_source.is_some()
                && !self
                    .world
                    .camp
                    .as_ref()
                    .is_some_and(|c| c.people.values().any(|p| p.ancestry & (1 << layer) != 0))
            {
                continue;
            }
            let grants = &self.world.organic.landings[usize::from(layer - 1)];
            let offset = layer * PLANE;
            // Retain site history after clearing, but only count active projects against demand.
            let mut funded = std::collections::BTreeMap::<Id, u32>::new();
            for &r in grants.iter().filter(|&&r| self.family_site_present(r)) {
                *funded
                    .entry(self.network[(r % PLANE) as usize])
                    .or_default() += 1;
            }
            for (&id, l) in self.world.lots.range(..PLANE) {
                if l.kind != Homes
                    || l.progress != 0
                    || self.root(id) != id
                    || reserved.contains(&id)
                {
                    continue;
                }
                let Some(road) = self.door(id) else { continue };
                let net = self.network[road as usize];

                let rule = self.zone_rule(id);
                if rule.habitat != 0 || !self.allows(id, layer as u8) {
                    continue;
                }
                let strict = rule.mode == 2 && rule.mask == 1 << layer;
                if !strict && networks.contains(&(layer, net)) {
                    continue;
                }
                let count = funded.get(&net).copied().unwrap_or_default();
                if !strict && count > 0 {
                    let local = &self.districts[&net];
                    let families = if layer == 1 {
                        local.dwarves
                    } else {
                        local.elves
                    };
                    if families < count * 32 || grants.last().is_some_and(|&r| r % PLANE == road) {
                        continue;
                    }
                }
                let landing = road + offset;
                let st = &self.world.strata;
                if grants.contains(&landing)
                    || st.terrain.contains(&landing)
                    || self.layer_preview(landing, landing, Build::Stairs).is_err()
                    || (1..4).any(|n| {
                        st.stairs.contains(&(road + n * PLANE))
                            || st.lifts.contains(&(road + n * PLANE))
                    })
                    || reserved.contains(&road)
                    || self.street_reserved(landing)
                {
                    continue;
                }
                let (width, depth) = match (layer, rule.density) {
                    (_, 3) => (4, 4),
                    (1, 2) => (3, 3),
                    (2, 2) => (3, 3),
                    (1, _) => (2, 2),
                    _ => (2, 3),
                };
                let plot = Plot {
                    front: road,
                    width,
                    depth,
                    reverse: false,
                };
                let cells = plot.cells(id);
                if cells.is_empty()
                    || !cells.iter().all(|&i| {
                        let dest = i + offset;
                        let local = self.zone_rule(i);
                        !reserved.contains(&i)
                            && self.root(i) == i
                            && self
                                .world
                                .lots
                                .get(&i)
                                .is_some_and(|l| l.kind == Homes && l.progress == 0)
                            && (local == rule
                                || (!self.custom_rule(id)
                                    && !self.custom_rule(i)
                                    && self.door(i).is_none()
                                    && local.habitat == 0))
                            && !st.terrain.contains(&dest)
                            && self.vertical_clear(i)
                            && !st.trees.contains(&i)
                            && !river_tile(i)
                            && !self.castle_reserved(dest)
                            && !self.street_reserved(dest)
                    })
                {
                    continue;
                }
                reserved.extend(cells.iter().copied());
                reserved.insert(road);
                networks.insert((layer, net));
                plans.push(FamilySite {
                    landing,
                    plot,
                    id,
                    cells,
                    rule,
                });
            }
        }
        plans
    }

    // Only connect new landings across short, uninterrupted public frontage.
    // Never rebuild an old landing or replace player construction.
    fn family_walk(&self, start: Id, index: usize) -> Vec<Id> {
        let w = &self.world;
        let grants = &w.organic.landings[index];
        let street = |i: Id| w.lots.get(&i).is_some_and(|l| l.kind == Road);
        let mut best = Vec::new();
        for &end in grants {
            if !street(end) || !street(end % PLANE) || !street(start % PLANE) {
                continue;
            }
            let step = if start / SIDE == end / SIDE {
                1
            } else if start % SIDE == end % SIDE {
                SIDE
            } else {
                continue;
            };
            let distance = start.abs_diff(end) / step;
            if !(2..=4).contains(&distance) {
                continue;
            }
            let span: Vec<_> = (1..distance).map(|i| start.min(end) + step * i).collect();
            if (best.is_empty() || span.len() < best.len())
                && span.iter().all(|&i| {
                    let base = i % PLANE;
                    street(base)
                        && !grants.contains(&i)
                        && !w.strata.terrain.contains(&i)
                        && !w.strata.trees.contains(&base)
                        && !w.strata.protected.contains(&base)
                        && !river_tile(base)
                        && !self.castle_reserved(i)
                        && !self.street_reserved(i)
                        && self.service_at(i).is_none()
                        && !w.lots.contains_key(&i)
                })
            {
                best = span;
            }
        }
        if w.finance.unlimited
            || w.finance.cash >= RESERVE + finance::cost(Road) * (1 + best.len() as i64)
        {
            best
        } else {
            Vec::new()
        }
    }

    pub(super) fn organic_step(&mut self, plans: Vec<FamilySite>) -> bool {
        if !self.world.organic.enabled || !self.world.ticks.is_multiple_of(60) {
            return false;
        }
        let index = usize::from((self.world.ticks / 60).is_multiple_of(2));
        let layer = index as Id + 1;
        let offset = PLANE * layer;
        let Some(site) = plans.into_iter().find(|p| floor(p.landing) == layer) else {
            self.world.organic.waiting[index] = self.world.organic.landings[index].is_empty()
                && self
                    .world
                    .economy
                    .residents
                    .values()
                    .any(|r| r.ancestry & (1 << layer) != 0);
            return false;
        };
        self.world.organic.waiting[index] = true;
        let walk = self.family_walk(site.landing, index);
        if !self.can_fund_access()
            || !self.finance_charge(finance::cost(Road) * (1 + walk.len() as i64))
        {
            return false;
        }
        let root = site.id + offset;
        let mut plot = site.plot;
        plot.front = site.landing;
        let w = &mut self.world;
        w.organic.landings[index].push(site.landing);
        w.organic.waiting[index] = false;
        // Transfer the deed, including all garden cells, rather than adding
        // a second dwelling at an occupied address.
        for surface in site.cells {
            let i = surface + offset;
            w.lots.remove(&surface);
            w.zoning.remove(surface);
            w.zoning.paint(i, site.rule);
            w.strata.insert(i, false);
            w.lots.insert(
                i,
                Lot {
                    kind: Homes,
                    progress: u8::from(i == root),
                },
            );
        }
        for id in walk.into_iter().chain([site.landing]) {
            w.strata.insert(id, false);
            w.lots.insert(
                id,
                Lot {
                    kind: Road,
                    progress: 6,
                },
            );
        }
        w.strata.stairs.insert(site.landing);
        w.strata.lifts.insert(site.landing);
        w.origins.insert(root, layer as u8);
        self.claim(root, plot);
        self.rebuild();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.world.organic.enabled = true;
        let p = tile(44, 46).unwrap();
        assert_eq!(c.edit(p, p + 21, Road), 22);
        c.edit(p + SIDE, p + 3 * SIDE + 21, Homes);
        c.edit(p - SIDE, p - 4 * SIDE + 11, Farms);
        c.edit(p - SIDE + 12, p - 3 * SIDE + 21, Commerce);
        c
    }
    #[test]
    fn neighboring_family_walks_survive_reload() -> Result<(), String> {
        for layer in [1, 2] {
            let mut c = town();
            let start = tile(44, 47).unwrap();
            c.edit_zone(
                start,
                start + 2 * SIDE + 21,
                Homes,
                ZoneRule {
                    mask: 1,
                    mode: 2,
                    ..Default::default()
                },
            );
            c.edit_zone(
                start,
                start + 2 * SIDE + 3,
                Homes,
                ZoneRule {
                    mask: 1 << layer,
                    mode: 2,
                    ..Default::default()
                },
            );
            for _ in 0..300 {
                c.step();
            }
            let grants = &c.world.organic.landings[layer - 1];
            assert_eq!(grants.len(), 2);
            let (a, b) = (grants[0], grants[1]);
            assert_eq!(a.abs_diff(b), 2);
            let mid = a.min(b) + 1;
            assert_eq!(c.world.lots[&mid].kind, Road);
            c.build_layer(a, a, Build::Stairs)?;
            c.restore(&c.encode()?)?;
            assert_eq!(c.network[a as usize], c.network[b as usize]);
            assert_eq!(c.network[a as usize], c.network[(b % PLANE) as usize]);
        }
        Ok(())
    }
    #[test]
    fn residents_settle_both_levels_and_replay() -> Result<(), String> {
        let mut c = town();
        let edits = c.undo.len();
        for _ in 0..90 {
            c.step();
        }
        assert!(c.organic_focus(1).is_some() && c.organic_focus(2).is_none());
        let mut other = town();
        other.restore(&c.encode()?)?;
        for _ in 0..60 {
            c.step();
            other.step();
        }
        assert!(c.world == other.world);
        assert_eq!(edits, c.undo.len());
        assert!(
            c.world.strata.supports.iter().any(|&i| floor(i) == 2) && c.world.strata.stone >= 12
        );
        for layer in [1, 2] {
            let landing = c.organic_focus(layer).unwrap();
            assert_eq!(c.links(landing, false), [landing % PLANE]);
            assert_eq!(c.links(landing, true), [landing % PLANE]);
            assert_eq!(
                c.world
                    .origins
                    .iter()
                    .filter(|&(&h, &origin)| floor(h) == layer && origin == layer as u8)
                    .count(),
                1
            );
            assert!(c
                .world
                .economy
                .residents
                .values()
                .any(|r| floor(r.home) == layer));
        }
        assert!(c.valid_finance() && !c.world.finance.unlimited);
        c.restore(&c.encode()?)?;
        let landing = c.organic_focus(1).unwrap();
        c.build_layer(landing, landing, Build::Stairs)?;
        c.toggle_growth();
        let permits = c.world.organic.clone();
        for _ in 0..180 {
            c.step();
        }
        assert!(c.world.organic == permits && c.links(landing, false).is_empty());
        Ok(())
    }
    #[test]
    fn manual_outages_and_removal_survive_reload() -> Result<(), String> {
        let mut c = town();
        for _ in 0..150 {
            c.step();
        }
        let landing = c.organic_focus(2).unwrap();
        for (tool, issue) in [
            (Build::Lift, "Lift offline"),
            (Build::Stairs, "Stairs closed"),
        ] {
            c.build_layer(landing, landing, tool)?;
            c.restore(&c.encode()?)?;
            assert_eq!(c.organic_focus(2), Some(landing));
            assert!(c.organic_status(2).contains(issue));
            c.build_layer(landing, landing, tool)?;
        }
        c.build_layer(landing, landing, Build::Remove)?;
        c.restore(&c.encode()?)?;
        assert!(c.organic_status(2).contains("Rebuild stairs"));
        for id in adjacent(landing).chain([landing]) {
            c.edit(id, id, Erase);
        }
        c.restore(&c.encode()?)?;
        assert_eq!(c.organic_focus(2), None);
        assert!(c.valid_finance() && !c.world.finance.unlimited);
        Ok(())
    }
    #[test]
    fn unzoned_protected_trees_do_not_attract_elven_homes() -> Result<(), String> {
        let mut c = town();
        let p = tile(44, 46).unwrap();
        for id in [p - 1, p + 22] {
            c.build_layer(id, id, Build::Tree)?;
            c.build_layer(id, id, Build::Protect)?;
        }
        for _ in 0..150 {
            c.step();
        }
        let landing = c.organic_focus(2).expect("Roadside trees available");
        let root = landing + SIDE;
        assert_eq!(c.surface_owner(root % PLANE), Some(root));
        assert_eq!(c.property(root).len(), 6);
        for &id in &c.world.strata.protected {
            assert!(!c.world.strata.terrain.contains(&(id + 2 * PLANE)));
        }
        assert_eq!(c.world.strata.trees.len(), 2);
        assert_eq!(c.world.strata.protected.len(), 2);
        assert!(c.valid_finance() && !c.world.finance.unlimited);
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn narrow_frontage_cannot_stack_on_a_cottage() {
        let mut c = town();
        let p = tile(44, 46).unwrap();
        c.edit(p + SIDE + 1, p + SIDE + 21, Industry);
        assert!(c.family_plans().is_empty());
        for _ in 0..150 {
            c.step();
        }
        assert!(c.organic_focus(1).is_none() && c.organic_focus(2).is_none());
        assert!(c.world.lots[&(p + SIDE)].built());
    }

    #[test]
    fn automatic_frontages_respect_and_inherit_neighboring_zone_rules() -> Result<(), String> {
        let mut c = town();
        let start = tile(44, 47).unwrap();
        let strict = |mask| ZoneRule {
            mask,
            mode: 2,
            ..Default::default()
        };
        c.edit_zone(start, start + 2 * SIDE + 21, Homes, strict(1));
        c.edit_zone(start + 2, start + 3 + SIDE, Homes, strict(2));
        c.edit_zone(start + 4, start + 5 + 2 * SIDE, Homes, strict(4));
        c.edit_zone(
            start + 6,
            start + 8 + 2 * SIDE,
            Homes,
            ZoneRule {
                habitat: 1,
                ..Default::default()
            },
        );
        for _ in 0..150 {
            c.step();
        }
        for layer in [1, 2] {
            let home = start + 2 * layer + layer * PLANE;
            assert_eq!(c.world.origins.get(&home), Some(&(layer as u8)));
            assert_eq!(c.property(home).len(), if layer == 1 { 4 } else { 6 });
            for cell in c.property(home) {
                assert!(!c.world.lots.contains_key(&(cell % PLANE)));
                assert_eq!(c.surface_owner(cell % PLANE), Some(home));
                assert!(c.allows(cell, layer as u8) && !c.allows(cell, 0));
                assert_eq!(c.edit(cell % PLANE, cell % PLANE, Homes), 0);
            }
        }
        c.restore(&c.encode()?)?;
        Ok(())
    }
    #[test]
    fn projects_wait_for_funding_and_clear_land() -> Result<(), String> {
        let mut c = town();
        for _ in 0..59 {
            c.step();
        }
        let opening = c.world.finance.cash;
        assert!(c.finance_charge(opening - RESERVE));
        for _ in 0..61 {
            c.step();
        }
        assert!(c.organic_focus(1).is_none() && c.organic_focus(2).is_none());
        assert!(c.world.organic.waiting == [true, true]);
        assert!(c.valid_finance() && !c.world.finance.unlimited);
        let mut c = town();
        let p = tile(44, 46).unwrap();
        c.build_layer(p + PLANE, p + PLANE + 21, Build::Dig)?;
        for _ in 0..70 {
            c.step();
        }
        assert!(c.organic_focus(1).is_none() && c.world.organic.waiting[0]);
        Ok(())
    }
}

#[test]
fn ninth_family_project_can_use_fresh_land() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.organic.enabled = true;
    let a = tile(44, 46).unwrap();
    c.edit(a, a + 21, Road);
    c.edit_zone(
        a + SIDE,
        a + 2 * SIDE + 21,
        Homes,
        ZoneRule {
            mask: 2,
            mode: 2,
            ..Default::default()
        },
    );
    for _ in 0..1080 {
        c.step();
    }
    assert!(c.world.organic.landings[0].len() > 8);
    assert!(c.valid_organic());
}
