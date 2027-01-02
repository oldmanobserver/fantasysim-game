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
        ChooseStart,
        Visits,
        New,
        Lessons,
        Confirm(ExtendedTour),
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
    g.home_draw();
    assert!(g
        .menu
        .buttons
        .iter()
        .map(|b| b.1)
        .eq([Go(NewGame), Go(Tab(0)), Quit]));
    let tick = g.city.world.ticks;
    g.title_tick(0.2);
    assert!(g.city.world.ticks > tick);
    g.access.still = true;
    let tick = g.city.world.ticks;
    g.title_tick(0.2);
    assert_eq!(tick, g.city.world.ticks);
    g.choose_home(Go(Catalogue));
    g.home_draw();
    for a in [Festival, FieldTrip(0), FieldTrip(7), HouseWalk] {
        assert!(g.menu.buttons.iter().any(|b| b.1 == a));
    }
    g.choose_home(Back);
    g.home_event(&WindowEvent::CloseRequested);
    assert!(!g.quitting() && g.menu.page == Confirm(Quit));
    g.choose_home(Back);
    assert!(g.menu.page == Root);
    g.change_pref(0);
    g.change_pref(3);
    g.change_pref(7);
    g.choose_home(Bind(0));
    g.bind_key(KeyCode::KeyQ);
    // Old profiles saved the physical F9 key. Preserve all unrelated customizations.
    let saved = dir.join("options.json");
    fs::write(
        &saved,
        fs::read_to_string(&saved).unwrap().replace("Insert", "F9"),
    )
    .unwrap();
    g.menu.prefs = Prefs::default();
    g.access.bells.music_off = false;
    g.read_prefs();
    assert!(g.fullscreen() && g.access.bells.music_off && !g.access.bells.ambience_off);
    assert_eq!(g.menu.translate(KeyCode::KeyQ), Some(KeyCode::Space));
    assert_eq!(g.menu.translate(KeyCode::Space), Some(KeyCode::KeyQ));
    assert!(g.menu.prefs.keys.contains(&KeyCode::Insert));
    assert!(!g.menu.prefs.keys.contains(&KeyCode::F9));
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
fn extended_tour_protects_current_town_and_starts_separately() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.menu.seed = 46;
    g.menu.playing = true;
    g.city.step();
    let original = g.city.encode().unwrap();
    g.open_chapters();
    for size in [(1024, 768), (1280, 720), (3840, 2054)] {
        g.size = size;
        g.home_draw();
        let ([x, y, w, h], _) = *g
            .menu
            .buttons
            .iter()
            .find(|(_, a)| *a == ExtendedTour)
            .unwrap();
        g.cursor = (x + w / 2., y + h / 2.);
        let (_, action) = g.menu.buttons[g.menu_hit().unwrap()];
        g.choose_home(action);
        assert!(g.menu.page == Confirm(ExtendedTour));
        g.choose_home(Back);
        assert!(g.menu.page == Lessons);
        assert_eq!(g.city.encode().unwrap(), original);
    }
    g.choose_home(ExtendedTour);
    g.choose_home(Accept);
    assert!(!g.menu_open() && g.paused && g.guided());
    assert_eq!(g.lesson_count(), 30);
    assert_eq!(g.lesson, Some(0));
    assert_eq!(g.city.world.ticks, 0);
    g.choose_home(Start(true));
    g.choose_home(Accept);
    assert!(g.guided() && g.lesson_count() < 55);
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

