use super::*;
fn street() -> Meadow {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_faces");
    g.access.immersive = false;
    g.tool = Inspect;
    g.size = (1280, 720);
    g.cursor = (640., 360.);
    view::world_people(&mut g);
    g
}
#[test]
fn eye_camera_stays_at_scaled_head_and_hides_only_subject() {
    let mut g = street();
    let id = g.pick_walker().unwrap();
    g.select_walker(id);
    g.switch_view();
    g.act(Button::Eyes);
    assert!(g.first_person());
    // Switching cameras changes the frustum. Compare the same eye position
    // with and without subject hiding, including the exact pickable identities.
    g.observation.chase.as_mut().unwrap().first = false;
    let full = view::world_people(&mut g);
    let identities = |g: &Meadow| {
        g.observation
            .walkers
            .borrow()
            .iter()
            .map(|w| w.id)
            .collect::<Vec<_>>()
    };
    let visible = identities(&g);
    assert!(visible.contains(&id));
    g.observation.chase.as_mut().unwrap().first = true;
    let hidden = view::world_people(&mut g);
    assert!(hidden.0.len() < full.0.len() && !hidden.0.is_empty());
    assert_eq!(identities(&g), visible);
    for (x, y) in [(0., 0.), (110., 180.), (-320., -240.)] {
        g.turn_chase(x, y);
        g.position_chase();
        let cam = g.surface_camera();
        let (s, c) = cam.yaw.sin_cos();
        let (h, v) = cam.pitch.sin_cos();
        let eye = cam.target + V::new(s * v, h, c * v) * cam.radius;
        let walkers = g.observation.walkers.borrow();
        let w = walkers.iter().find(|w| w.id == id).unwrap();
        assert!(eye.distance(w.feet + V::Y * w.eyes) < 0.0001);
    }
    g.recenter_chase();
    g.position_chase();
    assert_eq!(g.camera.pitch, 0.);
    g.finish_observing(true);
    assert!(!g.first_person());
}
#[test]
fn chase_shortens_before_a_tree() {
    let mut g = street();
    let id = g.pick_walker().unwrap();
    let cell = tile(50, 48).unwrap();
    g.city.world.strata.trees.insert(cell);
    let mut feet = point(cell) + V::Z * 1.6;
    feet.y += g.relief.rise(feet);
    *g.observation.walkers.get_mut() = vec![Walker {
        id,
        feet,
        layer: 0,
        eyes: 0.5,
        facing: V::Z,
    }];
    g.select_walker(id);
    g.switch_view();
    assert!(g.camera.radius < 1.4);
    assert!(g.camera.radius >= 0.24);
}
#[test]
fn chase_uses_displayed_pose_and_independent_orbit() {
    let mut g = street();
    let id = g.pick_walker().unwrap();
    g.select_walker(id);
    g.act(Button::Observe);
    assert!(g.close_view());
    let w = *g
        .observation
        .walkers
        .borrow()
        .iter()
        .find(|w| w.id == id)
        .unwrap();
    assert!(g.camera.target.distance(w.feet + V::Y * w.eyes * 0.85) < 0.001);
    let yaw = g.camera.yaw;
    g.orbit = true;
    g.drag_view(50., 0.);
    g.zoom_by(2.);
    g.position_chase();
    assert!(g.camera.radius < 2.15 && (g.camera.yaw - yaw).abs() > 0.01);
    g.switch_view();
    assert!(g.first_person());
    g.switch_view();
    assert!(!g.close_view() && g.observing());
}
#[test]
fn double_click_tracks_and_restores_while_paused() {
    let mut g = street();
    g.paused = true;
    let before = g.camera;
    let ticks = g.city.world.ticks;
    g.left_button(true);
    let id = g.observation.selected.unwrap();
    g.left_button(false);
    g.left_button(true);
    assert!(g.observing() && g.follow == Some(Focus::Person(id)));
    for _ in 0..20 {
        g.tick(0.05);
    }
    assert_eq!(ticks, g.city.world.ticks);
    assert!(g.camera.radius > 3.9);
    g.act(Button::Follow(Focus::Person(id)));
    assert!(!g.observing() && g.follow.is_none());
    assert_eq!(g.camera.target, before.target);
    assert_eq!(g.camera.radius, before.radius);
}
#[test]
fn pick_visible_walker_before_road_and_respect_ui() {
    let mut g = street();
    let id = g.pick_walker().expect("street portrait");
    g.left_button(true);
    assert_eq!(g.observation.selected, Some(id));
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| *b == Button::Journal(id)));
    g.cursor = (950., 270.);
    assert!(g.pick_walker().is_none());
    g.act(Button::Tool(Road));
    assert!(g.observation.selected.is_none());
    assert!(g.pick_walker().is_none());
}

