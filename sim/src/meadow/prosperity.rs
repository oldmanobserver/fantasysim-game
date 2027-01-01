//! Controlled fiscal trials. Street growth runs first. Ledger checkpoints then
//! hold the layout fixed. Hiring can adjust crews. Births and fixtures stay paused.
use super::*;
#[path = "clarity_trials.rs"]
mod clarity_trials;

#[test]
fn prosperity_projection_chunks() {
    let mut single = village_services();
    for _ in 0..720 {
        single.step();
    }
    for action in [finance::Action::Hiring, finance::Action::Markets] {
        single.finance_action(action).unwrap();
    }
    let mut split = single.clone();
    single.project(12, None);
    for _ in 0..12 {
        split.project(1, None);
    }
    assert_eq!(single.world.finance.cash, split.world.finance.cash);
    assert!(single.world == split.world);
}
#[test]
fn prosperity_live_strike_and_recovery() {
    let mut c = village_services();
    while c.day() < 4 {
        c.step();
    }
    for _ in 0..4 {
        c.finance_action(finance::Action::TaxUp).unwrap();
    }
    for _ in 0..720 * 9 {
        c.step();
    }
    assert!(c.tax_strike());
    assert_eq!(c.world.finance.breakdown.homes, 0);
    assert!(c.treasury_advice()[0].contains("strike"));
    for _ in 0..4 {
        c.finance_action(finance::Action::TaxDown).unwrap();
    }
    for _ in 0..720 * 9 {
        c.step();
    }
    assert!(!c.tax_strike());
    assert!(c.world.finance.breakdown.homes > 0);
    assert!(c.valid_finance());
}

fn village_services() -> City {
    use services::Kind::*;
    let mut c = City::new_game(46, [36, 12, 16, 250, 100]);
    c.start_residential_growth();
    let a = |x, z| tile(x, z).unwrap();
    for (x, z, u, v, k) in [
        (42, 46, 107, 46, Road),
        (42, 47, 68, 48, Homes),
        (42, 42, 53, 45, Farms),
        (54, 44, 69, 45, Commerce),
        (70, 44, 81, 45, Industry),
        (72, 47, 72, 47, Clinic),
        (76, 47, 76, 47, School),
    ] {
        assert!(c.edit(a(x, z), a(u, v), k) > 0);
    }
    for (i, k) in [Watch, Fire, Temple, Kitchen, TownHall, Library, Bank]
        .into_iter()
        .enumerate()
    {
        c.place_service(a(81 + i as i32 * 4, 47), k).unwrap();
    }
    c
}
#[test]
fn prosperity_village_coverage() {
    let mut c = village_services();
    while c.day() < 17 {
        c.step();
    }
    let f = &c.world.finance;
    println!("village pop {} homes {} firms {} day {} cash {} net {} monthly {} bills {} receipts {} hardship {} {:?}",c.total.people,f.households.len(),f.firms.len(),c.day(),f.cash,f.net,f.monthly_net(),f.spending,f.revenue,f.hardship,f.breakdown);
    assert!(c
        .world
        .services
        .sites
        .values()
        .all(|s| s.staff == s.kind.required()));
    assert!(c.valid_finance());
    assert!(f.monthly_net() > 0 && f.arrears == 0 && f.hardship == 0);
    assert!(c.total.people >= 70 && c.total.people <= 110);
    let snapshot = c.world.clone();
    let counts = c.license_readiness();
    assert!(counts.iter().sum::<usize>() > 0 && counts.iter().sum::<usize>() <= f.firms.len());
    assert!(snapshot == c.world);
    let mut twin = c.clone();
    twin.restore(&c.encode().unwrap()).unwrap();
    for _ in 0..720 {
        c.step();
        twin.step();
    }
    assert_eq!(c.world, twin.world);
    let id = *c.world.services.sites.keys().next().unwrap();
    for staff in [1, 0, 2] {
        c.cycle_staffing(id).unwrap();
        assert_eq!(c.world.services.sites[&id].staff, staff);
        c.restore(&c.encode().unwrap()).unwrap();
    }
    while c.day() < 90 {
        c.step();
    }
    let f = &c.world.finance;
    println!(
        "Day 90 village {} residents cash {} monthly {} hardship {} arrears {}",
        c.total.people,
        f.cash,
        f.monthly_net(),
        f.hardship,
        f.arrears
    );
    assert!(c.valid_finance() && f.arrears == 0);
}

