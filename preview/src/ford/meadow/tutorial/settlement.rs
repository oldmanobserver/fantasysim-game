//! First Settlement. Each chapter acts on the same funded town.
use super::*;
use zoning::Action::Only;
pub(super) const OPENING: &[(Task, &str, &str)] = &[
    (
        Choose(Tool(Road)),
        "Start with a dirt road",
        "Choose Dirt. The street will connect homes, food and jobs.",
    ),
    (
        Paint(43, 46, 58, 46),
        "Lay the first street",
        "Drag along the gold line. Dirt costs two crowns per tile.",
    ),
    (
        Choose(Tray(2)),
        "Open Zone",
        "You plan the land. Families build their own homes.",
    ),
    (
        Choose(Tool(Homes)),
        "Choose Homes",
        "Homes need a road along the edge of the plot.",
    ),
    (
        Choose(Zone(Only(1))),
        "Reserve the first cottages",
        "Choose Human only. This rule applies to the next plots.",
    ),
    (
        Paint(43, 47, 44, 49),
        "Make room for the first families",
        "Drag between the gold corners for two cottages. Time starts automatically.",
    ),
    (
        Wait,
        "Welcome to Alder Vale",
        "Watch the cottages go up. Time pauses when both families move in.",
    ),
    (
        Paint(44, 47, 44, 47),
        "Meet the neighbors",
        "Click the cottage. Compare the number of residents with places.",
    ),
    (
        Choose(Journal(0)),
        "Pick someone to meet",
        "Select any resident on the right to see their home and trade.",
    ),
    (
        Choose(Tray(2)),
        "Where will they get food?",
        "Read their journal, then open Zone. Food sites will be open to all.",
    ),
    (
        Choose(Tool(Farms)),
        "Choose Farms",
        "A farm grows food. A market gets it to the families.",
    ),
    (
        Paint(51, 47, 54, 50),
        "Plant the farm",
        "Drag across the gold plots. Leave the space by the cottages free.",
    ),
    (
        Choose(Tool(Commerce)),
        "Choose Commerce",
        "Markets collect meals from farms along connected roads.",
    ),
    (
        Paint(55, 47, 56, 48),
        "Give the market road access",
        "Drag beside the farm. Any family can shop here.",
    ),
    (
        Choose(Tool(Homes)),
        "Grow the neighborhood",
        "Choose Homes. Two more communities can share this street.",
    ),
    (
        Choose(Zone(Only(4))),
        "Invite elven families",
        "Choose Elf only. The rule decides who can move in.",
    ),
    (
        Paint(45, 47, 47, 49),
        "Reserve a grove",
        "Drag over the gold plots. Elves can grow homes in the canopy.",
    ),
    (
        Choose(Zone(Only(2))),
        "Invite dwarven families",
        "Choose Dwarf only. The grove keeps its elven rule.",
    ),
    (
        Paint(48, 47, 50, 49),
        "Make room for a hall",
        "Drag over the plots. Dwarves can build rooms below the street.",
    ),
    (
        Wait,
        "Watch the neighborhood grow",
        "Look for the stone entrance and the tree. Time will pause.",
    ),
    (
        Choose(Visit(1)),
        "Visit the Dwarf Hall",
        "Click Descend to hall or press F. Look below the doorway.",
    ),
    (
        Choose(Visit(2)),
        "Visit the Treehouse",
        "Click Rise to canopy or press R. Compare the two homes.",
    ),
    (
        Choose(Tray(3)),
        "Who will care for your neighbors?",
        "Open Civic to return to the street and plan public services.",
    ),
    (
        Choose(Tool(Clinic)),
        "Choose Clinic",
        "The town pays for care. A clinic costs 300 crowns.",
    ),
    (
        Paint(44, 45, 44, 45),
        "Place the clinic",
        "Click the gold site opposite the cottages. Everyone can visit.",
    ),
    (
        Choose(Tool(School)),
        "Your challenge: a school",
        "Families need a place to learn. Choose School for 450 crowns.",
    ),
    (
        Paint(51, 45, 51, 45),
        "Where should the school go?",
        "Choose a free site opposite the homes or farm. Choose any gold square.",
    ),
    (
        Wait,
        "Watch your first day end",
        "Services need staff. At midnight the town records income and expenses.",
    ),
    (
        Choose(Tray(6)),
        "Read your first statement",
        "Compare income and expenses. Click Treasury to close the report.",
    ),
    (
        Choose(Graduate),
        "Welcome to Alder Vale",
        "Your journey continues in this town.",
    ),
];
pub(super) const VOICE: &[&[u8]] = &[
    include_bytes!("../voice/600.mp3"),
    include_bytes!("../voice/601.mp3"),
    include_bytes!("../voice/602.mp3"),
    include_bytes!("../voice/603.mp3"),
    include_bytes!("../voice/604.mp3"),
    include_bytes!("../voice/605.mp3"),
    include_bytes!("../voice/606.mp3"),
    include_bytes!("../voice/607.mp3"),
    include_bytes!("../voice/608.mp3"),
    include_bytes!("../voice/609.mp3"),
    include_bytes!("../voice/610.mp3"),
    include_bytes!("../voice/611.mp3"),
    include_bytes!("../voice/612.mp3"),
    include_bytes!("../voice/613.mp3"),
    include_bytes!("../voice/614.mp3"),
    include_bytes!("../voice/615.mp3"),
    include_bytes!("../voice/616.mp3"),
    include_bytes!("../voice/617.mp3"),
    include_bytes!("../voice/618.mp3"),
    include_bytes!("../voice/619.mp3"),
    include_bytes!("../voice/620.mp3"),
    include_bytes!("../voice/621.mp3"),
    include_bytes!("../voice/622.mp3"),
    include_bytes!("../voice/623.mp3"),
    include_bytes!("../voice/624.mp3"),
    include_bytes!("../voice/625.mp3"),
    include_bytes!("../voice/626.mp3"),
    include_bytes!("../voice/627.mp3"),
    include_bytes!("../voice/628.mp3"),
    include_bytes!("../voice/629.mp3"),
    include_bytes!("../voice/630.mp3"),
    include_bytes!("../voice/631.mp3"),
    include_bytes!("../voice/632.mp3"),
    include_bytes!("../voice/633.mp3"),
    include_bytes!("../voice/634.mp3"),
    include_bytes!("../voice/635.mp3"),
    include_bytes!("../voice/636.mp3"),
    include_bytes!("../voice/637.mp3"),
    include_bytes!("../voice/638.mp3"),
    include_bytes!("../voice/639.mp3"),
    include_bytes!("../voice/640.mp3"),
    include_bytes!("../voice/641.mp3"),
    include_bytes!("../voice/642.mp3"),
];
pub(super) fn stage(i: usize) -> &'static str {
    match i {
        0..=5 => "1/8 A new beginning",
        6..=8 => "2/8 Welcome home",
        9..=13 => "3/8 Feeding the village",
        14..=21 => "4/8 Three peoples",
        22..=24 => "5/8 Local care",
        25..=26 => "6/8 First challenge",
        27..=28 => "7/8 Town accounts",
        _ => "8/8 You're in charge",
    }
}