#[test]
fn watching_a_live_town_preserves_simulation_and_save() {
    let mut g = street();
    let mut reference = street().city;
    let id = g.pick_walker().unwrap();
    g.select_walker(id);
    g.act(Button::Eyes);
    assert!(g.toggle_camera_option(KeyCode::KeyL));
    g.track_walker(0.);
    g.track_walker(0.);
    assert!(g.observation.log_open);
    assert_eq!(g.observation.events.len(), 1);
    assert_eq!(g.observation.events[0].2, g.city.daily_action(id));
    assert!(g.toggle_camera_option(KeyCode::KeyV));
    assert!(panel::draw(&mut g).is_empty());
    g.toggle_camera_option(KeyCode::KeyV);
    g.toggle_camera_option(KeyCode::KeyB);
    g.paused = false;
    g.clock = 0.;
    for speed in [1, 4, 12] {
        g.speed = speed;
        for _ in 0..8 {
            g.tick(0.25);
            view::world_people(&mut g);
            g.position_chase();
            assert!(g.surface_camera().target.is_finite());
            assert!(g.observing());
        }
        for _ in 0..speed * 2 {
            reference.step();
        }
        g.switch_view();
    }
    assert_eq!(g.city.world, reference.world);
    assert_eq!(g.city.encode().unwrap(), reference.encode().unwrap());
    g.city.world.economy.residents.remove(&id);
    g.tick(0.);
    assert!(!g.observing() && g.follow.is_none());
}

