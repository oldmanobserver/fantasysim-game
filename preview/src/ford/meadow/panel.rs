use super::super::ui::{Canvas, BG, GOLD, RED, SOFT, WHITE};
use super::*;
use Button::*;
mod needs;
pub(super) use needs::draw_needs;
const LEVELS: [&str; 4] = ["Surface", "Mine", "Canopy", "Loft"];

fn layer_controls(c: &mut Canvas<Button>, g: &Meadow) {
    if g.lantern.tab.is_some() {
        lantern::controls(c, g);
        return;
    }
    if ribbon::standard(g) {
        ribbon::dock(c, g);
        return;
    }
    if g.guided() && g.history.page != 0 {
        history::controls(c, g);
        return;
    }
    if g.guided() && g.breach.tab.is_some() {
        breach::controls(c, g);
        return;
    }
    let city = &g.city;
    let tab = [248., 82., 658., 76.];
    c.panel(tab, BG);
    c.buttons.push((tab, Ignore));
    for (i, label) in [
        "Build: Surface",
        "Build: Mine",
        "Build: Canopy",
        "Build: Loft",
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [258. + i as f32 * 161., 91., 155., 34.],
            label,
            Level(i as u16),
            i as u16 == g.layer,
        );
    }
    let population = city
        .world
        .economy
        .residents
        .values()
        .filter(|r| floor(r.home) == g.layer)
        .count();
    let s = &city.world.strata;
    c.text(
        262.,
        133.,
        0,
        &format!("{} residents here", population),
        WHITE,
    );
    c.text(433., 133., 0, &format!("Stone   {}", s.stone), GOLD);
    c.text(
        552.,
        133.,
        0,
        &format!(
            "Stairs   {} open",
            s.stairs
                .iter()
                .filter(|&&id| !city.links(id, false).is_empty())
                .count()
        ),
        SOFT,
    );
    c.text(
        720.,
        133.,
        0,
        &format!(
            "Freight lifts   {} open",
            s.lifts
                .iter()
                .filter(|&&id| !city.links(id, true).is_empty())
                .count()
        ),
        SOFT,
    );

    if g.studio.page != 0 {
        studio::controls(c, g);
        return;
    }
    if g.history.page != 0 {
        history::controls(c, g);
        return;
    }
    if g.breach.tab.is_some() {
        breach::controls(c, g)
    }
}
fn ground_status(g: &Meadow, id: Id) -> &'static str {
    if let Some(ruin) = g.city.world.wilds.ruins.iter().find(|r| r.at == id) {
        return if ruin.cave() {
            "Drake cave"
        } else {
            "Surface ruin"
        };
    }
    let s = &g.city.world.strata;
    if s.protected.contains(&id) {
        return "Protected tree";
    }
    if s.trees.contains(&id) {
        return "Tree";
    }
    if s.supports.contains(&id) {
        return if floor(id) == 2 {
            "Deck support"
        } else {
            "Mine support"
        };
    }
    if floor(id) == 0 && river_tile(id) {
        return "River crossing";
    }
    match (floor(id), g.city.ready(id)) {
        (1, true) => "Excavated tunnel",
        (1, false) => "Rock   /   Excavate here",
        (2, true) => "Canopy deck",
        (2, false) => "Open air   /   Build a deck",
        (3, true) => "Upper floor",
        (3, false) => "Open air   /   Build a loft",
        _ => "Open land",
    }
}
// A claimed plot must use its gate. Vacant tiles can use any shared edge.
pub(super) fn waiting_for_road(city: &City, id: Id) -> bool {
    let id = city.root(id);
    let pending = |i: Id| {
        city.world
            .lots
            .get(&i)
            .is_some_and(|l| l.kind.road() && !l.built())
    };
    city.district(id).is_none()
        && city
            .world
            .plots
            .get(&id)
            .map_or_else(|| adjacent(id).any(pending), |p| pending(p.front))
}

fn site_choice(city: &City, id: Id) -> Option<(&'static str, &'static str, Button)> {
    if floor(id) != 0
        || city.world.lots.contains_key(&id)
        || city.world.wilds.ruins.iter().any(|r| r.at == id)
    {
        return None;
    }
    if river_tile(id) && city.can_zone(id, Road) {
        return Some(("Drag a road from bank to bank.", "Choose road", Tool(Road)));
    }
    if !city.can_zone(id, Homes) {
        return None;
    }
    if city.door(id).is_some() {
        Some(("Road access / zone along edge", "Choose zone", Tray(2)))
    } else if waiting_for_road(city, id) {
        Some(("Road under construction", "Choose zone", Tray(2)))
    } else {
        Some((
            "No frontage / run a road beside it",
            "Choose road",
            Tool(Road),
        ))
    }
}
#[test]
fn graduation_identifies_the_scouted_site() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.walk_lesson(54);
    let id = g.selected.unwrap();
    assert_eq!(id, g.city.world.wilds.ruins[0].at);
    assert!(matches!(
        ground_status(&g, id),
        "Surface ruin" | "Drake cave"
    ));
    assert!(site_choice(&g.city, id).is_none());
}

#[test]
fn parcel_advice_tracks_frontage() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(44, 46).unwrap();
    let site = road + SIDE;
    assert!(matches!(site_choice(&c, site), Some((_, _, Tool(Road)))));
    c.edit(road, road + 3, Road);
    assert!(matches!(site_choice(&c, site), Some((_, _, Tray(2)))));
    c.edit(site, site, Homes);
    assert!(site_choice(&c, site).is_none());
}
#[test]
fn unfinished_road_advice_respects_corner_access() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let site = tile(17, 46).unwrap();
    city.edit(site - 1, site - 1, Road);
    city.enable_works();
    city.edit(site - SIDE, site - SIDE, Stone);
    assert!(!waiting_for_road(&city, site));
    assert!(!waiting_for_road(&city, site + SIDE));
    let other = site - SIDE + 1;
    assert!(matches!(
        site_choice(&city, other),
        Some(("Road under construction", _, Tray(2)))
    ));
    city.edit(other, other, Commerce);
    assert!(waiting_for_road(&city, other));
}
fn link_status(g: &Meadow, id: Id) -> String {
    let s = &g.city.world.strata;
    let mut links = vec![];
    for layer in 1..=3 {
        let peer = id % PLANE + layer * PLANE;
        if floor(id) != 0 && peer != id {
            continue;
        }
        for (label, installed, closed) in [
            ("Stairs", &s.stairs, &s.closed_stairs),
            ("Lift", &s.lifts, &s.closed_lifts),
        ] {
            if installed.contains(&peer) {
                links.push(format!(
                    "{label} / {} / {}",
                    LEVELS[layer as usize],
                    if g.city.links(peer, label == "Lift").is_empty() && !closed.contains(&peer) {
                        "Missing road"
                    } else if closed.contains(&peer) {
                        "Closed"
                    } else {
                        "Open"
                    }
                ));
            }
        }
    }
    links.join("\n")
}