#[test]
fn settings_commit_cancel_and_timeout() {
    use settings::Edit::*;
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!(
        "vale-display-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    g.menu.root = dir.clone();
    g.menu.session.monitors = vec!["Automatic".into(), "Second".into()];
    g.enter(Settings(0));
    g.edit(Mode, 1);
    g.edit(Monitor, 1);
    g.edit(Size, 3);
    assert_eq!(g.display().0, 0);
    g.edit(Apply, 1);
    assert_eq!(g.display(), (1, 1, 3, 0, true));
    assert!(!dir.join("options.json").exists());
    g.menu.session.deadline = Some(std::time::Instant::now() - std::time::Duration::from_secs(16));
    g.check_preview();
    assert_eq!(g.display(), (0, 0, 0, 0, false));
    g.edit(Mode, 1);
    g.edit(Apply, 1);
    g.choose_home(Back);
    assert_eq!(g.display().0, 0);
    g.edit(Mode, 2);
    g.edit(Cap, 3);
    g.edit(Idle, -1);
    g.edit(Scale, 2);
    g.enter(Settings(1));
    g.slide(1, preferences::TRACK + preferences::LENGTH / 2.);
    g.access.bells.music_off = true;
    g.edit(Mute(1), 1);
    assert!(!g.menu.prefs.data.mute[1] && !g.access.bells.music_off);
    g.edit(Mute(2), 1);
    g.edit(Pace, 2);
    g.edit(Sample, 1);
    g.enter(Settings(4));
    assert_eq!(g.menu.session.sample, 0);
    g.edit(Detail(8), 1);
    g.edit(Apply, 1);
    g.edit(Keep, 1);
    assert_eq!(g.display(), (2, 0, 0, 0, false));
    assert_eq!(g.rendering(true).3, 120);
    assert_eq!(g.rendering(false).3, 5);
    assert_eq!(g.menu.prefs.data.levels[1], 50);
    let saved = g.menu.prefs.data.clone();
    g.edit(ResetTab, 1);
    g.edit(Cancel, 1);
    assert_eq!(g.menu.prefs.data, saved);
    g.choose_home(Back);
    g.menu.prefs = Default::default();
    g.read_prefs();
    assert_eq!(g.menu.prefs.data, saved);
    g.enter(Settings(0));
    g.edit(Reset, 1);
    g.edit(Apply, 1);
    assert_eq!(g.display(), (0, 0, 0, 1, false));
    g.title_scene();
    g.choose_home(Start(false));
    g.menu.prefs.data.autosave = 1;
    g.menu.session.elapsed = 299.9;
    g.paused = true;
    g.preferences_tick(0.2);
    assert!(!dir.join("autosave").exists());
    g.paused = false;
    g.preferences_tick(0.2);
    assert!(dir.join("autosave/meadow.sav").exists(), "{}", g.message);
    let saved_city = g.city.encode().unwrap();
    g.city.step();
    g.slots(false);
    g.choose_home(Read(6));
    g.choose_home(Accept);
    assert_eq!(g.city.encode().unwrap(), saved_city);
    assert_eq!(g.menu.latest(), Some(6));
    g.menu.playing = false;
    g.enter(Root);
    g.home_draw();
    assert!(g.menu.buttons.iter().map(|b| b.1).eq([
        Read(6),
        Go(NewGame),
        Go(LoadGame),
        Go(Tab(0)),
        Quit
    ]));
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn settings_layout_and_targets() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    for size in [(960, 540), (3840, 2160), (1280, 1024), (3440, 1440)] {
        g.size = size;
        for tab in 0..6 {
            g.enter(Settings(tab));
            g.menu.prefs.data.ui = tab;
            let mesh = g.home_draw();
            assert!(mesh.iter().all(|v| v[0].abs() <= 1. && v[1].abs() <= 1.));
            for (i, ([x, y, w, h], _)) in g.menu.buttons.clone().into_iter().enumerate() {
                g.cursor = (x + w / 2., y + h / 2.);
                assert_eq!(g.menu_hit(), Some(i));
            }
        }
    }
}

#[test]
fn free_play_from_terrain_picker_to_resident_journal() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.title_scene();
    g.enter(New);
    for action in [Landscape, Landscape, Start(false)] {
        g.home_draw();
        let (index, ([x, y, w, h], _)) = g
            .menu
            .buttons
            .iter()
            .copied()
            .enumerate()
            .find(|(_, (_, a))| *a == action)
            .unwrap();
        g.cursor = (x + w / 2., y + h / 2.);
        assert_eq!(g.menu_hit(), Some(index));
        g.choose_home(action);
    }
    assert!(g.paused && !g.guided() && g.city.world.lots.is_empty());
    assert_eq!(g.city.world.landform, Landform::Lowlands);
    let a = tile(44, 46).unwrap();
    let site = a + SIDE;
    let choose = |g: &mut Meadow, b: Button| {
        panel::draw(g);
        assert!(g.buttons.iter().any(|(_, action)| *action == b));
        g.act(b);
    };
    g.act(Button::Tool(Inspect));
    g.commit(site, site);
    choose(&mut g, Button::Tool(Road));
    g.commit(a, a + 7);
    g.act(Button::Tool(Inspect));
    g.commit(site, site);
    choose(&mut g, Button::Tray(2));
    g.act(Button::Tool(Homes));
    // A one-tile strip cannot shelter either three-person household.
    g.commit(site, site + 4);
    for _ in 0..720 {
        g.city.step();
    }
    assert!(g.city.world.economy.residents.is_empty());
    let founders = g.city.register().camping;
    assert_eq!(founders.len(), 6);
    g.commit(site + SIDE, site + 4 + 2 * SIDE);
    for _ in 0..7 * 720 {
        g.city.step();
        if founders
            .iter()
            .all(|id| g.city.world.economy.residents.contains_key(id))
        {
            break;
        }
    }
    assert!(founders
        .iter()
        .all(|id| g.city.world.economy.residents.contains_key(id)));
    let (&pid, person) = g
        .city
        .world
        .economy
        .residents
        .iter()
        .next()
        .ok_or("no household")?;
    let home = person.home;
    g.act(Button::Tool(Inspect));
    g.commit(home, home);
    panel::draw(&mut g);
    let id = g
        .buttons
        .iter()
        .find_map(|(_, b)| {
            if let Button::Journal(i) = b {
                Some(*i)
            } else {
                None
            }
        })
        .ok_or("missing journal")?;
    assert_eq!(
        g.city.world.economy.residents[&id].home,
        g.city.world.economy.residents[&pid].home
    );
    choose(&mut g, Button::Journal(id));
    assert_eq!(g.city.journal_id(g.selected, g.resident_index), Some(id));
    let save = g.city.encode()?;
    let mut copy = City::new(46, g.city.capacity);
    copy.restore(&save)?;
    assert_eq!(copy.world, g.city.world);
    Ok(())
}

