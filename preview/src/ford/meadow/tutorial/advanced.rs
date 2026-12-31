//! Self-contained practice towns for the regional and historical chapters.
use super::*;
use breach::Command as Defense;
use history::Action as Record;

use legacy::Action as Pledge;
mod decisions;
pub(super) use decisions::{accept, act, context, follow};

pub(super) const SIX: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(9)),
        "Open Council",
        "Rowan has goods to sell. Who might buy them?",
    ),
    (
        Choose(Tray(11)),
        "Find Diplomacy",
        "Two neighbors share our valley.",
    ),
    (
        Choose(Tray(30)),
        "Find Neighbors",
        "Haven grows grain. Copperdeep makes tools.",
    ),
    (
        Choose(Region(0)),
        "Visit Haven",
        "Sage wants to know how farmers reach the fields.",
    ),
    (
        Choose(Region(6)),
        "Follow a household",
        "Watch where the first farmer spends the day.",
    ),
    (
        Choose(Region(3)),
        "Return to the trade desk",
        "We can invest in either town for a hundred crowns.",
    ),
    (
        Choose(Region(5)),
        "Choose a mill or a forge",
        "Help Haven with grain or Copperdeep with tools.",
    ),
    (
        Choose(Circuit),
        "Order a weekly shipment",
        "Our shop earns twelve crowns for each load.",
    ),
    (
        Run(60),
        "Send the caravan",
        "The gate connects our shop to the Copper Road.",
    ),
    (
        Choose(Region(2)),
        "Track the caravan",
        "A closed border would halt the cargo here.",
    ),
    (
        Run(61),
        "Follow the sale",
        "Copperdeep pays eighteen crowns at the market.",
    ),
    (
        Choose(Region(3)),
        "Bring the news home",
        "Six crowns earned! Project costs are separate.",
    ),
    (
        Choose(Graduate),
        "Rowan has a trading partner",
        "Each sale builds goodwill toward an aid pact.",
    ),
];

pub(super) const SEVEN: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "Sage spotted old stones near our keep.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Find Exploration",
        "Free companies search the wilds for relics.",
    ),
    (
        Choose(Breach(Defense::Page(breach::Tab::Frontiers))),
        "Find Frontiers",
        "Explorers need a route to the site and back.",
    ),
    (
        Choose(Breach(Defense::Scout)),
        "Scout for forty crowns",
        "A survey will reveal the ruin and its risks.",
    ),
    (
        Run(70),
        "Meet the explorers",
        "The Willow Guild has heard of our discovery.",
    ),
    (
        Choose(Breach(Defense::Order(DefenseAction::Threats))),
        "Enable threats for practice",
        "Beasts can force a retreat. Our keep sends two guards.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Pause keep patrols",
        "What happens if we leave the trail unguarded?",
    ),
    (
        Run(71),
        "Watch risk rise",
        "Compare risk with the strength of the explorers.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Decide how to respond",
        "Send guards, recall the guild or risk a costly retreat.",
    ),
    (
        Run(72),
        "Follow the search",
        "If they withdraw, guards will escort the next attempt.",
    ),
    (
        Run(73),
        "Bring the seal home",
        "Only a safe return earns research.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Leave the frontier",
        "The Ember seal earned six research points!",
    ),
    (
        Choose(History(Record::Toggle)),
        "Open Generations",
        "Our archivist keeps a record of each discovery.",
    ),
    (
        Choose(History(Record::Page(3))),
        "Find the Museum",
        "A relic can outlast the explorers who found it.",
    ),
    (
        Choose(History(Record::Page(4))),
        "Check recovered relics",
        "Look for the guild and its reward.",
    ),
    (
        Choose(Graduate),
        "The Ember seal is safe",
        "Later generations can visit the site of the discovery.",
    ),
];

