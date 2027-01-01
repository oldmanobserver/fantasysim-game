//! Travel coordinates for the North Road. Drawing, camera and status use
//! the same itinerary, parameterized by length so corners never cut lots.
use super::*;
use observer_sim::meadow::neighbors::{NORTH_Z, TRAVEL_TICKS};

pub(super) fn deck(x: f32) -> f32 {
    let d = (x - observer_sim::meadow::river_reach(NORTH_Z).0).abs();
    0.57 + ((12. - d) * 0.3).clamp(0., 1.8)
}
pub(super) fn road_pose(g: &Meadow, tools: bool, fraction: f32) -> (V, V) {
    let mut route = g.city.north_road();
    if tools {
        route.reverse();
    }
    let length =
        |pair: &[[f32; 2]]| (pair[1][0] - pair[0][0]).abs() + (pair[1][1] - pair[0][1]).abs();
    let mut remaining = route.windows(2).map(length).sum::<f32>() * fraction.clamp(0., 1.);
    for (i, seg) in route.windows(2).enumerate() {
        let len = length(seg);
        if remaining <= len || i == 4 {
            let point = |q: [f32; 2]| V::new(q[0], 0., q[1]);
            let dir = (point(seg[1]) - point(seg[0])) / len;
            let mut pos = point(seg[0]) + dir * remaining.min(len);
            // Opposite lanes. Blend to the center on approach to a turn.
            let offset = 0.39 * remaining.min(len - remaining).clamp(0., 1.);
            pos += V::new(-dir.z, 0., dir.x) * offset;
            pos.y = if i == 2 { deck(pos.x) } else { 0.57 };
            // Ease the facing over the last and first metre. The axle
            // remains on the exact route, including opposing traffic.
            let mut heading = dir;
            let along = remaining.min(len);
            let edge = |i: usize| (point(route[i + 1]) - point(route[i])).normalize_or(dir);
            if i > 0 && along < 1. {
                heading = dir.lerp(edge(i - 1), 0.5 * (1. - along)).normalize_or(dir);
            } else if i + 2 < route.len() && len - along < 1. {
                heading = dir
                    .lerp(edge(i + 1), 0.5 * (1. - len + along))
                    .normalize_or(dir);
            }
            return (pos, heading);
        }
        remaining -= len;
    }
    unreachable!()
}
pub(in crate::ford::meadow) fn freight_pose(g: &Meadow, tools: bool) -> (V, V) {
    let load = g.city.world.neighbors.freight;
    let phase = if g.city.freight_closed() || !load.moving() {
        0.
    } else {
        g.clock
    };
    road_pose(
        g,
        tools,
        (f32::from(load.elapsed) + phase) / f32::from(TRAVEL_TICKS),
    )
}
#[test]
fn continuous_routes_meet_on_separate_lanes() {
    let g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let mut last = road_pose(&g, false, 0.).0;
    let mut peak = 0.0_f32;
    for step in 0..=TRAVEL_TICKS {
        let f = f32::from(step) / f32::from(TRAVEL_TICKS);
        let (a, _) = road_pose(&g, false, f);
        let (b, _) = road_pose(&g, true, f);
        assert!(a.distance(last) < 0.7 && a.distance(b) > 0.7);
        assert!(a.x.abs() > 124. || a.z < -124.);
        peak = peak.max(a.y);
        last = a;
    }
    assert!(peak > 2.3);
    assert_eq!(last, road_pose(&g, true, 0.).0);
}
#[test]
fn continuous_routes_have_continuous_heading() {
    let g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    for tools in [false, true] {
        let mut prev = road_pose(&g, tools, 0.).1;
        for step in 1..=8192 {
            let d = road_pose(&g, tools, step as f32 / 8192.).1;
            assert!(prev.dot(d) > 0.99);
            prev = d;
        }
    }
}
