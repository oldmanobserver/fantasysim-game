//! Practice-only decisions. Replaying an accepted choice also reapplies its city action.
use super::*;

const RECALL: Button = Breach(Defense::Watch);
const RISK: Button = Breach(Defense::Party(ExpeditionAction::Survey));
const GUARD: Button = Breach(Defense::Patrol);
const MEALS: Button = Legacy(Pledge::Pledge);
const BOROUGH: Button = Legacy(Pledge::NextGoal);

pub(in crate::ford::meadow::tutorial) fn accept(g: &Meadow, expected: Button, b: Button) -> bool {
    if matches!(
        (g.training.journey, expected, b),
        (4, RoadShape(2), RoadShape(3))
            | (
                5,
                Civic(civic::Action::Style(_)),
                Civic(civic::Action::Style(_))
            )
    ) {
        return true;
    }
    if g.settlement() && matches!(expected, Journal(_)) {
        return matches!(b, Journal(id) if g.city.world.economy.residents.get(&id).is_some_and(|r|Some(r.home)==g.selected));
    }
    matches!(
        (g.training.number, g.lesson, expected, b),
        (6, Some(6), Region(5), Region(4))
            | (7, Some(8), GUARD, RECALL | RISK)
            | (8, Some(16), MEALS, BOROUGH)
    )
}

pub(in crate::ford::meadow::tutorial) fn act(g: &mut Meadow, b: Button) {
    let branch = &mut g.training.progress.branch;
    match (g.training.number, g.lesson, b) {
        (6, Some(5), Region(3)) => {
            g.act(b);
            g.act(Tray(30));
        }
        (6, Some(6), Region(4 | 5)) => {
            if b == Region(4) {
                *branch = 1;
            }
            let project = if *branch == 1 { 4 } else { 5 };
            g.act(Region(project));
        }
        (7, Some(8), GUARD | RECALL | RISK) => {
            if b == RECALL {
                *branch = 1;
            }
            if b == RISK {
                *branch = 2;
            }
            match *branch {
                1 => {
                    let wilds = &mut g.city.world.wilds;
                    if let Some(team) = wilds.ruins[0].company {
                        wilds.teams[usize::from(team)].retreat = true;
                    }
                }
                2 => {} // Leave the company searching without guards.
                _ => g.act(GUARD),
            }
        }
        (8, Some(4), History(Record::Jump(36000))) => {
            g.act(b);
            // One bounded, reproducible Ledger projection per accepted step.
            // Do not allow the next panel to interrupt checkpoint reconstruction.
            while g.history.remaining > 0 {
                g.history_tick();
            }
        }
        (8, Some(16), MEALS | BOROUGH) => {
            if b == BOROUGH {
                *branch = 1;
            }
            if *branch == 1 {
                g.act(BOROUGH);
            }
            g.act(MEALS);
        }
        _ => g.act(b),
    }
}

pub(in crate::ford::meadow::tutorial) fn follow(g: &mut Meadow) {
    if g.training.number != 7 || !matches!(g.lesson, Some(9 | 10)) {
        return;
    }
    let w = &mut g.city.world.wilds;
    let Some(c) = w.ruins.first().and_then(|r| r.company) else {
        return;
    };
    let team = &w.teams[usize::from(c)];
    // Escort the withdrawal as soon as it starts. This caps risk before
    // the next attempt without changing the threat toggle or clearing losses.
    if team.retreat {
        w.patrols_disabled = false;
    }
    if let Some(&at) = team.route.get(team.progress) {
        g.camera.target = point(at);
        g.flight.destination = None;
        g.mark = true;
    }
}

fn note(c: &mut Canvas<Button>, heading: &str, detail: &str) {
    ribbon::frame(c, [312., 483., 596., 75.]);
    c.text(326., 493., 1, heading, GOLD);
    c.text(326., 528., 0, detail, WHITE);
}

