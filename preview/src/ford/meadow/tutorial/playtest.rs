use super::*;

fn town() -> Meadow {
    Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]))
}

#[track_caller]
pub(super) fn click(g: &mut Meadow, b: Button) {
    panel::draw(g);
    let ([x, y, w, h], _) = *g
        .buttons
        .iter()
        .find(|(_, v)| *v == b)
        .expect("missing target");
    g.cursor = (x + w / 2., y + h / 2.);
    assert!(g.button() == Some(b), "blocked at {:?}", g.lesson);
    g.left_button(true);
    g.left_button(false);
}

#[test]
fn skip_and_restore_at_every_step() {
    for i in 0..STEPS.len() {
        let mut g = town();
        g.walk_lesson(i);
        click(&mut g, LeaveLesson);
        assert!(
            !g.guided()
                && g.paused
                && g.speed == 1
                && g.tool == Inspect
                && g.tray == 0
                && g.region.return_to.is_none(),
            "step {}",
            i + 1
        );
        let save = g.city.encode().unwrap();
        g.city
            .restore(&save)
            .unwrap_or_else(|err| panic!("step {} {err}", i + 1));
    }
}

#[test]
fn mouse_graduation_aspect_ratios() {
    for size in [
        (1366, 768),
        (1920, 1080),
        (2560, 1080),
        (1280, 1024),
        (800, 600),
        (3440, 1440),
    ] {
        let mut g = town();
        g.size = size;
        g.walk_lesson(STEPS.len());
        assert!(!g.guided() && g.paused);
    }
}

#[test]
fn report_detours_do_not_complete_other_tasks() {
    let mut g = town();
    g.walk_lesson(37);
    let old = g.city.encode().unwrap();
    click(&mut g, Tray(6));
    assert_eq!(g.tray, 6);
    click(&mut g, LessonFold);
    click(&mut g, LessonFold);
    click(&mut g, Tray(9));
    click(&mut g, Tray(27));
    click(&mut g, Tray(36));
    click(&mut g, InspectGoal(5));
    click(&mut g, ExploreBack);
    assert_eq!(g.report_prompt().map(|p| p.0), Some(0));
    click(&mut g, PreviewBudget(finance::Action::TaxUp));
    assert_eq!(g.report_prompt().map(|p| p.0), Some(1));
    click(&mut g, Tray(9));
    click(&mut g, ExploreBack);
    assert_eq!(g.report_prompt().map(|p| p.0), Some(0));
    click(&mut g, PreviewBudget(finance::Action::TaxUp));
    click(&mut g, CancelBudget);
    click(&mut g, Tray(8));
    click(&mut g, Tray(36));
    click(&mut g, Tray(6));
    click(&mut g, PreviewBudget(finance::Action::TaxUp));
    click(&mut g, CancelBudget);
    click(&mut g, ExploreBack);
    assert_eq!(g.report_prompt().map(|p| p.0), Some(2));
    click(&mut g, InspectGoal(5));
    assert_eq!(g.report_prompt().map(|p| p.0), Some(3));
    click(&mut g, PinGoal);
    click(&mut g, InspectGoal(5));
    assert!(
        g.report_prompt().is_none(),
        "never prompt Unpin to pin a goal"
    );
    assert_eq!(g.pinned, Some(5));
    click(&mut g, Tray(1));
    assert_eq!(g.lesson, Some(40));
    assert_eq!(g.city.encode().unwrap(), old);
}

