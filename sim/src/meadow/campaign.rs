//! Regular-funds path from the F1 village, with a live first month and
//! dated historical projections after the street layout has settled.
use super::*;
use legacy::Action::{Commission, Fund, NextGoal, Pace, Pledge};
use serde_json::{json, Value};
use services::Kind;

fn snapshot(c: &City) -> Value {
    let w = &c.world;
    let f = &w.finance;
    json!({"day":c.day(),"street_ticks":w.ticks,"cash":f.cash,"arrears":f.arrears,"debt":f.debt,"tax":f.tax,"funding":f.funding,"net30":f.monthly_net(),"households":f.households.len(),"hardship":f.hardship,"honors":w.legacy.honors().collect::<Vec<_>>(),"stage":c.age_lines()[0],"missed_at_last_live_meal":w.economy.relief.missed})
}
fn at(x: i32, z: i32) -> Id {
    // Keep the full road and food chain on the eastern floodplain.
    tile(x + 36, z).unwrap()
}

fn expand(c: &mut City, staged: bool) -> Result<(), String> {
    for (x, z, u, v, k) in [
        (19, 46, 43, 46, Road),
        (59, 46, 72, 46, Road),
        (20, 43, 70, 45, Homes),
        (20, 47, 30, 50, Farms),
        (31, 47, 36, 48, Commerce),
        (37, 47, 38, 48, Industry),
        (39, 47, 39, 47, Clinic),
        (41, 47, 41, 47, School),
    ] {
        if staged && k == Homes {
            continue;
        }
        if c.edit(at(x, z), at(u, v), k) == 0 {
            return Err(format!("Expansion failed at {x},{z}"));
        }
    }
    for (x, k) in [
        (59, Kind::Temple),
        (62, Kind::Library),
        (65, Kind::Guild),
        (68, Kind::Academy),
    ] {
        c.place_service(at(x, 47), k)?;
    }
    Ok(())
}
fn grow(c: &mut City, staged: bool) -> Result<u32, String> {
    expand(c, staged)?;
    let mut missed = 0;
    while c.day() < 31 {
        if staged && c.day() == 10 && c.minute() == 0 {
            c.edit(at(20, 43), at(70, 45), Homes);
        }
        c.step();
        if c.world.ticks.is_multiple_of(MEAL_INTERVAL) {
            missed += c.world.economy.relief.missed;
        }
        if c.world.finance.unlimited || c.world.finance.debt != 0 || c.world.finance.arrears != 0 {
            return Err("Starter ran out of operating funds".into());
        }
    }
    if c.world.economy.relief.missed > 0 || c.world.finance.households.len() != 58 {
        return Err(format!("Incomplete recovery {}", snapshot(c)));
    }
    Ok(missed)
}
/// Returns a mid-construction city for capture and the complete trial report.
pub fn ordinary_campaign() -> Result<(City, Value), String> {
    campaign_for_seed(46)
}

pub fn campaign_for_seed(seed: u32) -> Result<(City, Value), String> {
    let mut c = City::new(seed, [36, 12, 16, 30, 24]);
    let a = at(44, 46);
    c.author(creator::Action::Village, a, a)?;
    let mut log = vec![snapshot(&c)];
    while c.day() < 8 {
        c.step();
    }
    log.push(snapshot(&c));
    c.legacy_action(NextGoal)?;
    c.legacy_action(Pledge)?;
    let mut staged = c.clone();
    let staged_missed = grow(&mut staged, true)?;
    let missed = grow(&mut c, false)?;
    if missed != 0 || staged_missed != 0 {
        return Err(format!(
            "Supplied expansion missed meals: rapid {missed}, staged {staged_missed}"
        ));
    }
    log.push(snapshot(&c));
    // Compare tax pressure without changing the main playthrough.
    let mut pressure = c.clone();
    for _ in 0..4 {
        pressure.finance_action(finance::Action::TaxUp)?;
    }
    pressure.project(365, None);
    let high_risk = pressure.world.finance.hardship;
    if high_risk * 4 <= pressure.total.households || pressure.world.finance.unlimited {
        return Err(format!("No tax pressure {}", snapshot(&pressure)));
    }
    let mut low = c.world.finance.cash;
    let mut step = |c: &mut City, until: u64| -> Result<(), String> {
        while c.day() < until {
            c.project(1, None);
            let f = &c.world.finance;
            if f.unlimited || f.debt != 0 || f.arrears != 0 || !c.valid_finance() {
                return Err(format!("Fiscal check failed {}", snapshot(c)));
            }
            low = low.min(f.cash);
        }
        Ok(())
    };
    step(&mut c, 100)?;
    log.push(snapshot(&c));
    c.finance_action(finance::Action::TaxUp)?;
    c.finance_action(finance::Action::TaxUp)?;
    c.legacy_action(Fund)?;
    step(&mut c, 481)?;
    log.push(snapshot(&c));
    c.legacy_action(Commission)?;
    let mut regular = c.clone();
    step(&mut regular, 4381)?;
    let regular_day = regular
        .world
        .legacy
        .honors()
        .find(|(_, t)| *t == "Civilization")
        .ok_or("Regular progression stalled")?
        .0;
    let regular_cost = regular.world.legacy.wonder_spent();
    let mut paused = c.clone();
    paused.legacy_action(Pace)?;
    paused.legacy_action(Pace)?;
    paused.project(30, None);
    if paused.world.legacy.wonder_spent() != 0 {
        return Err("Paused crews billed the city".into());
    }
    let mut tight = c.clone();
    let excess = tight.world.finance.cash - 1000;
    if !tight.finance_charge(excess) || tight.wonder_budget(tight.day() + 1)[0].0 != 0 {
        return Err("Unprotected wonder reserve".into());
    }
    tight.project(30, None);
    if tight.world.legacy.wonder_spent() == 0 || tight.world.finance.cash < 1000 {
        return Err("Reserve did not recover".into());
    }
    c.legacy_action(Pace)?;
    let save = c.encode()?;
    step(&mut c, 511)?;
    let view = c.clone();
    log.push(snapshot(&c));
    step(&mut c, 3651)?;
    log.push(snapshot(&c));
    let expected = c.encode()?;
    c.restore(&save)?;
    c.project(3651 - 481, None);
    if c.encode()? != expected
        || !c
            .world
            .legacy
            .honors()
            .any(|(_, title)| title == "Civilization")
    {
        return Err(format!("Regular campaign incomplete {}", snapshot(&c)));
    }
    for _ in 0..720 {
        c.step();
    }
    if !c.world.economy.conserved()
        || !c.valid_finance()
        || c.world.finance.arrears > 0
        || c.world.finance.unlimited
    {
        return Err("Failed to resume live economy".into());
    }
    log.push(snapshot(&c));
    let rush_day = c
        .world
        .legacy
        .honors()
        .find(|(_, t)| *t == "Civilization")
        .unwrap()
        .0;
    let rush_cost = c.world.legacy.wonder_spent();
    if regular_day <= rush_day
        || regular_cost >= rush_cost
        || regular.world.finance.unlimited
        || regular.world.finance.arrears != 0
    {
        return Err("Wonder shift cost mismatch".into());
    }
    let report = json!({"high_tax_hardship":high_risk,"staged_missed":staged_missed,"regular_day":regular_day,"rush_day":rush_day,"regular_cost":regular_cost,"rush_cost":rush_cost,"replay":true,"unlimited":false,"lowest_projected_cash":low,"missed_during_growth":missed,"checkpoints":log});
    Ok((view, report))
}
#[test]
fn paid_campaign_reaches_final_age() {
    ordinary_campaign().unwrap();
}
