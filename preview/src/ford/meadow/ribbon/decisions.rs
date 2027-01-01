//! Decision controls stay beside the request and its consequences.
use super::*;
use ambitions::Action::{Accept, Decline, EventA, EventB, EventWait, Next};

type Board = Canvas<Button>;

pub(super) fn draw(c: &mut Board, g: &Meadow) {
    frame(c, [230., 64., 1036., 526.]);
    if g.tray == 15 {
        hearing(c, &g.city);
    } else {
        petition(c, &g.city);
    }
}

fn block(c: &mut Board, x: f32, y: f32, w: f32, h: f32, title: &str) {
    c.panel([x, y, w, h], PANEL);
    c.rect([x, y, 3., h], GOLD);
    c.fitted(x + 17., y + 14., w - 32., 2, title, GOLD);
}

fn petition(c: &mut Board, city: &City) {
    let a = &city.world.ambitions;
    let selected = a.selected();
    let Some((i, opened, issuer, goal, streak)) =
        a.open_petitions().find(|p| Some(p.0) == selected)
    else {
        c.text(253., 85., 3, "Petitions", WHITE);
        c.text(
            253.,
            137.,
            1,
            "No requests are waiting. The city checks for new requests at midnight.",
            SOFT,
        );
        block(c, 252., 189., 991., 366., "Completed petitions");
        let mut records = a.completed_petition_names().peekable();
        let empty = records.peek().is_none();
        for (n, (issuer, day)) in records.enumerate() {
            c.text(
                270.,
                242. + n as f32 * 43.,
                1,
                &format!("{issuer}    Completed on Day {day}"),
                WHITE,
            );
        }
        if empty {
            c.text(
                270.,
                242.,
                1,
                "Complete an accepted request to earn fame.",
                SOFT,
            );
        }
        return;
    };
    let count = a.open_petitions().count();
    c.text(253., 84., 3, &format!("{issuer} petition"), WHITE);
    c.text(
        253.,
        132.,
        1,
        &format!(
            "Received on Day {opened}     {}",
            if streak.is_some() {
                "In progress"
            } else {
                "Optional request"
            }
        ),
        GOLD,
    );
    if count > 1 {
        c.button(
            [973., 99., 268., 41.],
            &format!("Next request  ({count} open)"),
            Goal(Next),
            false,
        );
    }
    let [farms, markets, workshops, clinics, schools] = city.total.staffed;
    let (status, help, label, action) = match i {
        0 => (
            format!("Staffed farms {farms}     Staffed markets {markets}"),
            "Connect farm and commerce zones to homes by road.",
            "Open zoning",
            Tray(2),
        ),
        1 => (
            format!("Staffed schools {schools}"),
            "Check road access and available workers before building a school.",
            "School tool",
            Tool(School),
        ),
        2 => (
            format!("Staffed clinics {clinics}"),
            "Check road access and available workers before building a clinic.",
            "Clinic tool",
            Tool(Clinic),
        ),
        3 => (
            format!("Staffed workshops {workshops}"),
            "Zone industry near roads so residents can reach work.",
            "Zone industry",
            Tool(Industry),
        ),
        4 => (
            format!(
                "Unpaid bills   {} crowns",
                grouped(city.world.finance.arrears)
            ),
            "Review income and expenses. The treasury pays overdue bills automatically.",
            "Open Treasury",
            Tray(6),
        ),
        _ => (
            if a.agriculture() || a.metallurgy() || a.medicine() {
                "Discovery complete. No further research needed.".into()
            } else {
                "No discoveries yet".into()
            },
            "Choose a research priority. A grant can speed up the work.",
            "Open Research",
            GoalsPage(1),
        ),
    };
    block(c, 252., 170., 991., 129., goal);
    c.fitted(270., 219., 695., 1, &status, WHITE);
    c.fitted(270., 255., 690., 0, help, SOFT);
    c.button([980., 213., 244., 45.], label, action, streak.is_some());
    let progress = streak.map_or_else(
        || "How the city checks progress".to_string(),
        |n| format!("Progress    {n} of 3 consecutive days"),
    );
    block(c, 252., 312., 991., 127., &progress);
    c.text(
        270.,
        360.,
        0,
        if i == 5 {
            "One discovery is enough. It counts at three consecutive midnight checks."
        } else {
            "Meet the goal at three consecutive midnights. A missed check resets progress."
        },
        WHITE,
    );
    c.text(270.,395.,0,"Reward    10 fame for the city and up to 10 mandate for the ruling family if there is one.",GOLD);
    if streak.is_some() {
        c.text(
            253.,
            458.,
            0,
            "The city tracks progress automatically. There is no deadline.",
            WHITE,
        );
        c.text(
            253.,
            487.,
            0,
            "Withdrawing clears your progress and sets the request aside for 30 days.",
            SOFT,
        );
        c.button(
            [253., 525., 257., 42.],
            "Withdraw petition",
            Goal(Decline),
            false,
        );
    } else {
        c.text(253.,458.,0,"Accept before the goal is met to earn the reward. Declining sets the request aside for 30 days.",WHITE);
        c.text(253.,487.,0,"You can wait. If the city meets the goal on its own, this request closes without a reward.",SOFT);
        c.button(
            [253., 525., 236., 42.],
            "Accept petition",
            Goal(Accept),
            true,
        );
        c.button(
            [502., 525., 236., 42.],
            "Decline petition",
            Goal(Decline),
            false,
        );
    }
    c.button(
        [987., 525., 254., 42.],
        if streak.is_some() {
            "Return to city"
        } else {
            "Decide later"
        },
        Tray(8),
        false,
    );
}

