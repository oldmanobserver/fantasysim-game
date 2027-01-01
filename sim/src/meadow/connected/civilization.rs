//! Full clock, no rendering. Each annual JSON record is independent of the test harness.
use super::*;
use serde_json::{json, Value};
use std::time::Instant;
mod baseline;

const YEAR: u64 = super::super::lives::YEAR as u64;

fn world(weekly_zoning: bool, aid: bool, stress: bool) -> Result<(Realm, City), String> {
    let mut w = Realm::create(204);
    for i in 0..6 {
        let mut c = trade::tests::village();
        if stress {
            // Rotate the three founder ancestries across towns and households.
            for (&id, r) in &mut c.world.economy.residents {
                r.ancestry = 1 << ((id + i) % 3);
            }
        }
        let gate = tile(44, 46).unwrap();
        let corner = tile(123, 46).unwrap();
        c.edit(gate, corner, Road);
        c.edit(corner, c.east_exit(), Road);
        c.trade_action(gate, TradeAction::Gate)?;
        c.finance_action(finance::Action::Markets)?;
        c.finance_action(finance::Action::Hiring)?;
        if std::env::var("OBSERVER_CIV_RENT").is_ok_and(|v| v == "on") {
            c.housing_policy(true);
        }
        c.world.finance.market.as_mut().unwrap().cycle = Some(crisis::Cycle::new(i + 1));
        c.cycle_mut().unwrap().toggle_events(i + 1);
        c.cycle_mut().unwrap().aid = aid;
        if std::env::var("OBSERVER_CIV_PREPARED").is_ok_and(|v| v == "on") {
            c.crisis_action(crises::Action::Reserve)?;
            c.crisis_action(crises::Action::Levees)?;
        }
        c.world.economy.spares = 80;
        c.defense_action(0, DefenseAction::Threats)?;
        for order in [Muster::Budget, Muster::Claims] {
            c.muster_policy(order);
        }
        match i {
            0 | 1 => {
                c.muster_policy(Muster::Contest);
                if i == 1 {
                    c.muster_policy(Muster::Budget);
                }
            }
            2 | 3 => {
                c.muster_policy(Muster::Pact);
                c.muster_policy(Muster::Campaign);
            }
            _ => c.muster_policy(Muster::Campaign),
        }
        w.add(c, None)?;
        let m = w.book.members.last_mut().unwrap();
        m.government.enabled = true;
        m.supply = Supply::Delegate;
        let f = &mut m.frontier;
        f.auto_homes = true;
        f.migration = true;
        f.voluntary = true;
        f.plan.growth = weekly_zoning;
        f.plan.dividend = true;
        f.plan.specialty = [Specialty::Grain, Specialty::Tools, Specialty::Mixed][i as usize % 3];
    }
    // Three reciprocal pairs, plus three links closing the ring.
    for (from, to) in [
        (1, 2),
        (2, 1),
        (3, 4),
        (4, 3),
        (5, 6),
        (6, 5),
        (2, 3),
        (4, 5),
        (6, 1),
    ] {
        let key = Key {
            from,
            to,
            cargo: if from % 2 == 0 {
                Cargo::Tools
            } else {
                Cargo::Grain
            },
        };
        for side in [from, to] {
            w.book.active = side as usize - 1;
            w.book.adjust(
                key,
                0,
                if from.abs_diff(to) == 1 && from.min(to) % 2 == 1 {
                    10
                } else {
                    4
                },
            )?;
        }
    }
    w.activate(0)
}
fn pairs(w: &Realm) -> Vec<[u64; 2]> {
    let mut result = vec![];
    for m in &w.book.members {
        for (&id, r) in &m.government.ties {
            if id > m.id && r.regional.active() {
                result.push([m.id, id]);
            }
        }
    }
    result
}
fn sample(w: &Realm, c: &City) -> Value {
    let towns: Vec<_> = w
        .book
        .members
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let town = w.town(c, i);
            let f = &town.world.finance;
            let e = &town.world.economy;
            let military = &town.world.wilds.militia;
            let shipments = m
                .government
                .ties
                .values()
                .map(|r| u64::from(r.deliveries))
                .sum::<u64>();
            let (losses,crews,floods)=town.world.crises.emergency_totals();
            let [sheltered,exposed,lodging,returns,refugees,job_days,tracked_days]=town.world.society.refuge_totals();
            let [births,deaths,recruits]=town.demographics();
            let [reviews,stable,interrupted,arrival_reviews,integrated,later_days,later_jobs,prolonged,tension]=town.world.society.integration_totals();
            let [hosted,wings,donations,faith]=town.world.society.community_totals();
            let market=f.housing.as_ref();
            let mut report=json!({
                "hosted":hosted,"wings":wings,"donations":donations,"faith":faith,
                "rent_quote":market.and_then(|m|m.asking_rent()),
                "rent_gap":market.map_or(0,|m|m.unfunded),
                "reviews":reviews,"stable":stable,"interrupted":interrupted,"arrival_reviews":arrival_reviews,
                "integrated":integrated,"later_days":later_days,"later_jobs":later_jobs,"prolonged":prolonged,"tension":tension,
                "sheltered":sheltered,"exposed_days":exposed,"lodging":lodging,"local_returns":returns,"refugees":refugees,
                "job_days":job_days,"tracked_days":tracked_days,"rations":town.world.economy.relief.issued,
                "levee_cost":town.world.crises.levee_cost,
            });
            let metrics=json!({
                "births":births,"deaths":deaths,"recruits":recruits,
                "repair_cost":town.world.crises.recovery.spent,
                "cleared":town.world.crises.recovery.finished,
                "damaged":town.world.crises.recovery.sites.len(),
                "crisis_losses":losses,"crew_cost":crews,"floods":floods,
                "emergency_due":f.households.values().map(|a|a.emergency_due).sum::<i64>()+town.refugee_bills().map(|(_,n)|n).sum::<i64>(),
                "gini":town.world.wealth.inequality().unwrap_or_default().1,
                "poor_home_days":town.world.wealth.poor_home_days,
                "spells":town.world.wealth.spells,"recoveries":town.world.wealth.recoveries,
                "rises":town.world.wealth.rises,"falls":town.world.wealth.falls,
                "leases":town.independent_homes(),
                "renewals":town.world.enterprises.reinvested,
                "stipends":town.world.enterprises.bonuses,
                "expansions":town.world.enterprises.expansions,
                "investments":town.world.enterprises.household_investments,
                "returns":town.world.enterprises.distributions,
                "id": m.id, "people": e.residents.len(), "cash": f.cash,
                "home_cash": f.households.values().map(|a|a.cash).sum::<i64>(),
                "firm_cash": f.firms.values().map(|a|a.cash).sum::<i64>(),
                "debt": f.debt, "arrears": f.arrears, "tools": e.spares,
                "grain": Realm::available(town), "prosperity": town.prosperity(),
                "arrived": m.frontier.arrived, "left": m.frontier.left,
                "waiting": town.world.society.waiting_families(),
                "shipments": shipments, "wounds": military.casualties,
                "aid_sent": town.cycle().unwrap().sent, "aid_received": town.cycle().unwrap().received,
                "pay": military.spent, "successions": m.government.successions
            });
            report.as_object_mut().unwrap().extend(metrics.as_object().unwrap().clone());
            report
        })
        .collect();
    let passes: Vec<_> = w
        .book
        .security
        .camps
        .iter()
        .map(|camp| {
            let b = &camp.border;
            json!({
                "ids": camp.towns, "battles": b.battles, "signed": b.peace.signed,
                "renewed": b.peace.renewals, "expired": b.peace.lapses,
                "declined": b.peace.rejected, "raids": camp.raids, "stolen": camp.stolen,
                "patrols": camp.patrols, "wins": b.campaign.wins, "defeats": b.campaign.defeats
            })
        })
        .collect();
    json!({
        "towns": towns, "passes": passes, "alliances": pairs(w),
        "tick": w.book.tick, "traveling": w.book.journeys.len()
    })
}

