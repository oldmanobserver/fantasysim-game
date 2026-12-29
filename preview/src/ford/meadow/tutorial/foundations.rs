//! A fresh practice valley for each of the five introductory chapters.
use super::*;

pub(super) const ONE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road",
        "Start with one street linking homes, farms and jobs.",
    ),
    (
        Choose(Tool(Road)),
        "Choose Dirt",
        "Dirt costs two crowns per tile. Water crossings form bridges.",
    ),
    (
        Paint(43, 46, 58, 46),
        "Draw the village street",
        "Hold the left button at one gold end and drag to the other.",
    ),
    (
        Choose(Tray(2)),
        "Open Zone",
        "Mark land for residents to develop as the clock runs.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "Leave room beside the road for jobs and food.",
    ),
    (
        Paint(43, 47, 50, 49),
        "Lay out a neighborhood",
        "Drag from one corner of the gold rectangle to the opposite.",
    ),
    (
        Choose(Tool(Farms)),
        "Choose Farms",
        "Farmers need a route to deliver food to market.",
    ),
    (
        Paint(51, 47, 54, 50),
        "Zone the farmland",
        "Give the farm a broad plot with road access.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose Commerce",
        "Families buy food from shops along the street.",
    ),
    (
        Paint(55, 47, 56, 48),
        "Add a market",
        "Zone the small lot beside the farm to shorten deliveries.",
    ),
    (
        Choose(Tool(Industry)),
        "Choose Industry",
        "Workshops supply tools for local repairs.",
    ),
    (
        Paint(57, 47, 58, 48),
        "Add a workshop",
        "Drag across the last plot at the end of the road.",
    ),
    (
        Run(1),
        "Press Resume to watch construction",
        "Watch the home count rise. The clock will pause for you.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Compare income with upkeep before extending the street.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "Find the milestones your settlement can work toward.",
    ),
    (
        Choose(Tray(36)),
        "Open Living goals",
        "Check what the village needs to reach its next milestone.",
    ),
    (
        Choose(Graduate),
        "Your first settlement",
        "You linked homes, food and jobs with a single street.",
    ),
];

pub(super) const TWO: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(2)),
        "Open Zone",
        "This street is ready for three communities.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "Choose who can move in before marking each block.",
    ),
    (
        Choose(Zone(zoning::Action::NextGroup)),
        "Click Everyone to select Human",
        "Gold marks the communities allowed on the next plot.",
    ),
    (
        Paint(43, 47, 44, 49),
        "Reserve land for cottages",
        "Drag across the two plots closest to the start of the road.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Choose Open",
        "Reset your brush. Existing plots keep their rules.",
    ),
    (
        Choose(Zone(zoning::Action::Race(1))),
        "Turn off Human",
        "Leave Dwarf and Elf in gold to let either settle here.",
    ),
    (
        Paint(45, 47, 50, 49),
        "Zone the rest of the homes",
        "Each hall and great tree gets its own plot by default.",
    ),
    (
        Choose(Tool(Farms)),
        "Choose Farms",
        "On work sites the rule applies to owners. Anyone can work.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Open the farm to everyone",
        "Choose Open to let any community run this farm.",
    ),
    (
        Paint(51, 47, 54, 50),
        "Zone the farmland",
        "Drag across the large plot beside the homes.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose Commerce",
        "Plan an elven market where all families can shop.",
    ),
    (
        Choose(Zone(zoning::Action::Race(1))),
        "Turn off Human",
        "The farm keeps its open policy.",
    ),
    (
        Choose(Zone(zoning::Action::Race(2))),
        "Turn off Dwarf",
        "Only Elf should remain in gold.",
    ),
    (
        Paint(55, 47, 56, 48),
        "Mark the elven market",
        "Drag across the shop site beside the farm.",
    ),
    (
        Choose(Tool(Industry)),
        "Choose Industry",
        "Set aside the last plot for a dwarven forge.",
    ),
    (
        Choose(Zone(zoning::Action::Race(2))),
        "Add Dwarf",
        "Add the new owner before removing the previous choice.",
    ),
    (
        Choose(Zone(zoning::Action::Race(4))),
        "Turn off Elf",
        "Only Dwarf should remain in gold.",
    ),
    (
        Paint(57, 47, 58, 48),
        "Mark the forge",
        "Drag across the last plot to reserve it for industry.",
    ),
    (
        Run(2),
        "Resume to welcome families",
        "Watch for the stone entrance and the great tree.",
    ),
    (
        Choose(Tool(Inspect)),
        "Choose Inspect",
        "Check whether your first plots kept their original rules.",
    ),
    (
        Paint(44, 47, 44, 47),
        "Click a cottage",
        "Look for the Human rule on this property.",
    ),
    (
        Choose(Zone(zoning::Action::Overlay)),
        "Show the community overlay",
        "H means human, D means dwarf and E means elf.",
    ),
    (
        Choose(Elevate(-1)),
        "Lower the camera",
        "Look for D and E together. Click Lower or press F.",
    ),
    (
        Choose(Visit(1)),
        "Visit the Dwarf Hall",
        "Find the living quarters beneath the stone entrance.",
    ),
    (
        Choose(Elevate(1)),
        "Raise the camera",
        "Click Raise or press R to climb toward the treetops.",
    ),
    (
        Choose(Visit(2)),
        "Visit the Treehouse",
        "Follow the trunk from its own plot to the canopy.",
    ),
    (
        Choose(Elevate(0)),
        "Return to the Surface",
        "Use Home to bring the camera back to street level.",
    ),
    (
        Choose(Graduate),
        "Three communities, one street",
        "A plot decides who builds here. Everyone can use the road.",
    ),
];

