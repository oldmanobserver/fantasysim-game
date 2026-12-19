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
