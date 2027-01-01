use super::*;
use crate::ford::ui::{width, PANEL};
use observer_sim::meadow::needs::{Need, Plan, Priority};

fn shortcut(action: Plan) -> (Button, &'static str) {
    match action {
        Plan::Zone(kind) => (
            Tool(kind),
            match kind {
                Homes => "Zone homes",
                Farms => "Zone farms",
                Commerce => "Zone commerce",
                Industry => "Zone industry",
                _ => kind.label(),
            },
        ),
        Plan::Service(kind) => (Facility(kind), kind.label()),
        Plan::Castle(kind) => (
            Estate(kind),
            match kind {
                CastleKind::Keep => "Keep",
                CastleKind::Refuge => "Refuge",
                CastleKind::Citadel => "Citadel",
            },
        ),
    }
}

fn status(row: &Need) -> (&'static str, [f32; 3]) {
    match row.priority {
        Priority::Covered => ("Covered", [0.21, 0.8, 0.59]),
        Priority::Optional => ("Optional", SOFT),
        Priority::Consider => ("Review", GOLD),
        Priority::Shortage => ("Shortage", RED),
    }
}

pub(in crate::ford::meadow) fn draw_needs(c: &mut Canvas<Button>, g: &Meadow) {
    let rows = g.city.city_needs();
    let x = 654.;
    ribbon::frame(c, [x, 64., 612., 526.]);
    c.text(x + 15., 76., 2, "City needs", GOLD);
    let f = &g.city.world.finance;
    c.fitted(
        x + 154.,
        78.,
        300.,
        0,
        &format!("{} residents   Budget {:+}/day", g.city.total.people, f.net),
        if f.net < 0 { RED } else { WHITE },
    );
    c.button([x + 462., 72., 136., 25.], "Home details", Tray(18), false);
    for (offset, label) in [
        (26., "Category"),
        (161., "Status"),
        (246., "Current conditions"),
        (470., "Open tool"),
    ] {
        c.text(x + offset, 106., 0, label, SOFT);
    }
    let waiting = g.city.world.society.waiting_families() > 0;
    let mut focus = None;
    for (index, row) in rows.iter().enumerate() {
        let y = 128. + index as f32 * 29.;
        let (action, title) = shortcut(row.action);
        let (cx, cy) = g.cursor;
        let hover = (x + 9. ..x + 603.).contains(&cx) && (y..y + 28.).contains(&cy);
        if hover {
            focus = Some(row);
        }
        let bg = if hover {
            [0.1, 0.11, 0.11]
        } else if index % 2 == 0 {
            PANEL
        } else {
            BG
        };
        c.panel([x + 9., y, 594., 28.], bg);
        let (label, tint) = status(row);
        if let Plan::Zone(zone) = row.action {
            c.rect([x + 13., y + 9., 8., 9.], view::color(zone));
        }
        c.text(x + 26., y + 6., 0, row.category, WHITE);
        c.text(x + 161., y + 6., 0, label, tint);
        c.text(x + 246., y + 6., 0, &row.reason, WHITE);
        let housing = waiting && matches!(row.action, Plan::Zone(Homes));
        c.button(
            [x + 462., y + 1., 136., 26.],
            title,
            action,
            housing || (hover && !waiting),
        );
    }
    c.panel([x + 10., 537., 592., 44.], PANEL);
    let pending = g.city.total.households as i64 - f.households.len() as i64;
    let growth=format!("Coverage shows access. {pending} more homes since settlement.\nIncome and costs update at midnight. See Treasury > Development.");
    let help = if pending > 0
        && f.arrears == 0
        && f.cash > f.net.saturating_neg() * 7
        && !g.city.tax_strike()
    {
        growth.as_str()
    } else if f.net < 0 {
        "Covered measures access. Your treasury is losing money.\nOpen Treasury for costs. Optional services can wait."
    } else {
        "Hover for details. Check the budget before building.\nReview suggests improvements. Optional buildings are your choice."
    };
    if waiting {
        // Alert clicks often leave the cursor over an unrelated service.
        c.fitted(
            x + 19.,
            541.,
            570.,
            0,
            "Zone homes along a connected road. Private builders develop the lots.",
            GOLD,
        );
        c.fitted(
            x + 19.,
            559.,
            570.,
            0,
            focus.map_or("Open Home details to follow waiting families.", |r| {
                r.detail.lines().next().unwrap_or_default()
            }),
            WHITE,
        );
        return;
    }
    let detail = focus.map_or(help, |r| r.detail.as_str());
    let mut y = 541.;
    for line in detail.lines() {
        let mut part = String::new();
        for word in line.split_whitespace() {
            if width(0, &part) + width(0, word) + 5. > 570. {
                c.text(x + 19., y, 0, &part, WHITE);
                y += 18.;
                part.clear();
            }
            if !part.is_empty() {
                part.push(' ');
            }
            part.push_str(word);
        }
        c.text(x + 19., y, 0, &part, if y == 541. { GOLD } else { WHITE });
        y += 18.;
    }
}

#[test]
fn city_needs_buttons_open_tools_from_both_menus() -> Result<(), String> {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let pos = tile(44, 46).unwrap();
    g.city.author(creator::Action::Village, pos, pos)?;
    for _ in 0..1440 {
        g.city.step();
    }
    let rows = g.city.city_needs();
    assert_eq!(
        rows[0].priority == Priority::Shortage,
        g.city.short_on_housing()
    );
    for tray in [5, 7] {
        for (i, r) in rows.iter().enumerate() {
            if g.tray == tray {
                g.act(Tray(tray));
            }
            g.act(Tray(tray));
            g.cursor = (1180., 142. + i as f32 * 29.);
            super::draw(&mut g);
            let (target, title) = shortcut(r.action);
            assert!(width(0, r.category) < 134., "{}", r.category);
            assert!(width(0, &r.reason) < 215., "{}", r.reason);
            assert!(width(0, title) < 131., "{title}");
            assert!(g.button() == Some(target), "tray {tray}, {}", r.category);
            if matches!(r.action, Plan::Castle(_)) {
                g.layer = 1;
            }
            g.act(target);
            match r.action {
                Plan::Zone(k) => assert_eq!(g.tool, k),
                Plan::Service(k) => {
                    assert_eq!(g.tray, 7);
                    assert_eq!(g.facility, Some(k))
                }
                Plan::Castle(k) => {
                    assert_eq!(g.estate, Some(k));
                    assert_eq!(g.layer, 0);
                }
            }
        }
    }
    Ok(())
}