// Count public seats and hungry homes in one traversal of the plot roots.
#[test]
fn district_summary_matches_individual_checks() -> Result<(), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let pos = tile(44, 46).unwrap();
    city.author(creator::Action::Village, pos, pos)?;
    for _ in 0..1440 {
        city.step();
    }
    for net in std::iter::once(None).chain(
        city.districts
            .keys()
            .copied()
            .filter(|&n| n != SIZE)
            .map(Some),
    ) {
        let plots = city
            .world
            .plots
            .keys()
            .copied()
            .filter(|&id| net.is_none() || city.district(id) == net);
        let mut seats: [u32; 2] = [Clinic, School].map(|k| {
            plots
                .clone()
                .filter(|i| city.world.lots[i].kind == k)
                .map(|id| city.civic_capacity(id))
                .sum()
        });
        seats[0] += city.hospital_places(net);
        let hungry = plots
            .filter(|&id| {
                city.world.lots[&id].kind == Homes
                    && city.world.lots[&id].built()
                    && city.hungry(id)
            })
            .count();
        let totals = city.planning_totals(net);
        assert_eq!(
            [totals.services[3].capacity, totals.services[4].capacity],
            seats
        );
        assert_eq!(totals.hungry as usize, hungry);
    }
    Ok(())
}
pub(super) fn roster(c: &mut Canvas<Button>, g: &Meadow, id: Id) {
    let city = &g.city;
    let people = &city.world.economy.residents;
    let residents = city.sleeping_order(id);
    let n = residents.len();
    let pages = n.div_ceil(6).max(1);
    let page = g
        .sleep_page
        .filter(|&(h, _)| h == id)
        .map_or(0, |(_, i)| i % pages);
    let (beds, extra) = city.sleeping_spaces(id);
    let (nights, loss, joy, _) = city.crowding(id);
    ribbon::frame(c, [936., 85., 328., 232.]);
    c.fitted(
        948.,
        96.,
        if pages > 1 { 222. } else { 303. },
        0,
        &format!("{n} people   {beds} beds   +{extra} temporary"),
        GOLD,
    );
    if pages > 1 {
        c.button(
            [1175., 90., 80., 25.],
            &format!("{}/{} >", page + 1, pages),
            SleepPage(id, (page + 1) % pages),
            false,
        );
    }
    let links = if g.floor_site() == Some(id) {
        view::interior::home::room_links(g, id)
    } else {
        Vec::new()
    };
    let (mx, my) = g.cursor;
    if n == 0 {
        c.text(950., 148., 0, "Awaiting residents", SOFT);
    }
    for (index, pid) in residents.into_iter().skip(page * 6).take(6).enumerate() {
        let r = &people[&pid];
        let top = 118. + 21. * index as f32;
        let hot = (944. ..1256.).contains(&mx) && (top..top + 20.).contains(&my);
        let link = links.get(page * 6 + index).copied();
        let edge = if let Some(k) = link {
            c.button(
                [1219., top, 37., 20.],
                &format!("F{}", k + 1),
                Floors(floors::Mode::Only(k)),
                g.floor_mode(id) == floors::Mode::Only(k),
            );
            1216.
        } else {
            1256.
        };
        let bounds = [944., top, edge - 944., 20.];
        c.buttons.push((bounds, Journal(pid)));
        c.rect(
            bounds,
            if hot {
                [0.06, 0.14, 0.15]
            } else {
                [0.025, 0.04, 0.052]
            },
        );
        let tint = match r.ancestry {
            1 => [0.87, 0.44, 0.16],
            2 => [0.57, 0.42, 0.86],
            4 => [0.19, 0.69, 0.4],
            _ => GOLD,
        };
        c.rect([950., top + 15., 16., 7.], tint);
        c.rect([953., top + 5., 10., 10.], [0.87, 0.52, 0.28]);
        c.rect([952., top + 3., 12., 5.], tint);
        c.rect([955., top + 10., 1., 2.], BG);
        c.rect([960., top + 10., 1., 2.], BG);
        let detail = if hot {
            city.daily_action(pid).to_owned()
        } else {
            let (place, mood) = city.sleep_report_at(pid, page * 6 + index);
            format!("{place}  {mood}%")
        };
        let right = edge - 10. - super::super::ui::width(0, &detail).min(139.);
        c.fitted(
            972.,
            top + 4.,
            right - 980.,
            0,
            &city.resident_name(pid),
            if hot { GOLD } else { WHITE },
        );
        c.fitted(
            right,
            top + 4.,
            edge - 9. - right,
            0,
            &detail,
            if hot { GOLD } else { SOFT },
        );
    }
    let state = match nights {
        _ if n <= beds as usize && loss > 0 => "Recovering",
        0 if loss > 0 => "Recovering",
        0 if n > beds as usize => "Sharing",
        0 => "Settled",
        1..=3 => "Hosting",
        4..=7 => "Cramped",
        8..=14 => "Crowded",
        15..=30 => "Strained",
        _ => "Chronic",
    };
    let mut report = format!("{state}   Joy {joy}%");
    if nights > 0 {
        report.push_str(&format!(
            "   {nights} night{}",
            if nights == 1 { "" } else { "s" }
        ));
    }
    if loss > 0 {
        report.push_str(&format!("   -{loss}"));
    }
    c.fitted(
        948.,
        247.,
        302.,
        0,
        &report,
        if loss > 0 { GOLD } else { SOFT },
    );
    c.fitted(948., 268., 302., 0, &city.sleeping_plan(id), WHITE);
    c.text(
        948.,
        289.,
        0,
        if g.settlement() && g.lesson == Some(8) {
            "Pick a name to read their journal"
        } else if g.guided() {
            "Names open journals in free play"
        } else if links.is_empty() {
            "Select a name to read a journal"
        } else {
            "Name opens journal   F# shows bed"
        },
        GOLD,
    );
}
fn inspection(c: &mut Canvas<Button>, g: &Meadow, id: Id) {
    let city = &g.city;
    match city.world.lots.get(&id).map(|l| l.kind) {
        Some(Clinic) if city.civic_plan(id).is_some() => return civic::care_site(c, g, id),

        _ => {}
    }
    let mut lines = if city.sport_at(id).is_some() {
        vec![]
    } else {
        city.bonus_lines(id)
    };
    let title = if lines.is_empty() {
        lines = city.venue_lines(id);
        if lines.is_empty() {
            return;
        }
        "Neighborhood life"
    } else {
        "Local benefits"
    };
    let y = 239.;
    let spacing = if lines.len() > 12 { 18. } else { 23. };
    let school = city
        .world
        .lots
        .get(&id)
        .is_some_and(|l| l.built() && l.kind == School)
        && g.lesson.is_none();
    let height = 53. + lines.len() as f32 * spacing + if school { 38. } else { 0. };
    ribbon::frame(c, [14., y, 318., height]);
    if school {
        if city.classrooms(id) {
            c.text(27., y + height - 34., 1, "Classrooms expanded", GOLD);
        } else {
            c.button(
                [23., y + height - 42., 298., 34.],
                "Double classrooms   350 crowns",
                Button::Civic(civic::Action::Classrooms(id)),
                false,
            );
        }
    }
    c.text(27., y + 12., 1, title, GOLD);
    for (n, line) in lines.iter().enumerate() {
        let row = y + 40. + n as f32 * spacing;
        if n % 2 == 0 {
            c.rect([21., row - 3., 302., 21.], [0.025, 0.04, 0.052]);
        }
        c.fitted(27., row, 293., 0, line, if n == 0 { GOLD } else { WHITE });
    }
}

