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
                    Clinic => "Clinic 2x2",
                    School => "School 3x2",
                    _ => k.label(),
                }
            ),
            Tool(k),
            g.tool == k,
        );
        c.rect([26., y, 6., 33.], view::color(k));
        y += 38.;
    }
    let x = 1020.;
    if d.people > 0 {
        c.panel([x, 85., 244., 219.], BG);
        c.buttons.push(([x, 85., 244., 219.], Ignore));
        c.text(x + 16., 99., 0, "RESIDENT NEEDS", GOLD);
        for (i, k) in SERVICES.iter().enumerate() {
            let y = 133. + i as f32 * 32.;
            c.rect([x + 16., y + 4., 9., 9.], view::color(*k));
            c.text(
                x + 36.,
                y,
                1,
                ["Food", "Shops", "Workshops", "Health", "Education"][i],
                WHITE,
            );
            let n = d.needs[i];
            c.text(
                x + 146.,
                y,
                0,
                &if n > 0 {
                    format!("+{n}")
                } else if d.pending[i] > 0 {
                    "Building".into()
                } else if d.open[i] == 0 {
                    "Low".into()
                } else {
                    "Met".into()
                },
                if n > 0 { GOLD } else { SOFT },
            );
        }
    }
    if let Some(id) = g.selected.map(|i| city.root(i)) {
        let y = if d.people > 0 { 319. } else { 85. };
        c.panel([x, y, 244., 221.], BG);
        c.buttons.push(([x, y, 244., 221.], Ignore));
        c.text(
            x + 16.,
            y + 13.,
            0,
            &format!("PARCEL   {}  /  {}", id % SIDE + 1, id / SIDE + 1),
            GOLD,
        );
        if let Some(l) = city.world.lots.get(&id) {
            let title = city.world.plots.get(&id).map_or_else(
                || l.kind.label().to_owned(),
                |p| format!("{}  {}x{}", l.kind.label(), p.width, p.depth),
            );
            c.text(x + 16., y + 37., 3, &title, WHITE);
            let line = if l.kind.road() {
                "Road network".into()
            } else if l.kind == Farms && l.progress == 0 && city.placement(id, Farms).is_none() {
                "Needs 3x2 by road".into()
            } else if city.door(id).is_none() {
                "Needs a road".into()
            } else if !l.built() {
                if l.progress == 0 {
                    "Waiting for demand".into()
                } else {
                    format!("Building   {} / 6", l.progress)
                }
            } else if l.kind == Homes {
                let (n, dwarf) = city.family(id);
                format!(
                    "{} household   /   {n}",
                    if dwarf { "Dwarf" } else { "Human" }
                )
            } else {
                format!(
                    "Serves {} residents",
                    city.capacity[l.kind.service().unwrap()]
                )
            };
            c.text(x + 16., y + 81., 1, &line, SOFT);
            if let Some(net) = if l.kind.road() {
                Some(city.network[id as usize])
            } else {
                city.district(id)
            } {
                c.text(
                    x + 16.,
                    y + 110.,
                    0,
                    &format!("{} people on this network", city.districts[&net].people),
                    GOLD,
                );
                let district = &city.districts[&net];
                let gaps: Vec<_> = SERVICES
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| district.needs[*i] > 0)
                    .map(|(_, k)| k.label())
                    .collect();
                c.text(x + 16., y + 140., 0, "LOCAL NEEDS", GOLD);
                if gaps.is_empty() {
                    c.text(x + 16., y + 164., 1, "No unmet demand", SOFT);
                } else {
                    for (j, row) in gaps.chunks(2).enumerate() {
                        c.text(
                            x + 16.,
                            y + 161. + j as f32 * 17.,
                            0,
                            &row.join("  /  "),
                            WHITE,
                        );
                    }
                }
            }
        } else {
            c.text(x + 16., y + 45., 3, "Open land", WHITE)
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
            Clinic | School => "Click one clear roadside corner. Red means blocked.",
            Erase => "Drag to clear land. Occupied homes and residents will be removed.",
            Inspect => "Click a building, zone or road to inspect it.",
        }
    };
    c.text(
        116.,
        648.,
        2,
        &hint.chars().take(80).collect::<String>(),
        if g.tool == Erase { RED } else { WHITE },
    );
    c.text(21.,685.,0,"Right drag   Pan       Middle drag   Orbit & tilt       Wheel   Zoom       Space   Time       Ctrl+Z / Y   Undo / redo",SOFT);
    c.button([896., 651., 107., 44.], "Q   Left", Turn(-1), false);
    c.button([1010., 651., 110., 44.], "E   Right", Turn(1), false);
    c.button([1127., 651., 133., 44.], "R   Reset", Reset, false);
    g.buttons = c.buttons;
    c.mesh
}
