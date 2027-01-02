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
    if g.city.world.works.is_some() {
        return draw_briefing(c, g);
    }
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

fn draw_briefing(c: &mut Canvas<Button>, g: &Meadow) {
    use observer_sim::meadow::briefing::{Remedy, Urgency};
    let city = &g.city;
    let x = 654.;
    ribbon::frame(c, [x, 64., 612., 526.]);
    let f = &city.world.finance;
    c.text(x + 14., 75., 1, "City needs", GOLD);
    let net = if f.booked_day() > 0 {
        format!("Last day {:+} / 7d estimate {:+}", f.net, f.weekly_net())
    } else {
        format!("Cash {} / first day open", f.cash)
    };
    c.fitted(x + 126., 77., 251., 0, &net, WHITE);
    c.button([x + 386., 71., 87., 26.], "Homes", Tray(18), false);
    c.button(
        [x + 478., 71., 121., 26.],
        "F1 Field Guide",
        Access(access::Action::Guide),
        false,
    );
    for (dx, t) in [
        (14., "Need"),
        (126., "Urgency"),
        (252., "Evidence"),
        (409., "Build"),
        (469., "Next action"),
    ] {
        c.text(x + dx, 105., 0, t, SOFT);
    }
    let rows = city.briefing();
    let mut focus = None;
    let mut count = 0;
    for a in rows
        .iter()
        .filter(|a| a.urgency != Urgency::Optional || matches!(a.row.action, Plan::Castle(_)))
    {
        let y = 126. + count as f32 * 28.;
        let b = Access(access::Action::CouncilPlan(a.row.action));
        let hover =
            (x + 10. ..x + 602.).contains(&g.cursor.0) && (y..y + 27.).contains(&g.cursor.1);
        let active = g.access.focus == Some(b) || hover;
        if active {
            focus = Some(a);
        }
        let tint = match a.urgency {
            Urgency::Critical => RED,
            Urgency::Shortage | Urgency::Emerging => GOLD,
            Urgency::Investment => WHITE,
            _ => SOFT,
        };
        c.panel(
            [x + 9., y, 594., 27.],
            if active || count % 2 == 0 { PANEL } else { BG },
        );
        c.fitted(x + 14., y + 6., 106., 0, a.row.category, WHITE);
        c.fitted(x + 126., y + 6., 120., 0, a.urgency.label(), tint);
        c.fitted(x + 252., y + 6., 149., 0, &a.row.reason, WHITE);
        let price = if a.price > 0 {
            a.price.to_string()
        } else {
            "-".into()
        };
        c.fitted(x + 409., y + 6., 46., 0, &price, GOLD);
        let label = if matches!(a.remedy, Remedy::Develop | Remedy::Monitor) {
            shortcut(a.row.action).1
        } else {
            a.remedy.label()
        };
        c.button([x + 462., y, 136., 26.], label, b, active);
        count += 1;
    }
    let history = city.food_history();
    let travel = city.arrival_timeline();
    if count < 14 {
        let y = 128. + count as f32 * 28.;
        for (i, line) in travel
            .into_iter()
            .chain(history)
            .take(14 - count)
            .enumerate()
        {
            c.fitted(x + 14., y + i as f32 * 28., 577., 0, &line, SOFT);
        }
    }
    c.panel([x + 9., 527., 594., 53.], PANEL);
    if let Some(a) = focus {
        c.fitted(
            x + 15.,
            531.,
            580.,
            0,
            &format!(
                "{} / {} / {}",
                a.row.category,
                a.urgency.label(),
                a.row.reason
            ),
            GOLD,
        );
        for (i, line) in a.row.detail.lines().take(2).enumerate() {
            c.fitted(x + 15., 548. + 16. * i as f32, 580., 0, line, WHITE);
        }
    } else if let Some(works) = &city.world.works {
        let s = works.shift;
        let gap = s.gap();
        c.fitted(
            x + 15.,
            530.,
            578.,
            0,
            &format!(
                "Workforce / Last day shift    {} adults    {} young    {} jobs ({} farm)",
                s.adults,
                s.people.saturating_sub(s.adults),
                s.employed,
                s.farm_jobs
            ),
            GOLD,
        );
        c.fitted(
            x + 15.,
            547.,
            578.,
            0,
            &format!(
                "{} sites    {} eligible    {} building    {} crew slots    {} unfilled",
                s.projects, s.candidates, s.assigned, s.slots, gap
            ),
            if gap > 0 { GOLD } else { WHITE },
        );
        c.fitted(x + 15., 564., 578., 0, &city.workforce_advice(), WHITE);
    }
}
#[test]
fn phase419_field_guide_and_advice_targets() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.city.enable_works();
    g.act(Tray(5));
    super::draw(&mut g);
    let buttons: Vec<_> = g
        .buttons
        .iter()
        .filter(|(_, b)| matches!(b, Access(access::Action::CouncilPlan(_))))
        .copied()
        .collect();
    assert!(!buttons.is_empty());
    for ([x, y, w, h], a) in buttons {
        assert!(x + w < 1280. && y + h < 527.);
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(a));
    }
    assert!(g
        .buttons
        .iter()
        .any(|(_, b)| *b == Access(access::Action::Guide)));
}
