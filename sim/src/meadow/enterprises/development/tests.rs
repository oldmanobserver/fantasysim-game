use super::*;
#[test]
fn development_prices() {
    for kind in [Commerce, Industry, Farms] {
        for g in 1..6 {
            assert!(price(kind, g) > price(kind, g - 1));
        }
        assert!(!Building {
            grade: 7,
            ..Default::default()
        }
        .valid(1, kind, 1));
    }
}

fn growing_site(kind: Use) -> (City, Id) {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let id = tile(12, 6).unwrap();
    let front = tile(12, 5).unwrap();
    c.edit(tile(1, 5).unwrap(), tile(26, 5).unwrap(), Road);
    let (width, depth) = if kind == Farms { (2, 3) } else { (1, 1) };
    c.extend_property(
        id,
        Plot {
            front,
            width,
            depth,
            reverse: false,
        },
        kind,
    );
    c.world.lots.get_mut(&id).unwrap().progress = 6;
    (c, id)
}
fn check_growth(kind: Use, areas: [usize; 6]) {
    let (mut c, id) = growing_site(kind);
    for (g, expected) in areas.into_iter().enumerate() {
        let q = c.quote_building(id, kind, g as u8).expect("clear site");
        assert_eq!(q.plot.cells(id).len(), expected);
        assert_eq!(q.land, 20 * (expected - c.property(id).len()) as i64);
        c.extend_property(id, q.plot, kind);
        assert!(c.world.valid_plots(&c.civic));
        assert!(c.property(id).iter().all(|&i| c.root(i) == id));
    }
}
#[test]
fn commerce_development() {
    check_growth(Commerce, [1, 2, 4, 9, 16, 25]);
    let (mut c, id) = growing_site(Commerce);
    c.edit(id + SIDE, id + SIDE, Road);
    assert_eq!(
        c.quote_building(id, Commerce, 1).unwrap().plot,
        c.world.plots[&id]
    );
    assert!(c.quote_building(id, Commerce, 2).is_none());
}

#[test]
fn workshop_development() {
    check_growth(Industry, [2, 4, 6, 9, 16, 25]);
    assert!(price(Industry, 4) > price(Commerce, 4));
}

#[test]
fn farm_development() {
    check_growth(Farms, [9, 12, 16, 25, 36, 64]);
    let (mut c, id) = growing_site(Farms);
    c.edit(id + 4, id + 4, Road);
    let q = c.quote_building(id, Farms, 3).unwrap();
    assert_eq!((q.plot.width, q.plot.depth), (4, 6));
    assert!(qualifying_days(Farms, 0) >= 90);
}

#[test]
fn connected_development_move() {
    let (mut c, id) = growing_site(Farms);
    c.edit(id + 3 * SIDE, id + 3 * SIDE, Road);
    c.world.ticks = 720;
    let q = c.business_order(id, Farms, 2).unwrap();
    assert_ne!(q.site, id);
    let w = &mut c.world;
    w.enterprises.books.insert(id, Book::new(Farms, 1));
    w.economy.stock.insert(id, 49);
    w.finance.firms.entry(id).or_default().cash = 234;
    w.banking.grant_test_firm(17, id);
    w.banking.startup_note(id, 1);
    c.author_depot(id);
    c.lease_rate(Some(id), 2);
    c.world
        .economy
        .production
        .deposit(id, economy::production::Good::Hay, 30, 1);
    assert_eq!(c.business_fleet(id), 4);
    assert!(c.toggle_favorite_place(id + SIDE));
    assert!(c.is_favorite_place(id));
    c.handover(id, Farms, q);
    assert!(!c.is_favorite_place(id));
    assert!(c.is_favorite_place(q.site));
    assert_eq!(c.business_fleet(id), 0);
    assert_eq!(c.business_fleet(q.site), 4);
    assert!(!c.world.finance.leases.contains_key(&id));
    assert!(c.world.finance.leases.contains_key(&q.site));
    assert_eq!(
        c.world
            .economy
            .production
            .available(q.site, economy::production::Good::Hay),
        30
    );
    assert_eq!(c.world.economy.stock[&q.site], 49);
    assert_eq!(c.world.economy.stock[&id], 0);
    assert_eq!(c.world.finance.firms[&q.site].cash, 232);
    assert_eq!(c.world.finance.firms[&id].cash, 0);
    assert_eq!(c.world.banking.portfolio(17).collect::<Vec<_>>(), [q.site]);
    assert!(!c.world.banking.can_borrow(q.site));
    assert!(c.world.banking.can_borrow(id));
    assert!(!c.world.enterprises.open(id));
    assert!(c.world.valid_plots(&c.civic));
    c.world.banking.bequeath(q.site, 18);
    assert_eq!(c.world.banking.portfolio(17).count(), 0);
    assert_eq!(c.world.banking.portfolio(18).next(), Some(q.site));
    assert_eq!(c.world.banking.firm_debt(q.site), 112);
    assert_eq!(c.business_fleet(q.site), 4);
    assert!(c
        .banking_lines(Some(q.site))
        .iter()
        .any(|s| s.contains("4 vehicles")));
}

