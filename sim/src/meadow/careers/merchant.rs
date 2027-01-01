use super::*;
use economy::production::Good::*;

impl City {
    /// A master coachbuilder with one set of running gear and two axle suppliers.
    /// The interrupted eastern road leaves the western supplier as the only option.
    pub fn merchant_journey(capacity: [u32; 5]) -> Result<(Self, Id), String> {
        let mut c = City::new(46, capacity);
        let at = |x, z| tile(x, z).unwrap();
        for (kind, x, z, x2, z2) in [
            (Road, 1, 5, 45, 5),
            (Homes, 1, 6, 16, 8),
            (Farms, 1, 1, 4, 4),
            (Commerce, 16, 3, 17, 4),
            (Industry, 20, 2, 21, 4),
            (Commerce, 36, 3, 37, 4),
        ] {
            if c.edit(at(x, z), at(x2, z2), kind) == 0 {
                return Err(format!("No site for {kind:?} {x}"));
            }
        }
        // Allow construction and hiring before severing the east branch.
        for _ in 0..70 {
            c.step();
        }
        let shop = c.root(at(20, 4));
        let west = c.root(at(16, 4));
        let east = c.root(at(36, 4));
        let gap = at(35, 5);
        if c.district(shop) != c.district(east)
            || c.edit(gap, gap, Erase) != 1
            || c.district(shop) == c.district(east)
            || c.district(shop) != c.district(west)
        {
            return Err("Axle suppliers are on the wrong road".into());
        }
        c.undo.clear();
        for _ in 0..9 {
            c.step();
        }
        let (&who, _) = c
            .world
            .economy
            .residents
            .iter()
            .find(|(_, p)| {
                p.job == Some(shop)
                    && p.target == Some(shop)
                    && p.next == p.at
                    && Some(p.at) == c.door(shop)
            })
            .ok_or("No coachbuilder on shift")?;
        // The opening manifest includes this resident's prior training.
        // Production still requires attendance and payment for purchased parts.
        let record = c.world.careers.records.entry(who).or_default();
        Careers::import(record);
        record.lessons = 35;
        record.practice[Industry.service().unwrap()] = 70;
        if [west, east, shop]
            .iter()
            .any(|site| !c.world.plots.contains_key(site))
        {
            return Err("Coachworks or axle supplier unfinished".into());
        }
        let day = c.day();
        let p = &mut c.world.economy.production;
        for (good, n) in [
            (Axe, 1),
            (Wheel, 4),
            (Iron, 4),
            (Boards, 9),
            (Cloth, 2),
            (Leather, 1),
            (Chair, 1),
        ] {
            p.deposit(shop, good, n, day);
        }
        for site in [west, east] {
            p.deposit(site, Axle, 1, day);
        }
        Ok((c, shop))
    }
}
#[test]
fn merchant_journey_traces_substitute_axle_to_market() -> Result<(), String> {
    let (mut c, shop) = City::merchant_journey([36, 12, 16, 30, 24])?;
    let west = c.root(tile(16, 4).unwrap());
    let east = c.root(tile(36, 4).unwrap());
    assert_eq!(c.minute(), 638);
    assert_eq!(c.district(west), c.district(shop));
    assert_ne!(c.district(east), c.district(shop));
    assert_eq!(c.world.economy.production.available(shop, Axle), 0);
    c.restore(&c.encode()?)?;
    let mut outputs = Vec::new();
    let mut carried = false;
    let mut loaded = false;
    for _ in 0..720 * 5 {
        c.step();
        let p = &c.world.economy.production;
        if c.minute() == 660 && c.day() <= 4 {
            outputs.push(p.finished[&shop]);
            if c.day() == 3 {
                assert!(p
                    .latest_batch(shop)
                    .unwrap()
                    .contains(&format!("1 Axle #{west}")));
            }
        }
        if !loaded
            && c.world.economy.residents.keys().any(|&who| {
                p.carrying(who) && p.order_line(who).is_some_and(|s| s.contains("Axle"))
            })
        {
            c.restore(&c.encode()?)?;
            loaded = true;
            continue;
        }
        if c.world
            .economy
            .residents
            .keys()
            .any(|&who| p.carrying(who) && p.order_line(who).is_some_and(|s| s.contains("Coach")))
        {
            carried = true;
        }
        if p.available(west, Coach) == 1 {
            break;
        }
    }
    assert_eq!(outputs, [Axle, Nail, Wagon, Coach]);
    assert!(loaded && carried);
    let p = &c.world.economy.production;
    assert_eq!(p.available(west, Coach), 1);
    assert_eq!(p.available(east, Axle), 1);
    assert_eq!(p.available(shop, Wagon), 0);
    assert!(p.balanced());
    assert!(c
        .supplier_history(shop)
        .iter()
        .any(|line| line.contains("Coach") && line.contains(&format!("from #{west}"))));
    c.restore(&c.encode()?)?;
    Ok(())
}
#[test]
fn merchant_journey_shortage_if_both_axle_roads_are_cut() -> Result<(), String> {
    let (mut c, shop) = City::merchant_journey([36, 12, 16, 30, 24])?;
    // Break the alternate connection. The employer can no longer count on
    // workers or parts crossing the gap, even after a reload.
    let gap = tile(18, 5).unwrap();
    assert_eq!(c.edit(gap, gap, Erase), 1);
    c.restore(&c.encode()?)?;
    for _ in 0..720 * 5 {
        c.step();
    }
    let p = &c.world.economy.production;
    assert!(p.lots.values().all(|l| l.good != Coach));
    assert!(c.supplier_history(shop).is_empty());
    assert!(p.balanced());
    Ok(())
}
