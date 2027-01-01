//! Opt-in controlled trials. Keep long live runs out of the fast unit suite.
use super::*;
use finance::Action::*;
const DAYS: [u64; 12] = [1, 3, 4, 7, 10, 14, 20, 30, 60, 90, 365, 730];

fn sample(c: &City, name: &str, live: bool) {
    let f = &c.world.finance;
    let d = &f.breakdown;
    assert!(c.valid_finance(), "{name} day {}", c.day());
    assert_eq!(f.revenue - f.spending, f.net);
    assert_eq!(d.income(), f.revenue);
    assert_eq!(d.costs() + f.interest, f.spending);
    let before = c.world.clone();
    let _ = (
        c.license_readiness(),
        c.treasury_advice(),
        c.city_needs(),
        c.skyball_status(),
        f.monthly_net(),
    );
    assert!(before == c.world);
    println!(
        "PT {name} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        if live { "live" } else { "ledger" },
        c.day(),
        c.total.people,
        f.households.len(),
        f.firms.len(),
        f.tax,
        f.funding,
        f.cash,
        f.revenue,
        f.spending,
        f.net,
        f.weekly_net(),
        f.monthly_net(),
        f.arrears,
        f.hardship,
        d.licenses,
        d.events,
        d.tourism,
        d.exchange,
        d.firms[2],
        d.homes
    );
}

fn run(mut c: City, name: &str, through: u64) {
    let mut gates = 0;
    let mut expenses = 0;
    let mut earnings = 0;
    let mut events = 0;
    let mut first = None;
    let mut low = c.world.finance.cash;
    for target in DAYS {
        if target < c.day() {
            continue;
        }
        while c.day() < target.min(through) {
            let day = c.day();
            if day == 4 && name == "rapid" {
                let a = tile(6, 13).unwrap();
                c.edit(a, tile(100, 13).unwrap(), Road);
                c.edit(tile(6, 14).unwrap(), tile(100, 15).unwrap(), Homes);
            }
            if day == 10 && name == "recovery" {
                while c.world.finance.tax > 10 {
                    c.finance_action(TaxDown).unwrap();
                }
            }
            if name == "gradual" && [4, 7, 10].contains(&day) {
                let x = 69 + (day as i32 - 4) * 2;
                c.edit(tile(x, 47).unwrap(), tile(x + 4, 48).unwrap(), Homes);
            }
            while day == c.day() {
                c.step();
            }
            let f = &c.world.finance;
            low = low.min(f.cash);
            if f.net > 0 {
                first.get_or_insert(c.day());
            }
            expenses += f.spending;
            earnings += f.revenue;
            gates += f.breakdown.events;
            events += i32::from(f.breakdown.events > 0);
        }
        if target > through
            && c.day() == through
            && DAYS.iter().copied().find(|d| *d > through) == Some(target)
            && !DAYS.contains(&through)
        {
            sample(&c, name, true);
        }
        if target > through {
            c.project(target - c.day(), None);
        }
        sample(&c, name, target <= through);
    }
    println!("LIVE {name} through {through} first {first:?} low {low} earnings {earnings} expenses {expenses} sports {gates} paidDays {events}");
}

#[test]
#[ignore = "live development and strategy audit"]
fn clarity_villages() {
    for name in [
        "basic", "small", "low", "cuts", "recovery", "gradual", "sports", "tourism", "exports",
        "farm", "industry", "closed",
    ] {
        let mut c = village_services();
        let p = tile(92, 43).unwrap();
        match name {
            "small" => {
                c.edit(tile(58, 47).unwrap(), tile(68, 48).unwrap(), Erase);
            }
            "low" => {
                c.finance_action(TaxDown).unwrap();
            }
            "cuts" => {
                c.finance_action(FundingDown).unwrap();
            }
            "recovery" => {
                for _ in 0..4 {
                    c.finance_action(TaxUp).unwrap();
                }
            }
            "sports" => {
                c.place_service(p, services::Kind::Arena).unwrap();
            }
            "tourism" => {
                c.place_service(p, services::Kind::University).unwrap();
            }
            "exports" => {
                c.finance_action(Markets).unwrap();
                c.finance_action(Hiring).unwrap();
            }
            "closed" => {
                c.finance_action(Trade).unwrap();
            }
            "farm" | "industry" => {
                c.edit(
                    tile(82, 42).unwrap(),
                    tile(104, 45).unwrap(),
                    if name == "farm" { Farms } else { Industry },
                );
            }
            _ => {}
        }
        run(
            c,
            name,
            if matches!(name, "basic" | "sports") {
                90
            } else {
                20
            },
        );
    }
}
#[test]
#[ignore = "district audit"]
fn clarity_districts() {
    for rows in [1, 2, 4, 9] {
        let c = district(rows);
        if rows == 1 {
            run(c.clone(), "rapid", 14);
        }
        run(
            c,
            &format!("district{rows}"),
            if rows <= 2 { 14 } else { 3 },
        );
    }
}
#[test]
#[ignore = "two-level load fixture"]
fn clarity_metro() {
    let mut city = metro(18).unwrap();
    while city.total.people < 5000 && city.day() < 5 {
        city.step();
    }
    assert!(city.total.people >= 5000);
    let through = city.day() + 1;
    run(city, "stacked", through);
}
#[test]
#[ignore = "Comparable reported population and policy bands"]
fn clarity_growth_cases() {
    for (rows, width, rate, through) in [(1, 32, 20, 30), (2, 20, 30, 40)] {
        let mut c = district(rows);
        let z = 6 + 7 * rows;
        let a = |x, z| tile(x, z).unwrap();
        assert!(c.edit(a(55, z), a(56 + width, z), Road) > 0);
        assert!(c.edit(a(56, z + 1), a(55 + width, z + 2), Homes) > 0);
        while c.world.finance.tax < rate {
            c.finance_action(TaxUp).unwrap();
        }
        run(c, &format!("policy{rate}"), through);
    }
}