#[test]
fn journey_save_from_menu_reopens_the_same_town() {
    let dir = std::env::temp_dir().join(format!(
        "vale-journey-menu-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut game = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    game.menu.root = dir.clone();
    game.menu.seed = 46;
    game.menu.playing = true;
    game.walk_opening(29);
    game.lesson_action(Button::Journey(1));
    game.lesson_action(Button::Menu);
    game.home_draw();
    assert!(game.menu.buttons.iter().any(|(_, a)| *a == Go(SaveGame)));
    game.choose_home(Go(SaveGame));
    game.choose_home(Write(0));
    assert!(game.guided() && !game.menu_open());
    let before = game.city.encode().unwrap();
    game.scan();
    assert!(game.menu.slots[0].summary.contains("Guide"));
    game.open_menu();
    game.choose_home(Read(0));
    game.choose_home(Accept);
    assert!(!game.guided() && game.paused && game.training.can_review);
    game.access_action(access::Action::Guide);
    game.access_action(access::Action::ReviewTown);
    game.lesson_action(Button::NextGuide);
    assert!(game.guided() && game.lesson == Some(0));
    assert_eq!(before, game.city.encode().unwrap());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn match_day_region_returns_to_the_same_live_fixture() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.menu.playing = true;
    g.enter(New);
    g.choose_home(MapSize);
    g.enter(Visits);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|(_, a)| *a == Festival));
    g.choose_home(Festival);
    assert!(g.menu.page == Confirm(Festival));
    g.choose_home(Accept);
    assert!(g.paused && g.menu.page == Closed);
    assert_eq!(g.city.region_size(), Some(province::Extent::Empire));
    let cap = g.city.capital_number();
    assert!(g.city.regional_riders().len() >= 7);
    let arena = g.city.next_arena(None).unwrap();
    assert!(g.city.fixture_live(arena));
    use region_map::Op;
    for op in [Op::Open, Op::Select(0), Op::Enter] {
        g.region_map_action(op);
    }
    assert_eq!(g.city.district_number(), 0);
    assert!(g.city.world.lots.is_empty());
    g.city.step();
    let bytes = g.city.encode()?;
    let mut copy = City::new_game(46, g.city.capacity);
    copy.restore(&bytes)?;
    g.replace_town(copy, false);
    for op in [Op::Open, Op::Select(cap), Op::Enter] {
        g.region_map_action(op);
    }
    assert_eq!(g.city.minute(), 1142);
    assert!(g.city.fixture_live(arena) && g.city.venue_attendance(arena) > 0);
    Ok(())
}