pub(super) const THREE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(9)),
        "Open Council",
        "Meet a worker who wants to change trades.",
    ),
    (
        Choose(Tray(12)),
        "Open Journals",
        "Compare the resident's current job with their preferred work.",
    ),
    (
        Choose(Follow(Focus::Person(1))),
        "Follow resident",
        "Remember their trade. Two workers can agree to swap jobs.",
    ),
    (
        Run(3),
        "Resume until midnight",
        "Both workers need a route to work and a trade they prefer.",
    ),
    (
        Choose(Follow(Focus::Person(1))),
        "Check the new job and stop following",
        "Compare the journal with the job you saw before midnight.",
    ),
    (
        Choose(NextResident),
        "Choose Next resident",
        "Compare ages and traits. Elves generally outlive humans.",
    ),
    (
        Choose(Tray(9)),
        "Return to Council",
        "See how individual choices shape a whole household.",
    ),
    (
        Choose(Tray(13)),
        "Open Households",
        "Compare family needs with the supplies they can afford.",
    ),
    (
        Choose(Tray(17)),
        "Open Families",
        "Children can inherit traits from both sides of the family.",
    ),
    (
        Choose(Tray(19)),
        "Open Careers",
        "Check how well the village matches skills to jobs.",
    ),
    (
        Choose(Graduate),
        "Life in the village",
        "Return to Journals to follow another resident at any time.",
    ),
];

pub(super) const FOUR: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road",
        "Build a new route and connect it to the village market.",
    ),
    (
        Choose(Tool(Road)),
        "Choose Dirt",
        "Try two ways to draw a road across open land.",
    ),
    (
        Choose(RoadShape(2)),
        "Choose Freehand",
        "The road follows your pointer. Red tiles block the route.",
    ),
    (
        Paint(48, 40, 54, 43),
        "Draw a bend",
        "Drag between the gold ends through the middle marker.",
    ),
    (
        Choose(RoadShape(1)),
        "Choose Straight line",
        "Set the endpoints and let the road cut diagonally.",
    ),
    (
        Paint(54, 43, 58, 46),
        "Join the village street",
        "Drag between the two ends to connect the new road.",
    ),
    (
        Choose(RoadShape(0)),
        "Restore Snap to grid",
        "Snap follows the rows for tidy blocks of housing.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Road upkeep competes with other expenses in the budget.",
    ),
    (
        Choose(Tray(22)),
        "Open Economy",
        "Follow the supply chain from raw materials to finished goods.",
    ),
    (
        Choose(Tray(24)),
        "Open Enterprises",
        "Look for businesses that depend on a steady supply.",
    ),
    (
        Choose(Tray(14)),
        "Open Competition",
        "Check local prices before changing market rules.",
    ),
    (
        Choose(Graduate),
        "A connected economy",
        "Check routes and supplies when a business struggles.",
    ),
];