impl Meadow {
    pub(super) fn enter_opening(&mut self, i: usize) {
        match i {
            6 | 19 | 27 => {
                self.act(Tool(Inspect));
                self.paused = false;
            }
            25 => {
                self.act(Tool(Inspect));
                self.restore_site();
                self.training.view = Some(ViewStep::Growing);
                self.speed = 8;
                self.clock = 0.;
                self.paused = false;
            }
            10 => self.zone.brush = ZoneRule::default(),
            23 => {
                self.zone = Default::default();
                self.flight = Default::default();
                self.selected = None;
                self.lesson_camera();
                self.refresh();
            }
            28 => self.act(Tray(6)),
            29 => {
                self.act(Tool(Inspect));
                self.lesson_camera();
                self.camera.target.z += 4.6;
                if !self.access.still {
                    self.camera.radius = 22.;
                } else {
                    self.camera.radius = 47.;
                }
                self.zoom = 47.;
                self.refresh();
            }
            _ => {}
        }
    }
    // The landing is created before construction finishes. Follow the
    // same front door as visit_site, and wait for a real household.
    pub(super) fn opening_neighbor(&self, level: Id) -> Option<u64> {
        let landing = self.city.organic_focus(level)?;
        let (&home, _) = self
            .city
            .world
            .plots
            .iter()
            .find(|(_, plot)| plot.front == landing)?;
        self.city
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| r.home == home)
            .map(|(&id, _)| id)
    }
    pub(super) fn opening_tick(&mut self) {
        if self.founding_lesson() && self.lesson == Some(6) {
            self.first_street_tick();
            return;
        }
        let ready = match self.lesson {
            Some(6) => {
                self.city
                    .world
                    .camp
                    .as_ref()
                    .is_none_or(|c| c.people.is_empty())
                    && self
                        .city
                        .world
                        .economy
                        .residents
                        .values()
                        .any(|r| r.home == self.city.root(tile(44, 47).unwrap()))
            }
            Some(19) => [1, 2]
                .iter()
                .all(|&layer| self.opening_neighbor(layer).is_some()),
            Some(27) => self.city.minute() == 0,
            _ => false,
        };
        if ready {
            self.paused = true;
            self.speed = 1;
            self.clock = 0.;
            self.access.bells.protect_line();
            self.advance();
        }
    }
    pub(in crate::ford::meadow) fn walk_opening(&mut self, end: usize) {
        self.start_tutorial();
        for (i, &(task, title, _)) in OPENING.iter().take(end).enumerate() {
            assert_eq!(self.lesson, Some(i), "{title}");
            if i == 25 {
                self.practice_view();
            }
            #[cfg(test)]
            {
                assert!(duration(self.narration_line().expect("missing narration")) > 0.5);
                if i == 20 {
                    for layer in [1, 2] {
                        assert!(self.opening_neighbor(layer).is_some());
                    }
                }
                if i == 28 {
                    assert_eq!(self.city.world.finance.booked_day(), self.city.day());
                    assert!(self.city.world.economy.received > 0);
                    assert!(self
                        .city
                        .world
                        .lots
                        .values()
                        .any(|l| l.kind == School && l.built()));
                }
            }
            match task {
                Wait => {
                    for _ in 0..80 {
                        self.tick(1.);
                        if self.paused {
                            break;
                        }
                    }
                    assert!(
                        self.paused,
                        "{title} tick {} homes {} hall {:?} tree {:?}",
                        self.city.world.ticks,
                        self.city.world.economy.residents.len(),
                        self.city.organic_focus(1),
                        self.city.organic_focus(2)
                    );
                }
                _ => self.exercise_step(),
            }
        }
    }
}

