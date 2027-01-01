use super::*;

#[derive(Clone, Debug)]
pub(super) struct Entry {
    pub(super) id: Id,
    pub(super) name: String,
    pub(super) kind: String,
    pub(super) category: usize,
    pub(super) address: String,
    pub(super) floor: u8,
}

/// One record per property, not per painted tile. The simulation also stores
/// civilian services and fortifications outside the ordinary lot registry.
pub(super) fn entries(city: &City) -> Vec<Entry> {
    let world = &city.world;
    let mut rows = Vec::new();
    let mut add = |id, category, kind: &str, named: bool| {
        rows.push(Entry {
            id,
            name: if named {
                city.venue_name(id)
            } else {
                kind.to_owned()
            },
            kind: kind.to_owned(),
            category,
            address: city.street_address(id),
            floor: floor(id) as u8,
        });
    };
    for (&id, lot) in &world.lots {
        // Unclaimed zoning is land, not a business. A reserved footprint
        // becomes searchable as soon as it is claimed, even before opening.
        if city.root(id) != id || (lot.progress == 0 && !world.plots.contains_key(&id)) {
            continue;
        }
        let category = match lot.kind {
            Homes => 1,
            Commerce => 2,
            Industry => 3,
            Farms => 4,
            Clinic | School => 5,
            _ => continue,
        };
        if lot.kind == Commerce {
            add(id, category, city.venue_kind(id), true);
        } else {
            add(id, category, city.site_label(id), false);
        }
    }
    for (&id, site) in &world.services.sites {
        add(id, 5, site.kind.label(), site.kind.is_sport());
    }
    for (&id, estate) in &world.castle.estates {
        add(id, 6, &format!("{:?}", estate.kind), false);
    }
    rows.sort_unstable_by_key(|row| row.id);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_school_during_and_after_construction() {
        let mut city = City::new(42, [36, 12, 16, 30, 24]);
        let center = tile(48, 48).unwrap();
        city.edit(center + 2, center + 2, Road);
        let (root, _) = city.civic_site(center, School).unwrap();
        assert!(city.place_civic(center, School, CivicPlan::default()) > 0);
        assert!(city.property(root).len() > 1);
        for _ in 0..=6 {
            let rows = entries(&city);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, root);
            assert_eq!(rows[0].kind, "School");
            assert_eq!(rows[0].category, 5);
            city.step();
        }
        assert!(city.world.lots[&root].built());
    }

    #[test]
    fn business_identity_matches_venue_directory_and_ignores_bare_zoning() {
        let mut city = City::new(42, [36, 12, 16, 30, 24]);
        for kind in ["Pub", "Tavern"] {
            let id = (0..PLANE).find(|&id| city.venue_kind(id) == kind).unwrap();
            city.world.lots.insert(
                id,
                Lot {
                    kind: Commerce,
                    progress: 6,
                },
            );
        }
        let vacant = tile(49, 49).unwrap();
        city.edit(vacant, vacant, Commerce);
        let rows = entries(&city);
        assert_eq!(rows.len(), 2);
        for row in rows {
            assert_eq!(row.category, 2);
            assert_eq!(row.kind, city.venue_kind(row.id));
            assert_eq!(row.name, city.venue_name(row.id));
            assert_eq!(row.address, city.street_address(row.id));
            assert_eq!(row.floor, 0);
        }
    }
}