#[test]
fn house_walk_is_a_playable_menu_start() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.menu.playing = true;
    g.enter(Visits);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|(_, a)| *a == HouseWalk));
    g.choose_home(HouseWalk);
    assert!(g.menu.page == Confirm(HouseWalk));
    g.choose_home(Accept);
    assert!(g.paused && g.menu.page == Closed, "{}", g.menu.note);
    assert_eq!(g.city.region_size(), Some(province::Extent::Kingdom));
    assert!(g
        .city
        .world
        .plots
        .values()
        .any(|p| p.width == 5 && p.depth == 5));
}

#[test]
fn living_street_requires_confirmation_and_opens_paused() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.menu.playing = true;
    g.enter(Visits);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|(_, a)| *a == LivingStreet));
    g.choose_home(LivingStreet);
    assert!(g.menu.page == Confirm(LivingStreet));
    g.choose_home(Accept);
    assert!(
        g.paused && g.menu.page == Closed && g.city.total.people > 0,
        "{}",
        g.menu.note
    );
}

#[test]
fn free_play_expanded_arrivals_still_start_empty() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.enter(New);
    g.choose_home(Peoples);
    g.choose_home(Start(false));
    assert!(g.city.world.economy.all_peoples && g.paused && g.city.total.people == 0);
}
#[test]
fn visits_offer_active_atlas_controls() {
    for (visit, label) in [
        (Architecture, super::super::atlas::Op::Visit),
        (Neighbours, super::super::atlas::Op::Ride),
    ] {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.size = (1280, 720);
        g.menu.playing = true;
        g.enter(Visits);
        g.home_draw();
        assert!(g.menu.buttons.iter().any(|(_, a)| *a == visit));
        g.choose_home(visit);
        assert!(g.menu.page == Confirm(visit));
        g.choose_home(Accept);
        assert!(g.paused && g.menu.page == Closed, "{}", g.menu.note);
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| *b == Button::Atlas(label)));
        g.verify_visit_save().unwrap();
    }
}
#[test]
fn choose_households_and_supplies() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.enter(New);
    g.choose_home(ExpeditionSetup);
    g.choose_home(Roster);
    g.choose_home(Families);
    g.choose_home(Packing);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|(_, a)| *a == Families));
    let (_, camp) = g.prepare_party().unwrap();
    assert_eq!(camp.people.len(), 9);
    assert_eq!(camp.food_days(), 4);
    assert_eq!(camp.cargo.seed, 15);
}
#[test]
fn manifest_edits_follow_people_into_the_world() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.enter(New);
    g.choose_home(ExpeditionSetup);
    g.choose_home(Roster);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|(_, a)| *a == Train(0)));
    assert!(!g.menu.buttons.iter().any(|(_, a)| *a == Train(2)));
    let (_, old) = g.prepare_party().unwrap();
    g.choose_home(Train(0));
    g.choose_home(PackTools);
    let (mut city, camp) = g.prepare_party().unwrap();
    assert_eq!(old.cargo.kg(), camp.cargo.kg());
    assert_eq!(old.cargo.food, camp.cargo.food + 6);
    assert_eq!(old.cargo.tools + 2, camp.cargo.tools);
    assert_ne!(old.people[&1].skill, camp.people[&1].skill);
    assert_eq!(old.people[&3], camp.people[&3]);
    city.world.camp = Some(camp.clone());
    city.restore(&city.encode().unwrap()).unwrap();
    assert_eq!(city.world.camp, Some(camp));
}