#[test]
#[ignore = "Offscreen resident camera review"]
fn observation_offscreen() -> Result<(), Box<dyn std::error::Error>> {
    use wgpu::{
        BufferDescriptor, BufferUsages, ImageCopyBuffer, ImageDataLayout, Maintain, MapMode,
    };
    let mut g = street();
    let terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/resident-review");
    std::fs::create_dir_all(&out)?;
    let (w, h) = (1280, 720);
    let color = gpu.texture(w, h, false);
    let depth = gpu.texture(w, h, true);
    g.render(&mut gpu, w, h);
    let id = g.pick_walker().expect("visible resident");
    g.select_walker(id);
    g.cursor = (300., 550.);
    g.paused = true;
    for name in [
        "card",
        "overhead",
        "third",
        "first",
        "home_third",
        "home_eyes",
        "work_third",
        "work_eyes",
        "shopping",
        "sleep",
        "directory",
        "tour",
        "family_floor",
        "family_supper",
        "bakery_floor",
        "underground",
        "canopy",
        "terrace",
        "school",
        "day_log",
        "profiles",
        "walk_cellar",
        "walk_draconian",
        "walk_controls",
        "walk_hosting",
        "walk_shortage",
        "walk_recovery",
        "walk_capacity",
        "walk_spread",
        "walk_library",
        "walk_hospital",
        "walk_brewery",
        "walk_townhouse",
        "walk_estate",
        "walk_workshop",
        "house_walk",
        "cottage_walk",
        "family_walk",
        "manor_walk",
        "mansion_walk",
        "estate_floor",
        "gallery_floor",
        "stadium",
        "clubhouse",
        "pro_pitch",
        "arena_floor",
        "tavern_floor",
        "regional_map",
    ] {
        match name {
            "card" => {}
            "family_floor" => {
                g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
                g.paused = true;
                g.frame_family_house();
                g.refresh();
            }
            "family_supper" => {
                for _ in 0..720 {
                    if g.city.minute() == 1104 {
                        break;
                    }
                    g.city.step();
                }
                g.frame_family_house();
                g.refresh();
            }
            "tavern_floor" | "bakery_floor" | "underground" | "canopy" | "terrace" | "school" => {
                g = Meadow::from_city(if name == "tavern_floor" {
                    City::festival([36, 12, 16, 30, 24])?
                } else {
                    City::living_street([36, 12, 16, 30, 24])?
                });
                g.paused = true;
                let (&site, plot) = g
                    .city
                    .world
                    .plots
                    .iter()
                    .filter(|(id, _)| {
                        let k = g.city.world.lots[id].kind;
                        g.city.world.lots[id].built()
                            && match name {
                                "tavern_floor" => {
                                    k == Commerce
                                        && g.city.venue_kind(**id) == "Tavern"
                                        && g.city.venue_attendance(**id) > 0
                                }
                                "bakery_floor" => {
                                    floor(**id) == 0
                                        && k == Commerce
                                        && g.city.venue_kind(**id) == "Bakery"
                                }
                                "school" => k == School,
                                _ => {
                                    k == Homes
                                        && floor(**id)
                                            == match name {
                                                "underground" => 1,
                                                "canopy" => 2,
                                                _ => 3,
                                            }
                                }
                            }
                    })
                    .max_by_key(|(_, p)| p.width * p.depth)
                    .unwrap_or_else(|| panic!("Missing {name}"));
                g.flight.y = height(floor(site));
                g.flight.goal = g.flight.y;
                let front = point(plot.front) - point(site);
                let cells = plot.cells(site);
                g.camera = Camera {
                    target: g.room_center(
                        site,
                        (point(cells[0]) + point(*cells.last().unwrap())) * 0.5,
                    ) + V::Y * 0.42,
                    yaw: front.x.atan2(front.z),
                    pitch: 0.91,
                    radius: if name == "bakery_floor" { 3.3 } else { 5.1 },
                };
                g.zoom = g.camera.radius;
                g.refresh();
                assert_eq!(view::interior_key(&g).map(|p| p.0), Some(site), "{name}");
            }
            "day_log" => {
                let home = g.city.showcase_home().unwrap();
                let id = *g
                    .city
                    .world
                    .economy
                    .residents
                    .iter()
                    .find(|(_, r)| r.home == home)
                    .unwrap()
                    .0;
                g.select_walker(id);
                g.act(Button::Eyes);
                assert!(g.toggle_camera_option(KeyCode::KeyL));
                for _ in 0..260 {
                    g.city.step();
                    g.track_walker(0.15);
                }
                assert!((3..=8).contains(&g.observation.events.len()));
                g.refresh();
            }
            "walk_hosting" | "walk_shortage" | "walk_recovery" | "walk_capacity" => {
                g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
                g.size = (1280, 720);
                g.paused = true;
                g.walk_stop = Some(0);
                let stop = match name {
                    "walk_hosting" => 13,
                    "walk_shortage" => 14,
                    "walk_capacity" => 10,
                    _ => 15,
                };
                if stop == 13 || stop == 14 {
                    while g.city.minute() < 1200 {
                        g.city.step();
                    }
                }
                g.walk_jump(stop);
                g.camera.target = g.flight.destination.take().unwrap();
                g.camera.radius = g.zoom;
                g.refresh();
            }
            "walk_controls" | "walk_cellar" | "walk_draconian" | "walk_spread" | "walk_library"
            | "walk_hospital" | "walk_brewery" | "walk_townhouse" | "walk_workshop"
            | "walk_estate" => {
                g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
                g.size = (1280, 720);
                g.paused = true;
                g.walk_stop = Some(0);
                let stop = match name {
                    "walk_library" => 9,
                    "walk_draconian" => 6,
                    "walk_hospital" => 10,
                    "walk_brewery" => 11,
                    "walk_workshop" => 12,
                    "walk_townhouse" | "walk_spread" => 8,
                    _ => 5,
                };
                g.walk_jump(stop);
                g.camera.target = g.flight.destination.take().unwrap();
                g.camera.radius = g.zoom;
                let site = g.floor_site().expect("multi-storey stop");
                let n = view::interior::storeys(&g, site);
                g.set_floor(if name == "walk_cellar" {
                    floors::Mode::Cellar
                } else if name == "walk_spread" {
                    floors::Mode::Spread
                } else {
                    floors::Mode::Only(n - 1)
                });
                g.refresh();
            }
            "house_walk" | "cottage_walk" | "family_walk" | "manor_walk" | "mansion_walk"
            | "estate_floor" => {
                g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
                g.size = (1280, 720);
                g.paused = true;
                g.tool = Inspect;
                g.frame_house_walk();
                if name != "house_walk" {
                    let x = match name {
                        "cottage_walk" => 33,
                        "family_walk" => 34,
                        "manor_walk" => 36,
                        "mansion_walk" => 39,
                        _ => 43,
                    };
                    let site = tile(x, 45).unwrap();
                    g.focus_property(site, false);
                    g.camera.target = g.flight.destination.take().unwrap();
                    g.camera.pitch = 1.;
                    g.camera.radius = g.zoom;
                    assert_eq!(view::interior::interior_key(&g).map(|k| k.0), Some(site));
                }
                g.refresh();
            }
            "gallery_floor" => {
                g = Meadow::from_city(City::living_street([36, 12, 16, 30, 24])?);
                g.paused = true;
                let site = g.city.showcase_home().unwrap();
                let p = &g.city.world.plots[&site];
                assert!(p.width >= 2 && p.depth >= 2 && site < PLANE);
                g.city.start_residential_growth();
                // Isolate the upgraded interior without waiting on the housing market.
                let mut housing = serde_json::to_value(&g.city.world.finance.housing)?;
                housing["improvements"][site.to_string()] = serde_json::json!(1);
                g.city.world.finance.housing = serde_json::from_value(housing)?;
                g.frame_family_house();
                g.camera.target.y += 0.42;
                g.refresh();
            }
            "stadium" | "clubhouse" | "pro_pitch" | "arena_floor" | "regional_map" => {
                g = Meadow::from_city(City::festival([36, 12, 16, 30, 24])?);
                g.city.open_province(province::Extent::Kingdom);
                g.paused = true;
                g.size = (1280, 720);
                g.tool = Inspect;
                g.frame_match();
                match name {
                    "arena_floor" => {
                        g.camera.target = point(tile(51, 43).unwrap()) + V::new(2., 0.6, 2.);
                        g.camera.radius = 10.2;
                    }
                    "clubhouse" => {
                        g.camera.target += V::new(-3.2, 0., 7.8);
                        g.camera.radius = 10.7;
                    }
                    "pro_pitch" => {
                        g.camera.target -= V::Z * 2.;
                        g.camera.radius = 14.4;
                    }
                    _ => {}
                }
                g.zoom = g.camera.radius;
                g.refresh();
                if name == "regional_map" {
                    g.region_map_action(region_map::Op::Open);
                }
            }
            "profiles" => {}
            "directory" => {
                g.finish_observing(true);
                g.act(Button::Directory(0));
            }
            "tour" => {
                g.act(Button::Tour(cinema::Action::Start));
                assert!(g.tour.active());
            }
            "shopping" | "sleep" => {
                g.finish_observing(true);
                let pid = indoor_subject(&g, true);
                if name == "sleep" {
                    g.city.world.ticks = 450;
                } else {
                    let (&shop, plot) = g
                        .city
                        .world
                        .plots
                        .iter()
                        .find(|(id, _)| g.city.world.lots[id].kind == Commerce)
                        .unwrap();
                    let r = g.city.world.economy.residents.get_mut(&pid).unwrap();
                    r.at = plot.front;
                    r.next = plot.front;
                    r.shopping = true;
                    r.target = Some(shop);
                }
                g.select_walker(pid);
                g.switch_view();
            }
            "home_third" | "work_third" => {
                g.finish_observing(true);
                let pid = indoor_subject(&g, name == "home_third");
                g.select_walker(pid);
                g.switch_view();
            }
            "overhead" => g.start_observing(id),
            _ => g.switch_view(),
        }
        for _ in 0..12 {
            g.tick(0.05);
        }
        g.render(&mut gpu, w, h);
        let mut camera = g.surface_camera();
        if name == "profiles" {
            let mut stage = Mesh::default();
            view::figures::calibration(&mut stage, V::ZERO, 0.);
            gpu.board(&stage);
            for layer in 0..5 {
                gpu.layer(layer, &Mesh::default());
            }
            gpu.overlay(&[]);
            gpu.weather("Clear");
            camera = Camera {
                target: V::Y * 0.38,
                yaw: 0.,
                pitch: 0.19,
                radius: 3.6,
            };
        } else if matches!(
            name,
            "family_floor"
                | "family_supper"
                | "house_walk"
                | "walk_cellar"
                | "walk_draconian"
                | "walk_spread"
                | "walk_library"
                | "walk_hospital"
                | "walk_brewery"
                | "walk_townhouse"
                | "walk_workshop"
                | "walk_estate"
                | "cottage_walk"
                | "family_walk"
                | "manor_walk"
                | "mansion_walk"
                | "estate_floor"
                | "gallery_floor"
                | "arena_floor"
                | "stadium"
                | "clubhouse"
                | "pro_pitch"
                | "tavern_floor"
                | "bakery_floor"
                | "underground"
                | "canopy"
                | "terrace"
                | "school"
        ) {
            gpu.overlay(&[]);
        }
        gpu.draw(&color, &depth, &camera, 12., g.time());
        let buf = gpu.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (w * h * 4) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            color.as_image_copy(),
            ImageCopyBuffer {
                buffer: &buf,
                layout: ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(w * 4),
                    rows_per_image: None,
                },
            },
            color.size(),
        );
        gpu.queue.submit(Some(enc.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(MapMode::Read, move |v| {
            let _ = tx.send(v);
        });
        gpu.device.poll(Maintain::Wait);
        rx.recv()??;
        let data = buf.slice(..).get_mapped_range();
        if matches!(name, "bakery_floor" | "family_floor" | "family_supper") {
            let colors: std::collections::BTreeSet<_> = data
                .as_chunks::<4>()
                .0
                .iter()
                .step_by(13)
                .map(|p| (p[0] / 32, p[1] / 32, p[2] / 32))
                .collect();
            assert!(
                colors.len() > 34,
                "{name} may be obstructed, {} color bins",
                colors.len()
            );
        }
        let path = out.join(format!("{name}.png"));
        let mut png = png::Encoder::new(std::fs::File::create(path)?, w, h);
        png.set_color(png::ColorType::Rgba);
        {
            let mut writer = png.write_header()?;
            writer.write_image_data(&data)?;
            writer.finish()?;
        }
    }
    Ok(())
}

