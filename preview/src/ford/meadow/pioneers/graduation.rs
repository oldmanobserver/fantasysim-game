//! A one-time choice offered only after settlement outcomes are visible.
use super::*;

pub(super) fn established(c: &City) -> bool {
    let e = &c.world.economy;
    if c.world.camp.as_ref().is_some_and(|k| !k.people.is_empty())
        || e.residents.is_empty()
        || e.received == 0
        || e.receipts == 0
        || e.consumed == 0
        || c.total.staffed[0] == 0
        || c.total.staffed[1] == 0
        || !c.short_homes().is_empty()
    {
        return false;
    }
    e.residents.values().all(|r| {
        c.world
            .lots
            .get(&r.home)
            .is_some_and(|lot| lot.kind == Homes && lot.built())
    }) && e.residents.values().any(|r| r.job.is_some())
}
pub(super) fn draw(c: &mut Canvas<Button>) {
    let area = [360., 62., 560., 220.];
    c.buttons.push((area, Button::Ignore));
    c.panel(area, BG);
    c.center(640., 81., 2, "Your settlement is established!", GOLD);
    for (i, s) in [
        "Families have permanent homes. Farmers and shopkeepers",
        "are at work, and food has reached the market.",
        "Your town stays playable either way. Use F1 for help.",
        "Press F5 to save this town. Insert opens your saves.",
    ]
    .into_iter()
    .enumerate()
    {
        c.fitted(375., 119. + i as f32 * 24., 522., 0, s, WHITE)
    }
    for (x, label, choice) in [
        (376., "Continue with guidance", true),
        (645., "Play independently", false),
    ] {
        c.button(
            [x, 225., 258., 40.],
            label,
            Button::Pioneer(Action::Graduate(choice)),
            choice,
        );
    }
}
#[test]
fn graduation_is_earned_once_and_the_same_town_remains() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    assert!(!established(&c));
    let t = tile(44, 46).unwrap();
    c.author(creator::Action::Village, t, t).unwrap();
    assert!(!established(&c));
    for _ in 0..2880 {
        c.step();
        if established(&c) && c.world.economy.produced > 0 {
            break;
        }
    }
    assert!(established(&c));
    let mut g = Meadow::from_city(c);
    g.size = (1280, 720);
    for keep in [true, false] {
        g.city.world.pioneers = Some(PioneerRecord {
            chapter: 15,
            ..Default::default()
        });
        g.pioneer_action(Action::Advance(true));
        assert!(g.guide_graduation && g.paused);
        panel::draw(&mut g);
        assert!(g
            .buttons
            .iter()
            .any(|b| b.1 == Button::Pioneer(Action::Graduate(keep))));
        let tick = g.city.world.ticks;
        g.pioneer_action(Action::Graduate(keep));
        let p = g.city.world.pioneers.unwrap();
        assert!(p.graduated && p.hidden != keep && p.chapter == 16);
        assert_eq!(g.city.world.ticks, tick);
        g.show_topic(15);
        g.pioneer_action(Action::Advance(true));
        assert!(!g.guide_graduation);
    }
}
