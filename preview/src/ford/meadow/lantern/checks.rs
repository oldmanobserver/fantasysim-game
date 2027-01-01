use super::*;
#[test]
#[ignore = "native GPU visual review"]
fn capture_lantern_pages() -> Result<(), Box<dyn std::error::Error>> {
    let terrain = observer_content::read_terrain(
        &include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
        ))[..],
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/lantern-review");
    std::fs::create_dir_all(&out)?;
    for width in [1280, 1920, 3840] {
        let height = width * 9 / 16;
        let color = gpu.texture(width, height, false);
        let depth = gpu.texture(width, height, true);
        let mut capture = |g: &mut Meadow, name: &str| {
            g.refresh();
            g.render(&mut gpu, width, height);
            gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
            gpu.save_frame(&color, &out, &format!("{name}-{width}"))
                .unwrap();
        };

        let mut g = Meadow::from_city(lantern_town()?);
        for name in [
            "lantern_day",
            "lantern_trade",
            "lantern_utilities",
            "lantern_food",
        ] {
            g.capture_lantern(name);
            capture(&mut g, name);
        }
        g.act(Lantern(ReliefOrder(FoodPolicy::Emergency)));
        capture(&mut g, "review");
        g.act(Lantern(FindHome));
        capture(&mut g, "inspect");
        g.city.found_region(province::Extent::Village);
        g.act(Lantern(Page(Tab::Trade)));
        capture(&mut g, "regional");
    }
    Ok(())
}
#[test]
fn navigate_and_cancel_without_changes() -> Result<(), String> {
    let mut g = Meadow::from_city(lantern_town()?);
    g.act(Lantern(Toggle));
    panel::draw(&mut g);
    for _ in 0..4 {
        assert!(g.ledger_key(KeyCode::Tab, None));
    }
    assert!(g.ledger_key(KeyCode::Enter, None));
    assert!(g.lantern.tab == Some(Tab::Food));
    g.act(Lantern(ReliefOrder(FoodPolicy::Emergency)));
    assert!(g.ledger_key(KeyCode::Escape, None));
    assert!(g.lantern.pending.is_none());
    assert_eq!(g.city.world.economy.relief.policy, FoodPolicy::Local);
    Ok(())
}
