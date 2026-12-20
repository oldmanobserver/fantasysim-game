#![forbid(unsafe_code)]
mod scale;
mod storage;
fn main() -> Result<(), String> {
    let f = std::env::args_os()
        .nth(1)
        .ok_or("expected terrain.json path")?;
    let t = observer_content::load(f.as_ref())?;
    println!(
        "X04 permission probes passed = {}",
        observer_sim::site::verify()?
    );
    println!("seed={} {:?}", t.seed, observer_sim::replay()?);
    if let Some(out) = std::env::args_os().nth(2) {
        validate(std::path::Path::new(&out), &t).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn validate(
    out: &std::path::Path,
    t: &observer_content::Terrain,
) -> Result<(), Box<dyn std::error::Error>> {
    let dir = out.join("storage-trial");
    std::fs::create_dir(&dir)?;
    std::fs::write(
        out.join("vale-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::verify(t.seed, t.service_capacity)?)?,
    )?;
    std::fs::write(
        out.join("working-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::working_check(
            t.seed,
            t.service_capacity,
        )?)?,
    )?;
    std::fs::write(
        out.join("heights-check.json"),
        serde_json::to_vec_pretty(&observer_sim::heights::verify()?)?,
    )?;
    std::fs::write(
        out.join("layers-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::verify_layers(
            t.seed,
            t.service_capacity,
        )?)?,
    )?;
    std::fs::write(
        out.join("lantern-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::lantern_check()?)?,
    )?;
    std::fs::write(
        out.join("breach-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::breach_check()?)?,
    )?;
    std::fs::write(
        out.join("generations-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::generations_check(
            t.seed,
            t.service_capacity,
        )?)?,
    )?;
    std::fs::write(
        out.join("creator-check.json"),
        serde_json::to_vec_pretty(
            &serde_json::json!({"session":observer_sim::meadow::creator::session_check(t.seed,t.service_capacity)?,"ferry":observer_sim::meadow::creator::creator_check()?,"exchange":observer_sim::meadow::exchange::exchange_check()?}),
        )?,
    )?;
    std::fs::write(
        out.join("finance-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::finance::finance_check()?)?,
    )?;
    std::fs::write(
        out.join("services-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::services::services_check()?)?,
    )?;
    std::fs::write(
        out.join("ambitions-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::ambitions::ambitions_check()?)?,
    )?;
    std::fs::write(
        out.join("society-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::society::society_check()?)?,
    )?;
    std::fs::write(
        out.join("banking-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::banking::banking_check()?)?,
    )?;
    std::fs::write(
        out.join("campaign-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::campaign::ordinary_campaign()?.1)?,
    )?;
    std::fs::write(
        out.join("legacy-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::legacy::legacy_check()?)?,
    )?;
    std::fs::write(
        out.join("journals-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::journals::journals_check()?)?,
    )?;
    std::fs::write(
        out.join("diplomacy-check.json"),
        serde_json::to_vec_pretty(&observer_sim::meadow::diplomacy::diplomacy_check()?)?,
    )?;
    visitor_trial(out, t)?;
    let founding = observer_sim::founding::verify(t.seed, &t.founding, &dir)?;
    std::fs::write(
        out.join("development.json"),
        serde_json::to_vec_pretty(&observer_sim::founding::growth_verify(t.seed, &t.founding)?)?,
    )?;
    let city = observer_sim::founding::city_verify(t.seed, &t.founding, &dir.join("city"))?;
    std::fs::write(out.join("city.json"), serde_json::to_vec_pretty(&city)?)?;
    std::fs::write(
        out.join("founding.json"),
        serde_json::to_vec_pretty(&founding)?,
    )?;
    let storage = storage::probe(&dir, t.seed, t.validation.history_mib)?;
    std::fs::write(
        out.join("storage.json"),
        serde_json::to_vec_pretty(&storage)?,
    )?;
    std::fs::remove_dir_all(dir)?;
    let scale = scale::probe(t)?;
    std::fs::write(
        out.join("simulation.json"),
        serde_json::to_vec_pretty(&scale)?,
    )?;
    Ok(())
}

/// Ship review artifacts from the same APIs used by the desktop creator.
fn visitor_trial(
    out: &std::path::Path,
    t: &observer_content::Terrain,
) -> Result<(), Box<dyn std::error::Error>> {
    use observer_sim::meadow::{book::Export, creator::Action, tile, City, Decision};
    let mut source = City::from_terrain(t);
    let at = tile(38, 48).ok_or("Invalid ferry trial")?;
    for _ in 0..3 {
        source.decide(Decision::Era);
    }
    source.author(Action::Ferry, at, at)?;
    for _ in 0..40 {
        source.step();
    }
    source.author(Action::Start, at, at)?;
    source.project(89, None);
    let bytes = source.package()?;
    let mut guest = City::from_terrain(t);
    guest.import_package(&bytes)?;
    guest.project(1, None);
    if guest.world.creator.award != Some(guest.day()) || source.package()? != bytes {
        return Err("Guest trial diverged".into());
    }
    guest.decide(Decision::Library);
    guest.project(365 * 40, None);
    guest.decide(Decision::Memorial);
    let mut export = Export::new(&guest, u64::MAX);
    while !export.step() {}
    std::fs::write(out.join("Ferry-Day89.foworld"), bytes)?;
    std::fs::write(out.join("Chronicle.html"), export.finish()?)?;
    Ok(())
}
