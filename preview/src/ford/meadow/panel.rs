use super::super::ui::{Canvas, BG, GOLD, PANEL, RED, SOFT, WHITE};
use super::*;
use Button::*;
const LEVELS: [&str; 4] = ["Surface", "Mine", "Canopy", "Loft"];

fn layer_controls(c: &mut Canvas<Button>, g: &Meadow) {
    let city = &g.city;
    let tab = [248., 82., 658., 76.];
    c.panel(tab, BG);
    c.buttons.push((tab, Ignore));
    for (i, label) in ["F6   Surface", "F7   Mine", "F8   Canopy", "F10   Loft"]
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
    if g.lantern.tab.is_none() && g.breach.tab.is_none() {
        c.button(
            [434., 203., 180., 33.],
            "J   Creator",
            Studio(studio::Command::Toggle),
            g.studio.draft.is_some(),
        );
        c.button(
            [248., 203., 180., 33.],
            "H   Generations",
            History(history::Action::Toggle),
            false,
        );
    }
    if g.lantern.tab.is_none() {
        breach::controls(c, g);
        if g.breach.tab.is_some() {
            return;
        }
    }
    lantern::controls(c, g);
    if g.lantern.tab.is_some() {
        return;
    }
    let area = [16., 82., 206., 539.];
    c.panel(area, BG);
    c.buttons.push((area, Ignore));
    let actions: &[(Build, &str)] = match g.layer {
        1 => &[
            (Build::Stairs, "Stairs"),
            (Build::Lift, "Lift"),
            (Build::Dig, "Dig"),
            (Build::Support, "Support"),
            (Build::Remove, "Remove"),
        ],
        2 => &[
            (Build::Stairs, "Stairs"),
            (Build::Lift, "Lift"),
            (Build::Deck, "Deck"),
            (Build::Remove, "Remove"),
        ],
        3 => &[
            (Build::Stairs, "Stairs"),
            (Build::Lift, "Lift"),
            (Build::Loft, "Loft"),
            (Build::Remove, "Remove"),
        ],
        _ => &[
            (Build::Tree, "Plant"),
            (Build::Protect, "Protect"),
            (Build::Remove, "Remove"),
        ],
    };
    c.text(
        26.,
        91.,
        0,
        match g.layer {
            0 => "TREES",
            1 => "MINE WORKS",
            2 => "CANOPY WORKS",
            _ => "UPPER FLOOR",
        },
        GOLD,
    );
    let mut y = 113.;
    for (index, &(build, label)) in actions.iter().enumerate() {
        let wide = index + 1 == actions.len() && index % 2 == 0;
        c.button(
            [
                26. + (index % 2) as f32 * 95.,
                y,
                if wide { 186. } else { 91. },
                30.,
            ],
            label,
            BuildTool(build),
            g.build == Some(build),
        );
        if wide || index % 2 == 1 {
            y += 34.;
        }
    }
    c.button(
        [26., y, 186., 30.],
        &format!("Policy   /   {}", city.policy(g.layer)),
        Policy,
        false,
    );
    y += if g.layer == 0 { 34. } else { 39. };
    let surface = g.layer == 0;
    let pitch = if surface { 28. } else { 33. };
    let height = pitch - 3.;
    let tools = [
        Road, Stone, Homes, Commerce, Industry, Farms, Clinic, School, Erase, Inspect,
    ];
    let labels = ["1", "2", "3", "4", "5", "6", "7", "8", "X", "I"];
    for (i, k) in tools.into_iter().enumerate() {
        if surface && i == 8 {
            c.text(26., y, 0, "CASTLES", GOLD);
            y += 19.;
            for (index, &(kind, label)) in CASTLES.iter().enumerate() {
                let key = ["9", "0", "K"][index];
                c.button(
                    [26., y, 186., height],
                    &format!("{key}  {label}"),
                    Estate(kind),
                    g.estate == Some(kind),
                );
                c.rect(
                    [26., y, 5., height],
                    [[0.31, 0.57, 0.94], [0.29, 0.83, 0.62], [0.96, 0.46, 0.14]][index],
                );
                y += pitch;
            }
        }
        if let Some(title) = match i {
            0 => Some("ROADS"),
            2 => Some("ZONES"),
            6 => Some("SPECIAL BUILDINGS"),
            8 => Some("TOOLS"),
            _ => None,
        } {
            c.text(26., y, 0, title, GOLD);
            y += if surface { 19. } else { 21. };
        }
        let name = match k {
            Clinic | School => {
                let (w, d) = city.civic[usize::from(k == School)];
                format!("{} {w}x{d}", k.label())
            }
            Road => "Dirt".into(),
            Stone => "Stone".into(),
            _ => k.label().to_owned(),
        };
        let pair = !(2..8).contains(&i);
        let x = if pair && i % 2 == 1 { 121. } else { 26. };
        c.button(
            [x, y, if pair { 91. } else { 186. }, height],
            &format!("{}  {name}", labels[i]),
            Tool(k),
            g.estate.is_none() && g.build.is_none() && g.tool == k,
        );
        c.rect([x, y, 5., height], view::color(k));
        if !pair || i % 2 == 1 {
            y += pitch;
        }
    }
}

