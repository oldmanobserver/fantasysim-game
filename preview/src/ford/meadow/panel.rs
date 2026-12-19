use super::super::ui::{Canvas, BG, GOLD, PANEL, RED, SOFT, WHITE};
use super::*;
use Button::*;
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
        (200., "POPULATION", d.people.to_string()),
        (323., "HOMES", d.households.to_string()),
        (409., "HUMANS", (d.people - d.dwarves).to_string()),
        (505., "DWARVES", d.dwarves.to_string()),
        (612., "DAY", (1 + city.world.ticks / 120).to_string()),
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
    let tools = [
        Road, Stone, Homes, Commerce, Industry, Farms, Clinic, School, Erase, Inspect,
    ];
    let labels = ["1", "2", "3", "4", "5", "6", "7", "8", "X", "I"];
    let mut y = 94.;
    c.panel([16., 85., 181., 500.], BG);
    c.buttons.push(([16., 85., 181., 500.], Ignore));
    for (i, k) in tools.into_iter().enumerate() {
        if let Some(title) = match i {
            0 => Some("ROADS"),
            2 => Some("ZONES"),
            6 => Some("SPECIAL BUILDINGS"),
            8 => Some("TOOLS"),
            _ => None,
        } {
            c.text(28., y, 0, title, GOLD);
            y += 25.;
        }
        c.button(
            [26., y, 161., 33.],
            &format!(
                "{}   {}",
                labels[i],
                match k {
                    Clinic | School => {
                        let (w, d) = city.civic[usize::from(k == School)];
                        format!("{} {w}x{d}", k.label())
                    }

                    _ => k.label().to_owned(),
                }
            ),
            Tool(k),
            g.tool == k,
        );
        c.rect([26., y, 6., 33.], view::color(k));
        y += 38.;
    }
    let x = 936.;
    let e = &city.world.economy;
    let selected = g.selected.map(|id| city.root(id));
    let network = selected.and_then(|id| {
        if city.network[id as usize] != SIZE {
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
            format!("Blocked loads {blocked}  /  Repair roads")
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
            &format!("PARCEL {id}    /    {} , {}", id % SIDE + 1, id / SIDE + 1),
            GOLD,
        );
        if let Some(l) = city.world.lots.get(&id) {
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
            } else if l.progress == 0 && l.kind == Farms && city.placement(id, Farms).is_none() {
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
                    if dwarf { "Dwarf" } else { "Human" }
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
                    let job = r.job.map_or("No job".into(), |j| format!("Job {j}"));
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
                        &format!("{action}  /  Home {}  /  {} meals held", r.home, r.basket),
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
            c.text(x, y + 42., 1, "Open land", WHITE);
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
    } else {
        match g.tool {
            Road | Stone => {
                "Drag a road anywhere. Paint homes beside it, then press Space to grow."
            }
            Homes => "Drag beside a road. Families arrive automatically when time runs.",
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
        if g.tool == Erase { RED } else { WHITE },
    );
    c.text(21.,685.,0,"Right drag   Pan       Middle drag   Orbit & tilt       Wheel   Zoom       Space   Time       Ctrl+Z / Y   Undo / redo",SOFT);
    c.button([896., 651., 107., 44.], "Q   Left", Turn(-1), false);
    c.button([1010., 651., 110., 44.], "E   Right", Turn(1), false);
    c.button([1127., 651., 133., 44.], "R   Reset", Reset, false);
    c.button(
        [16., 594., 181., 32.],
        "F4   Three districts",
        District(district::Command::Switch),
        false,
    );
    g.buttons = c.buttons;
    c.mesh
}
