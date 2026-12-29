//! Self-contained practice towns for the regional and historical chapters.
use super::*;
use breach::Command as Defense;
use history::Action as Record;

pub(super) const SIX: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(9)),
        "Open Council",
        "This village already has a market and a trade gate.",
    ),
    (
        Choose(Tray(11)),
        "Choose Diplomacy",
        "Your neighbors have their own stores and workers.",
    ),
    (
        Choose(Tray(30)),
        "Open Neighbors",
        "Start with Haven, the farming town west of the Vale.",
    ),
    (
        Choose(Region(0)),
        "Visit Haven",
        "Look for the streets linking homes and fields.",
    ),
    (
        Choose(Region(6)),
        "Follow a household",
        "The panel shows what this resident is doing.",
    ),
    (
        Choose(Region(3)),
        "Return to Vale",
        "Return to the street where you started.",
    ),
    (
        Choose(Tray(9)),
        "Reopen Council",
        "Now put the trade gate to work.",
    ),
    (
        Choose(Tray(11)),
        "Choose Diplomacy",
        "Joint projects help a trading partner grow.",
    ),
    (
        Choose(Tray(30)),
        "Open Neighbors",
        "Look for the forge in Copperdeep.",
    ),
    (
        Choose(Region(5)),
        "Fund the forge",
        "Spend 100 crowns to bring toolmaking to Copperdeep.",
    ),
    (
        Choose(Circuit),
        "Choose Order weekly",
        "Each trip costs 12 crowns. A sale pays 18.",
    ),
    (
        Run(60),
        "Resume to send the caravan",
        "The clock pauses when the caravan leaves the gate.",
    ),
    (
        Choose(Region(2)),
        "Track the caravan",
        "The camera follows your traders along the Copper Road.",
    ),
    (
        Run(61),
        "Resume to reach the market",
        "Watch for the sale as the caravan reaches Copperdeep.",
    ),
    (
        Choose(Region(3)),
        "Return to Vale",
        "The caravan can travel home without you.",
    ),
    (
        Choose(Graduate),
        "Finish regional trade",
        "Use Stop next trip to let the current journey finish.",
    ),
];

pub(super) const SEVEN: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "A completed keep guards this street. Explore beyond it.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Choose Defense",
        "Free companies travel from settled roads to ruins.",
    ),
    (
        Choose(Breach(Defense::Page(breach::Tab::Frontiers))),
        "Open Frontiers",
        "Keep a clear path from the road to the site.",
    ),
    (
        Choose(Breach(Defense::Scout)),
        "Scout ruins for 40 crowns",
        "Read the new site report on the right.",
    ),
    (
        Run(70),
        "Resume to hire a company",
        "A company takes the contract when it finds a route.",
    ),
    (
        Choose(Breach(Defense::Order(DefenseAction::Threats))),
        "Turn on optional threats",
        "Beasts can force explorers to retreat.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Pause keep patrols",
        "Check the guard bonus before and after this change.",
    ),
    (
        Run(71),
        "Resume to see danger rise",
        "Watch the pressure at the ruin while patrols are off.",
    ),
    (
        Choose(Breach(Defense::Patrol)),
        "Restore keep patrols",
        "Guards on connected roads reduce pressure from beasts.",
    ),
    (
        Choose(Breach(Defense::Order(DefenseAction::Threats))),
        "Turn threats off",
        "Exploration continues even when attacks are disabled.",
    ),
    (
        Run(72),
        "Resume to discover a relic",
        "Watch the company search. A discovery still has to get home.",
    ),
    (
        Run(73),
        "Resume to bring it home",
        "The returning company earns six research points.",
    ),
    (
        Choose(Breach(Defense::Toggle)),
        "Exit Defense",
        "The Museum keeps a record of recovered relics.",
    ),
    (
        Choose(Graduate),
        "Finish the expedition",
        "Clearing a completed keep also leaves a ruin to explore.",
    ),
];

pub(super) const EIGHT: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(5)),
        "Open City",
        "This practice town has a projected family history.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Open Generations",
        "The deed links each property to a household.",
    ),
    (
        Choose(History(Record::NextHome)),
        "Visit the next household",
        "Check the owner's name and the ancestors on the deed.",
    ),
    (
        Choose(History(Record::Ancestors)),
        "Browse earlier ancestors",
        "The list wraps back to the newest names.",
    ),
    (
        Choose(History(Record::Mode)),
        "Switch to Ledger",
        "Ledger projects history while holding the streets still.",
    ),
    (
        Choose(History(Record::Mode)),
        "Return to Living",
        "Living advances residents, supplies and events together.",
    ),
    (
        Choose(History(Record::Page(2))),
        "Open Realms",
        "Check your mandate before changing leaders or treaties.",
    ),
    (
        Choose(History(Record::Page(3))),
        "Open the Museum",
        "Explore the records that survived through the years.",
    ),
    (
        Choose(History(Record::Page(4))),
        "Open Recovered relics",
        "Find the Watch banner and the company that brought it home.",
    ),
    (
        Choose(History(Record::Locate)),
        "Visit the site",
        "The old keep left a ruin worth twelve research points.",
    ),
    (
        Choose(History(Record::Toggle)),
        "Exit Generations",
        "Your camera stays at the old keep.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "See what your settlement can still achieve.",
    ),
    (
        Choose(Tray(36)),
        "Check Living goals",
        "Compare the targets with this town's progress.",
    ),
    (
        Choose(Graduate),
        "Finish Generations",
        "Choose your next goal or revisit another chapter.",
    ),
];

pub(super) fn ready(g: &Meadow, id: u8) -> bool {
    let w = &g.city.world;
    let ruin = w.wilds.ruins.first();
    match id {
        60 => w.neighbors.circuit.origin.is_some(),
        61 => w.neighbors.circuit.position >= 144,
        70 => ruin.is_some_and(|r| r.company.is_some()),
        71 => ruin.is_some_and(|r| r.pressure > 0),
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
        c.edit(street, street + 18, Road);
        c.edit(street + SIDE, street + SIDE + 18, Homes);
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
