//! A town-owned guide. No build commands or simulation rewards.
use super::*;
mod camp;
mod graduation;
mod guide;
mod show;
use super::super::ui::{width, Canvas, BG, GOLD, SOFT, WHITE};
pub(super) use guide::{draw, Action};
mod realm;
mod story;
mod street;

struct Lesson {
    title: &'static str,
    text: String,
    hint: String,
    evidence: String,
    done: bool,
    visit: Option<usize>,
}

fn lesson(g: &Meadow, p: PioneerRecord) -> Lesson {
    let n = p.chapter.clamp(1, 40);
    match n {
        1..=10 => camp::lesson(g, n, p.founder),
        11..=30 => street::lesson(g, n, p.founder),
        _ => realm::lesson(g, n, p.founder),
    }
}
fn advance(p: &mut PioneerRecord, done: bool) {
    let n = p.chapter.clamp(1, 40);
    let bit = 1u64 << (n - 1);
    if done {
        p.completed |= bit;
        p.skipped &= !bit;
    } else if p.completed & bit == 0 {
        p.skipped |= bit;
    }
    if n < 40 {
        p.chapter = n + 1;
    } else {
        p.folded = true;
    }
}
#[test]
fn skipped_is_not_completed() {
    let mut p = PioneerRecord {
        chapter: 1,
        ..Default::default()
    };
    advance(&mut p, false);
    assert_eq!((p.chapter, p.skipped, p.completed), (2, 1, 0));
    p.chapter = 1;
    advance(&mut p, true);
    assert_eq!((p.skipped, p.completed), (0, 1));
}
impl Meadow {
    pub(super) fn pin_settler(&mut self, id: u64) {
        let w = &mut self.city.world;
        if let Some(p) = &mut w.pioneers {
            if !p.hidden
                && (p.chapter == 1 || p.founder.is_none())
                && w.camp.as_ref().is_some_and(|c| c.people.contains_key(&id))
            {
                p.founder = Some(id);
                self.hud = true;
            }
        }
    }
    pub(super) fn survey_credit(&mut self) {
        if let Some(mut p) = self.city.world.pioneers {
            if !p.hidden && matches!(p.chapter, 29 | 31) && lesson(self, p).done {
                advance(&mut p, true);
                self.city.world.pioneers = Some(p);
            }
        }
    }
}
#[test]
fn only_founders_can_be_pinned() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.city.world.pioneers = Some(PioneerRecord {
        chapter: 1,
        ..Default::default()
    });
    g.pin_settler(11);
    assert_eq!(g.city.world.pioneers.unwrap().founder, None);
}
#[test]
fn default_family_reaches_town_lessons_without_skipping() {
    use observer_sim::meadow::settlers::{Camp, Scenario};
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let site = tile(41, 48).unwrap();
    let party = Camp::assemble(Scenario::Homesteaders, &mut city, site, 255, 2, false).unwrap();
    let id = *party.people.keys().next().unwrap();
    city.world.camp = Some(party);
    city.world.pioneers = Some(PioneerRecord {
        chapter: 1,
        ..Default::default()
    });
    let mut g = Meadow::from_city(city);
    g.selected = Some(site);
    g.act(Button::Follow(Focus::Person(id)));
    for _ in 0..24 * 100 {
        let p = g.city.world.pioneers.unwrap();
        if p.chapter == 11 {
            break;
        }
        if lesson(&g, p).done {
            g.act(Button::Pioneer(Action::Advance(true)));
        } else {
            let mut camp = g.city.world.camp.take().unwrap();
            camp.advance_hour(&g.city);
            g.city.world.camp = Some(camp);
        }
    }
    let p = g.city.world.pioneers.unwrap();
    assert_eq!(
        (p.chapter, p.completed, p.skipped),
        (11, 1023, 0),
        "{}",
        lesson(&g, p).evidence
    );
}
