#![forbid(unsafe_code)]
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
    Ok(())
}