pub fn draw(g: &mut Meadow) -> Vec<[f32; 6]> {
    if !g.guided() {
        g.alerts.sync(&g.city);
    }
    let mut c = Canvas::new(
        2. * g.scale() / g.size.0 as f32,
        2. * g.scale() / g.size.1 as f32,
    );
    let city = &g.city;
    let d = &city.total;
    if let Some(k) = g.regional_selection {
        region_map::draw(&mut c, g, k);
        g.buttons = c.buttons;
        return c.mesh;
    }
    if g.close_view() {
        observation::compact(&mut c, g);
        g.buttons = c.buttons;
        return c.mesh;
    }
    zoning::overlay(&mut c, g);
    ribbon::top(&mut c, g);
    layer_controls(&mut c, g);
    if observation::card(&mut c, g) {
        // The resident card replaces the property inspector.
    } else if inspector::draw(&mut c, g) {
        // Read-only selection owns this panel.
    } else if ribbon::standard(g) && g.tray == 5 && g.selected.is_none() {
        draw_needs(&mut c, g);
    } else if ribbon::standard(g) && g.tray < 6 && (g.selected.is_some() || g.follow.is_some()) {
        let x = 936.;
        let e = &city.world.economy;
        let selected = g
            .selected
            .map(|id| city.estate_at(id).unwrap_or_else(|| city.root(id)));
        let network = selected.and_then(|id| {
            if let Some(road) = city
                .estate_road(id)
                .or_else(|| city.service_at(id).and_then(|root| city.service_road(root)))
            {
                Some(city.network[road as usize])
            } else if city.network[id as usize] != SIZE {
                Some(city.network[id as usize])
            } else {
                city.district(id)
            }
        });
        let local = network.and_then(|net| city.districts.get(&net));
        let district = local.unwrap_or(d);
        let totals = city.planning_totals(network);
        let places = selected
            .filter(|_| g.tool == Inspect && !g.guided())
            .map(|id| city.building_places(id))
            .unwrap_or_default();
        if !places.is_empty() {
            ribbon::frame(&mut c, [x, 85., 328., 232.]);
            c.text(x + 13., 97., 1, "Building capacity", GOLD);
            for (i, (label, count)) in places.iter().enumerate() {
                let y = 133. + i as f32 * 25.;
                c.fitted(x + 13., y, 225., 0, label, WHITE);
                c.text(x + 255., y, 0, &count.to_string(), GOLD);
            }
            c.fitted(
                x + 13.,
                291.,
                302.,
                0,
                &g.building_register(selected.expect("capacity requires a selection")),
                SOFT,
            );
        } else if d.people > 0 {
            if let Some(home) = selected.filter(|id| {
                city.world
                    .lots
                    .get(id)
                    .is_some_and(|l| l.kind == Homes && l.built())
            }) {
                roster(&mut c, g, home);
            } else {
                let hungry = totals.hungry as usize;
                let box1 = [x, 85., 328., 232.];
                c.panel(box1, BG);
                c.buttons.push((box1, Ignore));
                c.text(
                    x + 13.,
                    96.,
                    1,
                    &format!(
                        "{}   /   {} residents",
                        if local.is_some() {
                            "Local roads"
                        } else {
                            "All districts"
                        },
                        district.people
                    ),
                    GOLD,
                );
                for (offset, label) in [
                    (13., "Service"),
                    (109., "Usable"),
                    (178., "Staffed"),
                    (252., "Add sites"),
                ] {
                    c.text(x + offset, 126., 0, label, SOFT);
                }
                for (i, k) in SERVICES.iter().enumerate() {
                    let y = 149. + i as f32 * 23.;
                    let row = &totals.services[i];
                    c.rect([x + 12., y + 4., 7., 8.], view::color(*k));
                    c.text(
                        x + 25.,
                        y,
                        0,
                        observer_sim::meadow::needs::category(*k),
                        WHITE,
                    );
                    c.text(x + 109., y, 0, &row.capacity.to_string(), WHITE);
                    c.text(
                        x + 178.,
                        y,
                        0,
                        &format!("{} of {}", district.staffed[i], district.open[i]),
                        WHITE,
                    );
                    c.text(
                        x + 252.,
                        y,
                        0,
                        &row.need.to_string(),
                        if row.need > 0 { GOLD } else { WHITE },
                    );
                }
                c.text(
                    x + 13.,
                    268.,
                    0,
                    &format!(
                        "Sites under construction   {}",
                        district.pending.iter().sum::<u32>()
                    ),
                    SOFT,
                );
                let blocked = e
                    .deliveries
                    .values()
                    .filter(|r| {
                        r.blocked
                            && network.is_none_or(|n| {
                                city.district(r.farm) == Some(n)
                                    || city.district(r.market) == Some(n)
                            })
                    })
                    .count();
                let status = if blocked > 0 {
                    format!("Blocked loads {blocked}  /  Check roads & lifts")
                } else if let Some(lost) = city
                    .districts
                    .get(&SIZE)
                    .filter(|d| network.is_none() && d.people > 0)
                {
                    format!("{} cut off  /  Restore gate roads", lost.people)
                } else if hungry > 0 && district.staffed[1] == 0 {
                    format!("{hungry} short of food. Connect market.")
                } else if hungry > 0 && district.staffed[0] == 0 {
                    format!("{hungry} short of food. Connect farm.")
                } else if hungry > 0 {
                    if hungry == 1 {
                        "1 household needs food".into()
                    } else {
                        format!("{hungry} households need food")
                    }
                } else {
                    format!(
                        "Vale meals   {} received   {} eaten",
                        e.received, e.consumed
                    )
                };
                c.text(
                    x + 13.,
                    290.,
                    0,
                    &status,
                    if blocked + hungry > 0 { RED } else { GOLD },
                );
            }
        }
        if let Some(id) = selected {
            if (g.tray == 0 || g.lesson.is_some())
                && !g.zone_active()
                && g.region.return_to.is_none()
            {
                inspection(&mut c, g, city.service_at(id).unwrap_or(id));
            }
            let y = if d.people > 0 || !places.is_empty() {
                327.
            } else {
                85.
            };
            let box2 = [x, y, 328., 292.];
            c.panel(box2, BG);
            c.buttons.push((box2, Ignore));
            let x = x + 13.;
            c.text(
                x,
                y + 12.,
                0,
                &city.civic_plan(id).map_or_else(
                    || {
                        if city.world.plots.contains_key(&id) {
                            return city.street_address(id);
                        }
                        format!(
                            "Selected   {}   /   {}, {}",
                            LEVELS[floor(id) as usize],
                            id % SIDE + 1,
                            id % PLANE / SIDE + 1
                        )
                    },
                    |p| {
                        format!(
                            "{}   /   {} {}",
                            p.architecture(),
                            if city.estate_at(id).is_some() {
                                "Crew"
                            } else {
                                "Serves"
                            },
                            p.public()
                        )
                    },
                ),
                GOLD,
            );
            if let Some(camp) = city
                .world
                .camp
                .as_ref()
                .filter(|party| party.site == id && !party.people.is_empty())
            {
                let stock = camp.stores;
                if let Some((who, member)) = g.follow.and_then(|focus| match focus {
                    Focus::Person(id) => camp.people.get_key_value(&id),
                    _ => None,
                }) {
                    let remaining = member.injured_until.saturating_sub(camp.hours);
                    let health = if remaining > 0 {
                        format!("Recovering {remaining}h")
                    } else {
                        format!("Fatigue {}", member.fatigue)
                    };
                    let history = camp
                        .history
                        .get(who)
                        .into_iter()
                        .flatten()
                        .rev()
                        .take(3)
                        .map(|(hour, duty)| format!("{:02}h {:?}", (hour + 8) % 24, duty))
                        .collect::<Vec<_>>()
                        .join(" / ");
                    c.fitted(
                        x,
                        y + 254.,
                        298.,
                        0,
                        &format!("{} / {:?} / {health}", member.name, member.skill),
                        WHITE,
                    );
                    c.fitted(x, y + 271., 298., 0, &history, GOLD);
                } else {
                    c.fitted(x, y + 254., 298., 0, &camp.trade_summary(), WHITE);
                    c.fitted(x, y + 271., 298., 0, &camp.outlook(), GOLD);
                }
                c.fitted(
                    x,
                    y + 36.,
                    298.,
                    0,
                    &format!(
                        "{} / {} h / {} exposed",
                        camp.scenario.label(),
                        camp.hours,
                        camp.exposed()
                    ),
                    GOLD,
                );
                c.fitted(
                    x,
                    y + 56.,
                    298.,
                    0,
                    &format!(
                        "Unpacked / Food {}  Water {}  Fuel {}  Seed {}",
                        stock.food, stock.water, stock.fuel, stock.seed
                    ),
                    WHITE,
                );
                c.fitted(
                    x,
                    y + 76.,
                    298.,
                    0,
                    &format!(
                        "{} kg packed   {} tents up   {} horses",
                        camp.cargo.kg(),
                        camp.pitched,
                        stock.horses + camp.cargo.horses
                    ),
                    WHITE,
                );
                let columns = camp.people.len().div_ceil(6).max(1);
                let width = 300. / columns as f32;
                for (i, (&who, p)) in camp.people.iter().enumerate() {
                    let f = Focus::Person(who);
                    let name = if columns > 1 {
                        p.name.split_whitespace().next().unwrap_or(&p.name)
                    } else {
                        &p.name
                    };
                    c.button(
                        [
                            x + (i / 6) as f32 * width,
                            y + 97. + (i % 6) as f32 * 26.,
                            width - 2.,
                            25.,
                        ],
                        &format!("{} / {:?}", name, p.duty),
                        Follow(f),
                        g.follow == Some(f),
                    );
                }
            } else if let Some(root) = city.service_at(id) {
                let controls = g.lesson.is_none() && city.world.services.sites[&root].progress == 6;
                let stand = controls
                    && city.sport_at(root).is_some()
                    && !city.world.services.sites[&root].grandstand;
                if stand {
                    c.button(
                        [x, y + 211., 300., 34.],
                        "Grandstand +50%   600 crowns",
                        Button::Civic(civic::Action::Stand(root)),
                        false,
                    );
                }
                if controls {
                    let mode = city.world.services.sites[&root].staffing;
                    c.button(
                        [x, y + 250., 300., 34.],
                        match mode {
                            1 => "Minimum crew / Close",
                            2 => "Closed / Reopen",
                            _ => "Full roster / Reduce crew",
                        },
                        Button::Civic(civic::Action::Staff(root)),
                        false,
                    );
                }
                for (i, s) in city
                    .service_lines(id)
                    .iter()
                    .take(if stand {
                        7
                    } else if controls {
                        9
                    } else {
                        10
                    })
                    .enumerate()
                {
                    c.text(
                        x,
                        y + 40. + i as f32 * 24.,
                        0,
                        s,
                        if i == 0 { GOLD } else { WHITE },
                    )
                }
            } else if let Some(root) = city.estate_at(id) {
                for (i, line) in city.estate_info(root).iter().take(10).enumerate() {
                    c.text(
                        x,
                        y + 40. + i as f32 * 24.,
                        usize::from(i == 0),
                        line,
                        if i == 0 { GOLD } else { WHITE },
                    );
                }
                if city.watch_worker(root).is_some() {
                    let focus = Focus::Patrol(root);
                    let active = g.follow == Some(focus);
                    c.button(
                        [x, y + 236., 200., 36.],
                        if active {
                            "Stop following"
                        } else {
                            "Follow guard"
                        },
                        Follow(focus),
                        active,
                    );
                }
            } else if let Some(l) = city.world.lots.get(&id) {
                let label = if city.extraction(id) {
                    "Extraction"
                } else {
                    l.kind.label()
                };
                let pending = network.is_none() && !l.kind.road() && waiting_for_road(city, id);
                let title = if l.kind.road() && !l.built() && city.disaster_work(id).is_none() {
                    format!("{label} / Under construction")
                } else {
                    city.world.plots.get(&id).map_or_else(
                        || label.to_owned(),
                        |p| {
                            format!(
                                "{}  {}x{}  /  {}",
                                label,
                                p.width,
                                p.depth,
                                if network.is_some() {
                                    "Road linked"
                                } else if pending {
                                    "Road pending"
                                } else {
                                    "No road"
                                }
                            )
                        },
                    )
                };
                c.text(x, y + 37., 1, &title, WHITE);
                let line = if let Some(days) = city.disaster_work(id) {
                    let status = if l.kind.road() {
                        "Freight closed"
                    } else {
                        "Ruined"
                    };
                    format!("{status} / {days} workdays left")
                } else if let Some(status) = city
                    .project_timeline(id)
                    .or_else(|| city.construction_status(id))
                {
                    status
                } else if l.kind.road() {
                    if network.is_some() {
                        "Connected road".into()
                    } else {
                        "Isolated road".into()
                    }
                } else if pending {
                    "Waiting for road construction".into()
                } else if l.progress == 0 && l.kind == Farms && city.placement(id, Farms).is_none()
                {
                    "Extend to 3x2 or 2x3 at road edge".into()
                } else if network.is_none() {
                    if l.progress > 0 {
                        "Connect a road at the gate".into()
                    } else {
                        "No frontage / Add a road here".into()
                    }
                } else if l.progress == 0 {
                    if g.paused {
                        "Ready for builders / Resume".into()
                    } else {
                        "Waiting for builders".into()
                    }
                } else if !l.built() {
                    format!("Building   {} / 6", l.progress)
                } else if l.kind == Homes {
                    let (n, _) = city.family(id);
                    let mask = city.home_ancestry(id);
                    let people = if mask.count_ones() > 1 {
                        "Mixed"
                    } else {
                        observer_sim::meadow::heritage_label(mask)
                    };
                    format!("{people} household  /  Residents {n}")
                } else if let Some((profile, _)) =
                    city.regional_call(id).filter(|_| l.kind == Commerce)
                {
                    format!(
                        "{} visitor / {}",
                        view::figures::CALIBRATION_NAMES[profile],
                        city.venue_kind(id)
                    )
                } else if city.staffed(id) {
                    let i = l.kind.service().unwrap();
                    let scope = &totals.services[i];
                    let gap = scope.demand.saturating_sub(scope.covered);
                    let capacity = if l.kind.special() {
                        city.civic_capacity(id)
                    } else {
                        city.effective_capacity(i)
                    };
                    format!("{capacity} places    Local gap {gap}")
                } else {
                    "Vacant shift / check hiring and access".into()
                };
                if let Some(lines) = city.home_proposal(id).filter(|_| !pending) {
                    for (row, text) in lines.iter().enumerate() {
                        c.fitted(
                            x,
                            y + 65. + row as f32 * 23.,
                            299.,
                            0,
                            text,
                            if row == 0 { GOLD } else { SOFT },
                        );
                    }
                } else if l.progress == 0
                    && matches!(l.kind, Farms | Commerce | Industry)
                    && network.is_some()
                    && city.disaster_work(id).is_none()
                {
                    for (row, text) in city.investment_report(id).iter().enumerate() {
                        c.fitted(
                            x,
                            y + 65. + row as f32 * 23.,
                            299.,
                            0,
                            text,
                            if row == 0 { GOLD } else { SOFT },
                        );
                    }
                    if g.paused {
                        c.text(x, y + 165., 0, "Resume for investment reviews", GOLD);
                    }
                } else {
                    c.text(x, y + 65., 0, &line, SOFT);
                }
                if l.kind.road() {
                    for (i, line) in link_status(g, id).lines().take(6).enumerate() {
                        c.text(x, y + 88. + i as f32 * 18., 0, line, GOLD);
                    }
                }
                if l.built() {
                    let stock = e.stock.get(&id).copied().unwrap_or_default();
                    let info = match l.kind {
                        Homes => format!(
                            "Meals stored   {}   {}",
                            stock,
                            if city.hungry(id) { " / Hungry" } else { "" }
                        ),
                        Commerce => format!("Food {stock} / {}", city.output_line(id)),
                        Farms | Industry => city.output_line(id),
                        _ => String::new(),
                    };
                    let production = city.production_summary(id);
                    let summary = if !production.is_empty()
                        && (matches!(l.kind, Farms | Industry | Commerce)
                            || production.starts_with("Home tailor"))
                    {
                        format!("{info} / {production}")
                    } else {
                        info
                    };
                    c.fitted(x, y + 90., 300., 0, &summary, GOLD);
                    let focus = g.follow.and_then(|f| {
                        if let Focus::Person(pid) = f {
                            e.residents.get_key_value(&pid)
                        } else {
                            None
                        }
                    });
                    if let Some((&pid, r)) = focus.or_else(|| {
                        e.residents
                            .iter()
                            .filter(|(_, r)| r.home == id || r.job == Some(id))
                            .max_by_key(|(_, r)| (r.shopping, r.job.is_some()))
                    }) {
                        let (name, memory) = city.street_story(pid).unwrap();
                        let address = city.street_address(r.home);
                        let caption = format!("{name}  /  {address}");
                        c.text(
                            x,
                            y + 110.,
                            0,
                            if super::super::ui::width(0, &caption) <= 302. {
                                &caption
                            } else {
                                &name
                            },
                            WHITE,
                        );
                        c.text(x, y + 130., 0, &city.workplace_label(pid), SOFT);
                        let action = city
                            .carrying_line(pid)
                            .unwrap_or_else(|| city.daily_action(pid).to_owned());
                        c.text(x, y + 150., 0, &action, GOLD);
                        let f = Focus::Person(pid);
                        c.button(
                            [x, y + 172., 149., 34.],
                            if g.follow == Some(f) {
                                "Stop following"
                            } else {
                                "Follow resident"
                            },
                            Follow(f),
                            g.follow == Some(f),
                        );
                        c.button(
                            [x + 155., y + 172., 144., 34.],
                            "Read journal",
                            Journal(pid),
                            false,
                        );
                        if l.kind == Homes {
                            if let Some(line) = memory {
                                c.text(x, y + 215., 0, &address, GOLD);
                                c.text(x, y + 242., 0, &line, WHITE);
                            }
                        }
                    }
                    if let Some((&farm, r)) = e
                        .deliveries
                        .iter()
                        .find(|(farm, r)| **farm == id || r.market == id || r.at == id)
                    {
                        let stage = if r.blocked {
                            "Blocked"
                        } else if r.picked {
                            "Moving"
                        } else {
                            "Reserved"
                        };
                        c.text(
                            x,
                            y + 213.,
                            0,
                            &format!("{stage}   {} meals to market", r.cargo),
                            if r.blocked { RED } else { GOLD },
                        );
                        let f = Focus::Freight(farm);
                        c.button(
                            [x, y + 235., 300., 34.],
                            if g.follow == Some(f) {
                                "Stop following"
                            } else {
                                "Follow delivery"
                            },
                            Follow(f),
                            g.follow == Some(f),
                        );
                    }
                }
            } else {
                c.text(x, y + 42., 1, ground_status(g, id), WHITE);
                if city.world.strata.trees.contains(&id) {
                    c.text(
                        x,
                        y + 76.,
                        1,
                        city.world
                            .strata
                            .names
                            .get(&id)
                            .map_or("Unnamed", String::as_str),
                        GOLD,
                    );
                    c.button([x, y + 115., 180., 34.], "Name tree", NameTree(id), false);
                }
                if !city.world.strata.trees.contains(&id) && link_status(g, id).is_empty() {
                    if let Some((hint, label, action)) = site_choice(city, id) {
                        c.text(x, y + 78., 0, hint, GOLD);
                        let rise = g.relief.rise(point(id));
                        c.text(
                            x,
                            y + 110.,
                            0,
                            &format!("{}  /  +{rise:.1} metres", city.world.landform.label()),
                            WHITE,
                        );
                        let col = id / SIDE * SIDE;
                        if let Some(bank) = (col..col + SIDE)
                            .filter(|&n| river_tile(n))
                            .min_by_key(|&n| id.abs_diff(n))
                        {
                            let side = if bank < id { "west" } else { "east" };
                            let distance = id.abs_diff(bank);
                            let note = if distance == 0 {
                                "Protected river channel".into()
                            } else {
                                format!("River  /  {distance} tiles {side}")
                            };
                            c.text(x, y + 137., 0, &note, SOFT);
                            let camp = city.world.camp.as_ref().filter(|c| !c.people.is_empty());
                            if camp.is_some_and(|c| !c.knows_land(id)) && !river_tile(id) {
                                c.text(x, y + 158., 0, "Unsurveyed land", GOLD);
                                c.fitted(
                                    x,
                                    y + 180.,
                                    295.,
                                    0,
                                    "Gatherers and scouts reveal local resources.",
                                    SOFT,
                                );
                            } else if let Some(s) = observer_sim::meadow::survey::scout(
                                city,
                                camp.map_or(id, |c| c.site),
                                id,
                                city.day() as u32,
                            ) {
                                for (i, line) in [
                                    format!(
                                        "Soil {}   Water {}   Flood {}",
                                        s.soil, s.water, s.flood
                                    ),
                                    camp.and_then(|c|c.harvest_estimate(city,id)).map_or_else(
                                        || format!("Wood {}   Food {}   Fish {}",s.timber,s.forage,s.fish),
                                        |[food,fish,game,wood]|format!("Can gather / Wood {wood} Food {food} Fish {fish} Game {game}")
                                    ),
                                    format!(
                                        "Game {}   Clay {}   Stone {}",
                                        s.game, s.clay, s.stone
                                    ),
                                ]
                                .iter()
                                .enumerate()
                                {
                                    c.fitted(x, y + 149. + i as f32 * 18., 295., 0, line, WHITE);
                                }
                                if let Some(camp) = camp {
                                    let route = camp.return_minutes(city, id).map_or_else(
                                        || "Blocked".to_string(),
                                        |m| format!("{m} min round trip"),
                                    );
                                    c.fitted(
                                        x,
                                        y + 203.,
                                        295.,
                                        0,
                                        &format!(
                                            "{route} / Slope {} / Pasture {} / Trees {}y",
                                            s.slope, s.pasture, s.forest_years
                                        ),
                                        GOLD,
                                    );
                                }
                            }
                        }
                        if g.lesson.is_none() {
                            c.button([x, y + 226., 295., 36.], label, action, false);
                        }
                    }
                }
                for (i, line) in link_status(g, id).lines().enumerate() {
                    c.text(x, y + 76. + i as f32 * 21., 0, line, GOLD);
                }
            }
        }
    }
    if let Some(step) = g.lesson {
        tutorial::draw(g, &mut c, step);
        g.buttons = c.buttons;
        return c.mesh;
    }
    let hint = if !g.message.is_empty() {
        g.message.as_str()
    } else if ribbon::standard(g) && g.tray == 13 {
        "Click a home to check its needs. Happiness updates at midnight."
    } else if ribbon::standard(g) && g.tray == 14 {
        "Select a seller or a home. Contract prices update at the next posting."
    } else if ribbon::standard(g) && g.tray == 15 {
        "Rulings affect city scores from tomorrow. Expired hearings go to the council."
    } else if ribbon::standard(g) && g.tray == 11 {
        "Choose a realm and offer terms. Review the reply before ratifying."
    } else if ribbon::standard(g) && g.tray == 12 {
        "Select a home to browse its residents. Journals follow the live town."
    } else if ribbon::standard(g) && g.tray == 10 {
        "Select a home or business to manage credit. Select a firm for ownership changes."
    } else if ribbon::standard(g) && g.tray == 9 {
        "Select a home. Weekly decisions affect jobs, neighbors and migration."
    } else if ribbon::standard(g) && g.tray == 8 {
        if g.goals == 0 {
            "Petitions are optional. Progress updates at midnight."
        } else {
            "Optional goals update at midnight. Earn titles while the city continues growing."
        }
    } else if ribbon::standard(g) && g.tray == 7 {
        "Choose one site. Local staff run it automatically once the access road is open."
    } else if ribbon::standard(g) && g.tray == 6 {
        "Use the left menu to browse. Review changes before applying."
    } else if g.studio.page == 2 {
        "Publish and open local copies or export an illustrated history."
    } else if g.studio.page != 0 {
        "Choose a template and click open land. Drag to copy roads or set banks."
    } else if g.history.page != 0 {
        "Living runs all systems. Ledger holds streets. Rewind before leaving H."
    } else if let Some(k) = g.estate {
        match k {
            CastleKind::Keep => "Click to place a Keep. Local guards patrol connected roads.",
            CastleKind::Refuge => "Click to place a Refuge. Staff open extra beds for evacuees.",
            CastleKind::Citadel => {
                "Click to place a Citadel. Staff stock supplies for nearby defenses."
            }
        }
    } else if g.breach.tab.is_some() {
        g.breach.hint()
    } else if g.tool == Inspect
        && g.build.is_none()
        && g.selected.and_then(|i| city.estate_at(i)).is_some()
    {
        "Castle staff and services run automatically. X removes the whole site."
    } else if g.lantern.tab.is_some() {
        "Tab to browse   Enter to choose   Esc to cancel   L to exit"
    } else if let Some(build) = g.build {
        match build {
            Build::Dig => "Drag from stairs to dig for stone. Add roads and zone the tunnel.",
            Build::Deck => "Drag from the stair to extend the deck. Add roads and zone homes.",
            Build::Loft => "Extend from stairs above finished buildings and roads.",
            Build::Stairs => {
                "Click to link this level to the surface. Click again to close or reopen."
            }
            Build::Lift => "Connect freight to the surface. Residents also need stairs.",
            Build::Support => "Reinforce an excavated tile for two stone.",
            Build::Tree => {
                "Click or drag on open land, vacant zones or back gardens. Remove trees to build."
            }
            Build::Protect => "Click a tree to protect it. Click again to release protection.",
            Build::Remove if g.layer == 0 => {
                "Remove an unprotected tree. Use X to erase zoning or properties."
            }
            Build::Remove => "Remove a link or unused ground. Use X to erase zoning or properties.",
        }
    } else if g.layer != 0
        && city
            .world
            .strata
            .terrain
            .range(g.layer * PLANE..(g.layer + 1) * PLANE)
            .next()
            .is_none()
    {
        "Begin with Stairs to connect this level to the surface."
    } else {
        match g.tool {
            Road | Stone if g.city.world.works.is_some() && !g.shaped() => {
                "Drag to lay out roads. Striped barriers stay until crews finish."
            }
            Road | Stone if g.layer != 0 => {
                "Drag roads across prepared ground. Zone homes along the road."
            }
            Road | Stone => {
                "Drag a road anywhere. Paint homes beside it, then press Space to grow."
            }
            Homes => "Drag beside a road. Choose who can move in under Community.",
            Farms => "Paint at least 3x2 or 2x3 by a road. Allow 4x4 for a large farm.",
            Commerce | Industry => {
                "Zone beside a road. Investors can build even when demand is low."
            }
            Clinic | School => "Place over unbuilt zones. Connect a road at the gold gate.",
            Erase => "Drag to clear land. Occupied homes and residents will be removed.",
            Inspect if g.observing() => {
                "Following resident    Wheel zoom    Middle drag to orbit    Esc to return"
            }
            Inspect => "Double-click a person to follow or a property to focus    Esc to leave",
        }
    };
    let strip = if ribbon::standard(g) || g.lantern.tab.is_some() {
        615.
    } else {
        653.
    };
    let plan;
    let hint = if let Some((a, b)) = g.stroke.zip(g.hover).filter(|_| {
        g.layer == 0
            && !g.guided()
            && g.zone.brush.habitat >= 2
            && matches!(g.tool, Homes | Farms | Commerce | Industry)
    }) {
        let preview = city.zone_plan(a, b, g.tool, g.zone.brush);
        plan = format!(
            "{} tiles / {} crowns   {}",
            preview.cells.len(),
            preview.bill,
            if preview.cells.is_empty() {
                "Choose a clear site beside a road"
            } else if city.world.finance.available() < preview.bill {
                "Insufficient funds"
            } else {
                "Release to zone and connect"
            }
        );
        &plan
    } else if let Some((a, b)) = g.stroke.zip(g.hover).filter(|_| g.tool.road()) {
        let route = g.shaped().then(|| g.paving(b));
        let bill = route
            .as_ref()
            .map_or_else(|| city.build_cost(a, b, g.tool), |r| r.bill);
        let text = if route.as_ref().is_some_and(|r| r.blocked.is_some()) {
            "Blocked   /   reroute".to_string()
        } else {
            format!(
                "{} tiles   /   {} crowns",
                route.map_or_else(|| area(a, b, g.tool).len(), |r| r.path.len()),
                bill
            )
        };
        let width = super::super::ui::width(0, &text) + 22.;
        let cam = g.surface_camera();
        let (s, r) = cam.yaw.sin_cos();
        let (h, v) = cam.pitch.sin_cos();
        let mut eye = cam.target + cam.radius * V::new(s * v, h, r * v);
        eye.y = eye.y.max(cam.eye_floor());
        let view = (cam.target - eye).normalize();
        let right = V::new(r, 0., -s);
        let offset = point(b) + V::Y * g.relief.rise(point(b)) - eye;
        let depth = offset.dot(view);
        if depth > 0.08 && ribbon::standard(g) {
            let unit = g.size.1 as f32 / (2. * g.scale() * 0.39_f32.tan() * depth);
            let x = (640. + offset.dot(right) * unit + 17.).clamp(213., 1260. - width);
            let y = (360. - offset.dot(right.cross(view)) * unit - 45.).clamp(58., 574.);
            c.rect([x - 1., y - 1., width + 2., 28.], GOLD);
            c.panel([x, y, width, 26.], BG);
            c.text(
                x + 11.,
                y + 5.,
                0,
                &text,
                if bill > city.world.finance.available() {
                    RED
                } else {
                    WHITE
                },
            );
        }
        plan = format!(
            "{}  /  {} cells  /  {} crowns    {}",
            g.tool.label(),
            area(a, b, g.tool).len(),
            bill,
            if city.world.finance.available() < bill {
                "Insufficient funds"
            } else {
                "Release to build   Right click cancels"
            }
        );
        &plan
    } else {
        hint
    };
    if g.tray == 47 && ribbon::standard(g) {
        c.panel([262., 611., 756., 28.], BG);
        c.center(
            640.,
            617.,
            0,
            "Click filters to cycle    Double-click to inspect    Ctrl+F to search    Esc to leave",
            SOFT,
        );
    } else if !buildings::shortcuts(&mut c, g) {
        let label = hint.chars().take(86).collect::<String>();
        let w = (super::super::ui::width(0, &label) + 32.).min(920.);
        let rect = [640. - w * 0.5, strip, w, 24.];
        c.panel(rect, BG);
        c.center(
            640.,
            strip + 4.,
            0,
            &label,
            if g.tool == Erase { RED } else { SOFT },
        );
    }
    inspector::return_button(&mut c, g);
    people::notice(&mut c, g);
    floors::draw(&mut c, g);
    observation::tooltip(&mut c, g);
    discovery::draw(&mut c, g);
    work_panel::draw(&mut c, g);
    finder::draw(&mut c, g);
    access::controls(&mut c, g);
    atlas::draw(&mut c, g);
    pioneers::draw(&mut c, g);
    g.buttons = c.buttons;
    c.mesh
}

