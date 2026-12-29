//! A fresh practice valley for each of the five introductory chapters.
use super::*;

pub(super) const ONE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road",
        "Our first families need a way to reach work and food.",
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
        "Your neighbors build on the land you set aside.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "An empty plot may need a street or room to grow.",
    ),
    (
        Paint(43, 47, 50, 49),
        "Lay out a neighborhood",
        "Drag corner to corner so homes face the street.",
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
        "Watch for your first family, shop and food delivery.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Every street costs money. Check income against upkeep.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "You've given the village a start. What comes next?",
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
        "Gold shows who can settle here. Start with cottages.",
    ),
    (
        Paint(43, 47, 44, 49),
        "Reserve land for cottages",
        "Drag across the two plots closest to the start of the road.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Choose Open",
        "The brush can change without changing older plots.",
    ),
    (
        Choose(Zone(zoning::Action::Race(1))),
        "Turn off Human",
        "Leave Dwarf and Elf in gold to let either settle here.",
    ),
    (
        Paint(45, 47, 50, 49),
        "Zone the rest of the homes",
        "Each family gets a hall or a great tree on its own plot.",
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
        "An elven market serves shoppers from every community.",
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
        "A dwarven forge makes tools. A hall houses a family.",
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
        "Look for the shared D and E rule. Press F to descend.",
    ),
    (
        Choose(Visit(1)),
        "Visit the Dwarf Hall",
        "A hearth below the street marks a home, not a mine.",
    ),
    (
        Choose(Elevate(1)),
        "Raise the camera",
        "Click Raise or press R to climb toward the treetops.",
    ),
    (
        Choose(Visit(2)),
        "Visit the Treehouse",
        "Look for living quarters above the roots, beyond the stalls.",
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
        "Rowan works on a farm but dreams of a market stall.",
    ),
    (
        Choose(Tray(12)),
        "Open Journals",
        "Find Rowan's current post and preferred trade.",
    ),
    (
        Choose(Follow(Focus::Person(1))),
        "Follow resident",
        "Sage wants to farm. Could the two trade places?",
    ),
    (
        Run(3),
        "Resume until midnight",
        "Each needs a route to the job the other prefers.",
    ),
    (
        Choose(Follow(Focus::Person(1))),
        "Check the new job and stop following",
        "Rowan moved to market. Sage now tends the farm.",
    ),
    (
        Choose(NextResident),
        "Choose Next resident",
        "Sage took Rowan's place. Compare their ages and traits.",
    ),
    (
        Choose(Tray(9)),
        "Return to Council",
        "See how individual choices shape a whole household.",
    ),
    (
        Choose(Tray(13)),
        "Open Households",
        "A worker's income helps buy meals for the whole family.",
    ),
    (
        Choose(Tray(17)),
        "Open Families",
        "A child can inherit traits from both sides of the family.",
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
        "Drag from one to three, passing through two.",
    ),
    (
        Choose(RoadShape(1)),
        "Choose Straight line",
        "Set the endpoints and let the road cut diagonally.",
    ),
    (
        Paint(54, 43, 58, 46),
        "Join the village street",
        "The last stretch links your bend to the village street.",
    ),
    (
        Choose(RoadShape(0)),
        "Restore Snap to grid",
        "Your route now reaches the shops. Check its cost next.",
    ),
    (
        Run(4),
        "Resume to follow a food cart",
        "A working road turns a harvest into meals at market.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Food carts need roads and each tile adds upkeep.",
    ),
    (
        Choose(Tray(22)),
        "Open Economy",
        "Trace food from the farm to the market before it sells.",
    ),
    (
        Choose(Tray(24)),
        "Open Enterprises",
        "A shop without stock may be missing a delivery.",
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
        "The right service depends on what your neighbors need.",
    ),
    (
        Choose(Tool(Clinic)),
        "Choose Clinic",
        "A crowd needs more places. Injured workers need recovery.",
    ),
    (
        Choose(Civic(civic::Action::Style(3))),
        "Choose the elven style",
        "We want healing. Compare the three clinic designs.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Place the clinic",
        "Start with +20% healing. Trees can add +10% here.",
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
        "Check the trees and staff against the +35% healing cap.",
    ),
    (
        Choose(Tray(3)),
        "Return to Civic",
        "You can choose a different style for the next service.",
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
