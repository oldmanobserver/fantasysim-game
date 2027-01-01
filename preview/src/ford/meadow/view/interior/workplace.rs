//! Indoor working floors. Keep the central aisle clear through to the rear
//! pair of stations. The positions match the approach lanes used by visit.
use super::*;
mod civic;
pub(in crate::ford::meadow::view) mod levels;
pub(in crate::ford::meadow) use levels::{storeys, RISE};
mod fittings;
pub(in crate::ford::meadow) mod shelter;
pub(in crate::ford::meadow::view) mod sports;
mod trade;
use fittings::*;

const LEFT: V = V::new(-0.445, 0., -0.272);
const RIGHT: V = V::new(0.445, 0., -0.272);
const NEAR: V = V::new(-0.445, 0., 0.272);
const COUNTER: V = V::new(0.445, 0., 0.272);

pub(super) fn furnish(
    g: &Meadow,
    id: Id,
    m: &mut Mesh,
    room: Room,
    view: V,
    seed: u32,
    level: usize,
) {
    let count = storeys(g, id);
    if count > 1 {
        levels::Deck { level, count }.draw(g, id, m, room, view, seed);
        return;
    }
    let site = g.city.world.services.sites.get(&id);
    if site.is_none() && !matches!(room.kind, Commerce | Farms | Industry | Clinic | School) {
        return;
    }
    let start = m.0.len();
    let cloth = shell(m, room, view, seed);
    if let Some(site) = site {
        civic::service(m, room, site.kind, site.staff > 0, cloth, seed);
    } else if room.kind == Clinic {
        civic::clinic(m, g.city.clinic_wing(id), cloth);
    } else if room.kind == School {
        civic::school(m, g.city.classrooms(id), cloth);
    } else {
        let (grade, building, worn) = g.city.business_stage(id);
        let trade = trade::Trade {
            kind: room.kind,
            venue: g.city.venue_kind(id),
            style: room.style,
            grade,
            building,
            worn,
            secondary: seed != u32::from(id),
            cloth,
        };
        if let Some(plan) = g.city.taproom(id) {
            // Only the shell follows the exterior's width and depth.
            if view == V::ZERO {
                block(m, V::Y * 0.80, 1.47, 0.04, 1.25, WOOD);
            }
            room.finish(m, start);
            trade.taproom(m, room.origin, plan);
            return;
        }
        trade.draw(m);
    }
    if view == V::ZERO {
        block(m, V::Y * 0.80, 1.47, 0.04, 1.25, WOOD);
    }
    room.finish(m, start);
}

#[cfg(test)]
fn check_aisle(m: &Mesh) {
    assert!(!m.0.is_empty() && m.0.len().is_multiple_of(3));
    for v in &m.0 {
        assert!(v.iter().all(|n| n.is_finite()));
        assert!(
            v[0].abs() < 0.67 && v[2].abs() < 0.56 && (0.0..0.795).contains(&v[1]),
            "{v:?}"
        );
    }
    // Reject a counter across the doorway even if neither end falls inside.
    for t in m.0.as_chunks::<3>().0 {
        assert!(
            t.iter().all(|v| v[0] <= -0.23)
                || t.iter().all(|v| v[0] >= 0.23)
                || t.iter().all(|v| v[2] <= -0.39),
            "{t:?}"
        );
    }
}
