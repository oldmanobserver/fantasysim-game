//! One full street year from a regular treasury. No historical jumps.
use observer_sim::meadow::*;
fn main() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    let mut missed = 0_u64;
    let mut low = c.world.finance.cash;
    for _ in 0..360 * 720 {
        c.step();
        let w = &c.world;
        assert!(!w.finance.unlimited);
        low = low.min(w.finance.cash);
        if w.ticks.is_multiple_of(MEAL_INTERVAL) {
            missed += u64::from(w.economy.relief.missed);
        }
        if w.ticks.is_multiple_of(30 * 720) {
            let data = c.encode()?;
            let mut loaded = City::new(46, c.capacity);
            loaded.restore(&data)?;
            assert!(c.world == loaded.world);
        }
    }
    assert!(c.world.economy.conserved());
    println!("Cash floor {low}, missed portions {missed}");
    for line in c
        .population_lines(None)
        .into_iter()
        .chain(c.family_lines(None))
        .chain(c.justice_lines(None))
    {
        println!("{line}");
    }
    Ok(())
}