fn indoor_subject(g: &Meadow, home: bool) -> u64 {
    g.city
        .world
        .economy
        .residents
        .iter()
        .find_map(|(&id, r)| {
            let site = if home { r.home } else { r.job? };
            (r.at == r.next
                && !r.blocked
                && g.city.door(site) == Some(r.at)
                && if home {
                    g.city.activity(id) == "At home"
                } else {
                    r.target == Some(site) && g.city.activity(id) == "Working"
                })
            .then_some(id)
        })
        .expect("resident in furnished room")
}
#[test]
fn a_single_pose_enters_and_leaves_a_real_room() {
    let mut g = street();
    g.relief = view::Relief::bake(&g);
    for home in [false, true] {
        g.paused = true;
        let pid = indoor_subject(&g, home);
        g.select_walker(pid);
        g.act(Button::Eyes);
        let saved = g.city.encode().unwrap();
        g.tick(0.05);
        let site = g.visit.unwrap().site;
        assert_eq!(view::interior_key(&g), Some((site, 8)));
        view::world_buildings(&mut g);
        view::world_people(&mut g);
        g.position_chase();
        assert!(g.camera.target.is_finite());
        assert_eq!(
            g.observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == pid)
                .count(),
            1
        );
        assert_eq!(g.city.encode().unwrap(), saved);
        g.paused = false;
        g.visit.as_mut().unwrap().progress = 0.;
        let mut last = None;
        for _ in 0..32 {
            g.update_visit(pid, 0.04);
            view::world_people(&mut g);
            let p = g
                .observation
                .walkers
                .borrow()
                .iter()
                .find(|w| w.id == pid)
                .unwrap()
                .feet;
            if let Some(q) = last {
                assert!(p.distance(q) < 0.55);
            }
            last = Some(p);
        }
        g.city
            .world
            .economy
            .residents
            .get_mut(&pid)
            .unwrap()
            .blocked = true;
        g.update_visit(pid, 0.2);
        assert!(g.visit.unwrap().leaving);
        g.update_visit(pid, 1.);
        assert!(g.visit.is_none());
        g.finish_observing(true);
        g.city.restore(&saved).unwrap();
    }
}

