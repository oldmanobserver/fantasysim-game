use super::*;
fn town() -> Meadow {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_faces");
    g
}
#[test]
fn turns_join_at_same_position_and_heading() {
    let g = town();
    let b = tile(50, 48).unwrap();
    for seed in 1..100 {
        for step in [b + SIDE, b - SIDE] {
            let (p, v) = sample(&g.city, seed, Some(b - 2), b - 1, b, 1.);
            let (q, w) = sample(&g.city, seed, Some(b - 1), b, step, 0.);
            assert!(p.distance(q) < 0.0001 && v.normalize().dot(w.normalize()) > 0.999);
            let mut last = q;
            for frame in 1..=60 {
                let (next, _) = sample(&g.city, seed, Some(b - 1), b, step, frame as f32 / 60.);
                assert!(last.distance(next) < 0.08);
                last = next;
            }
            let stop = sample(&g.city, seed, Some(b), step, step, 0.);
            assert!(last.distance(stop.0) < 0.0001);
        }
    }
}
#[test]
fn real_terrace_steps_leave_room_for_feet() {
    let mut g = town();
    g.relief = Relief::bake(&g);
    world_buildings(&mut g);
    let street = g.streets.borrow();
    assert!(!street.steps.is_empty());
    for (&road, dirs) in &street.steps {
        for &out in dirs {
            let c = flat(point(road));
            for k in -10..=10 {
                let p = c + out * 0.72 + left(out) * k as f32 * 0.05;
                let q = clear_fronts(&g.city, &street, p);
                assert!((q - c).dot(out) < 1. - STEP_RUN - 0.15);
            }
        }
    }
}
#[test]
fn passing_crossing_and_waiting_keep_personal_space() {
    let g = town();
    let c = flat(point(tile(50, 48).unwrap()));
    for v in [-V::X, V::Z, V::ZERO] {
        let mut memory = Memory::default();
        let mut last = None;
        for frame in 0..=60 {
            let t = frame as f32 / 60.;
            let mut people = [V::X, v].map(|dir| Pedestrian {
                id: u64::from(dir == V::X),
                position: c + dir * (t - 0.5) * 1.4,
                velocity: dir * 1.4,
            });
            resolve(
                &g.city,
                &Street::default(),
                Grid::default(),
                &mut people,
                Some(&mut memory),
                t,
            );
            let [a, b] = people.map(|a| a.position);
            assert!(a.distance(b) > 0.299, "{v:?} {t}: {a:?} {b:?}");
            if let Some((x, y)) = last {
                assert!(
                    a.distance(x) < 0.09 && b.distance(y) < 0.09,
                    "jump at {t} {v:?}"
                );
            }
            last = Some((a, b));
        }
    }
}
#[test]
fn steer_around_moving_cart_and_parked_obstacles() {
    let g = town();
    let c = flat(point(tile(50, 48).unwrap()));
    for speed in [0., -1.] {
        let mut memory = Memory::default();
        for frame in 0..=60 {
            let t = frame as f32 / 60.;
            let mut traffic = Grid::default();
            let center = c + V::X * (t - 0.5) * speed;
            traffic.obstacle(center, V::X * speed, 0.22);
            let mut people = [Pedestrian {
                id: 1,
                position: c + V::X * (t - 0.5) * 1.6,
                velocity: V::X * 1.6,
            }];
            resolve(
                &g.city,
                &Street::default(),
                traffic,
                &mut people,
                Some(&mut memory),
                t,
            );
            assert!(people[0].position.distance(center) > 0.369);
        }
    }
}

#[test]
fn route_ahead_of_visible_feet_still_yields_at_contact() {
    let g = town();
    let center = flat(point(tile(50, 48).unwrap()));
    let mut memory = Memory::default();
    let mut walkers = [
        Pedestrian {
            id: 1,
            position: center + V::X * 4.,
            velocity: V::X,
        },
        Pedestrian {
            id: 2,
            position: center,
            velocity: V::ZERO,
        },
    ];
    memory.offsets.insert(1, (V::ZERO, center - V::X * 0.31));
    memory.offsets.insert(2, (V::ZERO, center));
    resolve(
        &g.city,
        &Street::default(),
        Grid::default(),
        &mut walkers,
        Some(&mut memory),
        0.05,
    );
    assert!(walkers[0].position.distance(walkers[1].position) > 0.299);
    assert!(walkers[0].position.x < walkers[1].position.x);
}
#[test]
fn live_street_motion() {
    let mut g = town();
    g.paused = false;
    g.speed = 1;
    g.relief = Relief::bake(&g);
    world_buildings(&mut g);
    let mut old = HashMap::new();
    let mut worst = 0_f32;
    let mut overlaps = 0;
    let mut samples = 0;
    for frame in 0..180 {
        g.tick(1. / 20.);
        world_people(&mut g);
        let mut current = HashMap::new();
        for w in g
            .observation
            .walkers
            .borrow()
            .iter()
            .filter(|w| w.layer == 0)
        {
            let p = flat(w.feet);
            if let Some(&q) = old.get(&w.id) {
                let distance = p.distance(q);
                worst = worst.max(distance);
                samples += 1;
            }
            for (&other, &q) in &current {
                if p.distance_squared(q) < 0.25 * 0.25 {
                    eprintln!("overlap frame {frame} {} {other}: {p:?} {q:?}", w.id);
                    overlaps += 1;
                }
            }
            current.insert(w.id, p);
        }
        old = current;
    }
    eprintln!("{samples} observations, {overlaps} overlaps, largest jump {worst}");
    assert!(samples > 1000);
    assert!(worst < 0.25);
    assert_eq!(overlaps, 0);
}
#[test]
fn interpolation_never_leaves_confirmed_time() {
    let g = town();
    let a = tile(50, 48).unwrap();
    let pose = |t| sample(&g.city, 31, Some(a - 1), a, a + SIDE, t);
    assert_eq!(pose(-0.5), pose(0.));
    assert_eq!(pose(1.5), pose(1.));
    assert!(pose(0.).1.normalize().dot(V::X) > 0.999);
    assert!(pose(1.).1.normalize().dot(V::Z) > 0.999);
}
