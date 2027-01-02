//! Real popup hit regions and destination states, independent of notification timing.
use super::*;

fn exercise(mut capture: impl FnMut(&mut Meadow, &str)) {
    for name in [
        "hearing", "petition", "food", "housing", "crowding", "debt", "defense", "sports",
    ] {
        let mut g = tests::town();
        match name {
            "crowding" => g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24]).unwrap()),
            "sports" => g.capture("vale_skyball"),
            "food" => {
                g.capture_lantern("lantern_food");
                g.act(Button::Lantern(lantern::Command::Toggle));
            }
            "housing" => {
                let home = g.city.world.economy.residents.values().next().unwrap().home;
                assert!(g.city.edit(home, home, Erase) > 0);
            }
            "debt" => {
                g.city.world.finance.unlimited = false;
                g.city.world.finance.arrears = 150;
            }
            "defense" => {
                let road = tile(48, 48).unwrap();
                let mut c = City::new(46, [36, 12, 16, 30, 24]);
                c.edit(road, road + 9, Road);
                c.place_estate(road - 2 * SIDE, CastleKind::Keep).unwrap();
                c.edit(road + 4 + SIDE, road + 9 + SIDE, Homes);
                for _ in 0..385 {
                    c.step();
                }
                c.defense_action(road, DefenseAction::Rally).unwrap();
                c.defense_action(road + 9, DefenseAction::Shelter).unwrap();
                c.defense_action(0, DefenseAction::Threats).unwrap();
                c.defense_action(0, DefenseAction::Start).unwrap();
                g = Meadow::from_city(c);
            }
            "petition" => g.capture("vale_alerts"),
            _ => {}
        }
        g.selected = None;
        g.tray = 0;
        g.follow = None;
        g.alerts = Board::default();
        panel::draw(&mut g);
        let (index, key) = g
            .alerts
            .visible()
            .enumerate()
            .find_map(|(n, c)| {
                let hit = matches!(
                    (name, c.key),
                    ("hearing", Key::Hearing(_))
                        | ("petition", Key::Petition(5, _, false))
                        | ("food", Key::Food)
                        | ("housing", Key::Waiting)
                        | ("crowding", Key::Crowding)
                        | ("debt", Key::Debt)
                        | ("defense", Key::Attack)
                        | ("sports", Key::Fixture(..))
                );
                hit.then_some((n, c.key))
            })
            .unwrap_or_else(|| panic!("Missing {name}"));
        g.act(Alert(Page(index / 4)));
        panel::draw(&mut g);
        if name == "petition" {
            capture(&mut g, "board");
        }
        let ([x, y, w, h], button) = g
            .buttons
            .iter()
            .copied()
            .find(|(_, b)| *b == Alert(Review(key)))
            .unwrap_or_else(|| panic!("No button for {name}"));
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(button), "Blocked {name}");
        let before = (g.city.day(), g.city.world.finance.cash, g.paused);
        g.act(button);
        panel::draw(&mut g);
        assert_eq!(before, (g.city.day(), g.city.world.finance.cash, g.paused));
        match key {
            Key::Hearing(_) => assert_eq!(g.tray, 15),
            Key::Petition(..) => {
                assert_eq!((g.tray, g.goals), (8, 0));
                assert_eq!(g.city.world.ambitions.selected(), Some(5));
            }
            Key::Crowding => assert!(g
                .selected
                .is_some_and(|h| g.city.family(h).0 > g.city.household_room(h))),
            Key::Waiting => assert!(g.buttons.iter().any(|(_, b)| *b == Button::Tool(Homes))),
            Key::Debt => assert_eq!(g.tray, 6),
            Key::Attack => assert!(g.breach.tab == Some(breach::Tab::Defense)),
            Key::Food => assert!(g.lantern.tab == Some(lantern::Tab::Food)),
            Key::Construction(id) => assert_eq!(g.selected, Some(id)),
            Key::Fixture(id, _) => assert_eq!(g.venue_focus, Some(id)),
        }
        capture(&mut g, name);
        if name == "petition" {
            g.act(Button::Goal(ambitions::Action::Accept));
            panel::draw(&mut g);
            capture(&mut g, "progress");
        }
    }
}

#[test]
fn all_alert_destinations() {
    exercise(|_, _| {});
}

#[test]
#[ignore = "native GPU visual review"]
fn capture_alert_destinations() -> Result<(), Box<dyn std::error::Error>> {
    let terrain = observer_content::read_terrain(
        &include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
        ))[..],
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/alert-review");
    std::fs::create_dir_all(&out)?;
    let color = gpu.texture(1280, 720, false);
    let depth = gpu.texture(1280, 720, true);
    let mut capture = |g: &mut Meadow, name: &str| {
        g.refresh();
        g.render(&mut gpu, 1280, 720);
        gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
        gpu.save_frame(&color, &out, name).unwrap();
    };
    exercise(&mut capture);
    for i in 0..26 {
        let mut g = tests::town();
        g.show_test_advice(i);
        capture(&mut g, &format!("advisor-{i:02}"));
    }
    Ok(())
}

#[test]
fn scholars_history_distinguishes_completion_from_automatic_closure() {
    for accept in [true, false] {
        let mut g = tests::town();
        g.capture("vale_alerts");
        panel::draw(&mut g);
        let key = g
            .alerts
            .visible()
            .find(|c| matches!(c.key, Key::Petition(5, _, false)))
            .unwrap()
            .key;
        g.act(Alert(Review(key)));
        if accept {
            g.act(Button::Goal(ambitions::Action::Accept));
            panel::draw(&mut g);
        }
        g.city.ambition(ambitions::Action::Study).unwrap();
        for _ in 0..3 {
            g.city.ambition(ambitions::Action::Fund).unwrap();
        }
        g.city.project(3, None);
        panel::draw(&mut g);
        let status = if accept {
            "Completed"
        } else {
            "Closed automatically"
        };
        assert!(g
            .alerts
            .log
            .iter()
            .any(|(k, _, text)| matches!(k, Key::Petition(5, ..)) && text.starts_with(status)));
    }
}
