//! Replay the severe beta from the same first shortage with four player responses.
use observer_sim::meadow::*;
fn main() -> Result<(), String> {
    let mut town = City::new(91, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    town.author(creator::Action::Village, a, a)?;
    for _ in 0..3 {
        for action in [
            crises::Action::Severity,
            crises::Action::Frequency,
            crises::Action::Next,
        ] {
            town.crisis_action(action)?;
        }
    }
    for _ in 0..720 * 360 {
        town.step();
        if town.world.economy.relief.missed > 0 {
            break;
        }
    }
    if town.world.economy.relief.missed == 0 {
        return Err("No shortage to compare".into());
    }
    let save = town.encode()?;
    println!("First shortage on day {}", town.day());
    for policy in ["local", "crews", "week of imports", "crews and imports"] {
        let mut c = City::new(91, town.capacity);
        c.restore(&save)?;
        if policy != "local" {
            c.season_action()?;
            for _ in 0..3 {
                c.crisis_action(crises::Action::Auto)?;
                c.crisis_action(crises::Action::Next)?;
            }
        }
        if matches!(policy, "crews and imports" | "week of imports") {
            c.world.economy.relief.policy = FoodPolicy::Emergency;
        }
        let mut missed = 0u64;
        let mut last_month = 0u64;
        for day in 0..360 {
            if day == 7 && policy == "week of imports" {
                c.world.economy.relief.policy = FoodPolicy::Local;
            }
            for _ in 0..720 {
                c.step();
                if c.world.ticks.is_multiple_of(MEAL_INTERVAL) {
                    let n = u64::from(c.world.economy.relief.missed);
                    missed += n;
                    if day >= 330 {
                        last_month += n;
                    }
                }
            }
            assert!(c.valid_finance() && c.world.economy.conserved() && !c.world.finance.unlimited);
        }
        println!(
            "{policy} missed={missed} last30={last_month} food_cost={} cash={} residents={}",
            c.world.economy.relief.paid, c.world.finance.cash, c.total.people
        );
    }
    Ok(())
}