fn district(rows: i32) -> City {
    let mut city = City::new_game(46, [36, 12, 16, 250, 100]);
    city.start_residential_growth();
    let mut paint = |x, z, u, v, k| {
        assert!(
            city.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k) > 0,
            "{x} {z} {k:?}"
        );
    };
    paint(5, 6, 5, 6 + 7 * rows, Road);
    for i in 0..rows {
        let z = 6 + i * 7;
        paint(6, z, 105, z, Road);
        paint(6, z + 1, 105, z + 2, Homes);
        paint(6, z - 1, 34, z - 4, Farms);
        paint(35, z - 1, 74, z - 2, Commerce);
        paint(75, z - 1, 105, z - 2, Industry);
    }
    let z = 6 + 7 * rows;
    paint(6, z, 55, z, Road);
    for x in [10, 16, 20] {
        paint(x, z - 1, x, z - 1, Clinic);
    }
    for x in [42, 48] {
        paint(x, z - 1, x, z - 1, School);
    }
    for (x, k) in [
        (10, services::Kind::Watch),
        (16, services::Kind::Fire),
        (19, services::Kind::Temple),
        (42, services::Kind::TownHall),
        (48, services::Kind::Bank),
    ] {
        city.place_service(tile(x, z + 1).unwrap(), k).unwrap();
    }
    for _ in 0..480 {
        city.step();
    }
    city
}
#[test]
fn prosperity_ledger_matrix() {
    for rows in [2, 1, 3, 4, 5, 7, 12] {
        let start = district(rows);
        for (rate, market) in [(10, false), (15, false), (30, false), (10, true)] {
            let mut c = start.clone();
            if market {
                c.finance_action(finance::Action::Markets).unwrap();
                c.finance_action(finance::Action::Hiring).unwrap();
            }
            c.world.finance.tax = rate;
            let mut last = 0;
            for days in [30, 90, 365] {
                c.project(days - last, None);
                last = days;
                let f = &c.world.finance;
                println!("rows {rows} pop {} homes {} firms {} rate {rate} regional {market} day {days} cash {} net {} month {} bills {} income {} arrears {} hardship {} licenses {}",c.total.people,f.households.len(),f.firms.len(),f.cash,f.net,f.monthly_net(),f.spending,f.revenue,f.arrears,f.hardship,f.breakdown.licenses);
                assert!(c.valid_finance());
                if rows == 2 && rate == 10 && !market {
                    assert!(f.monthly_net() > 0 && f.arrears == 0);
                }
                assert!(f.breakdown.costs() + f.interest <= f.spending);
                assert!(f.breakdown.income() <= f.revenue);
                assert!(c.validate_economy());
                let bytes = c.encode().unwrap();
                let mut loaded = c.clone();
                loaded.restore(&bytes).unwrap();
                assert_eq!(loaded.world, c.world);
            }
        }
    }
}
#[test]
fn prosperity_grandstand() {
    let mut c = village_services();
    let id = tile(92, 43).unwrap();
    c.place_service(id, services::Kind::Arena).unwrap();
    for _ in 0..480 {
        c.step();
    }
    let cash = c.world.finance.cash;
    c.fit_grandstand(id).unwrap();
    assert_eq!(c.world.services.sites[&id].stadium_seats(), 96);
    assert_eq!(c.world.finance.cash, cash - 600);
    assert!(c.fit_grandstand(id).is_err());
    c.restore(&c.encode().unwrap()).unwrap();
    c.cycle_staffing(id).unwrap();
    assert_eq!(c.world.services.sites[&id].stadium_seats(), 48);
}
#[test]
fn prosperity_classroom_replay() {
    let mut c = district(1);
    let id = *c
        .world
        .plots
        .keys()
        .find(|i| c.world.lots[i].kind == School)
        .unwrap();
    let before = c.civic_capacity(id);
    let cash = c.world.finance.cash;
    assert!(before > 0);
    c.expand_school(id).unwrap();
    assert_eq!(c.civic_capacity(id), before * 2);
    assert_eq!(c.world.finance.cash, cash - 350);
    assert!(c.expand_school(id).is_err());
    c.restore(&c.encode().unwrap()).unwrap();
    assert!(c.classrooms(id));
}

#[test]
#[ignore = "large live estate market, repeated save and restore"]
fn estate_scale() -> Result<(), String> {
    let mut city = district(12);
    let start = std::time::Instant::now();
    let mut peak = 0;
    let mut base = 0;
    for day in 1..=30 {
        for _ in 0..720 {
            city.step();
        }
        let count = city.world.finance.households.len();
        peak = peak.max(count);
        if [1, 10, 20, 30].contains(&day) {
            let bytes = city.encode()?;
            let market = serde_json::to_vec(&city.world.finance.housing)
                .unwrap()
                .len();
            println!("Live day {day}: {count} households, {} residents, {} save bytes, {market} housing bytes, elapsed {:?}",city.total.people,bytes.len(),start.elapsed());
            if day == 1 {
                base = bytes.len();
            }
            assert!(bytes.len() < 64_000_000);
            let before = city.world.clone();
            city.restore(&bytes)?;
            assert_eq!(city.world, before);
            assert!(city.valid_finance() && city.validate_economy() && city.valid_banking());
        }
    }
    assert!(peak >= 200, "only {peak} households");
    println!(
        "30 day save delta {} bytes",
        city.encode()?.len() as i64 - base as i64
    );
    Ok(())
}

#[test]
fn guest_calls_follow_paid_visits() -> Result<(), String> {
    let mut city = village_services();
    city.place_service(tile(92, 43).unwrap(), services::Kind::University)?;
    while city.day() < 8 || city.minute() != 600 {
        city.step();
    }
    let site = *city
        .world
        .finance
        .firms
        .keys()
        .find(|&&site| city.regional_call(site).is_some())
        .expect("paid guest call");
    let save = city.encode()?;
    let call = city.regional_call(site);
    assert_eq!(city.encode()?, save);
    city.restore(&save)?;
    assert_eq!(city.regional_call(site), call);
    for _ in 0..15 {
        city.step();
    }
    assert!(city.regional_call(site).is_none());
    Ok(())
}