#[test]
fn reverse_drags_and_interrupted_growth() {
    let mut g = town();
    g.start_extended_tour();
    for (i, (action, _, _)) in STEPS.iter().enumerate() {
        assert_eq!(g.lesson, Some(i));
        match *action {
            Choose(b) => click(&mut g, b),
            Paint(x, z, u, v) => {
                panel::draw(&mut g);
                let start = project(&g, point(tile(u, v).unwrap()));
                let end = project(&g, point(tile(x, z).unwrap()));
                let before = g.city.encode().unwrap();
                g.cursor = start;
                g.left_button(true);
                g.event(&WindowEvent::Focused(false));
                g.event(&WindowEvent::Focused(true));
                g.cursor = end;
                g.left_button(false);
                assert_eq!(g.city.encode().unwrap(), before);
                g.cursor = start;
                g.left_button(true);
                g.cursor = end;
                g.hover = g.hit();
                g.left_button(false);
            }
            Wait => {
                for fps in [15, 60, 144] {
                    for _ in 0..fps {
                        g.tick(1. / fps as f32);
                    }
                    g.event(&WindowEvent::Focused(false));
                    let ticks = g.city.world.ticks;
                    g.tick(1.);
                    assert_eq!(g.city.world.ticks, ticks);
                    g.event(&WindowEvent::Focused(true));
                    click(&mut g, Play);
                }
                for _ in 0..1200 {
                    g.tick(1. / 60.);
                    if g.paused {
                        break;
                    }
                }
                assert!(g.paused && g.city.world.economy.received > 0);
            }
            Run(_) => unreachable!(),
        }
        g.tick(1. / 60.);
    }
    assert!(!g.guided() && g.paused && g.city.world.finance.cash == 19622);
}

#[test]
fn settlement_choices_and_layouts() {
    for (ix, size) in [
        (800, 600),
        (1024, 768),
        (1280, 720),
        (1280, 1024),
        (1366, 768),
        (1920, 1080),
        (2560, 1080),
        (3440, 1440),
        (3840, 2054),
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = town();
        g.size = size;
        g.walk_opening(8);
        let name = g
            .city
            .world
            .economy
            .residents
            .iter()
            .filter(|(_, r)| Some(r.home) == g.selected)
            .take(6)
            .last()
            .unwrap()
            .0
            .to_owned();
        click(&mut g, Journal(name));
        assert_eq!(g.tray, 12);
        while g.lesson != Some(26) {
            if g.lesson == Some(25) && g.view_step().is_some() {
                g.practice_view();
            } else if g.lesson == Some(19) {
                for _ in 0..60 {
                    g.tick(1.);
                }
                assert_eq!(g.lesson, Some(20));
            } else {
                g.exercise_step();
            }
        }
        let site = tile(49 + ix as i32 % 8, 45).unwrap();
        panel::draw(&mut g);
        g.cursor = project(&g, point(site));
        g.left_button(true);
        g.left_button(false);
        assert_eq!(g.lesson, Some(27), "school {site}");
        g.event(&WindowEvent::Focused(false));
        assert_eq!(g.narration_line(), Some(MAIN_VOICE + 30));
        g.event(&WindowEvent::Focused(true));
        click(&mut g, Play);
        for _ in 0..30 {
            g.tick(1.);
        }
        assert_eq!(g.lesson, Some(28));
        let old = g.city.encode().unwrap();
        click(&mut g, PreviewBudget(finance::Action::TaxUp));
        click(&mut g, CancelBudget);
        click(&mut g, Tray(6));
        click(&mut g, Tray(35));
        assert!(g.city.next_arena(None).is_none());
        click(&mut g, LeaveLesson);
        assert_eq!(g.training.completed, 1);
        g.guide_choices();
        click(&mut g, Graduate);
        assert_eq!(g.city.encode().unwrap(), old);
        assert!(g.paused && !g.guided());
        g.city.restore(&old).unwrap();
    }
}

#[test]
fn clinic_price_clears_lesson() {
    let mut g = town();
    g.walk_opening(23);
    panel::draw(&mut g);
    let bounds = |button| g.buttons.iter().find(|(_, b)| *b == button).unwrap().0;
    let [left, _, width, _] = bounds(Tool(Clinic));
    let lesson_left = bounds(LeaveLesson)[0] - 517.;
    assert!(lesson_left > left + width + 5.);
    click(&mut g, Tool(Clinic));
    assert_eq!(g.lesson, Some(24));
}

#[test]
fn settlement_interruption_at_every_step() {
    for i in 0..settlement::OPENING.len() {
        let mut g = town();
        g.walk_opening(i);
        let exit = if g.visit_end() { Graduate } else { LeaveLesson };
        click(&mut g, exit);
        assert!(!g.guided() && g.paused && g.speed == 1);
        let save = g.city.encode().unwrap();
        g.city.restore(&save).unwrap();
    }
}

