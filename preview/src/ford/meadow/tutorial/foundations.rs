//! A fresh practice valley for each of the five introductory chapters.
use super::*;
mod field;
pub(super) use field::{after, bill, segment};

pub(super) const ONE: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road",
        "Welcome to Alder Vale. As steward, I help families reach food and jobs.",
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
        "Watch the street come alive. We will pause after the first delivery.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Our street costs two crowns a day. Watch the treasury as taxes begin.",
    ),
    (
        Choose(Tray(8)),
        "Open Goals",
        "Savings cover this small deficit. Check again after the first tax day.",
    ),
    (
        Choose(Tray(36)),
        "Open Living goals",
        "Goals update at day end. Check our household target.",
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
        Choose(Zone(zoning::Action::Only(1))),
        "Choose Human only",
        "Restricted means only the groups in gold may settle here.",
    ),
    (
        Paint(43, 47, 44, 49),
        "Reserve land for cottages",
        "Drag across the two plots closest to the start of the road.",
    ),
    (
        Choose(Zone(zoning::Action::Mode(0))),
        "Choose Open",
        "Open accepts everyone here. Preferred gives priority without exclusion.",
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
        Choose(Zone(zoning::Action::Only(4))),
        "Choose Elf only",
        "An elf can own this stall. Anyone may work or shop here.",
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
        Choose(Zone(zoning::Action::Only(2))),
        "Choose Dwarf only",
        "The new setting leaves the elven market untouched.",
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
        Paint(55, 47, 55, 47),
        "Inspect the elven market",
        "Look for the Elf rule. The stalls sell food to all our families.",
    ),
    (
        Paint(57, 47, 57, 47),
        "Inspect the dwarven forge",
        "Tools come from this workshop. Where does the smith sleep?",
    ),
    (
        Choose(Elevate(-1)),
        "Lower the camera",
        "Press F to descend below our street.",
    ),
    (
        Choose(Visit(1)),
        "Visit the Dwarf Hall",
        "Find our smith's hearth beneath the homes.",
    ),
    (
        Choose(Elevate(1)),
        "Raise the camera",
        "Look around the hall. Press R when ready to rise to street level.",
    ),
    (
        Choose(Visit(2)),
        "Visit the Treehouse",
        "The merchant sleeps among the branches above the roots.",
    ),
    (
        Choose(Elevate(0)),
        "Return to the Surface",
        "Enjoy the view. When ready, click Surface or press Home.",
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
        "Rowan and Sage share a home. Their earnings feed the same family.",
    ),
    (
        Choose(Tray(13)),
        "Open Households",
        "Look for missed meals and savings in Rowan's household.",
    ),
    (
        Choose(Tray(17)),
        "Open Families",
        "Check the heir. An adult child gets the first claim on a home.",
    ),
    (
        Choose(Tray(19)),
        "Open Careers",
        "A new trade takes practice. Watch the apprentice count.",
    ),
    (
        Choose(Graduate),
        "Life in the village",
        "The journal links a worker's ambitions to a real post and a home.",
    ),
];

pub(super) const FOUR: &[(Task, &str, &str)] = &[
    (
        Choose(Tray(1)),
        "Open Road",
        "Sage has a harvest. Rowan's stall is cut off across the valley.",
    ),
    (
        Choose(Tool(Road)),
        "Choose Dirt",
        "Two separate roads leave the market empty. Join them for two crowns per tile.",
    ),
    (
        Choose(RoadShape(2)),
        "Choose Freehand",
        "The road follows your pointer. Red tiles block the route.",
    ),
    (
        Paint(48, 40, 54, 43),
        "Draw a bend",
        "Drag from 1 to 2, then 2 to 3. A single bend also works.",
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
        "Check the new road bill. Each eight dirt tiles add a crown per day.",
    ),
    (
        Run(4),
        "Resume to follow a food cart",
        "Follow the first harvest across the road you just built.",
    ),
    (
        Choose(Tray(6)),
        "Open Treasury",
        "Our first cart arrived. Review public works and daily expenses.",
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
        "Our healers need a clinic. The trees near the road can help.",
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
        "Elven design improves healing by twenty percent. Trees add ten more.",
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
        Run(51),
        "Resume for the midnight exchange",
        "An elven farm worker wants to heal. Let the two workers swap posts.",
    ),
    (
        Choose(Tray(3)),
        "Return to Civic",
        "Our new healer adds five points. We reached the healing cap!",
    ),
    (
        Choose(Tool(School)),
        "Compare school designs",
        "More children need seats. Look for the design that adds capacity.",
    ),
    (
        Choose(Tray(7)),
        "Open More services",
        "Human schools add seats. Dwarven schools favor technical skills.",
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
        5 => ticks >= 388,
        51 => ticks >= 480,
        _ => false,
    }
}

pub(super) fn prepare(g: &mut Meadow, chapter: u8) {
    // Seed 46 gives the first two workers reciprocal interests. Putting
    // the farm last puts Rowan there until the first weekly job exchange.
    if chapter >= 3 {
        g.city = City::new_game(if chapter == 5 { 26 } else { 46 }, [36, 12, 16, 30, 24]);
        g.resident_index = 0;
    }
    g.city.world.organic.enabled = true;
    if chapter >= 2 {
        g.city
            .edit(tile(43, 46).unwrap(), tile(58, 46).unwrap(), Road);
    }
    if chapter >= 3 {
        let start = match chapter {
            3 => {
                village(&mut g.city);
                400
            }
            4 => {
                field::cut_off(&mut g.city);
                75
            }
            _ => {
                field::healers(&mut g.city);
                144
            }
        };
        for _ in 0..start {
            g.city.step();
        }
    }
    g.lesson_camera();
    if chapter == 4 {
        g.camera.target = point(tile(51, 43).unwrap());
        g.camera.radius = 56.;
        g.zoom = 56.;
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
