use super::super::super::ui::BG;
use super::*;
use glam::Vec2;

pub(super) fn compact(c: &mut Canvas<Button>, g: &Meadow, site: Id) {
    ribbon::frame(c, [895., 85., 369., 106.]);
    c.fitted(907., 97., 340., 1, &title(&g.city, site), GOLD);
    c.fitted(
        907.,
        128.,
        340.,
        0,
        &format!(
            "{} local guests    {} connected residents",
            people::present(&g.city, site),
            people::related(g, site).len()
        ),
        SOFT,
    );
    for (n, (label, a)) in [
        ("Inspect", Action::Watch),
        ("Map labels", Action::Labels),
        ("Take tour", Action::Tour),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [907. + n as f32 * 115., 151., 112., 29.],
            label,
            I(a),
            a == Action::Labels && g.inspector.labels,
        );
    }
}
fn color(role: &str) -> [f32; 3] {
    match role {
        "Owner" => GOLD,
        "Staff" => [0.34, 0.76, 1.],
        "Delivery" => [1., 0.62, 0.25],
        "Incoming" => [0.84, 0.6, 1.],
        "Blocked" => [1., 0.42, 0.3],
        "Resident" => WHITE,
        _ => [0.38, 1., 0.67],
    }
}
// Dots use the current road route, never an invented past journey.
pub(in crate::ford::meadow) fn overlay(
    c: &mut Canvas<Button>,
    g: &Meadow,
    project: impl Fn(V) -> Option<Vec2>,
) {
    let Some(site) = selected(g).filter(|_| g.inspector.labels && g.inspector.manage.is_none())
    else {
        return;
    };
    let local = people::related(g, site);
    let walkers = g.observation.walkers.borrow();
    let mut occupied: Vec<Vec2> = vec![];
    let end = g.city.service_road(site).or_else(|| g.city.door(site));
    let mut paths = 0;
    // One backwards road search for the six dotted journeys. Reusing
    // route_step at every dot would repeat the same search hundreds of times.
    let mut next = Vec::new();
    if let Some(gate) = end.filter(|&gate| {
        gate < SIZE
            && g.city.network[gate as usize] != SIZE
            && local.iter().any(|p| p.1 == "Incoming")
    }) {
        let mut waiting: std::collections::BTreeSet<_> = local
            .iter()
            .filter(|p| p.1 == "Incoming")
            .take(6)
            .map(|p| g.city.world.economy.residents[&p.0].at)
            .filter(|&at| {
                at < SIZE
                    && at != gate
                    && g.city.network[at as usize] == g.city.network[gate as usize]
            })
            .collect();
        let mut queue = std::collections::VecDeque::from([gate]);
        next.resize(SIZE as usize, SIZE);
        next[gate as usize] = gate;
        while !waiting.is_empty() {
            let Some(at) = queue.pop_front() else { break };
            for tile in adjacent(at).chain(g.city.links(at, false)) {
                if next[tile as usize] == SIZE && g.city.network[tile as usize] != SIZE {
                    next[tile as usize] = at;
                    waiting.remove(&tile);
                    queue.push_back(tile);
                }
            }
        }
    }
    for (who, role) in local {
        let r = &g.city.world.economy.residents[&who];
        let tint = color(role);
        if role == "Incoming" && paths < 6 {
            if let Some(gate) = end {
                paths += 1;
                let mut at = r.at;
                for _ in 0..96 {
                    if at == gate || at >= SIZE {
                        break;
                    }
                    let Some(&next) = next.get(at as usize).filter(|&&n| n < SIZE) else {
                        break;
                    };
                    if next == at {
                        break;
                    }
                    at = next;
                    if floor(at) != g.layer {
                        continue;
                    }
                    let pt = point(at);
                    if let Some(p) =
                        project(pt + V::Y * (g.relief.rise(pt) + height(g.layer) + 0.13))
                    {
                        if (5. ..1260.).contains(&p.x) && (60. ..600.).contains(&p.y) {
                            c.rect([p.x - 2., p.y - 2., 4., 4.], tint);
                        }
                    }
                }
            }
        }
        let Some(w) = walkers.iter().find(|w| w.id == who && w.layer == g.layer) else {
            continue;
        };
        let Some(p) = project(w.feet + V::Y * w.eyes) else {
            continue;
        };
        if !(96. ..1180.).contains(&p.x) || !(150. ..590.).contains(&p.y) {
            continue;
        }
        c.rect([p.x - 4., p.y - 4., 8., 8.], BG);
        c.rect([p.x - 3., p.y - 3., 6., 6.], tint);
        if occupied.len() >= 18
            || occupied
                .iter()
                .any(|q| (p.x - q.x).abs() < 174. && (p.y - q.y).abs() < 25.)
        {
            continue;
        }
        occupied.push(p);
        let rect = [p.x - 86., p.y - 28., 172., 22.];
        c.panel(rect, BG);
        c.fitted(
            rect[0] + 4.,
            rect[1] + 3.,
            164.,
            0,
            &format!("{role}  {}", g.city.resident_name(who)),
            tint,
        );
        c.buttons.push((rect, I(Action::Person(who))));
    }
}
#[test]
fn tour_and_map_keep_the_selected_place() -> Result<(), String> {
    let mut g = Meadow::from_city(City::festival([36, 12, 16, 30, 24])?);
    let id = g
        .city
        .venue_ids()
        .into_iter()
        .max_by_key(|&i| g.city.venue_attendance(i))
        .unwrap();
    let before = g.city.encode()?;
    g.act(Button::Locate(id));
    g.act(I(Action::Watch));
    g.act(I(Action::Labels));
    panel::draw(&mut g);
    g.act(I(Action::Tour));
    assert!(g.observing() && g.tour.active());
    g.finish_observing(true);
    assert_eq!(g.selected, Some(id));
    assert!(g.inspector.watch && g.inspector.labels);
    assert!(before == g.city.encode()?);
    Ok(())
}
