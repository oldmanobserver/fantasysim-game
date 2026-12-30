//! Matched normal-funds villages. No projections or artificial clock changes.
//! cargo run --release --locked -p observer-sim --example endurance -- 3
use observer_sim::meadow::*;
use serde_json::json;

const DAY: u64 = 720;
fn trial(seed: u32, managed: bool, years: u64) -> Result<(), String> {
    let mut city = City::new(seed, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    city.author(creator::Action::Village, a, a)?;
    if managed {
        city.season_action()?;
    }
    let severe = seed == 91;
    for _ in 0..3 {
        if severe {
            city.crisis_action(crises::Action::Severity)?;
            city.crisis_action(crises::Action::Frequency)?;
        }
        if managed {
            city.crisis_action(crises::Action::Auto)?;
        }
        city.crisis_action(crises::Action::Next)?;
    }
    let mut low = city.world.finance.cash;
    let mut missed = 0u64;
    let mut hardship_days = 0;
    for year in 1..=years {
        for day in 1..=seasons::YEAR {
            for _ in 0..DAY {
                city.step();
                let w = &city.world;
                assert!(!w.finance.unlimited);
                low = low.min(w.finance.cash);
                if w.ticks.is_multiple_of(MEAL_INTERVAL) {
                    missed += u64::from(w.economy.relief.missed);
                }
            }
            if city.world.finance.hardship > 0 {
                hardship_days += 1;
            }
            if day.is_multiple_of(90) {
                assert!(city.valid_finance() && city.world.economy.conserved());
                let save = city.encode()?;
                let mut restored = City::new(seed, city.capacity);
                restored
                    .restore(&save)
                    .map_err(|e| format!("{} day {} managed {}: {e}", seed, city.day(), managed))?;
                assert!(city.world == restored.world);
                let mut control = city.clone();
                for _ in 0..DAY {
                    control.step();
                    restored.step();
                }
                assert!(
                    control.world == restored.world,
                    "Seed {seed} day {} replay diverged",
                    city.day()
                );
            }
        }
        let w = &city.world;
        let f = &w.finance;
        let households: i64 = f.households.values().map(|h| h.cash).sum();
        println!(
            "{}",
            json!({
            "seed":seed,"managed":managed,"severe_and_frequent":severe,"year":year,
            "people":city.total.people,"cash":f.cash,"low":low,"household_cash":households,
            "hardship_days":hardship_days,"arrears":f.arrears,"missed":missed,
            "weather":w.seasons,"hazards":w.crises,"unlimited":f.unlimited,
            "quarterly_replays":year*4,"in_transit":w.neighbors.freight,
            "neighbors":([false,true]).map(|east| {
                let t=city.settlement(east);
                json!({"population":city.reaches()[usize::from(east)].population,"homes":t.families.len(),
                "farms":t.farms,"smithies":t.smithies,"births":t.births,"shortage_weeks":t.shortage_weeks,
                "grain":t.grain,"tools":t.tools,"trade_lots":t.traded})
            })
            })
        );
    }
    Ok(())
}
fn main() -> Result<(), String> {
    let years = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "3".into())
        .parse::<u64>()
        .map_err(|e| e.to_string())?;
    if !(1..=100).contains(&years) {
        return Err("Use 1 to 100 live years".to_string());
    }
    for seed in [46, 91] {
        for managed in [false, true] {
            trial(seed, managed, years)?;
        }
    }
    Ok(())
}