pub(in crate::ford::meadow::tutorial) fn context(g: &Meadow, c: &mut Canvas<Button>, i: usize) {
    let branch = g.training.progress.branch;
    match (g.training.number, i) {
        (6, 6) => {
            ribbon::frame(c, [248., 187., 625., 75.]);
            c.text(260., 196., 1, "Invest 100 crowns once in one town", GOLD);
            c.text(
                260.,
                230.,
                0,
                "Mill +4 crowns per week with aid pact. Forge +4 crowns per week with gate.",
                WHITE,
            );
        }
        (6, 7) => {
            let name = if branch == 1 {
                "Haven mill"
            } else {
                "Copperdeep forge"
            };
            ribbon::frame(c, [248., 187., 625., 75.]);
            c.text(
                260.,
                196.,
                1,
                &format!("{name} built    /    100 crowns paid"),
                GOLD,
            );
            c.text(
                260.,
                230.,
                0,
                "The weekly caravan always trades with Copperdeep.",
                WHITE,
            );
        }
        (6, 11) => note(
            c,
            "Copperdeep   /   Sale 18 crowns   Cargo 12 crowns",
            "Trip +6 crowns. Goodwill +1. At 65 goodwill partners can help poor families.",
        ),
        (7, 8) => {
            let risk = g.city.world.wilds.ruins[0].pressure;
            ribbon::frame(c, [247., 440., 660., 132.]);
            c.text(
                259.,
                450.,
                1,
                &format!("Risk {risk}/8    /    Strength 3    /    Guards 0"),
                GOLD,
            );
            c.text(
                259.,
                482.,
                0,
                "Risk above strength forces retreat. Recall now saves 4 crowns.",
                WHITE,
            );
            c.button([258., 514., 205., 43.], "Send guards +2", GUARD, false);
            c.button([475., 514., 204., 43.], "Recall guild", RECALL, false);
            c.button([690., 514., 205., 43.], "Risk retreat", RISK, false);
        }
        (7, 9 | 10) => {
            let w = &g.city.world.wilds;
            let r = &w.ruins[0];
            let result = match branch {
                1 => "Voluntary recall. A guarded retry costs time but no retreat fee.",
                2 if r.losses > 0 => "Forced retreat cost 4 crowns. Guards escort the next search.",
                2 => "Searching without guards. Watch the retreat cost.",
                _ => "Two guards bolster the guild. Threats remain active.",
            };
            note(
                c,
                &format!("Risk {}/8   /   Losses {} crowns", r.pressure, r.losses),
                result,
            );
        }
        (7, 11) => note(
            c,
            "Ember seal returned    /    +6 research",
            "The guild has earned experience. Your archive holds the seal.",
        ),
        (8, 3 | 4) => note(
            c,
            "Year 50    /    Rowan Birch and one heir",
            "Ledger advances the deeds. Living also runs jobs and meals.",
        ),
        (8, 5 | 6) => note(
            c,
            "Year 150    /    Five transfers",
            "Earlier deeds on the right start with the founder.",
        ),
        (8, 16) => {
            // In the practice city the second option commits immediately.
            // Label the underlying controls with the same commitment.
            for (action, label) in [(MEALS, "Pledge meals"), (BOROUGH, "Pledge borough")] {
                if let Some(&(rect, _)) = c.buttons.iter().find(|(_, b)| *b == action) {
                    c.button(rect, label, action, false);
                }
            }
            ribbon::frame(c, [242., 399., 642., 150.]);
            c.text(
                256.,
                411.,
                1,
                "Choose one pledge for this practice town",
                GOLD,
            );
            c.text(
                256.,
                449.,
                0,
                "Deliver 120 meals or keep taxes at 10% or less without debt for 90 days.",
                WHITE,
            );
            c.button(
                [256., 487., 290., 44.],
                "Breadbasket of Haven",
                MEALS,
                false,
            );
            c.button([557., 487., 306., 44.], "Free Borough", BOROUGH, false);
        }
        _ => {}
    }
}
