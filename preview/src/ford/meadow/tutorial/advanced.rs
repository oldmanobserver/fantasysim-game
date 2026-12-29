//! Self-contained practice towns for the regional and historical chapters.
use super::*;
use breach::Command as Defense;
use history::Action as Record;

pub(super) const SIX: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(9)),
        "Open Council",
        "Your market has a gate. Who might buy its goods?",
    ),
    (
        Choose(Tray(11)),
        "Choose Diplomacy",
        "Nearby towns have workers and stores of their own.",
    ),
    (
        Choose(Tray(30)),
        "Open Neighbors",
        "Our western neighbor Haven grows food for the region.",
    ),
    (
        Choose(Region(0)),
        "Visit Haven",
        "Farm roads connect its households to the fields.",
    ),
    (
        Choose(Region(6)),
        "Follow a household",
        "A resident can show you how this town works.",
    ),
    (
        Choose(Region(3)),
        "Return to Vale",
        "You can bring new opportunities to your neighbors.",
    ),
    (
        Choose(Tray(9)),
        "Reopen Council",
        "Trade starts with a partner and a working gate.",
    ),
    (
        Choose(Tray(11)),
        "Choose Diplomacy",
        "A shared project can help a trading partner grow.",
    ),
    (
        Choose(Tray(30)),
        "Open Neighbors",
        "To the east, Copperdeep specializes in tools.",
    ),
    (
        Choose(Region(5)),
        "Fund the forge",
        "A hundred crowns brings toolmaking to Copperdeep.",
    ),
    (
        Choose(Circuit),
        "Choose Order weekly",
        "A shop needs twelve crowns to supply each trip.",
    ),
    (
        Run(60),
        "Resume to send the caravan",
        "The gate needs a road to a staffed shop.",
    ),
    (
        Choose(Region(2)),
        "Track the caravan",
        "Cargo is on the Copper Road. A closed border halts it.",
    ),
    (
        Run(61),
        "Resume to reach the market",
        "Copperdeep pays eighteen crowns when the goods arrive.",
    ),
    (
        Choose(Region(3)),
        "Return to Vale",
        "Sold! Eighteen less twelve leaves six crowns in profit.",
    ),
    (
        Choose(Graduate),
        "Finish regional trade",
        "The sale also earned goodwill with Copperdeep.",
    ),
];

pub(super) const SEVEN: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "Your keep guards a village. What lies beyond the road?",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Choose Defense",
        "Free companies explore ruins for your town.",
    ),
    (
        Choose(Breach(Defense::Page(breach::Tab::Frontiers))),
        "Open Frontiers",
        "Explorers need a clear route to the site and back.",
    ),
    (
        Choose(Breach(Defense::Scout)),
        "Scout ruins for 40 crowns",
        "A survey reveals a site and its risks.",
    ),
    (
        Run(70),
        "Resume to hire a company",
        "The ruins are in reach. A company can take the job.",
    ),
    (
        Choose(Breach(Defense::Order(DefenseAction::Threats))),
        "Turn on optional threats",
        "Your explorers are on the trail. Beasts may force retreat.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Pause keep patrols",
        "Your keep adds two guards. Watch the guard bonus.",
    ),
    (
        Run(71),
        "Resume to see risk rise",
        "No guards now. Watch Risk in the frontier journal.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Restore keep patrols",
        "Risk is rising. Connected keeps protect the trail.",
    ),
    (
        Choose(Breach(Defense::Order(DefenseAction::Threats))),
        "Turn threats off",
        "The guards are back. The search can continue in peace.",
    ),
    (
        Run(72),
        "Resume to discover a relic",
        "Watch the search count climb to twelve.",
    ),
    (
        Run(73),
        "Resume to bring it home",
        "Found it! Only a safe return earns research.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Exit Defense",
        "Six research points earned! The Museum keeps the record.",
    ),
    (
        Choose(Graduate),
        "Finish the expedition",
        "Even an abandoned keep can leave a relic for your heirs.",
    ),
];

pub(super) const EIGHT: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "Imagine your first street a century and a half later.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Open Generations",
        "The first deeds tell us who built a home here.",
    ),
    (
        Choose(History(Record::NextHome)),
        "Visit the next household",
        "Look for the Birch family and their first deed.",
    ),
    (
        Choose(History(Record::Ancestors)),
        "Browse earlier ancestors",
        "The Birch home has passed from one owner to the next.",
    ),
    (
        Choose(History(Record::Mode)),
        "Switch to Ledger",
        "How did we see a century pass so quickly?",
    ),
    (
        Choose(History(Record::Mode)),
        "Return to Living",
        "Ledger projects family history while streets stand still.",
    ),
    (
        Choose(History(Record::Page(2))),
        "Open Realms",
        "Living advances daily life too. Families can lead realms.",
    ),
    (
        Choose(History(Record::Page(3))),
        "Open the Museum",
        "A ruler's term ends. The town keeps its memories.",
    ),
    (
        Choose(History(Record::Page(4))),
        "Open Recovered relics",
        "Remember the explorers? Their finds can outlast a keep.",
    ),
    (
        Choose(History(Record::Locate)),
        "Visit the site",
        "The Watch banner earned twelve research points.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Exit Generations",
        "This ruin once guarded the street below.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "What will the next generation inherit from you?",
    ),
    (
        Choose(Tray(36)),
        "Check Living goals",
        "Choose a milestone that would matter to this town.",
    ),
    (
        Choose(Graduate),
        "Finish Generations",
        "From one family to a realm, the next story is yours.",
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
            c.erase_estate(site).unwrap();
            while c.day() < 2 {
                c.step();
            }
            c.project(360 * 150, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn practice_outcomes() {
        for chapter in 6..=8 {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            assert!(g.begin_chapter(chapter, Default::default(), false));
            // Follow the scripted portion, before the independent exercise.
            let mut last = 0;
            let mut before_trade = None;
            for _ in 0..[15, 13, 11][chapter as usize - 6] {
                g.exercise_step();
                let w = &g.city.world;
                if chapter == 6 && g.lesson == Some(11) {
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
                    assert!(!city.threats_enabled());
                    assert_eq!(w.wilds.ruins[0].reward(), 6);
                }
                _ => {
                    let home = w.lineage.titles.keys().nth(1).unwrap();
                    assert!(w.lineage.titles[home].len() > 4);
                    assert_eq!(w.wilds.ruins[0].reward(), 12);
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
