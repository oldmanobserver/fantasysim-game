//! Focus an existing example in Inspect. No placement, spending or time advance.
use super::*;
impl Meadow {
    pub(in crate::ford::meadow) fn show_topic(&mut self, chapter: u8) {
        let n = if chapter <= 10
            && self
                .city
                .world
                .camp
                .as_ref()
                .is_none_or(|k| k.people.is_empty())
        {
            match chapter {
                4 => 30,
                8 => 14,
                _ => 11,
            }
        } else {
            chapter.clamp(1, 40)
        };
        if self.observing() {
            self.finish_observing(true);
        }
        self.access.help = false;
        self.access.immersive = false;
        self.guide_story = false;
        self.guide_graduation = false;
        self.guide_index = None;
        self.guide_hint = true;
        self.guide_read = None;
        self.paused = true;
        self.hud = true;
        self.tray = 0;
        let p = self
            .city
            .world
            .pioneers
            .get_or_insert_with(Default::default);
        p.chapter = n;
        p.folded = false;
        p.hidden = false;
        let founder = p.founder;
        self.act(Button::Tool(Inspect));
        if let Some(button) = target(self, n, founder) {
            self.act(button);
            if n == 11
                && self
                    .selected
                    .is_some_and(|id| !self.city.world.lots.contains_key(&id))
            {
                self.message =
                    "Suggested street / choose Dirt and drag eight tiles east from here.".into();
            }
        }
    }
}
fn target(g: &Meadow, n: u8, founder: Option<u64>) -> Option<Button> {
    use Button::{Journal, Locate, Tray};
    let city = &g.city;
    let w = &city.world;
    let residents = &w.economy.residents;
    let resident = founder
        .filter(|id| residents.contains_key(id))
        .or_else(|| residents.keys().next().copied());
    let home = resident.map(|id| residents[&id].home);
    let camp = w
        .camp
        .as_ref()
        .filter(|k| !k.people.is_empty())
        .map(|k| k.site);
    let site = |kind| {
        w.lots
            .iter()
            .filter(|(_, lot)| lot.kind == kind)
            .max_by_key(|(_, lot)| lot.built())
            .map(|(&id, _)| id)
    };
    let focus = |kind| site(kind).or(camp).or(home).map_or(Button::Ignore, Locate);
    Some(match n {
        1..=10 => Locate(camp.or(home)?),
        11 => Locate(
            site(Road)
                .or_else(|| site(Stone))
                .or_else(|| street_start(city))?,
        ),
        12 => focus(Homes),
        13 | 17 | 19 | 20 | 40 => Locate(home.or(camp)?),
        14 => {
            let [farms, shops, ..] = city.total.staffed;
            focus(if farms == 0 {
                Farms
            } else if shops == 0 {
                Commerce
            } else {
                Industry
            })
        }
        15 | 23 => focus(Commerce),
        16 | 18 => Journal(resident?),
        21 => Locate(
            w.plots
                .keys()
                .copied()
                .find(|&id| view::interior::storeys(g, id) > 1)
                .or(home)?,
        ),
        22 => focus(if city.total.staffed[3] == 0 {
            Clinic
        } else {
            School
        }),
        24 => Locate(city.venue_ids().first().copied()?),
        25 => Locate(
            w.services
                .sites
                .iter()
                .find(|(_, s)| s.kind == services::Kind::Watch)
                .map(|(&id, _)| id)
                .or_else(|| w.castle.estates.keys().next().copied())?,
        ),
        26 => focus(Industry),
        27 | 28 => focus(Farms),
        29 => Tray(6),
        30 => Locate(city.short_homes().first().copied().or(home)?),
        31..=35 | 37 if city.region_size().is_some() => Button::RegionMap(region_map::Op::Open),
        36 => Tray(9),
        38 => focus(Commerce),
        39 => Locate(w.lineage.titles.keys().next().copied().or(home)?),
        _ => return None,
    })
}
fn street_start(c: &City) -> Option<Id> {
    let center = c.world.camp.as_ref().map_or(tile(48, 48)?, |k| k.site);
    let x = (center % SIDE) as i32 - 4;
    let z = (center / SIDE) as i32;
    for i in 1..=15 {
        for row in [z + i, z - i] {
            if let (Some(id), Some(_)) = (tile(x, row), tile(x + 7, row)) {
                let plan = c.road_plan(
                    &[
                        [200 * x + 100, 200 * row + 100],
                        [200 * x + 1500, 200 * row + 100],
                    ],
                    Road,
                );
                if plan.blocked.is_none()
                    && plan.path.len() == 8
                    && plan.path.iter().all(|id| !c.world.lots.contains_key(id))
                {
                    return Some(id);
                }
            }
        }
    }
    None
}
#[test]
fn empty_town_uses_town_lessons_and_a_buildable_street() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    for (topic, n) in [(4, 30), (8, 14), (1, 11)] {
        g.show_topic(topic);
        assert_eq!(g.city.world.pioneers.as_ref().unwrap().chapter, n);
    }
    let start = g.selected.unwrap();
    assert!(g.city.world.lots.is_empty());
    g.city.edit(start, start + 7, Road);
    assert!(g.city.world.lots[&start].kind.road());
}
#[test]
fn showing_a_topic_never_builds_or_moves_time() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let before = g.city.encode().unwrap();
    for i in 1..=40 {
        g.show_topic(i);
        assert!(g.paused && g.guide_hint && g.city.world.pioneers.is_some());
        assert!(g.tool == Inspect);
    }
    g.city.world.pioneers = None;
    assert_eq!(before, g.city.encode().unwrap());
}