pub(super) const FIVE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(3)),
        "Open Civic",
        "Choose a service, then choose its building style.",
    ),
    (
        Choose(Tool(Clinic)),
        "Choose Clinic",
        "Compare the bonuses for human, dwarven and elven clinics.",
    ),
    (
        Choose(Civic(civic::Action::Style(3))),
        "Choose the elven style",
        "Elven clinics give +20% healing and serve everyone.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Place the clinic",
        "Nearby trees can add +10% healing. Click the gold site.",
    ),
    (
        Run(5),
        "Resume to hire staff",
        "An elven staff majority can add another +5% healing.",
    ),
    (
        Choose(Tool(Inspect)),
        "Choose Inspect",
        "Check which bonuses your clinic has earned.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Inspect the clinic",
        "Compare the style, nearby trees and staff on its card.",
    ),
    (
        Choose(Tray(3)),
        "Return to Civic",
        "Healing caps at +35%. Elven patients also gain satisfaction.",
    ),
    (
        Choose(Tray(7)),
        "Open More services",
        "Look for other services that can support this neighborhood.",
    ),
    (
        Choose(Civic(civic::Action::Catalogue(true))),
        "Open Signatures",
        "Population, research and culture unlock special buildings.",
    ),
    (
        Choose(Graduate),
        "Plan your next service",
        "Check the unlock requirements before reserving a site.",
    ),
];

pub(super) fn ready(g: &Meadow, id: u8) -> bool {
    let ticks = g.city.world.ticks;
    match id {
        1 | 2 => ticks >= 144,
        3 => ticks >= 480,
        5 => ticks >= 288,
        _ => false,
    }
}

pub(super) fn prepare(g: &mut Meadow, chapter: u8) {
    // Seed 46 gives the first two workers reciprocal interests. Putting
    // the farm last puts Rowan there until the first weekly job exchange.
    if chapter == 3 {
        g.city = City::new_game(46, [36, 12, 16, 30, 24]);
        g.resident_index = 0;
    }
    g.city.world.organic.enabled = true;
    if chapter >= 2 {
        g.city
            .edit(tile(43, 46).unwrap(), tile(58, 46).unwrap(), Road);
    }
    if chapter >= 3 {
        village(&mut g.city);
        let start = if chapter == 3 { 400 } else { 144 };
        for _ in 0..start {
            g.city.step();
        }
    }
    g.lesson_camera();
    if chapter == 4 {
        g.camera.target = point(tile(51, 44).unwrap());
    }
    g.refresh();
}

fn village(city: &mut City) {
    for (x, z, w, h, kind, mask) in [
        (43, 47, 2, 3, Homes, 1),
        (45, 47, 6, 3, Homes, 6),
        (55, 47, 4, 4, Farms, 7),
        (53, 47, 2, 2, Commerce, 4),
        (51, 47, 2, 2, Industry, 2),
    ] {
        let rule = ZoneRule {
            mode: if mask == 7 { 0 } else { 2 },
            mask,
            ..Default::default()
        };
        city.edit_zone(
            tile(x, z).unwrap(),
            tile(x + w - 1, z + h - 1).unwrap(),
            kind,
            rule,
        );
    }
}

#[test]
fn chapter_three_workers_exchange_posts_at_midnight() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    prepare(&mut g, 3);
    let jobs = |g: &Meadow| [1, 2].map(|id| g.city.world.economy.residents[&id].job.unwrap());
    let [farm, market] = jobs(&g);
    assert_eq!(g.city.world.lots[&farm].kind, Farms);
    assert_eq!(g.city.world.lots[&market].kind, Commerce);
    assert_eq!(g.city.journal_id(g.selected, g.resident_index), Some(1));
    for _ in 0..80 {
        assert!(!ready(&g, 3));
        g.city.step();
    }
    assert!(ready(&g, 3));
    assert_eq!(jobs(&g), [market, farm]);
}
