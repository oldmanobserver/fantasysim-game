use super::*;
use std::time::Instant;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("crowns-test-{}", getrandom::u64().unwrap()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "Release-mode GPU and six-city checkpoint benchmark"]
fn six_metros() -> Result<(), Box<dyn std::error::Error>> {
    metro_benchmark(false, (1920, 1080))
}
#[test]
#[ignore = "Six cities with regional markets and crew hiring"]
fn market_six() -> Result<(), Box<dyn std::error::Error>> {
    metro_benchmark(true, (1920, 1080))
}
#[test]
#[ignore = "1440p GPU and six-city market checkpoint benchmark"]
fn market_qhd() -> Result<(), Box<dyn std::error::Error>> {
    metro_benchmark(true, (2560, 1440))
}
#[test]
#[ignore = "4K GPU and six-city market checkpoint benchmark"]
fn market_uhd() -> Result<(), Box<dyn std::error::Error>> {
    metro_benchmark(true, (3840, 2160))
}
fn metro_benchmark(
    markets: bool,
    (width, height): (u32, u32),
) -> Result<(), Box<dyn std::error::Error>> {
    let dir = Scratch::new();
    let terrain: Terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let color = gpu.texture(width, height, false);
    let depth = gpu.texture(width, height, true);
    let mut city = metro(19)?;
    if markets {
        city.finance_action(finance::Action::Markets)?;
        city.finance_action(finance::Action::Hiring)?;
    }
    for _ in 0..1440 {
        city.step();
    }
    println!(
        "people={} cash={} market={} plots={}",
        city.total.people,
        city.world.finance.cash,
        Realm::available(&city),
        city.world.plots.len()
    );
    assert!(city.total.people >= 10000 && !city.world.finance.unlimited);
    // Seed identical spare inventories so dispatch is independent of daily workshop timing.
    city.world.economy.spares = 100;
    let mut g = Meadow::from_city(city.clone());
    g.menu.root = dir.0.clone();
    g.menu.seed = 46;
    g.menu.playing = true;
    g.enter(Closed);
    for count in [1, 6] {
        if count == 6 {
            let mut w = Realm::create(17);
            for _ in 0..6 {
                w.add(city.clone(), None)?;
            }
            for i in 0..6 {
                let k = Key {
                    from: i + 1,
                    to: (i + 1) % 6 + 1,
                    cargo: Cargo::Tools,
                };
                w.book.active = i as usize;
                w.book.adjust(k, 0, 10)?;
                w.book.active = (i as usize + 1) % 6;
                w.book.adjust(k, 0, 10)?;
            }
            let (w, c) = w.activate(0)?;
            g.install(c, false);
            g.realm = Some(Box::new(w));
        }
        g.camera = home();
        g.camera.target = point(tile(44, 42).unwrap());
        g.camera.radius = 21.;
        g.zoom = 21.;
        g.refresh();
        g.act(Button::Tool(Inspect));
        let mut draw = |g: &mut Meadow| {
            g.render(&mut gpu, width, height);
            gpu.draw(&color, &depth, &g.surface_camera(), 8., g.time());
            gpu.device.poll(wgpu::Maintain::Wait);
        };
        draw(&mut g);
        for speed in [0, 1, 12] {
            g.paused = speed == 0;
            g.speed = speed.max(1);
            g.clock = 0.;
            let before = g.city.world.ticks;
            let mut frames = vec![];
            let mut updates = vec![];
            for _ in 0..24 {
                let now = Instant::now();
                g.tick(0.25);
                updates.push(now.elapsed().as_micros());
                draw(&mut g);
                frames.push(now.elapsed().as_micros());
            }
            assert_eq!(g.city.world.ticks - before, 6 * u64::from(speed));
            frames.sort_unstable();
            updates.sort_unstable();
            println!("cities={count} speed={speed} update_us p50={} p95={} max={} frame_us p50={} p95={} max={}",updates[11],updates[22],updates[23],frames[11],frames[22],frames[23]);
        }
    }
    let w = g.registry().unwrap();
    assert_eq!(w.book.lines.iter().filter(|l| l.load.is_some()).count(), 6);
    assert!((0..6).all(|i| w.town(&g.city, i).world.ticks == 1440 + 78));
    for _ in 0..3 {
        let now = Instant::now();
        g.save_realm()?;
        println!("save_ms={}", now.elapsed().as_millis());
    }
    for i in 1..=6 {
        let now = Instant::now();
        g.realm_change(Visit(i % 6))?;
        println!("switch_ms={}", now.elapsed().as_millis());
    }
    let now = Instant::now();
    let world = Realm::load(&dir.0, &city, false)?.unwrap();
    println!(
        "reload_ms={} bytes={}",
        now.elapsed().as_millis(),
        fs::metadata(dir.0.join("realms-a.sav"))?.len()
    );
    assert_eq!(world.book.tick, 78);
    assert_eq!(world.book.lines.len(), 6);
    assert!(world.book.lines.iter().all(|l| l
        .load
        .as_ref()
        .is_some_and(|x| x.qty == 10 && x.elapsed == 77)));
    // Compare with a fresh replay watched from the opposite end of the ring.
    let mut reference = Realm::create(18);
    for _ in 0..6 {
        reference.add(city.clone(), None)?;
    }
    for line in &world.book.lines {
        let k = line.key;
        reference.book.active = k.from as usize - 1;
        reference.book.adjust(k, 0, 10)?;
        reference.book.active = k.to as usize - 1;
        reference.book.adjust(k, 0, 10)?;
    }
    let (mut reference, mut live) = reference.activate(3)?;
    for _ in 0..78 {
        reference.step(&mut live);
    }
    for i in 0..6 {
        assert!(reference.town(&live, i).world == world.town(&city, i).world);
    }
    for i in 0..6 {
        assert!(world.town(&city, i).world == g.registry().unwrap().town(&g.city, i).world);
    }
    Ok(())
}

