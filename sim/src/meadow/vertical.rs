//! A street may serve several levels. A private property reserves its whole
//! footprint unless both parcels explicitly consent to a shared column.
use super::*;
impl City {
    pub fn surface_owner(&self, base: Id) -> Option<Id> {
        if base >= PLANE || self.world.lots.contains_key(&base) {
            return None;
        }
        [PLANE, 2 * PLANE].into_iter().find_map(|offset| {
            let i = base + offset;
            self.world
                .lots
                .get(&i)
                .filter(|lot| !lot.kind.road())
                .map(|_| self.root(i))
        })
    }
    pub fn vertical_clear(&self, id: Id) -> bool {
        self.permits_vertical(id, ZoneRule::default())
    }
    pub fn permits_vertical(&self, id: Id, rule: ZoneRule) -> bool {
        if id >= SIZE {
            return false;
        }
        // Lofts are explicit additions to an existing surface structure.
        if floor(id) == 3 {
            return true;
        }
        let base = id % PLANE;
        if floor(id) == 1 && self.world.strata.protected.contains(&base) {
            return false;
        }
        for layer in 0..3 {
            let other = base + layer * PLANE;
            if id == other {
                continue;
            }
            if self.service_at(other).is_some()
                || self.castle_reserved(other)
                || self.street_reserved(other)
            {
                return false;
            }
            let Some(lot) = self.world.lots.get(&other) else {
                continue;
            };
            if lot.kind.road() || lot.kind.special() || rule.vertical == 0 {
                return false;
            }
            let old = self.zone_rule(other);
            if old.vertical == 0 {
                return false;
            }
            // Same-community expansion requires an unambiguous community on
            // both deeds. This remains true even when a household moves out.
            if rule.vertical.min(old.vertical) == 1
                && !(rule.mode == 2
                    && old.mode == 2
                    && old.mask == rule.mask
                    && rule.mask.count_ones() == 1)
            {
                return false;
            }
        }
        true
    }
    pub(super) fn valid_vertical(&self) -> bool {
        self.world.lots.iter().all(|(&i, l)| {
            l.kind.road()
                || self.permits_vertical(i, self.zone_rule(i))
                || self
                    .world
                    .legacy_overlap
                    .as_ref()
                    .is_some_and(|old| old.contains(&i))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sharing_requires_consent_on_both_deeds() {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let road = tile(44, 46).unwrap();
        let id = road + SIDE;
        city.edit(road, road + 5, Road);
        let mut rule = ZoneRule {
            mask: 2,
            mode: 2,
            habitat: 2,
            ..Default::default()
        };
        assert_eq!(city.edit_zone(id, id, Homes, rule), 1);
        let hall = id + PLANE;
        assert_eq!(city.surface_owner(id), Some(hall));
        assert_eq!(city.edit(id, id, Road), 0);
        assert!(city
            .layer_preview(id + 2 * PLANE, id + 2 * PLANE, Build::Stairs)
            .is_err());
        let mut top = ZoneRule {
            habitat: 0,
            vertical: 2,
            ..rule
        };
        assert_eq!(city.edit_zone(id, id, Homes, top), 0);
        rule.vertical = 1;
        assert!(city.set_rule(hall, rule));
        top.mask = 4;
        assert_eq!(city.edit_zone(id, id, Homes, top), 0);
        top.mask = 2;
        assert_eq!(city.edit_zone(id, id, Homes, top), 1);
        assert!(!city.clear_rule(hall));
        rule.vertical = 2;
        assert!(city.set_rule(hall, rule));
        top.mask = 4;
        assert!(city.set_rule(id, top));
        assert!(city.valid_vertical());
        let mut old_city = City::new(46, [36, 12, 16, 30, 24]);
        city.world.legacy_overlap = None;
        city.world.zoning.clear_paint(hall);
        city.world.zoning.clear_paint(id);
        let old_bytes = city.encode().unwrap();
        old_city.restore(&old_bytes).unwrap();
        assert!(old_city.valid_vertical());
        let upgraded = old_city.encode().unwrap();
        city.restore(&upgraded).unwrap();
        assert_eq!(city.encode().unwrap(), upgraded);
        city.edit(id, id, Erase);
        assert_eq!(city.edit(id, id, Homes), 0);
        assert_eq!(city.surface_owner(id), Some(hall));
        city.edit(hall, hall, Erase);
        assert_eq!(city.surface_owner(id), None);
        assert_eq!(city.edit(id, id, Homes), 1);
    }
}