#[test]
fn opening_reverse_strokes_and_focus_recovery() {
    let mut g = town();
    g.start_tutorial();
    for (i, &(task, title, _)) in settlement::OPENING.iter().enumerate() {
        assert_eq!(g.lesson, Some(i), "{title}");
        if i == 25 {
            g.practice_view();
        }
        match task {
            Paint(x, z, u, v) => {
                panel::draw(&mut g);
                let end = project(&g, point(tile(x, z).unwrap()));
                let start = project(&g, point(tile(u, v).unwrap()));
                let cash = g.city.world.finance.cash;
                g.cursor = start;
                g.left_button(true);
                g.event(&WindowEvent::Focused(false));
                g.event(&WindowEvent::Focused(true));
                g.cursor = end;
                g.left_button(false);
                assert_eq!(cash, g.city.world.finance.cash);
                g.cursor = start;
                g.left_button(true);
                g.cursor = end;
                g.hover = g.hit();
                g.left_button(false);
            }
            Wait => {
                g.tick(0.1);
                g.event(&WindowEvent::Focused(false));
                let before = g.city.world.ticks;
                g.tick(1.);
                assert_eq!(before, g.city.world.ticks);
                g.event(&WindowEvent::Focused(true));
                click(&mut g, Play);
                for j in 0..3600 {
                    if g.paused {
                        break;
                    }
                    g.tick(1. / [15., 60., 144.][j % 3]);
                }
            }
            Choose(b) => g.lesson_action(field::resolve(&g, b)),
            Run(_) => unreachable!(),
        }
        g.tick(1. / 60.);
    }
    assert!(!g.guided() && g.paused);
    assert_eq!(g.city.world.ticks, 480);
}
#[test]
fn camera_after_clinic_before_school() {
    for size in [(800, 600), (1280, 720), (3440, 1440)] {
        let mut g = town();
        g.size = size;
        g.walk_opening(25);
        let ticks = g.city.world.ticks;
        assert_eq!(g.view_step(), Some(ViewStep::Growing));
        g.event(&WindowEvent::Focused(false));
        click(&mut g, Play);
        for _ in 0..6 {
            g.tick(1.);
        }
        assert!(g.paused && g.city.world.ticks == ticks + 36);
        assert!(g
            .city
            .world
            .lots
            .values()
            .any(|l| l.kind == Clinic && l.built()));
        let before = g.city.encode().unwrap();
        let initial = g.camera.target;
        g.view_key(KeyCode::Enter);
        g.view_key(KeyCode::Minus);
        assert_eq!(g.narration_line(), Some(MAIN_VOICE + 35));
        g.view_key(KeyCode::KeyW);
        g.tick(0.12);
        g.fly_key(KeyCode::KeyW, false);
        assert_ne!(initial, g.camera.target);
        assert_eq!(g.view_step(), Some(ViewStep::Move));
        click(&mut g, CameraNext);
        for (i, k) in [KeyCode::Equal, KeyCode::Minus].into_iter().enumerate() {
            assert_eq!(g.narration_line(), Some(MAIN_VOICE + 36 + i));
            let old = g.zoom;
            g.view_key(k);
            g.tick(0.1);
            assert_eq!(g.zoom < old, i == 0);
            click(&mut g, CameraNext);
        }
        let yaw = g.camera.yaw;
        click(&mut g, Turn(1));
        assert_ne!(yaw, g.camera.yaw);
        click(&mut g, CameraNext);
        click(&mut g, Reset);
        assert_eq!(g.camera.target, initial);
        assert_eq!(g.camera.yaw, yaw);
        assert_eq!(before, g.city.encode().unwrap());
        assert_eq!(g.narration_line(), Some(MAIN_VOICE + 40));
        panel::draw(&mut g);
        let id = tile(43, 47).unwrap();
        assert!(g
            .city
            .world
            .lots
            .get(&g.city.root(id))
            .is_some_and(|lot| lot.kind == Homes && lot.built()));
        g.cursor = project(&g, point(id));
        if size.0 == 800 {
            g.view_key(KeyCode::Enter);
        } else {
            g.left_button(true);
            g.left_button(false);
            assert_eq!(g.view_step(), Some(ViewStep::Focus));
            panel::draw(&mut g);
            g.left_button(true);
            g.left_button(false);
        }
        assert_eq!(g.view_step(), Some(ViewStep::CloseUp));
        assert_eq!(g.selected, Some(g.city.root(id)));
        assert!(g.flight.destination.is_some());
        g.tick(1.);
        click(&mut g, ContinueSchool);
        assert_eq!(g.camera.target, initial);
        g.exercise_step();
        assert_eq!(g.lesson, Some(26));
    }
}

