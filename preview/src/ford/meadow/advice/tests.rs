use super::*;

#[test]
fn profile_and_non_interrupting_tips() {
    let root = std::env::temp_dir().join(format!(
        "vale-advice-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut g = Meadow::from_city(City::new(73, [36, 12, 16, 30, 24]));
    g.load_advice(&root);
    g.city.total.people = 1;
    g.city.world.finance.arrears = 40;
    g.access_action(Advice(Snooze(5)));
    g.advisor_tick(299.);
    assert!(g.access.advisor.current.is_none());
    g.advisor_tick(1.);
    assert_eq!(g.access.advisor.current, Some(1));
    g.access_action(Advice(Snooze(15)));
    assert_eq!(g.access.advisor.snooze, 900.);
    g.access_action(Advice(Snooze(0)));
    assert_eq!(g.access.advisor.snooze, 0.);
    g.access_action(Advice(Reset));
    g.access_action(Advice(Mode(2)));
    g.advisor_tick(60.);
    assert!(g.access.advisor.current.is_none());
    g.access_action(Advice(Mode(1)));
    let before = (g.paused, g.tray, g.city.day());
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, Some(1));
    assert_eq!(before, (g.paused, g.tray, g.city.day()));
    g.access_action(Advice(Later));
    g.load_advice(&root);
    assert_eq!(g.access.advisor.mode, 1);
    assert_eq!(g.access.advisor.seen, 2);
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, None);
    g.access_action(Advice(Reset));
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, Some(1));
    g.access_action(Advice(Mute(1)));
    g.load_advice(&root);
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, None);
    g.access_action(Advice(Open));
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| *b == Access(Advice(Show(1)))));
    g.access_action(Advice(Show(1)));
    assert_eq!(g.tray, 6);
    assert!(!g.access.help);
    fs::remove_file(root.join("advice.json")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn localized_tips_fit() {
    for (_, _, en, de) in TOPICS {
        for s in [en, de] {
            assert!(crate::ford::ui::width(0, s) < 535., "{s}");
        }
    }
}

#[test]
fn vacancy_hints_wait_for_move_ins_to_settle() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut a = Advisor {
        cooldown: 90.,
        poll: 0.5,
        ..Default::default()
    };
    for (homes, seconds, ready) in [
        (1, 1., false),
        (1, 15., false),
        (2, 6., false),
        (2, 19., false),
        (2, 1., true),
    ] {
        city.total.households = homes;
        a.advance(&city, 12, seconds, true);
        for i in [11, 12] {
            a.active = 1 << i;
            a.age[i] = 30.;
            assert_eq!(a.candidate(12), ready.then_some(i));
        }
    }
}
#[test]
fn urgent_alerts_interrupt_tips_and_rearm_after_recovery() {
    for (speed, delay) in [(1, 5.), (4, 4.), (12, 3.)] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.total.people = 1;
        let mut a = Advisor {
            cooldown: 90.,
            poll: 0.5,
            ..Default::default()
        };
        a.advance(&city, speed, 9., true);
        assert_eq!(a.current, Some(FOOD_PLAN));
        city.world.finance.arrears = 10;
        a.advance(&city, speed, delay - 0.5, true);
        assert_eq!(a.current, Some(FOOD_PLAN));
        a.advance(&city, speed, 0.5, true);
        assert_eq!(a.current, Some(1));
        assert_eq!(a.acknowledged, 0);
        a.advance(&city, speed, 16., true);
        assert_eq!(a.current, None);
        assert_eq!(a.acknowledged, 0);
        a.advance(&city, speed, 44., true);
        assert_eq!(a.current, Some(1));
        a.acknowledged |= 2;
        city.world.finance.arrears = 0;
        a.advance(&city, speed, 0.5, true);
        assert_eq!(a.resolved & 2, 2);
        city.world.finance.arrears = 5;
        a.advance(&city, speed, delay, true);
        assert_eq!(a.current, Some(1));
        assert_eq!(a.resolved & 2, 0);
        assert_eq!(a.acknowledged & 2, 0);
    }
}
#[test]
fn advisor_topics_have_controls_and_destinations() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    for german in [false, true] {
        g.access.german = german;
        g.access_action(Advice(Open));
        let mut mask = 0;
        for page in 0..3 {
            g.access_action(Advice(Page(page)));
            panel::draw(&mut g);
            for &i in topics(page) {
                mask |= 1 << i;
                assert!(target(i) != Button::Ignore);
                for cmd in [Show(i), Mute(i)] {
                    let ([x, y, w, h], b) = g
                        .buttons
                        .iter()
                        .find(|(_, b)| *b == Access(Advice(cmd)))
                        .unwrap();
                    g.cursor = (*x + *w / 2., *y + *h / 2.);
                    assert!(g.button() == Some(*b));
                }
            }
        }
        assert_eq!(mask, (1 << TOPICS.len()) - 1);
    }
}