#[test]
fn tour_keeps_filters_pause_and_original_camera() {
    use cinema::Action::*;
    let mut g = street();
    let ids: Vec<_> = people::rows(&g)
        .into_iter()
        .map(|(_, id)| id)
        .filter(|&id| !g.city.is_guard(id))
        .take(2)
        .collect();
    assert_eq!(ids.len(), 2);
    g.city.world.journals.favorites = ids.iter().copied().collect();
    g.act(Button::Directory(0));
    g.act(Button::People(people::Action::Filter(0)));
    g.act(Button::Tour(Duration));
    assert_eq!(g.tour.seconds(), 30);
    g.paused = true;
    let original = g.camera;
    g.act(Button::Tour(Start));
    assert!(g.paused && g.close_view() && g.tour.active());
    assert_eq!(g.tray, 0);
    let first = g.observation.selected.unwrap();
    assert!(ids.contains(&first));
    g.direct_tour(31.);
    assert_eq!(g.observation.selected, Some(first));
    g.paused = false;
    g.access.still = true;
    g.direct_tour(15.);
    let offset = g.observation.chase.as_ref().unwrap().offset;
    g.direct_tour(10.);
    assert_eq!(g.observation.chase.as_ref().unwrap().offset, offset);
    g.direct_tour(5.);
    let second = g.observation.selected.unwrap();
    assert_ne!(first, second);
    assert!(ids.contains(&second));
    g.act(Button::Tour(Relax));
    assert!(g.observation.chase.as_ref().unwrap().hidden);
    g.act(Button::Tour(Next));
    assert_eq!(g.observation.selected, Some(first));
    g.city.world.economy.residents.remove(&first);
    g.direct_tour(0.);
    assert_eq!(g.observation.selected, Some(second));
    g.city.world.economy.residents.remove(&second);
    g.direct_tour(0.);
    assert!(!g.tour.active() && !g.observing());
    assert_eq!(g.camera.target, original.target);
    assert_eq!(g.camera.radius, original.radius);
}