fn hearing(c: &mut Board, city: &City) {
    let Some((title, deadline)) = city.hearing_deadline() else {
        c.text(253., 84., 3, "Council hearings", WHITE);
        c.text(253., 136., 1, "No decision is pending.", GOLD);
        for (n, line) in city.event_lines().iter().enumerate() {
            c.fitted(253., 181. + n as f32 * 30., 940., 1, line, WHITE);
        }
        return;
    };
    let f = &city.world.finance;
    let (cause, options) = city.hearing_options().expect("open hearing");
    c.text(253., 82., 3, title, WHITE);
    c.fitted(253., 131., 675., 1, cause, SOFT);
    c.fitted(
        931.,
        91.,
        311.,
        1,
        &if f.unlimited {
            "Unlimited funds".into()
        } else {
            format!("Treasury   {} crowns", grouped(f.cash))
        },
        GOLD,
    );
    c.text(
        253.,
        167.,
        0,
        &format!(
            "Decide by the end of Day {deadline}. If you wait, the council chooses {} on Day {}.",
            options[2].name,
            deadline + 1
        ),
        GOLD,
    );
    for (n, (p, action)) in options.iter().zip([EventA, EventB, EventWait]).enumerate() {
        let x = 252. + n as f32 * 335.;
        block(c, x, 208., 320., 287., p.name);
        let cost = if p.cost == 0 {
            "No cost".into()
        } else {
            format!("{} crowns", p.cost)
        };
        c.text(x + 17., 260., 1, &cost, WHITE);
        c.text(x + 17., 302., 0, &format!("Happiness {:+}", p.joy), WHITE);
        c.text(
            x + 17.,
            330.,
            0,
            &format!("Prosperity {:+}", p.wealth),
            WHITE,
        );
        if let Some(effect) = &p.extra {
            c.fitted(x + 17., 368., 286., 0, effect, SOFT);
        }
        if f.cash < p.cost {
            c.fitted(
                x + 17.,
                441.,
                286.,
                0,
                &format!("Need {} more crowns", p.cost - f.cash),
                SOFT,
            );
        } else {
            let label = if action == EventWait {
                "Let council decide".into()
            } else {
                format!("Choose {}", p.name)
            };
            c.button([x + 15., 426., 290., 48.], &label, Goal(action), false);
        }
    }
    c.text(
        253.,
        516.,
        0,
        "Happiness and prosperity change tomorrow and last for 10 days.",
        SOFT,
    );
    c.text(
        253.,
        547.,
        0,
        "A ruling takes effect immediately for payments and research.",
        SOFT,
    );
    c.button([1009., 519., 231., 42.], "Decide later", Tray(15), false);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> Meadow {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        city.edit(tile(1, 5).unwrap(), tile(45, 5).unwrap(), Road);
        city.edit(tile(1, 6).unwrap(), tile(12, 8).unwrap(), Homes);
        for _ in 0..40 {
            city.step();
        }
        city.project(1, None);
        Meadow::from_city(city)
    }
    fn button(g: &Meadow, b: Button) -> bool {
        g.buttons
            .iter()
            .any(|([x, _, _, _], action)| *x >= 230. && *action == b)
    }
    #[test]
    fn petition_decision_becomes_progress_and_withdrawal() {
        let mut g = town();
        g.act(GoalsPage(0));
        panel::draw(&mut g);
        assert!(button(&g, Goal(Accept)) && button(&g, Goal(Decline)));
        let issuer = g.city.world.ambitions.selected().unwrap();
        g.act(Goal(Accept));
        panel::draw(&mut g);
        assert!(!button(&g, Goal(Accept)) && button(&g, Goal(Decline)));
        assert_eq!(Some(issuer), g.city.world.ambitions.selected());
        g.act(Goal(Decline));
        assert!(!g
            .city
            .world
            .ambitions
            .open_petitions()
            .any(|p| p.0 == issuer));
    }
    #[test]
    fn hearing_only_offers_affordable_rulings_and_closes_after_vote() {
        let mut g = town();
        g.city.world.finance.unlimited = false;
        g.city.world.finance.cash = 0;
        g.act(Tray(15));
        panel::draw(&mut g);
        assert!(!button(&g, Goal(EventA)));
        assert!(button(&g, Goal(EventWait)));
        g.city.world.finance.cash = 1000;
        panel::draw(&mut g);
        assert!(button(&g, Goal(EventA)) && button(&g, Goal(EventB)));
        g.act(Goal(EventA));
        panel::draw(&mut g);
        assert!(!button(&g, Goal(EventA)) && !button(&g, Goal(EventWait)));
    }
}
