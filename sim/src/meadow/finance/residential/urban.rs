//! An upper lease is a true cadastral lot. It uses the existing loft street,
//! so each door participates in commuting, rent, removal and save validation.
use super::*;

impl City {
    pub fn suite_label(&self, id: Id) -> Option<&'static str> {
        if id >= SIZE {
            return None;
        }
        let root = self.root(id);
        if self
            .world
            .lots
            .get(&root)
            .is_some_and(|l| l.kind == Commerce)
        {
            return if floor(root) == 3 {
                Some("Upstairs business")
            } else if floor(root) == 0 {
                match self.world.lots.get(&(root + 3 * PLANE)).map(|l| l.kind) {
                    Some(Commerce) => Some("Shopping arcade"),
                    Some(Homes) => Some("Shop with apartment"),
                    _ => None,
                }
            } else {
                None
            };
        }
        if !self.world.lots.get(&root).is_some_and(|l| l.kind == Homes) {
            return None;
        }
        if floor(root) == 3 {
            return Some("Upper apartment");
        }
        if floor(root) != 0 {
            return None;
        }
        if self
            .world
            .finance
            .housing
            .as_ref()
            .is_some_and(|m| m.lodgings.contains(&root))
        {
            return Some("Boarding house");
        }
        if self
            .world
            .lots
            .get(&(root + 3 * PLANE))
            .is_some_and(|l| l.kind == Homes)
        {
            return Some("Duplex / lower home");
        }
        let p = self.world.plots.get(&root)?;
        if p.width <= 2
            && self.zone_rule(root).density == 3
            && self.home_storeys(root) == 1
            && self.property(root).into_iter().flat_map(adjacent).any(|i| {
                let n = self.root(i);
                n != root
                    && self
                        .world
                        .lots
                        .get(&n)
                        .is_some_and(|l| l.kind == Homes && l.built())
                    && self.world.plots.get(&n).is_some_and(|other| {
                        other.width <= 2 && other.front.abs_diff(n) == p.front.abs_diff(root)
                    })
            })
        {
            return Some("Row house");
        }
        None
    }
    pub fn add_suite(&mut self, id: Id, kind: Use) -> Result<Id, String> {
        if id >= PLANE
            || !matches!(kind, Homes | Commerce)
            || !self
                .world
                .lots
                .get(&self.root(id))
                .is_some_and(|l| l.built() && matches!(l.kind, Homes | Commerce))
        {
            return Err("Select a finished home or shop".into());
        }
        let root = self.root(id);
        let front = self.door(root).ok_or("Connect the street first")? + 3 * PLANE;
        let upper = root + 3 * PLANE;
        let mut p = self.world.plots.get(&root).copied().unwrap_or(Plot {
            width: 1,
            depth: 1,
            front: front % PLANE,
            reverse: false,
        });
        p.width = p.width.min(2);
        p.depth = p.depth.min(if kind == Commerce { 2 } else { 3 });
        p.front = front;
        let cells = p.cells(upper);
        if cells.is_empty()
            || cells
                .iter()
                .any(|i| self.world.lots.contains_key(i) || self.service_at(*i).is_some())
        {
            return Err("Upper floor already claimed".into());
        }
        // Group the three native edits into one reversible command. Preserve
        // history even when the last step fails, including a pending redo.
        let history = std::mem::take(&mut self.undo);
        let redo = std::mem::take(&mut self.redo);
        let result = (|| {
            if !self.world.strata.stairs.contains(&front) {
                self.build_layer(front, front, Build::Stairs)?;
            }
            if !self.links(front, false).contains(&(front % PLANE)) {
                return Err("Open the upstairs landing first".to_owned());
            }
            // Suppliers use a freight lift, independent of the public stairs.
            if kind == Commerce && !self.world.strata.lifts.contains(&front) {
                self.build_layer(front, front, Build::Lift)?;
            }
            let a = cells[0];
            let b = cells[cells.len() - 1];
            if cells.iter().any(|&i| !self.ready(i)) {
                self.build_layer(a, b, Build::Loft)?;
            }
            let rule = ZoneRule {
                density: if kind == Commerce { 2 } else { 3 },
                habitat: 0,
                ..self.zone_rule(root)
            };
            if self.edit_zone(a, b, kind, rule) != cells.len() {
                return Err("No space for a private lease".into());
            }
            Ok(upper)
        })();
        let initial = self.undo.pop_front();
        self.undo = history;
        if result.is_err() {
            self.redo = redo;
            if let Some(original) = initial {
                self.world = original;
                self.rebuild();
            }
        } else if let Some(original) = initial {
            if self.undo.len() >= 64 {
                self.undo.pop_front();
            }
            self.undo.push_back(original);
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn urban_arcade_and_live_work() -> Result<(), String> {
        let c = City::house_walk([36, 12, 16, 30, 24])?;
        for (x, kind) in [(52, Homes), (54, Commerce)] {
            let base = tile(x, 47).unwrap();
            let upper = base + 3 * PLANE;
            assert_eq!(c.world.lots[&base].kind, Commerce);
            assert_eq!(c.world.lots[&upper].kind, kind);
            assert!(c.world.lots[&upper].built());
            assert_eq!(c.district(base), c.district(upper));
            if kind == Commerce {
                assert!(c.world.strata.lifts.contains(&c.door(upper).unwrap()));
            } else {
                assert!(c.family(upper).0 > 0);
            }
        }
        Ok(())
    }
    #[test]
    fn independent_duplex() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.welcome_all_peoples();
        let base = 300 + SIDE;
        c.edit(300, 304, Road);
        c.edit(base, base + 2 * SIDE, Homes);
        for _ in 0..50 {
            c.step();
        }
        let upper = c.add_suite(base, Homes)?;
        assert!(c.undo(false));
        assert!(!c.ready(upper));
        assert!(c.undo(true));
        assert!(c.add_suite(base, Homes).is_err());
        for _ in 0..720 {
            c.step();
        }
        assert_eq!(c.suite_label(base), Some("Duplex / lower home"));
        for id in [base, upper] {
            assert!(c.family(id).0 > 0);
            assert!(c.world.finance.households.contains_key(&id));
        }
        let bytes = c.encode()?;
        c.restore(&bytes)?;
        assert_eq!(c.district(base), c.district(upper));
        Ok(())
    }
}
