//! Topic pages map to real lessons, practice towns and visits.
use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(in crate::ford::meadow) enum Op {
    Select(usize),
    Controls,
    Examples,
    Show,
    Practice,
    Visit(usize),
    Tips,
}
use Op::*;
struct Topic {
    name: &'static str,
    chapter: u8,
    practice: u8,
    visit: usize,
    learn: &'static str,
    try_it: &'static str,
}
const fn topic(
    name: &'static str,
    chapter: u8,
    practice: u8,
    visit: usize,
    learn: &'static str,
    try_it: &'static str,
) -> Topic {
    Topic {
        name,
        chapter,
        practice,
        visit,
        learn,
        try_it,
    }
}
const BOOK:[Topic;14]=[
topic("Getting started",1,1,13,"Choose Road, Dirt and drag the street. Choose Zone, Homes and mark two plots three tiles deep. Builders need time, tools and supplies.","Space pauses time. T changes speed. Ctrl+drag drafts a road or zone. Ctrl+0 clears it. In a lesson, F6 replays and F12 toggles voice."),
topic("Settlers and families",17,3,10,"A household moves together when it finds room. Relatives can share a home while keeping their own careers, traditions and memories.","Inspect a home, choose a resident and read their journal. Compare their daily routine with a relative's."),
topic("Food and survival",4,9,0,"A camp needs water and fuel as well as food. Unpacked stores can be low even when a wagon is full. Hunger and exposure can interrupt work.","Check the packed load before the first supper. In town, trace a hungry family's route to a stocked market."),
topic("Housing and property",19,2,9,"Beds indicate how many people can live comfortably. Crowding over time can hurt morale. A family may need income, space and a suitable plot to move.","Inspect a site. Check road access, crews and deliveries. Ctrl+2 waits for completion. Space cancels. Review progress after one day."),
topic("Agriculture and animals",8,4,3,"Seed can feed a hungry camp today or provide a later harvest. Livestock need fodder even when the fields stop growing.","Compare the herd with stored feed. Protect land for grazing and leave seed for the next planting."),
topic("Businesses and jobs",18,3,7,"A workplace has to pay its staff. An open post, a funded job and someone arriving for a shift are different things.","Follow a worker to the premises. Check staffing, wages and whether the household can afford its next purchase."),
topic("Manufacturing",26,4,4,"A workshop depends on people, tools and raw materials. A missing input can idle production even with a full workforce.","Inspect a workshop. Follow a missing item back to its supplier and check stock before adding another workshop."),
topic("Transportation",28,4,5,"Passenger coaches and freight wagons need a usable route, a driver and animals fit for work. An idle vehicle alone cannot make a delivery.","Ctrl+1 waits for dawn, Ctrl+3 for delivery, Ctrl+4 for arrivals and Ctrl+5 for harvest. A day passes at most. Space cancels."),
topic("Public services",22,5,1,"A school or clinic must be built, staffed and within reach. The same residents you follow at home can serve the public during a shift.","Inspect the service, check staff on duty and follow a visitor. Compare the route from a distant house."),
topic("Recreation and sports",24,5,8,"A venue comes to life on its event schedule. Spectators travel from home and concessions need supplies and staff.","Find an arena before a match. Watch arrivals, inspect the crowd and follow someone home after the final whistle."),
topic("Government and finance",29,10,15,"Public services create ongoing expenses. Taxes help fund them. Borrowing adds payments that continue after construction ends.","Read the daily balance and outstanding debt in Treasury. Compare them with the cost of another staffed service."),
topic("Trade and diplomacy",32,6,14,"A trade partner needs a surplus and a working route. A promised shipment and goods received are separate events.","Check both towns. Find the supplier, inspect the border roads and watch for a receipt at the destination."),
topic("Neighboring settlements",35,11,6,"Extending your district keeps a single town. A charter sends people and supplies to start a separate settlement.","Open Map. Compare the charter requirements with your reserves. Track the party until it reaches the new site."),
topic("History and generations",39,8,7,"A deed records ownership over time. An heir can be named long before the property changes hands.","Open History and inspect a household. Compare its deed with the family journal and any memories of camp."),
];
const NAMES: [&str; 16] = [
    "First Winter",
    "Night Watch",
    "The Storehouse",
    "Harvest and Foaling",
    "Workshop Row",
    "The Coach Yard",
    "Two Foundings",
    "Founders' Day",
    "Match Day",
    "House Walk",
    "Living Street",
    "Architecture",
    "Neighbours",
    "The Homestead",
    "Merchant's Journey",
    "The Great City",
];
fn btn(o: Op) -> Button {
    Access(Field(o))
}
impl Meadow {
    pub(super) fn field_act(&mut self, o: Op) {
        self.access.focus = None;
        let t = &BOOK[self.access.topic];
        match o {
            Select(i) => {
                self.access.topic = i.min(BOOK.len() - 1);
                self.access.controls = false;
            }
            Controls => self.access.controls = !self.access.controls,
            Examples => self.access.examples = !self.access.examples,
            Show => {
                let ch = match self.access.topic {
                    0 if self.city.world.camp.is_none() => 11,
                    2 if self.city.world.camp.is_none() => 30,
                    4 if self.city.world.camp.is_none() => 14,
                    _ => t.chapter,
                };
                self.show_topic(ch);
            }
            Tips => self.toggle_discovery(),
            Practice if self.menu.example_return.is_none() => {
                self.open_chapters();
                self.launch_chapter(t.practice, true);
            }
            Visit(i) if i < NAMES.len() => self.example(i),
            _ => {}
        }
    }
}
fn paragraph(c: &mut Canvas<Button>, s: &str, y: f32, color: [f32; 3]) {
    let mut line = String::new();
    let mut yy = y;
    for word in s.split_whitespace() {
        if super::super::super::ui::width(0, &line) + super::super::super::ui::width(0, word) + 6.
            > 505.
        {
            c.text(558., yy, 0, &line, color);
            yy += 21.;
            line.clear();
        }
        if !line.is_empty() {
            line.push(' ')
        }
        line.push_str(word);
    }
    c.text(558., yy, 0, &line, color);
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let i = g.access.topic;
    let t = &BOOK[i];
    let pine = [0.012, 0.048, 0.053];
    c.rect([157., 42., 966., 636.], GOLD);
    c.panel([159., 44., 962., 632.], pine);
    c.text(188., 68., 3, "Field Guide", WHITE);
    c.button(
        [768., 61., 201., 38.],
        if g.discovery_enabled() {
            "Town tips   On"
        } else {
            "Town tips   Off"
        },
        btn(Tips),
        false,
    );
    c.button([977., 61., 118., 38.], "Close   F1", Access(Guide), false);
    c.rect([188., 114., 906., 1.], GOLD);
    if g.access.examples {
        c.text(188., 144., 2, "Working examples", GOLD);
        c.text(
            188.,
            183.,
            0,
            "Visit a running town. Esc brings you back to this page with your settlement paused.",
            SOFT,
        );
        for (j, name) in NAMES.iter().enumerate() {
            c.button(
                [
                    188. + 460. * (j / 8) as f32,
                    228. + (j % 8) as f32 * 45.,
                    446.,
                    40.,
                ],
                name,
                btn(Visit(j)),
                false,
            );
        }
        c.button(
            [188., 608., 260., 41.],
            "Back to topics",
            btn(Examples),
            true,
        );
        return;
    }
    for (j, page) in BOOK.iter().enumerate() {
        c.button(
            [188., 133. + j as f32 * 37., 321., 34.],
            page.name,
            btn(Select(j)),
            i == j,
        );
    }
    c.panel([529., 133., 565., 453.], BG);
    c.fitted(558., 155., 505., 2, t.name, GOLD);
    paragraph(c, t.learn, 195., WHITE);
    c.text(558., 285., 1, "Try this in your town", GOLD);
    paragraph(c, t.try_it, 314., SOFT);
    c.button([558., 401., 505., 42.], "Show me", btn(Show), true);
    if g.menu.example_return.is_none() {
        c.button(
            [558., 452., 505., 42.],
            &format!(
                "Practice   /   {}",
                tutorial::TITLES[t.practice as usize - 1].0
            ),
            btn(Practice),
            false,
        );
        c.button(
            [558., 503., 505., 42.],
            &format!("Visit example   /   {}", NAMES[t.visit]),
            btn(Visit(t.visit)),
            false,
        );
        c.text(
            558.,
            555.,
            0,
            "Practice and visits keep your town separate.",
            SOFT,
        );
    } else {
        c.text(558., 469., 0, "Press Esc to return to your own town.", SOFT);
    }
    c.button([529., 605., 132., 42.], "Controls", btn(Controls), false);
    c.button([667., 605., 113., 42.], "Sports", Access(Sports), false);
    if g.menu.example_return.is_none() {
        c.button(
            [786., 605., 145., 42.],
            "Practice list",
            Access(Lessons),
            false,
        );
        c.button(
            [937., 605., 157., 42.],
            "All examples",
            btn(Examples),
            false,
        );
    }
    c.buttons[1..].rotate_left(2);
}