#[test]
fn founding_expeditions_launch() {
    for start in 0..5 {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.size = (1280, 720);
        g.enter(New);
        g.choose_home(ExpeditionSetup);
        g.menu.origin = start;
        g.menu.tradition = start + 3;
        g.home_draw();
        assert!(g.menu.buttons.iter().any(|(_, a)| *a == Depart));
        g.choose_home(Depart);
        if g.menu.page == Confirm(Depart) {
            g.choose_home(Accept);
        }
        assert!(g.paused && g.city.world.camp.is_some(), "{}", g.menu.note);
        for _ in 0..30 {
            g.city.step();
        }
        assert_eq!(g.city.world.camp.as_ref().unwrap().hours, 1);
    }
}
#[test]
fn catalogue_controls_and_clocks() {
    for size in [(1280, 720), (3840, 2160)] {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.size = size;
        g.enter(Visits);
        g.home_draw();
        assert_eq!(g.menu.buttons.len(), 17);
        for (i, ([x, y, w, h], a)) in g.menu.buttons.clone().into_iter().take(16).enumerate() {
            g.cursor = (x + w / 2., y + h / 2.);
            assert_eq!(g.menu_hit(), Some(i));
            if size.0 == 1280 {
                let mut town = Meadow::from_city(City::new(46, g.city.capacity));
                town.choose_home(a);
                town.poll_city_visit(true);
                assert!(town.menu.playing && town.paused);
                let t = town.city.minute();
                assert!(
                    visits::HINTS[i].starts_with(&format!("{:02}:{:02}", t / 60, t % 60)),
                    "visit {i} at {t}"
                );
            }
        }
    }
}
#[test]
fn visit_review_restart_and_cancel() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.choose_home(FieldTrip(2));
    assert!(g.menu.review.is_some());
    let start = g.city.encode().unwrap();
    g.city.step();
    let later = g.city.encode().unwrap();
    assert_ne!(start, later);
    g.enter(Root);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|b| b.1 == FieldTrip(2)));
    g.choose_home(FieldTrip(2));
    g.choose_home(Back);
    assert_eq!(later, g.city.encode().unwrap());
    g.choose_home(FieldTrip(2));
    g.choose_home(Accept);
    assert_eq!(start, g.city.encode().unwrap());
    assert!(g.paused);
    g.choose_home(Start(false));
    g.choose_home(Accept);
    assert!(g.menu.review.is_none());
}
#[test]
fn visit_columns_reach_all_destinations() {
    for size in [(1024, 768), (1280, 720), (2560, 1080), (3840, 2160)] {
        let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        g.size = size;
        g.enter(Visits);
        g.home_draw();
        assert!(g.menu.buttons[16].1 == Back);
        for column in [0, 8] {
            g.menu.focus = Some(column);
            for row in 0..8 {
                assert_eq!(g.menu.focus, Some(column + row));
                g.visit_row(true);
            }
            assert_eq!(g.menu.focus, Some(16));
            g.visit_row(true);
            assert_eq!(g.menu.focus, Some(0));
            g.visit_row(false);
            assert_eq!(g.menu.focus, Some(16));
        }
        for i in 0..8 {
            g.menu.focus = Some(i);
            for right in [true, false] {
                g.visit_column(right);
                let index = g.menu.focus.unwrap();
                assert_eq!(index, i + if right { 8 } else { 0 });
                let ([x, y, w, h], _) = g.menu.buttons[index];
                g.cursor = (x + w * 0.5, y + h * 0.5);
                assert_eq!(g.menu_hit(), Some(index));
            }
        }
    }
}
fn click_arrival(g: &mut Meadow) {
    panel::draw(g);
    let ([x, y, w, h], _) = *g
        .buttons
        .iter()
        .find(|(_, v)| *v == Button::NextGuide)
        .unwrap();
    g.cursor = (x + w / 2., y + h / 2.);
    g.left_button(true);
    g.left_button(false);
    assert!(!g.arriving() && g.settlement());
}
#[test]
fn phase425_guided_road_launch_from_new_game() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.choose_home(Go(NewGame));
    g.home_draw();
    assert!(g.menu.buttons[0].1 == FoundingTour);
    assert!(g
        .menu
        .buttons
        .iter()
        .map(|b| b.1)
        .eq([FoundingTour, Pick, Back]));
    let start = g.menu.buttons[0].1;
    g.choose_home(start);
    assert!(g.paused && g.guided() && g.settlement() && !g.menu_open());
    assert!(g.city.world.pioneers.is_none());
    assert_eq!(g.narration_line(), Some(tutorial::ARRIVAL_VOICE));
    assert!(tutorial::duration(tutorial::ARRIVAL_VOICE) > 4.);
    let founders: Vec<_> = g
        .city
        .world
        .camp
        .as_ref()
        .unwrap()
        .people
        .keys()
        .copied()
        .collect();
    assert_eq!(founders.len(), 6);
    assert_eq!(g.city.world.camp.as_ref().unwrap().cargo.kg(), 0);
    g.lesson_action(Button::Tool(Road));
    assert!(g.arriving());
    click_arrival(&mut g);
    assert_eq!(g.tray, 0);
    assert!(g.founding_lesson());
    let first = g.narration_line().unwrap();
    assert_ne!(first, bells::READ);
    assert_ne!(first, tutorial::ARRIVAL_VOICE);
    g.lesson_action(Button::Tray(2));
    assert_eq!(g.tray, 0);
    assert_eq!(g.lesson, Some(0));
    g.lesson_action(Button::Tray(1));
    assert_eq!(g.lesson, Some(1));
    assert_ne!(g.narration_line(), Some(first));
    for _ in 1..6 {
        g.exercise_step();
    }
    for _ in 0..600 {
        if g.lesson != Some(6) {
            break;
        }
        if g.paused {
            g.lesson_action(Button::Play);
        }
        g.tick(1.);
    }
    assert_eq!(g.lesson, Some(7));
    let camp = g.city.world.camp.as_ref().unwrap();
    assert_eq!(camp.home.moved.len(), 6);
    assert!(camp.people.is_empty());
    let homes: std::collections::BTreeSet<_> = founders
        .iter()
        .map(|id| g.city.world.economy.residents[id].home)
        .collect();
    assert_eq!(homes.len(), 2);
    assert_eq!(g.city.world.economy.residents.len(), 6);
    for home in homes {
        assert_eq!(
            founders
                .iter()
                .filter(|id| g.city.world.economy.residents[id].home == home)
                .count(),
            3
        );
    }
    let data = g.city.encode().unwrap();
    g.city.restore(&data).unwrap();
}
#[test]
fn guided_road_with_founders_through_graduation() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.choose_home(ExtendedTour);
    click_arrival(&mut g);
    g.walk_opening(30);
    assert!(!g.guided());
    let camp = g.city.world.camp.as_ref().unwrap();
    assert_eq!((camp.home.moved.len(), camp.people.len()), (6, 0));
    assert!(camp
        .home
        .moved
        .keys()
        .all(|id| g.city.world.economy.residents.contains_key(id)));
    let save = g.city.encode().unwrap();
    g.city.restore(&save).unwrap();
}
#[test]
fn guided_homesteaders_launch() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.choose_home(Go(NewGame));
    g.choose_home(Pick);
    assert!(g.menu.page == New);
    g.menu.landscape = Landform::Ridges;
    g.menu.seed = 87;
    g.menu.origin = 4;
    g.menu.group = 1;
    g.choose_home(Back);
    assert!(g.menu.page == ChooseStart);
    g.choose_home(GuideStart);
    assert!(g.menu.page == Closed);
    assert_eq!(g.city.world.landform, Landform::Vale);
    assert_eq!(g.city.world.seed, 46);
    assert_eq!(g.city.world.pioneers.unwrap().chapter, 1);
    let camp = g.city.world.camp.as_ref().unwrap();
    assert!(g.paused && g.selected == Some(camp.site));
    assert_eq!(camp.scenario, settlers::Scenario::Homesteaders);
    assert_eq!(camp.people.len(), 6);
    g.prepare_settler_voice();
    assert_eq!(g.narration_line(), Some(bells::READ));
    g.hud = false;
    g.prepare_settler_voice();
    assert!(!g.hud);
    g.pioneer_action(pioneers::Action::Fold);
    g.prepare_settler_voice();
    assert!(g.narration_line().is_none());
    g.pioneer_action(pioneers::Action::Jump(11));
    g.prepare_settler_voice();
    assert_eq!(g.guide_read, Some(11));
    assert_eq!(g.narration_line(), Some(bells::READ));
}
fn settled_start() -> Meadow {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    g.choose_home(GuideStart);
    g
}
#[test]
fn settler_guide_uses_actual_camp_buttons_and_saved_identity() {
    use pioneers::Action::*;
    let mut g = settled_start();
    panel::draw(&mut g);
    let id = *g
        .city
        .world
        .camp
        .as_ref()
        .unwrap()
        .people
        .keys()
        .next()
        .unwrap();
    for action in [
        Button::Follow(Focus::Person(id)),
        Button::Pioneer(Advance(true)),
    ] {
        assert!(g.buttons.iter().any(|b| b.1 == action));
        g.act(action);
        panel::draw(&mut g);
    }
    let data = g.city.encode().unwrap();
    g.city.world.pioneers = None;
    g.city.restore(&data).unwrap();
    let p = g.city.world.pioneers.unwrap();
    assert_eq!((p.founder, p.completed, p.chapter), (Some(id), 1, 2));
    g.open_chapters();
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|b| b.1 == ContinueSettlers));
    g.choose_home(ContinueSettlers);
    assert!(g.paused && !g.menu_open() && g.guide_index == Some(0));
}
#[test]
#[ignore = "Requires GPU"]
fn capture_first_settlement() -> Result<(), Box<dyn std::error::Error>> {
    let terrain: Terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let color = gpu.texture(1280, 720, false);
    let depth = gpu.texture(1280, 720, true);
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    let out = std::env::temp_dir().join("vale-guide-frames");
    fs::create_dir_all(&out)?;
    println!("{}", out.display());
    for name in [
        "landing", "old", "new", "party", "camp", "selected", "story", "index", "field",
        "examples", "arrival", "dirt", "drag", "cottages", "clinic",
    ] {
        match name {
            "landing" => g.title_scene(),
            "old" => {
                let dir = out.join(format!("temp-{}", std::process::id()));
                fs::create_dir(&dir)?;
                let mut old = g.blank().encode().unwrap();
                old[7] = b'F';
                fs::write(dir.join("meadow.sav"), old)?;
                g.menu.root = dir.clone();
                g.scan();
                g.check_old_maps();
                fs::remove_dir_all(dir)?;
            }
            "new" => {
                g.choose_home(Back);
                g.enter(ChooseStart)
            }
            "field" => g.open_field_topic(0),
            "examples" => g.open_field_topic(12),
            "arrival" => {
                g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
                g.size = (1280, 720);
                g.title_scene();
                g.enter(ChooseStart);
                g.home_draw();
                g.choose_home(g.menu.buttons[0].1);
                assert!(g.settlement() && !g.menu_open());
            }
            "dirt" => g.lesson_action(Button::NextGuide),
            "drag" => g.lesson_action(Button::Tool(Road)),
            "cottages" => {
                for _ in 1..5 {
                    g.exercise_step();
                }
            }
            "clinic" => {
                g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
                g.size = (1280, 720);
                g.choose_home(ExtendedTour);
                click_arrival(&mut g);
                g.walk_opening(23);
            }
            "party" => g.choose_home(Pick),
            "camp" => g.choose_home(GuideStart),
            "selected" => g.act(Button::Follow(Focus::Person(
                *g.city
                    .world
                    .camp
                    .as_ref()
                    .unwrap()
                    .people
                    .keys()
                    .next()
                    .unwrap(),
            ))),
            "story" => g.act(Button::Pioneer(pioneers::Action::Find)),
            _ => g.act(Button::Pioneer(pioneers::Action::Index(0))),
        }
        g.render(&mut gpu, 1280, 720);
        gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
        gpu.save_frame(&color, &out, name)?;
    }
    Ok(())
}
#[test]
fn example_preserves_the_live_settlement() {
    let mut g = settled_start();
    let original = g.city.encode().unwrap();
    let site = g.selected;
    for action in [
        Button::Pioneer(pioneers::Action::Return),
        Button::Save,
        Button::Menu,
    ] {
        g.act(Button::Pioneer(pioneers::Action::Example));
        assert!(g.menu.example_return.is_some() && g.menu.root.as_os_str().is_empty());
        g.act(action);
        assert!(g.menu.example_return.is_none() && g.paused);
        assert_eq!(g.city.encode().unwrap(), original);
        assert_eq!(g.selected, site);
    }
}
#[test]
fn settler_guide_f1_preserves_camp_and_chapter() {
    let mut g = settled_start();
    g.act(Button::Pioneer(pioneers::Action::Jump(13)));
    let data = g.city.encode().unwrap();
    g.act(Button::Pioneer(pioneers::Action::Hide));
    assert!(g.city.world.pioneers.unwrap().hidden);
    g.access_action(access::Action::Guide);
    g.access_action(access::Action::Starter);
    assert_eq!(g.city.encode().unwrap(), data);
    assert_eq!(g.guide_index, Some(2));
}
#[test]
fn map_options_match_the_actual_site_and_do_not_modify_the_active_town() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    let data = g.city.encode().unwrap();
    g.choose_home(Go(NewGame));
    g.choose_home(Pick);
    for _ in 0..3 {
        for _ in 0..3 {
            g.home_draw();
            for (i, ([x, y, w, h], _)) in g.menu.buttons.clone().into_iter().enumerate() {
                g.cursor = (x + w / 2., y + h / 2.);
                assert_eq!(g.menu_hit(), Some(i));
            }
            let (town, party) = g.prepare_party().unwrap();
            assert_eq!(party.site, chart::site(g.menu.campsite));
            assert_eq!(town.world.landform, g.menu.landscape);
            g.choose_home(Campsite);
        }
        g.choose_home(Landscape);
    }
    assert_eq!(g.city.encode().unwrap(), data);
    g.choose_home(ExpeditionSetup);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|b| b.1 == Roster));
    assert!(!g.menu.buttons.iter().any(|b| b.1 == Families));
    g.choose_home(Roster);
    g.home_draw();
    assert!(g.menu.buttons.iter().any(|b| b.1 == Families));
}

