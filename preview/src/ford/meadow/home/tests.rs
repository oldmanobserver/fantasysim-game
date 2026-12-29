use super::*;
#[test]
fn front_door_round_trip() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!(
        "vale-menu-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    g.menu.root = dir.clone();
    g.title_scene();
    assert!(g.city.total.people > 0);
    assert!(g.menu.latest().is_none());
    for page in [
        Root,
        New,
        Save,
        Load,
        Settings(0),
        Settings(1),
        Settings(2),
        Settings(3),
        Confirm(Quit),
    ] {
        g.enter(page);
        g.home_draw();
        for (i, ([x, y, w, h], _)) in g.menu.buttons.clone().into_iter().enumerate() {
            g.cursor = (x + w / 2., y + h / 2.);
            assert_eq!(g.menu_hit(), Some(i));
        }
    }
    g.enter(Root);
    g.home_event(&WindowEvent::CloseRequested);
    assert!(!g.quitting() && g.menu.page == Confirm(Quit));
    g.choose_home(Back);
    assert!(g.menu.page == Root);
    g.change_pref(0);
    g.change_pref(3);
    g.change_pref(7);
    g.choose_home(Bind(0));
    g.bind_key(KeyCode::KeyQ);
    g.menu.prefs = Prefs::default();
    g.access.bells.music_off = false;
    g.read_prefs();
    assert!(g.fullscreen() && g.access.bells.music_off && !g.access.bells.ambience_off);
    assert_eq!(g.menu.translate(KeyCode::KeyQ), Some(KeyCode::Space));
    assert_eq!(g.menu.translate(KeyCode::Space), Some(KeyCode::KeyQ));
    g.choose_home(Start(false));
    assert!(g.paused && !g.guided() && !g.city.world.finance.unlimited);
    assert_eq!(g.city.total.people, 0);
    let first = g.city.encode().unwrap();
    g.slots(true);
    g.choose_home(Write(0));
    assert!(dir.join("meadow.sav").exists());
    g.city.step();
    let second = g.city.encode().unwrap();
    g.slots(true);
    g.choose_home(Write(1));
    assert!(dir.join("slot-2/meadow.sav").exists());
    let mut restart = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    restart.menu.root = dir.clone();
    restart.title_scene();
    restart.scan();
    assert_eq!(restart.menu.latest(), Some(1));
    restart.home_draw();
    assert!(restart.menu.buttons[0].1 == Read(1));
    restart.choose_home(Read(1));
    assert_eq!(restart.city.encode().unwrap(), second);
    g.slots(true);
    g.choose_home(Write(0));
    assert!(g.menu.page == Confirm(Write(0)));
    g.choose_home(Back);
    assert_eq!(fs::read(dir.join("meadow.sav")).unwrap(), first);
    g.choose_home(Write(0));
    g.choose_home(Accept);
    fs::write(dir.join("meadow.sav"), b"broken").unwrap();
    g.slots(false);
    assert!(g.menu.slots[0].summary.contains("Backup"));
    g.choose_home(Read(0));
    assert_eq!(g.city.encode().unwrap(), second);
    g.choose_home(Accept);
    assert_eq!(g.city.encode().unwrap(), first);
    g.open_menu();
    g.choose_home(Start(true));
    g.choose_home(Accept);
    assert!(g.guided() && g.paused);
    g.lesson_action(Button::Menu);
    assert!(g.menu_open());
    g.choose_home(Quit);
    g.choose_home(Accept);
    assert!(g.quitting());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn independent_chapters() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!(
        "vale-course-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    g.menu.root = dir.clone();
    g.menu.seed = 46;
    g.menu.playing = true;
    g.city.step();
    let original = g.city.encode().unwrap();
    g.open_chapters();
    for n in (1..=11).rev() {
        g.size = if n % 2 == 0 {
            (1024, 768)
        } else {
            (3840, 2054)
        };
        g.home_draw();
        assert!(g.menu.buttons.iter().any(|(_, a)| *a == Launch(n, false)));
        g.choose_home(Skip(n));
        g.open_chapters();
        assert!(g.menu.progress[n as usize - 1].skipped);
        g.choose_home(Launch(n, false));
        g.exercise_step();
        g.lesson_action(Button::LeaveLesson);
        g.choose_home(Launch(n, true));
        assert_eq!(g.lesson, Some(1));
        while g.guided() {
            g.exercise_step();
            if n == 1 && g.lesson == Some(2) {
                g.finish_lesson_stroke(tile(43, 46).unwrap(), tile(46, 46).unwrap());
            }
            if n == 1 && g.lesson == Some(12) {
                g.lesson_action(Button::Play);
                g.tick(1.);
            }
            if (n == 1 && matches!(g.lesson, Some(2 | 12)))
                || g.lesson == Some(6)
                || g.lesson.is_some_and(|i| i + 1 == g.lesson_count())
            {
                let step = g.lesson;
                let before = g.city.encode().unwrap();
                g.lesson_action(Button::Chapters);
                g.choose_home(Launch(n, true));
                assert_eq!(g.lesson, step);
                assert!(
                    before == g.city.encode().unwrap(),
                    "resume differs chapter {n}"
                );
            }
        }
        assert!(g.menu.progress[n as usize - 1].completed);
        g.choose_home(Launch(n, false));
        assert_eq!(g.lesson, Some(0));
        g.exercise_step();
        g.lesson_action(Button::Chapters);
        assert!(original == g.city.encode().unwrap());
    }
    for n in 1..=11 {
        g.choose_home(Launch(n, true));
        assert_eq!(g.lesson, Some(1));
        g.lesson_action(Button::Chapters);
    }
    assert!(g.menu.progress.iter().all(|p| p.completed));
    g.choose_home(Launch(1, false));
    assert!(g.menu.page == Confirm(Launch(1, false)));
    g.choose_home(Back);
    g.choose_home(Launch(1, true));
    assert_eq!(g.lesson, Some(1));
    g.lesson_action(Button::Chapters);
    g.choose_home(Launch(1, false));
    g.choose_home(Accept);
    assert_eq!(g.lesson, Some(0));
    g.lesson_action(Button::Chapters);
    g.choose_home(Launch(2, true));
    assert_eq!(g.lesson, Some(1));
    g.lesson_action(Button::Chapters);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn continue_learning_preserves_other_lessons() {
    use tutorial::Coach;
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    let root = std::env::temp_dir().join(format!(
        "vale-next-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    g.menu.root = root.clone();
    g.open_chapters();
    g.choose_home(Launch(2, false));
    g.exercise_step();
    g.lesson_action(Button::Chapters);
    g.choose_home(Launch(1, false));
    for _ in 0..16 {
        g.exercise_step();
    }
    g.lesson_action(Button::Mentor(Coach::Answer(1)));
    assert!(!g.menu.progress[0].mastered);
    g.finish_lesson_stroke(tile(45, 43).unwrap(), tile(47, 45).unwrap());
    let expanded = g.city.encode().unwrap();
    g.lesson_action(Button::Chapters);
    g.choose_home(Launch(1, true));
    assert!(expanded == g.city.encode().unwrap());
    g.lesson_action(Button::Mentor(Coach::Next));
    assert_eq!((g.training.number, g.lesson), (2, Some(1)));
    g.lesson_action(Button::Chapters);
    assert!(g.menu.progress[0].mastered && g.menu.progress[0].completed);
    fs::remove_dir_all(root).unwrap();
}
