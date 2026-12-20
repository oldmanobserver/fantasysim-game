//! Run the reproducible F1 campaign using the same simulation as the game.
fn main() -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(&observer_sim::meadow::campaign::ordinary_campaign()?.1)
            .map_err(|e| e.to_string())?
    );
    Ok(())
}