#[test]
fn council_and_treasury_share_selection_and_allow_policy_changes() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.act(Tray(6));
    let site = tile(42, 41).unwrap();
    g.commit(site, site);
    g.act(Tray(9));
    assert_eq!(g.selected, Some(site));
    draw(&mut g);
    assert_eq!(
        g.buttons
            .iter()
            .filter(|(_, b)| matches!(b, Council(_)))
            .count(),
        7
    );
    let before = g.city.world.society.clone();
    g.act(Council(society::Action::Border));
    assert_ne!(g.city.world.society, before);
    g.act(Undo);
    assert_eq!(g.city.world.society, before);
    g.act(Tray(8));
    for page in 0..9 {
        g.act(GoalsPage(page));
        draw(&mut g);
        assert_eq!(g.goals, page);
        assert_eq!(
            g.buttons
                .iter()
                .filter(|(bounds, b)| bounds[0] < 225. && matches!(b, GoalsPage(_)))
                .count(),
            9
        );
    }
}
#[test]
fn local_scores_rotate_and_bad_input_is_preserved() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let dir = std::env::temp_dir().join(format!("vale-scores-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    for _ in 0..13 {
        g.store_score(&dir).unwrap();
    }
    let scores = Meadow::scores(&dir).unwrap();
    assert_eq!(scores.len(), 12);
    assert_eq!(scores[0].0, 2);
    assert_eq!(scores[11].0, 13);
    let file = dir.join("scores.json");
    std::fs::write(&file, "bad").unwrap();
    assert!(g.store_score(&dir).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "bad");
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
#[test]
fn journals_follow_live_residents_and_treaties_can_be_undone() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_diplomacy");
    let before = g.city.world.diplomacy.clone();
    g.act(Foreign(diplomacy::Action::Accept));
    assert_ne!(g.city.world.diplomacy, before);
    g.act(Undo);
    assert_eq!(g.city.world.diplomacy, before);
    g.act(Tray(12));
    draw(&mut g);
    let id = g.city.journal_id(None, 0).unwrap();
    let follow = Follow(Focus::Person(id));
    assert!(g.buttons.iter().any(|(_, b)| *b == follow));
    g.act(follow);
    assert!(g.follow == Some(Focus::Person(id)));
    g.act(NextResident);
    assert!(g.follow.is_none());
    assert_ne!(g.city.journal_id(None, g.resident_index), Some(id));
}
#[test]
fn estate_map_buttons_keep_selection() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.city.start_residential_growth();
    let a = tile(44, 46).unwrap();
    g.city.author(creator::Action::Village, a, a).unwrap();
    for _ in 0..720 {
        g.city.step();
    }
    let home = g.city.world.economy.residents.values().next().unwrap().home;
    g.selected = Some(home);
    g.act(Tray(42));
    for i in [206, 42, 201, 202, 203, 204, 205, 42] {
        draw(&mut g);
        let button = Tray(i);
        assert!(g.buttons.iter().any(|(_, b)| *b == button));
        g.act(button);
        assert_eq!(g.selected, Some(home));
        assert_eq!(g.tray, i);
    }
}
#[test]
fn all_layer_tools_have_clickable_centers() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    for layer in 0..4 {
        g.layer = layer;
        let mut actions = Vec::new();
        for tray in 0..=12 {
            g.tray = tray;
            draw(&mut g);
            for &(_, b) in &g.buttons {
                if !actions.contains(&b) {
                    actions.push(b)
                }
            }
            for ([x, y, w, h], button) in g.buttons.clone() {
                if button != Ignore {
                    g.cursor = (x + w / 2., y + h / 2.);
                    assert!(
                        g.button() == Some(button),
                        "Layer {layer}, target at {x}, {y}"
                    );
                }
            }
        }
        assert_eq!(actions.iter().filter(|a| matches!(a, Tool(_))).count(), 10);
        assert_eq!(actions.iter().filter(|a| matches!(a, Level(_))).count(), 4);
        assert_eq!(
            actions.iter().filter(|a| matches!(a, Elevate(_))).count(),
            3
        );
        assert_eq!(
            actions.iter().filter(|a| matches!(a, Estate(_))).count(),
            // The citywide defence shortcut returns to the surface.
            if layer == 0 { 3 } else { 1 }
        );
    }
}