fn trial(years: usize, weekly_zoning: bool) -> Result<(), String> {
    let aid = match std::env::var("OBSERVER_CIV_AID").as_deref() {
        Ok("on") => true,
        Ok("off") | Err(std::env::VarError::NotPresent) => false,
        _ => return Err("Expected OBSERVER_CIV_AID on or off".into()),
    };
    let stress = std::env::var("OBSERVER_CIV_STRESS").is_ok_and(|v| v == "on");
    let (mut w, mut live) = world(weekly_zoning, aid, stress)?;
    let mut previous = pairs(&w);
    println!(
        "CIV {}",
        json!({"year":0,"stress":stress,"aid":aid,"weekly_zoning":weekly_zoning,"state":sample(&w,&live)})
    );
    for year in 1..=years {
        let mut roots = [[0_u64; 2]; 4];
        let mut days = Vec::new();
        let mut accounts = [[0_i64; 8]; 6];
        let mut distress = [[0_u32; 4]; 6];
        let (mut joined, mut ended) = (0, 0);
        for day in 0..YEAR {
            if day % 90 == 0 {
                eprintln!("Trial year {year}, day {} / simulation", day + 1);
            }
            // In the stress fixture each town loses outside sales for one season.
            if stress && year % 4 == 2 && matches!(day, 90 | 180) {
                for saved in &mut w.towns {
                    let town = saved.as_mut().unwrap_or(&mut live);
                    town.finance_action(finance::Action::Trade)?;
                    assert_eq!(town.world.finance.exports, day == 180);
                }
            }
            let start = Instant::now();
            for _ in 0..DAY {
                w.step(&mut live);
            }
            days.push(start.elapsed().as_micros() as u64);
            let next = pairs(&w);
            joined += next.iter().filter(|p| !previous.contains(p)).count();
            ended += previous.iter().filter(|p| !next.contains(p)).count();
            previous = next;
            for (i, pressure) in distress.iter_mut().enumerate() {
                let town = w.town(&live, i);
                for r in town.world.economy.residents.values() {
                    let group = match r.ancestry {
                        1 => 0,
                        2 => 1,
                        4 => 2,
                        _ => 3,
                    };
                    roots[group][0] += 1;
                    roots[group][1] += u64::from(town.world.society.missed_at_home(r.home));
                }
                let f = &town.world.finance;
                for (total, amount) in accounts[i].iter_mut().zip([
                    f.revenue,
                    f.spending,
                    f.wages,
                    w.book.members[i].frontier.plan.paid,
                    f.households
                        .values()
                        .flat_map(|a| a.comforts)
                        .map(i64::from)
                        .sum(),
                    f.households.values().map(|a| i64::from(a.domestic)).sum(),
                    f.firms.values().map(|a| a.overhead).sum(),
                    f.households
                        .keys()
                        .filter(|&&h| town.vulnerable_home(h))
                        .count() as i64,
                ]) {
                    *total += amount;
                }
                let [food, jobs, _, homes] = town.prosperity();
                for (n, flag) in pressure.iter_mut().zip([
                    food < 100,
                    jobs < 75,
                    homes < 100,
                    town.world.finance.arrears > 0,
                ]) {
                    *n += u32::from(flag);
                }
            }
        }
        assert_eq!(w.book.tick, year as u64 * YEAR * DAY);
        let transfers = |sent: bool| {
            (0..6)
                .map(|i| {
                    let cycle = w.town(&live, i).cycle().unwrap();
                    if sent {
                        cycle.sent
                    } else {
                        cycle.received
                    }
                })
                .sum::<u64>()
        };
        assert_eq!(
            transfers(true),
            transfers(false),
            "unbalanced aid in year {year}"
        );
        eprintln!("Trial year {year} / checkpoint and reload");
        let save = Instant::now();
        let bytes = w.bytes(&live)?;
        let (again, other) = Realm::parse(&bytes, &live)
            .and_then(|r| r.activate(year % 6))
            .map_err(|e| format!("Year {year} reload: {e}"))?;
        let reload_us = save.elapsed().as_micros();
        for i in 0..6 {
            let town = w.town(&live, i);
            assert!(
                town.valid_finance() && town.world.economy.conserved(),
                "year {year}, town {i}"
            );
            assert!(
                town.world == again.town(&other, i).world,
                "year {year}, town {i} changed on reload"
            );
        }
        (w, live) = (again, other);
        days.sort_unstable();
        println!(
            "CIV {}",
            json!({
                "year": year, "exposure":roots,"state": sample(&w, &live), "distress": distress,"accounts":accounts,
                "formed": joined, "ended": ended, "sim_us": days.iter().sum::<u64>(),
                "median_day_us": days[days.len() / 2],
                "p95_day_us": days[days.len() * 95 / 100 - 1],
                "bytes": bytes.len(), "roundtrip_us": reload_us
            })
        );
    }
    Ok(())
}
#[test]
#[ignore = "Full six-town endurance benchmark, use --release and --nocapture"]
fn civilization_decades() -> Result<(), String> {
    let years = std::env::var("OBSERVER_CIV_YEARS")
        .unwrap_or_else(|_| "20".into())
        .parse()
        .map_err(|_| "Expected years 1 to 50")?;
    assert!((1..=50).contains(&years));
    let zoning = match std::env::var("OBSERVER_CIV_ZONING").as_deref() {
        Ok("off") => false,
        Ok("on") | Err(std::env::VarError::NotPresent) => true,
        _ => return Err("Expected OBSERVER_CIV_ZONING on or off".into()),
    };
    // Keep the test harness stack independent of the full realm and reload.
    std::thread::Builder::new()
        .name("civilization-trial".into())
        .stack_size(16 * 1024 * 1024)
        .spawn(move || trial(years, zoning))
        .map_err(|error| format!("Starting civilization trial: {error}"))?
        .join()
        .unwrap_or_else(|cause| std::panic::resume_unwind(cause))
}