#[test]
fn developed_farm_reopens_without_losing_land() {
    let (mut c, id) = growing_site(Farms);
    let q = c.quote_building(id, Farms, 3).unwrap();
    c.extend_property(id, q.plot, Farms);
    let mut book = Book::new(Farms, 1);
    book.building.grade = 4;
    book.building.history = (1..=4).map(|t| (t, id)).collect();
    book.bankrupt = Some(4);
    book.building.vacant = true;
    c.world.enterprises.books.insert(id, book);
    c.world.enterprises.opened = 1;
    c.world.enterprises.vacated = 1;
    c.world.finance.firms.entry(id).or_default().cash = 44;
    c.world.ticks = 5 * 720 + 480;
    c.enterprises_day();
    assert_eq!(c.property(id).len(), 25);
    assert_eq!(c.world.enterprises.maintenance(id), 1);
    assert!(c.world.enterprises.open(id));
    assert!(!c.world.enterprises.books[&id].building.vacant);
    assert!(c.valid_enterprises());
}

#[test]
fn development_report() {
    let (mut c, id) = growing_site(Commerce);
    let mut b = Book::new(Commerce, 1);
    b.building.order = c.quote_building(id, Commerce, 0);
    c.world.enterprises.books.insert(id, b);
    c.world.finance.firms.entry(id).or_default();
    assert_eq!(c.investment_badge(id).as_deref(), Some("Grow"));
    let lines = c.enterprise_lines(Some(id));
    assert!(lines[0].contains("Market stall") && lines[1].contains("Small shop"));
    assert!(lines[2].contains("live days"));
}

#[test]
fn live_development_street() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (k, x, z, u, v) in [
        (Road, 1, 10, 42, 10),
        (Homes, 1, 11, 18, 12),
        (Commerce, 6, 9, 6, 9),
        (Industry, 17, 9, 17, 9),
        (Farms, 29, 7, 30, 9),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
    }
    for day in 1..=420 {
        for _ in 0..720 {
            c.step();
        }
        if day % 30 == 0 {
            let before = c.world.clone();
            c.restore(&c.encode()?)
                .map_err(|e| format!("day {day}: {e}"))?;
            assert!(c.world == before);
        }
    }
    for kind in [Farms, Commerce, Industry] {
        let (&id, b) = c
            .world
            .enterprises
            .books
            .iter()
            .filter(|(_, b)| b.kind == kind)
            .max_by_key(|(_, b)| b.building.grade)
            .unwrap();
        println!(
            "{kind:?} {} {:?}",
            c.property(id).len(),
            c.enterprise_lines(Some(id))
        );
        assert!(b.building.grade >= 1 && c.property(id).len() > if kind == Farms { 6 } else { 1 });
    }
    assert!(c.valid_finance() && c.valid_banking());
    Ok(())
}

