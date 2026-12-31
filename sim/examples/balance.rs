//! Run with cargo run --locked --release -p observer-sim --example balance.
//! Hold the street snapshot after day 15 to compare projected fiscal policies.
use observer_sim::meadow::{services::Kind, Use::*, *};
fn main() -> Result<(), String> {
    for (name, tax) in [
        ("starter", 10),
        ("capital", 10),
        ("capital", 15),
        ("capital", 20),
        ("capital", 25),
        ("capital", 30),
    ] {
        let mut c = City::new(46, [36, 12, 16, 250, 100]);
        if name == "starter" {
            let a = tile(44, 46).unwrap();
            c.author(creator::Action::Village, a, a)?;
        } else {
            let at = |x, z| tile(x + 37, z + 34).unwrap();
            c.edit(at(5, 12), at(60, 12), Road);
            c.edit(at(5, 13), at(54, 15), Homes);
            c.edit(at(6, 8), at(9, 11), Farms);
            c.edit(at(10, 10), at(11, 11), Commerce);
            c.edit(at(12, 10), at(13, 11), Industry);
            c.edit(at(44, 8), at(53, 11), Farms);
            c.edit(at(54, 10), at(59, 11), Commerce);
            c.edit(at(16, 11), at(16, 11), Clinic);
            c.edit(at(20, 11), at(20, 11), School);
            for (x, k) in [
                (25, Kind::Academy),
                (30, Kind::Guild),
                (35, Kind::Temple),
                (40, Kind::Library),
            ] {
                c.place_service(at(x, 12 - i32::from(k.size())), k)?;
            }
        }
        for _ in 0..(tax - 10) / 5 {
            c.finance_action(finance::Action::TaxUp)?;
        }
        if name == "capital" {
            c.finance_action(finance::Action::FundingDown)?;
        }
        for day in [2, 8, 15, 120, 150, 365, 3650, 9125] {
            if day <= 15 {
                while c.day() < day {
                    c.step();
                }
            } else {
                c.project(day - c.day(), None);
            }
            let f = &c.world.finance;
            assert!(!f.unlimited && c.valid_finance() && c.world.economy.conserved());
            if day == 9125 {
                if tax <= 20 {
                    assert_eq!((f.hardship, f.arrears), (0, 0));
                } else {
                    // High levies can exhaust city funds before households run short.
                    assert!(f.arrears > 0 && f.cash == 0);
                }
            }
            println!("{name} tax{tax} d{day} pop{} homes{} posts{:?} cash{} due{} net{} in{} out{} poor{} lastLiveShort{} lastLiveJoy{:?} {}",c.total.people,c.total.households,c.total.staffed,f.cash,f.arrears,f.net,f.revenue,f.spending,f.hardship,c.world.economy.relief.missed,c.household_happiness(),c.age_lines()[0]);
        }
    }
    Ok(())
}
