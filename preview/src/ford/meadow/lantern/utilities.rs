//! Road equipment is local. Water, mana and lamp demand are district totals.
use super::super::super::ui::PANEL;
use super::*;
use UtilityAction::*;

fn service(action: UtilityAction, enabled: bool) -> (&'static str, &'static str, &'static str) {
    let (name, off, on, add, remove) = match action {
        Source => (
            "Well and mana source",
            "Absent",
            "Installed",
            "Install well",
            "Remove well",
        ),
        BlockWater => (
            "Well water",
            "Open",
            "Blocked",
            "Block water",
            "Reopen water",
        ),
        Sanitation => (
            "Waste treatment",
            "Absent",
            "Installed",
            "Add drain",
            "Remove drain",
        ),
        Store => (
            "Mana storage",
            "Absent",
            "21 units",
            "Add storage",
            "Remove storage",
        ),
        Widen => (
            "Extra conduit capacity",
            "None",
            "+30 mana",
            "Widen",
            "Remove upgrade",
        ),
        Oil => ("Oil lighting", "Off", "On", "Use oil", "Stop using oil"),
        Storms => (
            "Storm simulation",
            "Off",
            "On",
            "Enable storms",
            "Disable here",
        ),
    };
    if enabled {
        (name, on, remove)
    } else {
        (name, off, add)
    }
}

fn effect(action: UtilityAction, enabled: bool) -> &'static str {
    match (action, enabled) {
        (Source, false) => "Adds 100 water and 100 mana output.",
        (Source, true) => "Removes this well and its mana supply.",
        (BlockWater, false) => "Stops water here. Mana still flows.",
        (BlockWater, true) => "Restores 100 water from this well.",
        (Sanitation, false) => "Treats up to 100 units of wastewater.",
        (Sanitation, true) => "Removes 100 units of treatment capacity.",
        (Store, false) => "Stores surplus mana for shortages.",
        (Store, true) => "Discards all mana stored on this road.",
        (Widen, false) => "Carries 30 more mana on the main.",
        (Widen, true) => "Cuts main capacity by 30 mana.",
        (Oil, false) => "District lamps stop drawing mana.",
        (Oil, true) => "Lamps need mana if no oil sites remain.",
        (Storms, false) => "Storms interrupt district mana output.",
        (Storms, true) => "Other storm sites can still cut power.",
    }
}

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let city = &g.city;
    let road = g
        .selected
        .filter(|&id| city.utility_enabled(id, Source).is_some());
    let title = road.map_or_else(
        || "Select a road".to_string(),
        |id| format!("Road   {} , {}", id % SIDE, id % PLANE / SIDE),
    );
    if !g.lantern.look {
        c.text(249., 188., 1, &title, GOLD);

        c.text(251., 222., 0, "Service", SOFT);
        if road.is_some() {
            c.text(500., 222., 0, "On this road", SOFT);
        }
        c.text(
            if road.is_some() { 639. } else { 500. },
            222.,
            0,
            if road.is_some() {
                "Review change"
            } else {
                "How it works"
            },
            SOFT,
        );
        for (i, a) in UTILITY_TOOLS.into_iter().enumerate() {
            let y = 246. + 46. * i as f32;
            let enabled = road.and_then(|id| city.utility_enabled(id, a));
            let (name, status, action) = service(a, enabled.unwrap_or_default());
            c.rect([249., y - 5., 620., 1.], PANEL);
            c.fitted(251., y + 9., 237., 0, name, WHITE);
            if enabled.is_some() {
                c.text(500., y + 9., 0, status, GOLD);
                c.button(
                    [633., y, 236., 36.],
                    action,
                    Lantern(Utility(a)),
                    g.lantern.pending == Some(Utility(a)),
                );
            } else if road.is_some() {
                c.text(500., y + 9., 0, "No well", SOFT);
                c.text(639., y + 9., 0, "Install a well first", SOFT);
            } else {
                c.fitted(500., y + 9., 367., 0, effect(a, false), SOFT);
            }
        }
    }
    c.text(924., 82., 2, "District supply", GOLD);
    c.text(925., 116., 0, &title, SOFT);
    if let Some(id) = road {
        let lines = city.utility_info(id);
        if let Some((advice, report)) = lines.split_last() {
            for (i, line) in report.iter().enumerate() {
                c.fitted(925., 144. + i as f32 * 22., 321., 0, line, WHITE);
            }
            c.fitted(925., 349., 321., 0, advice, GOLD);
        }
    } else {
        for (i, line) in [
            "Choose a road to see its services.",
            "Connected roads share a utility main.",
            "A well supplies water and mana.",
            "Add a drain to treat wastewater.",
            "Lifts need 5 crowns per restart.",
        ]
        .iter()
        .enumerate()
        {
            c.fitted(925., 151. + i as f32 * 30., 321., 0, line, WHITE);
        }
    }
    c.panel([922., 382., 328., 124.], PANEL);
    c.rect([922., 382., 3., 124.], GOLD);
    if let (Some(id), Some(Utility(a))) = (road, g.lantern.pending) {
        if let Some(enabled) = city.utility_enabled(id, a) {
            let (name, before, _) = service(a, enabled);
            let after = service(a, !enabled).1;
            c.text(936., 394., 1, "Pending change", GOLD);
            c.fitted(
                936.,
                433.,
                303.,
                0,
                &format!("{name}   {before} to {after}"),
                WHITE,
            );
            c.fitted(936., 466., 303., 0, effect(a, enabled), SOFT);
            c.button([922., 521., 153., 39.], "Cancel", Lantern(Cancel), false);
            c.button([1084., 521., 166., 39.], "Apply", Lantern(Apply), true);
            return;
        }
    }
    c.text(936., 394., 1, "Next step", GOLD);
    let (help, button, command) = if g.lantern.look {
        (
            "Click a road, then review its services.",
            "Manage utilities",
            Page(Tab::Utilities),
        )
    } else if road.is_some() {
        (
            "Review a change or pick another road.",
            "Choose another road",
            Look,
        )
    } else {
        ("Select a road on the map to begin.", "Choose a road", Look)
    };
    c.fitted(936., 435., 303., 0, help, WHITE);
    c.fitted(
        936.,
        467.,
        303.,
        0,
        "Inspecting a road changes nothing.",
        SOFT,
    );
    c.button([922., 521., 328., 39.], button, Lantern(command), false);
}