#[test]
fn camera_required_before_school() {
    for n in 35..=42 {
        assert!(duration(MAIN_VOICE + n) > 2.);
    }
    let mut g = town();
    g.start_tutorial();
    assert!(g.view_step().is_none());
    click(&mut g, Tool(Road));
    assert_eq!(g.lesson, Some(1));
    g.walk_opening(25);
    for _ in 0..6 {
        g.tick(1.);
    }
    for b in [ContinueSchool, Tool(School), Turn(1), Reset] {
        g.lesson_action(b);
    }
    g.view_key(KeyCode::Enter);
    assert_eq!(g.view_step(), Some(ViewStep::Move));
    g.view_key(KeyCode::KeyA);
    g.fly_key(KeyCode::KeyA, false);
    g.view_key(KeyCode::Enter);
    assert_eq!(g.view_step(), Some(ViewStep::Closer));
}

#[test]
fn camera_mouse_gestures() {
    let mut g = town();
    g.walk_opening(25);
    for _ in 0..6 {
        g.tick(1.);
    }
    let drag = |g: &mut Meadow, button| {
        g.pan = button == MouseButton::Right;
        g.orbit = button == MouseButton::Middle;
        g.drag_view(-100., 0.);
        g.pan = false;
        g.orbit = false;
    };
    drag(&mut g, MouseButton::Right);
    drag(&mut g, MouseButton::Right);
    assert_eq!(g.view_step(), Some(ViewStep::Move));
    click(&mut g, CameraNext);
    assert_eq!(g.view_step(), Some(ViewStep::Closer));
    for n in [1., -1.] {
        g.view_zoom(n);
        g.tick(0.2);
        click(&mut g, CameraNext);
    }
    assert_eq!(g.view_step(), Some(ViewStep::Rotate));
    drag(&mut g, MouseButton::Middle);
    click(&mut g, CameraNext);
    assert_eq!(g.view_step(), Some(ViewStep::Return));
    g.view_key(KeyCode::KeyG);
    assert_eq!(g.view_step(), Some(ViewStep::Focus));
    assert!(!g.pan && !g.orbit);
}

#[test]
fn camera_exploration_keeps_credit_and_controls() {
    let mut g = town();
    g.walk_opening(25);
    for _ in 0..6 {
        g.tick(1.);
    }
    let before = g.city.encode().unwrap();
    g.view_key(KeyCode::KeyD);
    g.fly_key(KeyCode::KeyD, false);
    click(&mut g, CameraNext);
    for (step, direction) in [(ViewStep::Closer, 1.), (ViewStep::Wider, -1.)] {
        let original = g.zoom;
        g.view_zoom(-direction);
        assert_ne!(g.zoom, original);
        g.view_key(KeyCode::Enter);
        assert_eq!(g.view_step(), Some(step));
        assert!(!g.training.practiced);
        let old = g.camera.target;
        g.view_key(KeyCode::KeyW);
        g.fly_key(KeyCode::KeyW, false);
        assert_ne!(old, g.camera.target);
        click(&mut g, Turn(1));
        assert!(!g.training.practiced);
        g.view_zoom(direction);
        let zoom = g.zoom;
        g.view_zoom(-direction);
        assert_ne!(zoom, g.zoom);
        assert!(g.training.practiced);
        click(&mut g, CameraNext);
    }
    assert_eq!(g.view_step(), Some(ViewStep::Rotate));
    g.pan = true;
    g.drag_view(80., 0.);
    g.pan = false;
    assert!(!g.training.practiced);
    click(&mut g, Turn(-1));
    click(&mut g, CameraNext);
    click(&mut g, Reset);
    g.view_key(KeyCode::Enter);
    click(&mut g, ContinueSchool);
    let lesson = g.lesson;
    let yaw = g.camera.yaw;
    click(&mut g, Turn(1));
    assert_ne!(yaw, g.camera.yaw);
    click(&mut g, Reset);
    assert_eq!(yaw, g.camera.yaw);
    assert_eq!(lesson, g.lesson);
    assert_eq!(before, g.city.encode().unwrap());
}
