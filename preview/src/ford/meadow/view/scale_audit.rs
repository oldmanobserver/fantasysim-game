//! Physical consistency of the meshes people see, in atlas metres.
use super::*;

fn metres() -> f32 {
    let step = point(1).distance(point(0));
    assert_eq!(point(SIDE).distance(point(0)), step);
    province::DISTRICT_METRES as f32 / f32::from(SIDE) / step
}

fn bounds(name: &str, draw: impl FnOnce(&mut Mesh)) -> V {
    let mut mesh = Mesh::default();
    draw(&mut mesh);
    assert!(!mesh.0.is_empty());
    let mut min = V::splat(f32::INFINITY);
    let mut max = -min;
    for vertex in mesh.0 {
        let p = V::new(vertex[0], vertex[1], vertex[2]);
        assert!(p.is_finite());
        min = min.min(p);
        max = max.max(p);
    }
    let size = (max - min) * metres();
    eprintln!("{name}: x={:.3} y={:.3} z={:.3} m", size.x, size.y, size.z);
    size
}

#[test]
fn road_vehicle_and_pedestrian_width() {
    let cell = point(1).distance(point(0)) * metres();
    let mut clear = cell;
    for k in [Road, Stone] {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let id = tile(43, 46).unwrap();
        city.edit(id - 1, id + 1, k);
        let size = bounds(k.label(), |m| {
            architecture::build(m, V::ZERO, city.world.lots[&id], id, (2., 2.), &city);
            if k == Stone {
                let kerb =
                    m.0.iter()
                        .filter(|v| v[3] >= 17. && (v[4] - 0.72).abs() < 0.001)
                        .map(|v| v[2].abs())
                        .fold(f32::INFINITY, f32::min);
                clear = 2. * kerb * metres();
            }
        });
        assert!((size.z - cell).abs() < 0.01);
    }
    assert!(clear > 0. && clear < cell);
    eprintln!("Stone between kerbs: {clear:.3} m");
    let cart = bounds("Handcart", |m| {
        figures::cart(m, V::ZERO, V::X, 0., true, true)
    });
    assert!(cart.z < clear);
    for passenger in [false, true] {
        let name = if passenger { "Coach" } else { "Wagon" };
        let rig = bounds(name, |m| {
            figures::coach_model(m, V::ZERO, V::X, 0., !passenger, passenger, false)
        });
        assert!(rig.x > cart.x && rig.x < cell);
        for i in 0..8 {
            let adult = bounds(figures::CALIBRATION_NAMES[i], |m| {
                figures::guest(m, V::ZERO, V::X, i, 0.)
            });
            assert!(rig.z + adult.z * 2. < clear, "{name} and two walkers");
        }
    }
}

#[test]
fn adult_scale_and_shared_furniture() {
    let bed = bounds("Bed frame", |m| interior::bed(m, V::ZERO, WOOD));
    let stool = bounds("Bar stool", |m| social::taproom::stool(m, V::ZERO, WOOD));
    let table = bounds("Table with two stools and mugs", |m| {
        social::taproom::pair(m, V::ZERO, WOOD)
    });
    assert!(stool.y > 0.3 && stool.y < 0.55 && stool.y < table.y);
    assert!(bed.z > bed.x && bed.z > 1.8);
    assert_eq!(figures::CALIBRATION_NAMES.len(), 8);
    for (i, name) in figures::CALIBRATION_NAMES.iter().enumerate() {
        let adult = bounds(name, |m| figures::guest(m, V::ZERO, V::X, i, 0.));
        eprintln!(
            "{name} frame allowance length={:.3}, width={:.3} m",
            bed.z - adult.y,
            bed.x - adult.z
        );
        assert!((0.7..2.4).contains(&adult.y));
        assert!(adult.z < bed.x);
    }
}