#[test]
fn street_story_follows_the_selected_person() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let pos = tile(44, 46).unwrap();
    c.author(creator::Action::Village, pos, pos)?;
    for _ in 0..1440 {
        c.step();
    }
    let mut g = Meadow::from_city(c);
    let pid = *g.city.world.economy.residents.keys().next_back().unwrap();
    let (name, memory) = g.city.street_story(pid).unwrap();
    g.act(Journal(pid));
    assert_eq!(g.tray, 12);
    let lines = g.city.journal_lines(g.selected, g.resident_index);
    assert!(lines[0].starts_with(&name));
    assert!(memory.is_some());
    assert_eq!(g.city.journal_id(g.selected, g.resident_index), Some(pid));
    Ok(())
}

#[test]
fn household_roster_pages_to_last_temporary_sleeper() -> Result<(), String> {
    let mut g = Meadow::from_city(City::house_walk([36, 12, 16, 30, 24])?);
    let home = tile(59, 47).unwrap();
    g.selected = Some(home);
    g.tool = Inspect;
    g.tray = 0;
    let residents = g.city.sleeping_order(home);
    assert!(residents.len() > 6);
    draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| *b == SleepPage(home, 1)));
    g.act(SleepPage(home, 1));
    draw(&mut g);
    let last = *residents.last().unwrap();
    assert!(g.buttons.iter().any(|(_, b)| *b == Journal(last)));
    assert_eq!(g.city.sleep_report(last).0, "Mat");
    Ok(())
}

#[test]
fn household_roster_routes_to_each_journal() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    let pos = tile(44, 46).unwrap();
    c.author(creator::Action::Village, pos, pos)?;
    for _ in 0..360 {
        c.step();
    }
    let home = c.world.economy.residents.values().next().unwrap().home;
    let ids: Vec<_> = c
        .world
        .economy
        .residents
        .iter()
        .filter_map(|(&i, r)| (r.home == home).then_some(i))
        .collect();
    let mut g = Meadow::from_city(c);
    g.selected = Some(home);
    g.tray = 0;
    g.tool = Inspect;
    draw(&mut g);
    for pid in ids.into_iter().take(6) {
        let ([x, y, w, h], _) = g
            .buttons
            .iter()
            .find(|(bounds, action)| {
                bounds[0] > 930. && bounds[1] < 320. && *action == Journal(pid)
            })
            .unwrap();
        g.cursor = (*x + *w / 2., *y + *h / 2.);
        assert!(g.button() == Some(Journal(pid)));
    }
    Ok(())
}