#[test]
fn edited_construction_cancels_without_payment() {
    let (mut c, id) = growing_site(Industry);
    let mut b = Book::new(Industry, 1);
    b.expanded = true;
    b.building.order = c.quote_building(id, Industry, 0);
    c.world.enterprises.hiring = true;
    c.world.enterprises.books.insert(id, b);
    let a = c.world.finance.firms.entry(id).or_default();
    a.cash = 1500;
    a.sales = 70;
    c.edit(id + SIDE, id + SIDE, Road);
    c.world.ticks = 4 * 720;
    let before = c.world.finance.clone();
    assert!(!c.develop_businesses(&BTreeMap::from([(id, 1)])));
    assert_eq!(before, c.world.finance);
    assert!(c.world.enterprises.books[&id].building.order.is_none());
    assert_eq!(c.world.lots[&(id + SIDE)].kind, Road);
}
#[test]
fn live_business_move_replay() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (k, x, z, u, v) in [
        (Road, 1, 10, 25, 10),
        (Homes, 1, 11, 10, 12),
        (Industry, 17, 9, 17, 9),
        (Road, 17, 8, 17, 8),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
    }
    let old = tile(17, 9).unwrap();
    for _ in 0..720 * 450 {
        c.step();
        if c.world
            .enterprises
            .books
            .get(&old)
            .is_some_and(|b| b.building.order.is_some_and(|o| o.site != old))
        {
            let mut restored = City::new(46, c.capacity);
            restored.restore(&c.encode()?)?;
            for town in [&mut c, &mut restored] {
                for _ in 0..720 * 30 {
                    town.step();
                }
                assert!(town.world.enterprises.vacated > 0);
                assert!(town.valid_finance() && town.valid_banking() && town.valid_capital());
                town.restore(&town.encode()?)?;
            }
            assert!(c.world == restored.world);
            return Ok(());
        }
    }
    Err(format!(
        "No relocation: {:?}",
        c.enterprise_lines(Some(old))
    ))
}
#[test]
#[ignore = "100 years of uninterrupted live street ticks"]
fn business_live_century() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    for (k, x, z, u, v) in [
        (Road, 1, 10, 17, 10),
        (Homes, 1, 11, 3, 12),
        (Industry, 1, 9, 1, 9),
        (Commerce, 7, 9, 7, 9),
        (Farms, 13, 7, 14, 9),
    ] {
        assert!(c.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0);
    }
    for year in 1..=100 {
        for _ in 0..720 * 360 {
            c.step();
        }
        if year == 1 || year % 10 == 0 {
            let before = c.world.clone();
            c.restore(&c.encode()?)?;
            assert!(before == c.world);
            println!(
                "Year {year}: {} residents, {:?}, grades {:?}",
                c.total.people,
                c.world.enterprises.health(),
                c.world
                    .enterprises
                    .books
                    .values()
                    .map(|b| b.building.grade)
                    .collect::<Vec<_>>()
            );
        }
    }
    assert!(c.valid_finance() && c.valid_banking());
    Ok(())
}

#[test]
fn owner_draw_preserves_building_fund() {
    let (mut c, id) = growing_site(Industry);
    let w = &mut c.world;
    w.banking.grant_test_firm(9, id);
    w.enterprises.books.insert(id, Book::new(Industry, 1));
    w.finance.households.entry(9).or_default();
    let a = w.finance.firms.entry(id).or_default();
    a.cash = 80;
    a.sales = 20;
    w.banking.post(&mut w.finance, 1, 1, &w.enterprises);
    assert_eq!(w.finance.households[&9].cash, 10);
    assert_eq!(w.finance.firms[&id].cash, 70);
    w.finance.firms.get_mut(&id).unwrap().cash = 1000;
    w.banking.post(&mut w.finance, 2, 1, &w.enterprises);
    assert_eq!(w.finance.households[&9].cash, 30);
    assert_eq!(w.finance.firms[&id].cash, 980);
}
