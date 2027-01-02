use super::*;

// Until pickup a cart reservation is still counted in the farm's inventory.
pub(in crate::meadow) fn available(
    stock: &BTreeMap<Id, u32>,
    deliveries: &BTreeMap<Id, Delivery>,
    site: Id,
) -> u32 {
    let held = deliveries
        .get(&site)
        .filter(|d| !d.picked)
        .map_or(0, |d| d.cargo);
    stock
        .get(&site)
        .copied()
        .unwrap_or_default()
        .saturating_sub(held)
}

pub(super) fn collect(
    stock: &mut BTreeMap<Id, u32>,
    deliveries: &BTreeMap<Id, Delivery>,
    site: Id,
    want: u32,
) -> u32 {
    let take = available(stock, deliveries, site).min(want);
    if take > 0 {
        *stock.get_mut(&site).unwrap() -= take;
    }
    take
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickup_cannot_spend_cart_cargo_twice() {
        let mut stock = BTreeMap::from([(1, 18)]);
        let mut carts = BTreeMap::from([(
            1,
            Delivery {
                farm: 1,
                market: 2,
                at: 3,
                next: 3,
                cargo: 12,
                blocked: true,
                picked: false,
            },
        )]);
        assert_eq!(collect(&mut stock, &carts, 1, 10), 6);
        assert_eq!(collect(&mut stock, &carts, 1, 1), 0);
        assert_eq!(stock[&1], 12);
        carts.get_mut(&1).unwrap().picked = true;
        stock.insert(1, 4);
        assert_eq!(collect(&mut stock, &carts, 1, 5), 4);
        assert_eq!(stock[&1], 0);
    }

    #[test]
    fn frontage_distance_is_independent_of_floor() {
        let gate = tile(43, 46).unwrap();
        assert!(nearby_farm(gate + 2 * PLANE + 24, gate));
        assert!(!nearby_farm(gate + 25, gate));
    }

    #[test]
    fn farm_neighbors_collect_without_a_shop() -> Result<(), String> {
        let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
        c.world.family_plots = true;
        c.begin_frontier(120)?;
        for (x, y, a, b, k) in [
            (43, 46, 58, 46, Road),
            (43, 47, 58, 49, Homes),
            (43, 45, 48, 43, Farms),
        ] {
            c.edit(tile(x, y).unwrap(), tile(a, b).unwrap(), k);
        }
        let mut neighbor = false;
        let mut farmer = false;
        for _ in 0..720 * 35 {
            c.step();
            let e = &c.world.economy;
            if c.world.ticks.is_multiple_of(MEAL_INTERVAL) {
                assert!(e.conserved());
            }
            for r in e.residents.values().filter(|r| r.basket > 0) {
                if r.job.is_some_and(|j| c.world.lots[&j].kind == Farms) {
                    farmer = true;
                } else {
                    neighbor = true;
                }
            }
        }
        assert!(farmer && neighbor);
        assert_eq!(c.total.open[1], 0);
        assert_eq!(c.world.economy.relief.imported, 0);
        assert!(c.world.economy.produced > 0);
        let saved = c.encode()?;
        c.restore(&saved)?;
        assert!(c.world.economy.conserved());
        Ok(())
    }
}