pub(super) const EIGHT: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "Fifty years have passed. Who owns our first homes?",
    ),
    (
        Choose(History(Record::Toggle)),
        "Find Generations",
        "A deed tells us who inherited a home.",
    ),
    (
        Choose(History(Record::NextHome)),
        "Visit the next household",
        "Look for Rowan Birch and the first heir.",
    ),
    (
        Choose(History(Record::Mode)),
        "Switch to Ledger",
        "We can project family history while streets stand still.",
    ),
    (
        Choose(History(Record::Jump(36000))),
        "Advance a century",
        "Watch for a new owner on the Birch deed.",
    ),
    (
        Choose(History(Record::Ancestors)),
        "Trace the earlier deeds",
        "Follow the family back to Rowan. Who was adopted?",
    ),
    (
        Choose(History(Record::Mode)),
        "Return to Living",
        "Only Living runs daily jobs, supplies and events.",
    ),
    (
        Choose(History(Record::Page(2))),
        "Explore Realms",
        "Family members can lead a realm.",
    ),
    (
        Choose(History(Record::Page(3))),
        "Find the Museum",
        "The Willow Guild left us something to remember.",
    ),
    (
        Choose(History(Record::Page(4))),
        "Find recovered relics",
        "The Ember seal survived a century and a half.",
    ),
    (
        Choose(History(Record::Locate)),
        "Visit the original ruin",
        "The guild brought back six points of research.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Exit Generations",
        "What will our descendants remember us for?",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "Sage hoped for full tables. Rowan wanted sound accounts.",
    ),
    (
        Choose(Tray(36)),
        "Read the living goals",
        "These milestones reward sustained progress.",
    ),
    (
        Choose(Tray(8)),
        "Return to city goals",
        "A pledge gives the next generation a specific task.",
    ),
    (
        Choose(GoalsPage(6)),
        "Find Pledges",
        "We can feed our neighbors or keep a balanced budget.",
    ),
    (
        Choose(Legacy(Pledge::Pledge)),
        "Choose a family legacy",
        "Pledge meals for Haven or choose the Free Borough.",
    ),
    (
        Choose(Graduate),
        "The next chapter is yours",
        "Our town has a promise to keep. Check the record.",
    ),
];

pub(super) fn ready(g: &Meadow, id: u8) -> bool {
    let w = &g.city.world;
    let ruin = w.wilds.ruins.first();
    match id {
        60 => w.neighbors.circuit.origin.is_some() && w.neighbors.circuit.position >= 48,
        61 => w.neighbors.circuit.position >= 144,
        70 => ruin.is_some_and(|r| r.company.is_some()) && w.ticks >= 112,
        71 => ruin.is_some_and(|r| r.pressure > 0) && w.ticks >= 152,
        72 => ruin.is_some_and(|r| r.found.is_some()),
        73 => ruin.is_some_and(|r| r.returned.is_some()),
        _ => false,
    }
}