#[test]
fn food_warning_precedes_first_meal_without_vacancy_during_building() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut a = Advisor::default();
    let id = tile(46, 48).unwrap();
    city.edit(id, id + 5, Road);
    city.edit(id + SIDE, id + 5 + 3 * SIDE, Homes);
    a.advance(&city, 1, 90., false);
    assert_eq!(a.current, None);
    city.step();
    a.advance(&city, 1, 0.5, true);
    assert_eq!(a.current, Some(FOOD_PLAN));
    assert_eq!(city.world.economy.relief.missed, 0);
    a.advance(&city, 1, 0.5, true);
    a.advance(&city, 1, 90., true);
    assert_eq!(a.settled_for, 0.);
    assert_eq!(a.seen & (1 << 11), 0);
    city.edit(id - SIDE, id + 1 - 2 * SIDE, Commerce);
    city.edit(id + 2 - SIDE, id + 5 - 4 * SIDE, Farms);
    assert!(!relevant(&city, FOOD_PLAN));
}
#[test]
fn low_reserve_deterioration_and_immediate_danger() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut a = Advisor::default();
    city.world.finance.net = -10;
    city.world.finance.cash = 71;
    a.advance(&city, 1, 1., true);
    assert_eq!(a.current, None);
    city.world.finance.cash = 70;
    a.advance(&city, 1, 0.5, true);
    assert_eq!(a.current, Some(LOW_RESERVES));
    a.acknowledged |= 1 << LOW_RESERVES;
    a.current = None;
    city.world.finance.cash = 40;
    a.advance(&city, 1, 60., true);
    assert_eq!(a.current, None);
    city.world.finance.cash = 10;
    a.advance(&city, 1, 0.5, true);
    assert_eq!(a.current, Some(LOW_RESERVES));
    city.world.defense.active = true;
    a.advance(&city, 1, 0.5, true);
    assert_eq!(a.current, Some(DANGER));
}
#[test]
fn discovery_tips_wait_for_idle_time() {
    for (speed, interval) in [(1, 120.), (4, 105.), (12, 90.)] {
        let mut a = Advisor {
            active: 1 << 4,
            cooldown: interval - 1.,
            idle: 10.,
            ..Default::default()
        };
        a.age[4] = 40.;
        assert_eq!(a.candidate(speed), None);
        a.cooldown += 1.;
        a.idle = 0.;
        assert_eq!(a.candidate(speed), None);
        a.idle = 4.;
        assert_eq!(a.candidate(speed), Some(4));
    }
}

#[test]
fn every_advisor_action_fits_in_both_languages() {
    let g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    for i in 0..COUNT {
        let (en, de) = action_label(&g, i);
        for label in [en, de] {
            assert!(
                !label.is_empty() && crate::ford::ui::width(0, label) <= 181.,
                "{label}"
            );
        }
    }
}

#[test]
fn advisor_opens_the_specific_page_without_spending_or_toggling_it_closed() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    let before = (g.city.day(), g.city.world.finance.cash, g.paused);
    for (topic, tray) in [
        (21, 7),
        (9, 40),
        (2, 5),
        (3, 5),
        (19, 5),
        (17, 23),
        (22, 36),
    ] {
        for _ in 0..2 {
            g.access_action(Advice(Show(topic)));
            assert_eq!(g.tray, tray, "topic {topic}");
            if topic == 21 {
                assert!(g.signatures);
            }
            if topic == 9 {
                assert_eq!(g.desk, 0);
                assert!(g.selected.is_none());
            }
        }
    }
    assert_eq!(before, (g.city.day(), g.city.world.finance.cash, g.paused));
}

impl Meadow {
    pub(in crate::ford::meadow) fn show_test_advice(&mut self, i: usize) {
        self.access.advisor.current = Some(i);
    }
}
#[test]
fn every_toast_opens_without_spending_or_advancing_time() {
    for i in 0..COUNT {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.show_test_advice(i);
        panel::draw(&mut g);
        let ([x, y, w, h], b) = g
            .buttons
            .iter()
            .copied()
            .find(|(_, b)| *b == Access(Advice(Show(i))))
            .unwrap();
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(b), "Blocked topic {i}");
        let before = (g.city.day(), g.city.world.finance.cash, g.paused);
        g.act(b);
        panel::draw(&mut g);
        assert!(g.access.advisor.current.is_none());
        assert_eq!(
            before,
            (g.city.day(), g.city.world.finance.cash, g.paused),
            "Topic {i}"
        );
    }
}

#[test]
fn frontier_farm_does_not_require_a_market() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.begin_frontier(12).unwrap();
    city.edit(tile(43, 45).unwrap(), tile(48, 43).unwrap(), Farms);
    city.total.people = 6;
    assert!(!relevant(&city, FOOD_PLAN));
    assert!(!relevant(&city, 3));
}