#[test]
fn phase426_first_move_pauses_and_skip_keeps_the_same_world() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.choose_home(FoundingTour);
    click_arrival(&mut g);
    for _ in 0..6 {
        g.exercise_step();
    }
    assert_eq!(g.lesson, Some(6));
    assert!(g.speed == 12 && !g.paused);
    for _ in 0..600 {
        g.tick(1.);
        if g.paused {
            break;
        }
    }
    assert!(g.paused && g.timing.paused_for_first);
    assert_eq!(g.city.world.camp.as_ref().unwrap().home.moved.len(), 3);
    let before = g.city.encode()?;
    g.lesson_action(Button::LeaveLesson);
    assert!(!g.guided() && g.paused);
    assert!(before == g.city.encode()?);
    Ok(())
}

#[test]
fn phase427_home_and_clinic_stay_clear() {
    for size in [(1280, 720), (1920, 1080), (3840, 2054)] {
        for kind in [Homes, Clinic] {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            g.size = size;
            if kind == Homes {
                g.choose_home(FoundingTour);
                click_arrival(&mut g);
                for _ in 0..4 {
                    g.exercise_step();
                }
            } else {
                g.walk_opening(23);
            }
            panel::draw(&mut g);
            let bounds = |b| g.buttons.iter().find(|(_, x)| *x == b).unwrap().0;
            let [x, y, w, h] = bounds(Button::Tool(kind));
            assert!(x + w + 5. < bounds(Button::LeaveLesson)[0] - 517.);
            g.cursor = (x + w / 2., y + h / 2.);
            assert!(g.button() == Some(Button::Tool(kind)));
        }
    }
}