pub(super) fn prepare(g: &mut Meadow, chapter: u8) {
    let c = &mut g.city;
    let site = tile(44, 46).unwrap();
    if chapter == 6 {
        c.author(creator::Action::Village, site, site).unwrap();
        while c.day() < 4 {
            c.step();
        }
        for _ in 0..320 {
            c.step();
        }
        c.trade_action(site, TradeAction::Gate).unwrap();
    } else if matches!(chapter, 7 | 8) {
        let street = tile(44, 48).unwrap();
        c.author(creator::Action::Village, street, street).unwrap();
        for _ in 0..32 {
            c.step();
        }
        c.place_estate(site, CastleKind::Keep).unwrap();
        for _ in 0..40 {
            c.step();
        }
        if chapter == 8 {
            c.scout_ruin().unwrap();
            while c.day() < 2 {
                c.step();
            }
            // A projection freezes street movement. Let late shoppers deliver first.
            for _ in 0..120 {
                if !c
                    .world
                    .lots
                    .iter()
                    .any(|(&id, l)| l.kind == Homes && l.built() && c.hungry(id))
                {
                    break;
                }
                c.step();
            }
            c.project(360 * 50, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternate_branches_rebuild() {
        for (n, step, choice) in [
            (6, 6, Region(4)),
            (7, 8, Breach(Defense::Watch)),
            (7, 8, Breach(Defense::Party(ExpeditionAction::Survey))),
            (8, 16, Legacy(Pledge::NextGoal)),
        ] {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            assert!(g.begin_chapter(n, Default::default(), false));
            for _ in 0..step {
                g.exercise_step();
            }
            panel::draw(&mut g);
            let &([x, y, w, h], _) = g.buttons.iter().rev().find(|(_, b)| *b == choice).unwrap();
            g.cursor = (x + w / 2., y + h / 2.);
            assert!(g.button() == Some(choice));
            g.left_button(true);
            g.left_button(false);
            assert_eq!(g.lesson, Some(step + 1));
            for _ in step + 1..g.steps().len() - 1 {
                g.exercise_step();
            }
            let branch = g.training.progress.branch;
            assert_ne!(branch, 0);
            let mut checkpoint = g.training.progress.clone();
            checkpoint.step = g.lesson;
            let mut restored = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            assert!(restored.begin_chapter(n, checkpoint, true));
            for city in [&g.city, &restored.city] {
                match n {
                    6 => {
                        assert!(city.reaches()[0].works && city.world.neighbors.circuit.sold() == 1)
                    }
                    7 => {
                        let r = &city.world.wilds.ruins[0];
                        assert!(r.returned.is_some());
                        assert_eq!(r.losses, if branch == 2 { 4 } else { 0 });
                        assert_eq!(city.world.wilds.teams[0].retreats, 1);
                    }
                    _ => {
                        assert_eq!(city.legacy_lines(2)[0], "Free Borough");
                        assert!(city.legacy_lines(2)[2].starts_with("Pledged day"));
                    }
                }
            }
        }
    }
    #[test]
    fn practice_outcomes() {
        for chapter in 6..=8 {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            assert!(g.begin_chapter(chapter, Default::default(), false));
            // Follow the scripted portion, before the independent exercise.
            let mut last = 0;
            let mut before_trade = None;
            for _ in 0..g.steps().len() - 1 {
                g.exercise_step();
                let w = &g.city.world;
                if chapter == 6 && g.lesson == Some(8) {
                    before_trade = Some(w.finance.cash);
                }
                if chapter == 7 && matches!(g.lesson, Some(6..=9)) {
                    let road = w.wilds.teams.iter().find_map(|t| t.route.first()).unwrap();
                    assert_eq!(
                        g.city.guard_bonus(*road),
                        if matches!(g.lesson, Some(7 | 8)) {
                            0
                        } else {
                            2
                        }
                    );
                    last = last.max(w.wilds.ruins[0].pressure);
                }
            }
            let city = &g.city;
            let w = &city.world;
            match chapter {
                6 => {
                    assert_eq!(w.neighbors.circuit.sold(), 1);
                    assert_eq!(w.finance.cash, before_trade.unwrap() + 6);
                }
                7 => {
                    assert!(last > 0);
                    assert!(city.threats_enabled());
                    assert_eq!(w.wilds.ruins[0].reward(), 6);
                }
                _ => {
                    let home = w.lineage.titles.keys().nth(1).unwrap();
                    assert!(w.lineage.titles[home].len() > 4);
                    assert_eq!(w.wilds.ruins[0].relic(), "Ember seal");
                    assert_eq!(city.day() / 360, 150);
                    assert!(city.legacy_lines(2)[2].starts_with("Pledged day"));
                }
            }
            if chapter >= 7 {
                assert!(w.wilds.ruins[0].returned.is_some());
                assert!(city.total.staffed[..3].iter().all(|&v| v > 0));
                assert_eq!(w.economy.relief.missed, 0);
                assert!(!w
                    .lots
                    .iter()
                    .any(|(&id, l)| l.kind == Homes && l.built() && city.hungry(id)));
            }
        }
    }
}
