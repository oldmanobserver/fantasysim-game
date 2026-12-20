//! Paid expansion and civilization replay across several starting seeds.
fn main() -> Result<(), String> {
    for seed in [46, 7, 23, 91] {
        let (_, report) = observer_sim::meadow::campaign::campaign_for_seed(seed)?;
        println!("seed {seed} {report}");
    }
    Ok(())
}