#[test]
fn phase428_guidance_changes_controls_not_construction() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.choose_home(FoundingTour);
    click_arrival(&mut g);
    g.exercise_step();
    g.exercise_step();
    g.missed_lesson_start();
    assert_eq!(g.timing.retries, 1);
    for _ in 2..6 {
        g.exercise_step();
    }
    assert_eq!(g.timing.retries, 0);
    let mut manual = g.city.clone();
    let start = manual.world.ticks;
    for _ in 0..600 {
        if g.lesson != Some(6) {
            break;
        }
        if g.paused {
            g.lesson_action(Button::Play);
        }
        g.tick(1.);
        while manual.world.ticks < g.city.world.ticks {
            manual.step();
        }
    }
    assert_eq!(g.lesson, Some(7));
    assert!((start + 1..=start + 720).contains(&manual.world.ticks));
    assert_eq!(manual.total.households, 2);
    assert!(manual.encode()? == g.city.encode()?);
    g.lesson_action(Button::Graduate);
    assert!(g.paused && !g.guided() && manual.encode()? == g.city.encode()?);
    Ok(())
}
#[test]
#[ignore = "requires native GPU"]
fn phase435_capture_lesson_targets() -> Result<(), Box<dyn std::error::Error>> {
    let terrain = observer_content::read_terrain(
        &include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
        ))[..],
    )?;
    let mut gpu = pollster::block_on(Gpu::new(&wgpu::Instance::default(), None, terrain))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/lesson-review");
    std::fs::create_dir_all(&out)?;
    for (width, height) in [(1280, 720), (1920, 1080), (3840, 2054)] {
        let color = gpu.texture(width, height, false);
        let depth = gpu.texture(width, height, true);
        for (label, step) in [
            ("arrival", None),
            ("road", Some(0)),
            ("homes", Some(4)),
            ("clinic", Some(23)),
        ] {
            let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
            g.size = (width, height);
            if step == Some(23) {
                g.walk_opening(23);
            } else {
                g.choose_home(FoundingTour);
                if let Some(n) = step {
                    click_arrival(&mut g);
                    for _ in 0..n {
                        g.exercise_step();
                    }
                }
            }
            g.refresh();
            g.render(&mut gpu, width, height);
            gpu.draw(&color, &depth, &g.surface_camera(), g.hour(), g.time());
            gpu.save_frame(&color, &out, &format!("{label}-{width}"))?;
        }
    }
    Ok(())
}