#[test]
fn field_pages_are_reachable_and_read_only() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    let before = g.city.encode().unwrap();
    for (i, t) in BOOK.iter().enumerate() {
        g.open_field_topic(i);
        panel::draw(&mut g);
        for b in [
            btn(Select(i)),
            btn(Show),
            btn(Practice),
            btn(Visit(t.visit)),
            Access(Guide),
        ] {
            let (r, _) = g.buttons.iter().find(|(_, a)| *a == b).unwrap();
            g.cursor = (r[0] + r[2] * 0.5, r[1] + r[3] * 0.5);
            assert!(g.button() == Some(b));
        }
    }
    assert_eq!(before, g.city.encode().unwrap());
}
#[test]
fn field_visits_and_practice_return_to_the_same_page() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    let dir = std::env::temp_dir().join(format!(
        "vale-field-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    g.menu.root = dir.clone();
    let initial = g.city.encode().unwrap();
    g.open_field_topic(3);
    g.act(btn(Examples));
    panel::draw(&mut g);
    for i in 0..16 {
        assert!(g.buttons.iter().any(|b| b.1 == btn(Visit(i))))
    }
    g.act(btn(Visit(9)));
    assert!(g.menu.example_return.is_some());
    g.return_from_example();
    assert!(g.access.examples && g.access.help);
    g.access_key(KeyCode::Escape);
    assert!(!g.access.examples && g.access.help);
    g.act(btn(Practice));
    assert!(g.guided());
    g.lesson_action(Button::LeaveLesson);
    assert!(g.access.help && !g.menu_open() && g.access.topic == 3);
    assert_eq!(initial, g.city.encode().unwrap());
    std::fs::remove_dir_all(dir).unwrap();
}