#[test]
fn first_neighborhood() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.walk_opening(OPENING.len());
    assert!(!g.guided() && g.paused);
    assert_eq!(g.city.world.ticks, 480);
    for level in [1, 2] {
        assert!(g
            .city
            .world
            .economy
            .residents
            .values()
            .any(|r| floor(r.home) == level && r.ancestry & (1 << level) != 0));
    }
    let save = g.city.encode().unwrap();
    g.city.restore(&save).unwrap();
    for _ in 0..30 * 720 {
        g.city.step();
        assert_eq!(g.city.world.finance.arrears, 0);
        assert_eq!(g.city.world.economy.relief.shortage_tick, 0);
    }
}

// Stable clip indices for the full Town Planning course and its bookmarks.
// The primary launch has its own short road-to-homes route.
pub(super) const FOUNDING: &[Step] = &[
    STEPS[0],
    OPENING[0],
    OPENING[1],
    OPENING[2],
    OPENING[3],
    OPENING[5],
    OPENING[6],
    OPENING[29],
];
impl Meadow {
    pub(in crate::ford::meadow) fn founding_lesson(&self) -> bool {
        self.settlement() && self.city.world.settlement_source.is_some()
    }
}

impl Meadow {
    fn moved_in(&self) -> usize {
        self.city.world.camp.as_ref().map_or(0, |c| {
            c.home
                .moved
                .keys()
                .filter(|id| self.city.world.economy.residents.contains_key(id))
                .count()
        })
    }
    fn first_street_tick(&mut self) {
        let housed = self.moved_in();
        let done = housed == 6
            && self
                .city
                .world
                .camp
                .as_ref()
                .is_some_and(|c| c.people.is_empty());
        let first = housed >= 3 && !self.timing.paused_for_first;
        let tick = self.city.world.ticks;
        let output = self.city.world.works.as_ref().map_or(0, |w| {
            w.sites
                .values()
                .map(|p| u64::from(p.minutes) + u64::from(p.delivered) * 60)
                .sum::<u64>()
        });
        let blocked = self
            .timing
            .last_work
            .is_some_and(|(n, then)| n == output && tick.saturating_sub(then) >= 720);
        if self.timing.last_work.is_none_or(|(n, _)| n != output) || blocked {
            self.timing.last_work = Some((output, tick));
        }
        if first || done || blocked {
            self.paused = true;
            self.clock = 0.;
            self.hud = true;
            self.access.bells.protect_line();
            if first {
                self.timing.paused_for_first = true;
            }
            if done {
                self.speed = 1;
                self.advance();
            }
        }
    }
    pub(super) fn street_status(&self) -> String {
        let moved = self.moved_in();
        let w = &self.city.world;
        let roads = w
            .lots
            .values()
            .filter(|l| l.kind == Road && l.built())
            .count();
        if self.paused {
            if moved >= 3 && self.timing.paused_for_first {
                return "One family is home. Resume to finish the second cottage.".into();
            }
            return "Check the street and supplies. Resume to retry or Skip to make repairs."
                .into();
        }
        let date = format!("Day {} / {}x", self.city.day(), self.speed);
        if roads < 16 {
            return format!("{date}   Building the street   {roads}/16   /   Crews rest at night");
        }
        for x in 43..=44 {
            let site = tile(x, 47).unwrap();
            if let Some(line) = self.city.construction_status(site) {
                return format!("{date}   {moved}/6 housed   /   {line}");
            }
        }
        format!("{date}   {moved}/6 housed   /   Preparing the cottage plots")
    }
}