#[test]
fn manual_orbit_lasts_one_shot_and_f4_takes_over() {
    let mut g = street();
    g.act(Button::Directory(0));
    g.act(Button::Tour(cinema::Action::Start));
    g.paused = false;
    g.turn_chase(28., 0.);
    let angle = g.observation.chase.as_ref().unwrap().offset;
    g.direct_tour(3.);
    assert_eq!(g.observation.chase.as_ref().unwrap().offset, angle);
    g.direct_tour(12.);
    assert_ne!(g.observation.chase.as_ref().unwrap().offset, angle);
    g.switch_view();
    assert!(g.first_person() && !g.tour.active());
    g.finish_observing(true);
    assert!(!g.close_view());
}
#[test]
fn three_views_share_one_clock_and_resident() {
    let mut g = street();
    let id = g.pick_walker().unwrap();
    g.select_walker(id);
    g.start_observing(id);
    g.paused = false;
    let mut reference = g.city.clone();
    for (close, first) in [(true, false), (true, true), (false, false)] {
        g.switch_view();
        assert_eq!((g.close_view(), g.first_person()), (close, first));
        for _ in 0..4 {
            g.tick(0.25);
            view::world_people(&mut g);
            g.position_chase();
            assert_eq!(g.observation.selected, Some(id));
            assert!(g.frame_state().0.target.is_finite());
        }
        reference.step();
        assert_eq!(g.city.encode().unwrap(), reference.encode().unwrap());
    }
}
