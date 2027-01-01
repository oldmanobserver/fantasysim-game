//! Focus an existing example in Inspect. No placement, spending or time advance.
use super::*;
impl Meadow {
    pub(in crate::ford::meadow) fn show_topic(&mut self, chapter: u8) {
        let n = chapter.clamp(1, 40);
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
        11 => Locate(site(Road).or_else(|| site(Stone)).or(camp).or(home)?),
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