fn ground_status(g: &Meadow, id: Id) -> &'static str {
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

pub fn draw(g: &mut Meadow) -> Vec<[f32; 6]> {
    let mut c = Canvas::new(
        2. * g.scale() / g.size.0 as f32,
        2. * g.scale() / g.size.1 as f32,
    );
    let city = &g.city;
    let d = &city.total;
    c.panel([0., 0., 1280., 68.], BG);
    c.buttons.push(([0., 0., 1280., 68.], Ignore));
    c.rect([0., 66., 1280., 2.], GOLD);
    c.text(21., 7., 3, "Alder Vale", WHITE);
    c.text(22., 41., 0, "FREE BUILD    /    96 x 96", GOLD);
    for (x, title, v) in [
        (200., "PEOPLE", d.people.to_string()),
        (280., "HOMES", d.households.to_string()),
        (360., "HUMANS", (d.people - d.dwarves - d.elves).to_string()),
        (447., "DWARVES", d.dwarves.to_string()),
        (540., "ELVES", d.elves.to_string()),
        (620., "DAY", city.day().to_string()),
    ] {
        c.text(x, 12., 0, title, GOLD);
        c.text(x, 34., 2, &v, WHITE)
    }
    c.button(
        [694., 13., 107., 40.],
        if g.paused { "Resume" } else { "Pause" },
        Play,
        g.paused,
    );
    c.button(
        [808., 13., 57., 40.],
        &format!("{}x", g.speed),
        Speed,
        false,
    );
    c.button([878., 13., 88., 40.], "Undo", Undo, false);
    c.button([973., 13., 79., 40.], "Redo", Redo, false);
    c.button([1067., 13., 90., 40.], "Save F5", Save, false);
    c.button([1164., 13., 95., 40.], "Load F9", Load, false);
    layer_controls(&mut c, g);
    if g.studio.page == 0
        && g.history.page == 0
        && g.lantern.tab.is_none()
        && g.breach.tab.is_none()
    {
        let x = 936.;
        let e = &city.world.economy;
        let selected = g
            .selected
            .map(|id| city.estate_at(id).unwrap_or_else(|| city.root(id)));
        let network = selected.and_then(|id| {
            if let Some(road) = city.estate_road(id) {
                Some(city.network[road as usize])
            } else if city.network[id as usize] != SIZE {
                Some(city.network[id as usize])
            } else {
                city.district(id)
            }
        });
        let local = network.and_then(|net| city.districts.get(&net));
        if d.people > 0 {
            let district = local.unwrap_or(d);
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
                (110., "Places"),
                (174., "Staff"),
                (223., "Build"),
                (277., "Need"),
            ] {
                c.text(x + offset, 126., 0, label, SOFT);
            }
            for (i, k) in SERVICES.iter().enumerate() {
                let y = 149. + i as f32 * 23.;
                c.rect([x + 12., y + 4., 7., 8.], view::color(*k));
                c.text(
                    x + 25.,
                    y,
                    0,
                    ["Farm", "Market", "Workshop", "Clinic", "School"][i],
                    WHITE,
                );
                for (offset, value) in [
                    (110., (district.staffed[i] * city.capacity[i]).to_string()),
                    (
                        174.,
                        format!("{}/{}", district.staffed[i], district.open[i]),
                    ),
                    (223., district.pending[i].to_string()),
                    (277., district.needs[i].to_string()),
                ] {
                    c.text(
                        x + offset,
                        y,
                        0,
                        &value,
                        if offset == 277. && district.needs[i] > 0 {
                            GOLD
                        } else {
                            WHITE
                        },
                    );
                }
            }
            c.text(
                x + 13.,
                268.,
                0,
                "Build = pending    /    Need = extra sites",
                SOFT,
            );
            let blocked = e
                .deliveries
                .values()
                .filter(|r| {
                    r.blocked
                        && network.is_none_or(|n| {
                            city.district(r.farm) == Some(n) || city.district(r.market) == Some(n)
                        })
                })
                .count();
            let hungry = city
                .world
                .plots
                .keys()
                .filter(|&&id| {
                    city.world.lots[&id].kind == Homes
                        && city.world.lots[&id].built()
                        && city.hungry(id)
                        && network.is_none_or(|n| city.district(id) == Some(n))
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
                format!("{hungry} hungry homes / Connect market")
            } else if hungry > 0 && district.staffed[0] == 0 {
                format!("{hungry} hungry homes / Connect farm")
            } else if hungry > 0 {
                format!("{hungry} hungry homes  /  Check market")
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
        if let Some(id) = selected {
            let y = if d.people > 0 { 327. } else { 85. };
            let box2 = [x, y, 328., 292.];
            c.panel(box2, BG);
            c.buttons.push((box2, Ignore));
            let x = x + 13.;
            c.text(
                x,
                y + 12.,
                0,
                &format!(
                    "{}   /   Parcel {id}   /   {}, {}",
                    LEVELS[floor(id) as usize],
                    id % SIDE + 1,
                    id % PLANE / SIDE + 1
                ),
                GOLD,
            );
            if let Some(root) = city.estate_at(id) {
                for (i, line) in city.estate_info(root).iter().take(10).enumerate() {
                    c.text(
                        x,
                        y + 40. + i as f32 * 24.,
                        usize::from(i == 0),
                        line,
                        if i == 0 { GOLD } else { WHITE },
                    );
                }
                if city.world.castle.estates[&root].patrol.is_some() {
                    let focus = Focus::Patrol(root);
                    let active = g.follow == Some(focus);
                    c.button(
                        [x, y + 236., 200., 36.],
                        if active {
                            "Stop following"
                        } else {
                            "Follow patrol"
                        },
                        Follow(focus),
                        active,
                    );
                }
            } else if let Some(l) = city.world.lots.get(&id) {
                let title = city.world.plots.get(&id).map_or_else(
                    || l.kind.label().to_owned(),
                    |p| {
                        format!(
                            "{}  {}x{}  /  Gate {}",
                            l.kind.label(),
                            p.width,
                            p.depth,
                            p.front
                        )
                    },
                );
                c.text(x, y + 37., 1, &title, WHITE);
                let line = if l.kind.road() {
                    format!("Road network {}", network.unwrap_or(SIZE))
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
                    if l.kind
                        .service()
                        .is_some_and(|i| local.is_some_and(|d| d.needs[i] == 0))
                    {
                        "No local demand / Add homes".into()
                    } else if g.paused {
                        "Ready for builders / Resume".into()
                    } else {
                        "Waiting for builders".into()
                    }
                } else if !l.built() {
                    format!("Building   {} / 6", l.progress)
                } else if l.kind == Homes {
                    let (n, dwarf) = city.family(id);
                    format!(
                        "{} household  /  Residents {n}",
                        if city.mixed(id) {
                            "Mixed"
                        } else if city.elves(id) {
                            "Elf"
                        } else if dwarf {
                            "Dwarf"
                        } else {
                            "Human"
                        }
                    )
                } else if city.staffed(id) {
                    let i = l.kind.service().unwrap();
                    let gap = local.map_or(0, |d| {
                        d.people.saturating_sub(d.staffed[i] * city.capacity[i])
                    });
                    format!("{} places  /  {gap} unserved locally", city.capacity[i])
                } else {
                    "No worker / Connect more homes".into()
                };
                c.text(x, y + 65., 0, &line, SOFT);
                if l.kind.road() {
                    for (i, line) in link_status(g, id).lines().take(6).enumerate() {
                        c.text(x, y + 88. + i as f32 * 18., 0, line, GOLD);
                    }
                }
                if l.built() {
                    let stock = e.stock.get(&id).copied().unwrap_or_default();
                    let info = match l.kind {
                        Homes | Farms | Commerce => format!(
                            "Meals stored   {}   {}",
                            stock,
                            if l.kind == Homes && city.hungry(id) {
                                " / Hungry"
                            } else {
                                ""
                            }
                        ),
                        Industry => format!("Tools {}  /  Farm repairs {}", e.tools, e.repairs),
                        _ => String::new(),
                    };
                    c.text(x, y + 90., 0, &info, GOLD);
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
                        let job = city.castle_job(pid).map_or_else(
                            || r.job.map_or("No job".into(), |j| format!("Job {j}")),
                            |k| format!("{k:?} staff"),
                        );
                        c.text(
                            x,
                            y + 113.,
                            0,
                            &format!("Resident {pid}   /   {job}"),
                            WHITE,
                        );
                        let action = if r.blocked {
                            "Blocked"
                        } else if r.shopping {
                            "Shopping"
                        } else if r.at == r.next {
                            "At rest"
                        } else {
                            "Walking"
                        };
                        c.text(
                            x,
                            y + 135.,
                            0,
                            &format!("{action}  /  Home {}  /  {} meals", r.home, r.basket),
                            SOFT,
                        );
                        let f = Focus::Person(pid);
                        c.button(
                            [x, y + 158., 300., 34.],
                            if g.follow == Some(f) {
                                "Stop following"
                            } else {
                                "Follow resident"
                            },
                            Follow(f),
                            g.follow == Some(f),
                        );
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
                            y + 205.,
                            0,
                            &format!("{stage}   {} meals   {farm} > {}", r.cargo, r.market),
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
                for (i, line) in link_status(g, id).lines().enumerate() {
                    c.text(x, y + 76. + i as f32 * 21., 0, line, GOLD);
                }
            }
        }
    }
    c.panel([0., 632., 1280., 88.], BG);
    c.buttons.push(([0., 632., 1280., 88.], Ignore));
    c.rect([0., 632., 1280., 2.], PANEL);
    c.text(
        21.,
        648.,
        2,
        if g.paused { "PAUSED" } else { "RUNNING" },
        if g.paused { GOLD } else { SOFT },
    );
    let hint = if !g.message.is_empty() {
        g.message.as_str()
    } else if g.studio.page == 2 {
        "Publish and open local copies or export an illustrated history."
    } else if g.studio.page != 0 {
        "Choose a template and click open land. Drag to copy roads or set banks."
    } else if g.history.page != 0 {
        "Select a home for its lineage. Jumps hold street activity still."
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
        "Choose a tool, then click the map. L or Esc returns to building."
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
            Build::Tree => "Plant a tree on the surface.",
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
            Road | Stone if g.layer != 0 => {
                "Drag roads across prepared ground. Zone homes along the road."
            }
            Road | Stone => {
                "Drag a road anywhere. Paint homes beside it, then press Space to grow."
            }
            Homes => "Drag beside a road. Policy sets which households can move in.",
            Farms => "Paint at least 3x2 or 2x3 by a road. Allow 4x4 for a large farm.",
            Commerce | Industry => {
                "Drag a zone beside a road. Local demand determines when it develops."
            }
            Clinic | School => "Place over unbuilt zones. Connect a road at the gold gate.",
            Erase => "Drag to clear land. Occupied homes and residents will be removed.",
            Inspect => "Inspect a home to follow a resident or a farm to track freight.",
        }
    };
    c.text(
        116.,
        648.,
        1,
        &hint.chars().take(80).collect::<String>(),
        if g.build == Some(Build::Remove) || g.build.is_none() && g.tool == Erase {
            RED
        } else {
            WHITE
        },
    );
    c.text(21.,685.,0,"Right drag   Pan       Middle drag   Orbit & tilt       Wheel   Zoom       Space   Time       Ctrl+Z / Y   Undo / redo",SOFT);
    c.button([896., 651., 107., 44.], "Q   Left", Turn(-1), false);
    c.button([1010., 651., 110., 44.], "E   Right", Turn(1), false);
    c.button([1127., 651., 133., 44.], "R   Reset", Reset, false);
    access::controls(&mut c, g);
    g.buttons = c.buttons;
    c.mesh
}

#[test]
fn all_layer_tools_have_clickable_centers() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    for layer in 0..4 {
        g.layer = layer;
        draw(&mut g);
        assert_eq!(
            g.buttons
                .iter()
                .filter(|(_, b)| matches!(b, Level(_)))
                .count(),
            4
        );
        assert_eq!(
            g.buttons
                .iter()
                .filter(|(_, b)| matches!(b, Tool(_)))
                .count(),
            10
        );
        assert_eq!(
            g.buttons
                .iter()
                .filter(|(_, b)| matches!(b, Estate(_)))
                .count(),
            if layer == 0 { 3 } else { 0 }
        );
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
}
