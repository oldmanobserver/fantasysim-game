//! Exercise inspection against real placed parcels. Unlock prerequisites and
//! completed construction are controlled fixtures for these rendering tests.
use super::*;
use floors::Mode;

fn usable(mesh: &Mesh) {
    assert!(mesh.0.len() > 30 && mesh.0.len().is_multiple_of(3));
    assert!(mesh.0.iter().all(|v| v.iter().all(|n| n.is_finite())));
}

#[test]
fn civic_catalogue_has_stable_exteriors_and_inspectable_working_floors() {
    let id = tile(56, 44).unwrap();
    let mut count = 0;
    for kind in services::ALL
        .into_iter()
        .chain(services::SIGNATURES)
        .chain(services::SPORTS)
        .chain([Kind::Stadium])
    {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        city.total.people = 150;
        city.world.services.research = 60;
        city.world.services.culture = 15;
        city.place_service(id, kind)
            .unwrap_or_else(|why| panic!("{kind:?} {why}"));
        city.world.services.sites.get_mut(&id).unwrap().progress = 6;
        let mut g = Meadow::from_city(city);
        g.camera.target = point(id);
        g.camera.radius = 14.;
        assert_eq!(interior_key(&g), None);
        let render = |g: &Meadow| {
            let mut m = Mesh::default();
            institutions::draw(g, &mut m);
            usable(&m);
            m
        };
        let shell = render(&g);
        let baseline = g.city.encode().unwrap();
        g.camera.radius = 4.;
        g.camera.pitch = 0.85;
        if kind.is_sport() {
            assert_eq!(interior_key(&g), None);
            assert_eq!(render(&g).0, shell.0);
        } else {
            assert_eq!(interior_key(&g).unwrap().0, id);
            for octant in 0..8 {
                g.camera.yaw = octant as f32 * FRAC_PI_4;
                let open = render(&g);
                assert_ne!(open.0, shell.0, "{kind:?}");
            }
            let n = storeys(&g, id);
            if n > 1 {
                for mode in [Mode::Only(n - 1), Mode::Through(0), Mode::Spread] {
                    g.set_floor(mode);
                    let camera = g.floor_camera(g.camera);
                    assert!(camera.target.is_finite() && camera.radius.is_finite());
                    let stack = Stack::new(&g, 0).unwrap();
                    render(&g);
                    for mask in 1..=u8::MAX {
                        let (width, scale) = body_scale(mask, u32::from(mask), 1.);
                        assert!(width > 0. && scale > 0. && scale < stack.step);
                        for level in 0..n {
                            let mut foot = V::Y * (stack.base + stack.step * level as f32);
                            assert_eq!(
                                stack.place(&g, u64::from(mask), &mut foot),
                                mode.visible(level),
                                "{kind:?} {level} {mode:?}"
                            );
                            assert!(foot.is_finite());
                        }
                    }
                }
                g.set_floor(Mode::Exterior);
                assert_eq!(interior_key(&g), None);
            }
        }
        g.camera.radius = 14.;
        assert_eq!(render(&g).0, shell.0);
        assert_eq!(g.city.encode().unwrap(), baseline);
        count += 1;
    }
    assert_eq!(count, 36);
}
#[test]
fn catalogue_adult_meshes_clear_the_door_and_stair_opening() {
    for (i, name) in figures::CALIBRATION_NAMES.iter().enumerate() {
        for t in [0., 0.5, 1., 1.5, 2.] {
            let mut mesh = Mesh::default();
            figures::guest(&mut mesh, V::ZERO, V::Z, i, t);
            usable(&mesh);
            let half_width = mesh.0.iter().map(|v| v[0].abs()).fold(0.0, f32::max);
            let head = mesh.0.iter().map(|v| v[1]).fold(0.0, f32::max);
            assert!(
                half_width < 0.189 && head < 0.754,
                "{name} at {t} has half width {half_width}, height {head}"
            );
            assert!(head < gallery::Stairs::RISE);
        }
    }
}
