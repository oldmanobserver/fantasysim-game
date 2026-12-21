//! New residents can sponsor a small extension off their own surface street.
//! Historical permits prevent endless rebuilding after demolition.
use super::*;
use std::collections::BTreeSet;

const LIMIT: usize = 8;
const RESERVE: i64 = 500;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growth {
    pub enabled: bool,
    landings: [Vec<Id>; 2],
    waiting: [bool; 2],
}

impl City {
    pub fn toggle_growth(&mut self) -> &'static str {
        self.checkpoint();
        let g = &mut self.world.organic;
        g.enabled = !g.enabled;
        if g.enabled {
            "Families may expand for 2 cr per pair."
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
            if !self.can_fund_pair() {
                return "Need 502 cr and no arrears".into();
            }
            return if level == 1 {
                "Need clear rock under road"
            } else {
                "Need open roadside for tree"
            }
            .into();
        }
        if let Some(id) = self.organic_focus(level) {
            return format!("Latest {} stairs {},{}", name, id % SIDE, id % PLANE / SIDE);
        }
        if !g.landings[i].is_empty() {
            return if g.landings[i].len() == LIMIT {
                "Family permits spent".into()
            } else {
                format!("Need {} {} homes", g.landings[i].len() * 8 + 1, name)
            };
        }
        format!("Awaiting {} families", name)
    }

    pub(super) fn organic_origin(&self, id: Id, pick: u8) -> u8 {
        let g = &self.world.organic;
        let layer = floor(id);
        if matches!(layer, 1 | 2)
            && adjacent(id).any(|n| {
                g.landings[usize::from(layer - 1)].contains(&n)
                    && self.world.strata.stairs.contains(&n)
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
                v.len() <= LIMIT
                    && v.iter()
                        .enumerate()
                        .all(|(j, &id)| usize::from(floor(id)) == i + 1 && !v[..j].contains(&id))
            })
    }

    fn can_fund_pair(&self) -> bool {
        self.world.finance.arrears == 0 && self.world.finance.cash >= RESERVE + finance::cost(Road)
    }

    /// The two home plots share a landing, with one real tree supporting the deck.
    fn family_site(&self, road: Id, layer: Id) -> Option<[Id; 3]> {
        let base = road + layer * PLANE;
        let s = &self.world.strata;
        let free = |id: Id| {
            !s.terrain.contains(&id)
                && !self.world.lots.contains_key(&id)
                && self.service_at(id).is_none()
                && !self.castle_reserved(id)
                && !self.street_reserved(id)
                && (layer != 1 || !s.protected.contains(&(id % PLANE)))
        };
        if !free(base)
            || river_tile(road)
            || self.world.organic.landings[usize::from(layer - 1)].contains(&base)
            || self.layer_preview(base, base, Build::Stairs).is_err()
        {
            return None;
        }
        let cells = || adjacent(base).filter(|&id| free(id));
        let a = cells().find(|&id| {
            layer == 1
                || (!self.world.lots.contains_key(&(id % PLANE))
                    && !river_tile(id % PLANE)
                    && (s.trees.contains(&(id % PLANE))
                        || self
                            .layer_preview(id % PLANE, id % PLANE, Build::Tree)
                            .is_ok()))
        })?;
        let b = cells().find(|&id| id != a)?;
        Some([base, a, b])
    }

    fn branch_site(&self, doors: BTreeSet<Id>, layer: Id) -> Option<[Id; 3]> {
        // Search outward from actual residents' doors, keeping to their street network.
        let mut queue: VecDeque<_> = doors.iter().map(|&r| (r, 0)).collect();
        let mut seen = doors;
        while let Some((road, distance)) = queue.pop_front() {
            if let Some(site) = self.family_site(road, layer) {
                return Some(site);
            }
            if distance < 16 {
                for n in adjacent(road) {
                    if self.network[n as usize] == self.network[road as usize] && seen.insert(n) {
                        queue.push_back((n, distance + 1));
                    }
                }
            }
        }
        None
    }

    pub(super) fn organic_step(&mut self) -> bool {
        if !self.world.organic.enabled || !self.world.ticks.is_multiple_of(60) {
            return false;
        }
        let i = usize::from((self.world.ticks / 60).is_multiple_of(2));
        let layer = i as Id + 1;
        let granted = self.world.organic.landings[i].len();
        if granted >= LIMIT {
            return false;
        }
        let mut families = BTreeSet::new();
        for r in self.world.economy.residents.values() {
            if r.home < PLANE && r.ancestry & (1 << layer) != 0 {
                families.insert(r.home);
            }
        }
        let doors: BTreeSet<_> = families.iter().filter_map(|&id| self.door(id)).collect();
        self.world.organic.waiting[i] = false;
        if families.len() <= granted * 8 || doors.is_empty() {
            return false;
        }
        self.world.organic.waiting[i] = true;
        if !self.can_fund_pair() {
            return false;
        }
        let Some([base, a, b]) = self.branch_site(doors, layer) else {
            return false;
        };
        // One simulation event, no player undo entries. Keep the normal six-tick
        // construction process, housing queue, migration and freight simulation.
        if !self.finance_charge(finance::cost(Road)) {
            return false;
        }
        let w = &mut self.world;
        w.organic.landings[i].push(base);
        w.organic.waiting[i] = false;
        w.strata.insert(a, layer == 2);
        if layer == 2 {
            w.strata.trees.insert(a % PLANE);
            w.strata.supports.insert(a);
        }
        w.strata.insert(base, false);
        w.strata.insert(b, false);
        w.strata.stairs.insert(base);
        w.strata.lifts.insert(base);
        w.lots.insert(
            base,
            Lot {
                kind: Road,
                progress: 6,
            },
        );
        for home in [a, b] {
            w.lots.insert(
                home,
                Lot {
                    kind: Homes,
                    progress: 0,
                },
            );
        }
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
        c.edit(p + SIDE, p + SIDE + 21, Homes);
        c.edit(p - SIDE, p - 4 * SIDE + 11, Farms);
        c.edit(p - SIDE + 12, p - 3 * SIDE + 21, Commerce);
        c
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
        assert!(!c.world.strata.trees.is_empty() && c.world.strata.stone >= 12);
        for layer in [1, 2] {
            let landing = c.organic_focus(layer).unwrap();
            assert_eq!(c.links(landing, false), [landing % PLANE]);
            assert_eq!(c.links(landing, true), [landing % PLANE]);
            assert_eq!(
                adjacent(landing)
                    .filter(|&h| c.world.origins.get(&h) == Some(&(layer as u8)))
                    .count(),
                2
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
    fn protected_roadside_trees_can_host_elves_without_excavation() -> Result<(), String> {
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
        assert!(
            adjacent(landing).any(|i| c.world.strata.supports.contains(&i)
                && c.world.strata.protected.contains(&(i % PLANE)))
        );
        assert_eq!(c.world.strata.trees.len(), 2);
        assert_eq!(c.world.strata.protected.len(), 2);
        assert!(c.valid_finance() && !c.world.finance.unlimited);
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