#[track_caller]
fn press(g: &mut Meadow, action: Action) {
    g.home_draw();
    assert!(
        g.menu.buttons.iter().any(|(_, a)| *a == action),
        "Expected a visible menu control"
    );
    g.choose_home(action);
    g.poll_save(true);
    assert!(g.menu.note.is_empty(), "{}", g.menu.note);
}

fn atlas(g: &mut Meadow) {
    g.open_menu();
    if !g.menu.playing {
        press(g, Go(NewGame));
        press(g, Pick);
    }
    press(g, RealmOp(Open));
}

fn play(g: &mut Meadow, ticks: u64) {
    g.paused = false;
    g.speed = 1;
    let before = g.registry().unwrap().book.tick;
    for _ in 0..ticks {
        g.tick(1.);
    }
    assert_eq!(g.registry().unwrap().book.tick, before + ticks);
}

#[test]
fn commerce_journey() -> Result<(), String> {
    let dir = Scratch::new();
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.menu.root = dir.0.clone();
    g.title_scene();
    let a = tile(44, 46).unwrap();
    let end = tile(123, 46).unwrap();
    g.city.edit(a, end, Road);
    g.city.edit(end, g.city.east_exit(), Road);
    g.city.trade_action(a, TradeAction::Gate)?;
    for i in 0..2 {
        g.city.save_verified(&slot_path(&dir.0, i))?;
    }
    for i in 0..2 {
        atlas(&mut g);
        press(&mut g, RealmOp(Link(i)));
        press(&mut g, Accept);
    }
    let key = Key {
        from: 1,
        to: 2,
        cargo: Cargo::Grain,
    };
    let line = |g: &Meadow| g.registry().unwrap().book.line(key);
    atlas(&mut g);
    press(&mut g, RealmOp(GovernmentPage));
    press(&mut g, RealmOp(Elections));
    let b = &g.realm.as_ref().unwrap().book;
    assert!(b.members[b.active].government.enabled);
    press(&mut g, RealmOp(Cabinet));
    assert!(g.menu.cabinet_open);
    press(&mut g, Back);
    assert!(!g.menu.cabinet_open && g.menu.government_open);
    press(&mut g, RealmOp(Elections));
    press(&mut g, Back);
    press(&mut g, RealmOp(Prosperity));
    press(&mut g, RealmOp(Crises));
    assert!(g.city.cycle().unwrap().dynamic());
    press(&mut g, RealmOp(EventMode));
    assert!(!g.city.cycle().unwrap().dynamic());
    press(&mut g, RealmOp(EventMode));
    press(&mut g, RealmOp(Mutual));
    assert!(g.city.cycle().unwrap().aid);
    press(&mut g, RealmOp(Crises));
    press(&mut g, Back);
    assert!(g.city.cycle().is_none());
    g.city.finance_action(finance::Action::Markets)?;
    for mode in [Supply::Guard, Supply::Delegate, Supply::Manual] {
        press(&mut g, RealmOp(SupplyMode(mode)));
        let w = g.registry().unwrap();
        assert_eq!(w.book.members[w.book.active].supply, mode);
    }
    press(&mut g, RealmOp(Trade(key)));
    let mut route = key;
    for cargo in [
        Cargo::Tools,
        Cargo::Stone,
        Cargo::Ore,
        Cargo::Resin,
        Cargo::Coats,
        Cargo::Wares,
        Cargo::Grain,
    ] {
        route.cargo = cargo;
        press(&mut g, RealmOp(Trade(route)));
    }
    press(&mut g, RealmOp(Markets));
    assert!(g.city.world.finance.market.is_some());
    press(&mut g, RealmOp(Markets));
    press(&mut g, RealmOp(Revise(5, 0)));
    assert!(line(&g).adaptive[1]);
    press(&mut g, RealmOp(Revise(5, 0)));
    press(&mut g, RealmOp(Revise(0, 10)));
    press(&mut g, Back);
    press(&mut g, Back);
    press(&mut g, Resume);
    play(&mut g, 1);
    assert_eq!(line(&g).status, "Seller must set export cap");
    atlas(&mut g);
    press(&mut g, RealmOp(Visit(0)));
    atlas(&mut g);
    press(&mut g, RealmOp(Trade(key)));
    assert_eq!(line(&g).order[0], 10);
    press(&mut g, RealmOp(Revise(0, 10)));
    press(&mut g, Back);
    press(&mut g, Back);
    press(&mut g, Resume);
    play(&mut g, 1);
    let shipment = line(&g).load.ok_or_else(|| line(&g).status)?;
    assert_eq!((shipment.qty, shipment.cost), (10, 30));
    atlas(&mut g);
    press(&mut g, RealmOp(Trade(key)));
    press(&mut g, RealmOp(Revise(0, -10)));
    press(&mut g, RealmOp(TrackRealm(key)));
    assert!(g.watching == Some(key));
    play(&mut g, 50);
    g.city.trade_action(a, TradeAction::Border)?;
    play(&mut g, 10);
    assert_eq!(line(&g).load.unwrap().elapsed, 50);
    g.city.trade_action(a, TradeAction::Border)?;
    play(&mut g, 490);
    atlas(&mut g);
    press(&mut g, RealmOp(Visit(1)));
    atlas(&mut g);
    press(&mut g, RealmOp(Trade(key)));
    assert_eq!(line(&g).offer[0], 0);
    assert_eq!(line(&g).check_terms(), Err("Seller must set export cap"));
    press(&mut g, RealmOp(TrackRealm(key)));
    assert!(g.watching == Some(key));
    play(&mut g, 181);
    assert_eq!(line(&g).status, "Paid 30 for 10");
    assert_eq!(g.city.world.economy.realm_in, 10);
    assert!(g.watching.is_none());
    g.save_realm()?;
    let r = Realm::load(&dir.0, &g.city, false)?.unwrap();
    assert_eq!(r.town(&g.city, 0).world.economy.realm_out, 10);
    assert_eq!(
        r.book
            .events
            .iter()
            .filter(|e| e.detail.contains("Paid"))
            .count(),
        1
    );
    Ok(())
}

#[test]
fn stale_switch_keeps_playable_town() -> Result<(), String> {
    let dir = Scratch::new();
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.menu.root = dir.0.clone();
    g.title_scene();
    g.realm_change(NewMap)?;
    g.realm_change(NewMap)?;
    let mut other = Realm::load(&dir.0, &g.city, false)?.unwrap();
    other.save(&dir.0, &g.city)?;
    play(&mut g, 3);
    let before = g.city.encode()?;
    assert!(g.realm_change(Visit(0)).is_err());
    let w = g.registry().unwrap();
    assert_eq!(w.book.active, 1);
    assert_eq!(w.book.members[0].away.ticks, 3);
    assert_eq!(g.city.encode()?, before);
    play(&mut g, 1);
    Ok(())
}

#[test]
fn frontier_menu() -> Result<(), String> {
    let dir = Scratch::new();
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.menu.root = dir.0.clone();
    g.frontier_example();
    g.city.save_verified(&dir.0)?;
    atlas(&mut g);
    press(&mut g, RealmOp(Link(0)));
    press(&mut g, Accept);
    atlas(&mut g);
    press(&mut g, RealmOp(Frontiers));
    press(&mut g, RealmOp(Migration));
    press(&mut g, RealmOp(Opportunity));
    press(&mut g, RealmOp(AutoHomes));
    for op in [
        Planning, GrowTown, Dividend, Specialize, Crews, Markets, Frontiers,
    ] {
        press(&mut g, RealmOp(op));
    }
    let plan = &g.realm.as_ref().unwrap().book.members[0].frontier.plan;
    assert!(g.city.world.enterprises.hiring);
    assert!(g.city.world.finance.market.is_some());
    assert!(plan.growth && plan.dividend && plan.specialty.name() == "Agriculture");
    for op in [
        Policy::Find,
        Policy::Survey,
        Policy::Claim,
        Policy::Outpost,
        Policy::Charter,
        Policy::Grant,
        Policy::Expand,
        Policy::Delegate,
        Policy::Freedom,
    ] {
        press(&mut g, RealmOp(Land(op)));
        if matches!(op, Policy::Survey | Policy::Charter) {
            press(&mut g, RealmOp(Look));
            play(&mut g, 240);
            atlas(&mut g);
            press(&mut g, RealmOp(Frontiers));
        }
    }
    press(&mut g, Back);
    assert!(g
        .city
        .world
        .finance
        .councils
        .first()
        .unwrap()
        .independent
        .is_none());
    press(&mut g, RealmOp(Land(Policy::Freedom)));
    press(&mut g, Accept);
    assert!(g
        .city
        .world
        .finance
        .councils
        .first()
        .unwrap()
        .independent
        .is_some());
    press(&mut g, RealmOp(Land(Policy::Pact)));
    assert!(g.city.world.finance.councils[0].pact);
    g.save_realm()?;
    Ok(())
}
#[test]
#[ignore = "Real visit cameras, busy buildings, sport and horse transport"]
fn busy_visits() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Scratch::new();
    let terrain: Terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let color = gpu.texture(1920, 1080, false);
    let depth = gpu.texture(1920, 1080, true);
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    for (visit, label) in [
        (2, "storehouse"),
        (5, "coach"),
        (7, "festival"),
        (8, "stadium"),
        (9, "homes"),
        (12, "neighbors"),
    ] {
        g.visit_check(&mut gpu, &dir.0, visit)?;
        if visit == 7 {
            assert!(g.city.founders_day());
            assert!(g
                .city
                .venue_ids()
                .into_iter()
                .any(|id| g.city.venue_attendance(id) > 0));
        }
        let mut reference = g.city.clone();
        g.paused = false;
        g.clock = 0.;
        g.speed = 4;
        let mut samples = vec![];
        for _ in 0..24 {
            let start = Instant::now();
            g.tick(0.25);
            g.render(&mut gpu, 1920, 1080);
            gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
            gpu.device.poll(wgpu::Maintain::Wait);
            samples.push(start.elapsed().as_micros());
            reference.step();
        }
        assert!(reference.encode()? == g.city.encode()?, "{label} diverged");
        samples.sort_unstable();
        println!(
            "VISIT {label} people={} p95_us={}",
            g.city.total.people, samples[22]
        );
    }
    Ok(())
}
