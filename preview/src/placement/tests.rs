use super::*;

fn screen() -> Screen {
    Screen {
        name: "second".into(),
        origin: PhysicalPosition::new(-1920, -260),
        size: PhysicalSize::new(1920, 1080),
        scale: 1.,
    }
}

#[test]
fn first_start_and_reset_use_centered_eighty_percent() {
    let m = screen();
    let n = Normal::fit(&m, None, 0, (16, 40));
    assert_eq!(n.position(&m), PhysicalPosition::new(-1736, -172));
    assert_eq!(n.size, PhysicalSize::new(1536, 864));
    assert!(!n.maximized);
}

#[test]
fn remember_normal_bounds_across_maximize_and_minimize() {
    let m = screen();
    let mut n = Normal::fit(&m, None, 0, (16, 40));
    n.observe(
        &m,
        PhysicalPosition::new(-1700, -120),
        PhysicalSize::new(1180, 790),
        false,
        false,
    );
    let mut expected = n.clone();
    n.observe(&m, m.origin, m.size, true, false);
    n.observe(
        &m,
        PhysicalPosition::new(-32000, -32000),
        PhysicalSize::new(0, 0),
        false,
        true,
    );
    expected.maximized = true;
    assert_eq!(n, expected);
    let stored = Normal::read(n.json().to_string().as_bytes()).unwrap();
    assert_eq!(stored, expected);
    assert_eq!(stored.position(&m), PhysicalPosition::new(-1700, -120));
    let mut moved = screen();
    moved.origin = PhysicalPosition::new(1920, 0);
    assert_eq!(stored.position(&moved), PhysicalPosition::new(2140, 140));
}

#[test]
fn reconnect_smaller_screen_and_clamp_extreme_coordinates() {
    let mut m = screen();
    let mut n = Normal::fit(&m, None, 0, (0, 0));
    n.offset = PhysicalPosition::new(i32::MAX, i32::MIN);
    m.size = PhysicalSize::new(1700, 800);
    let p = Normal::fit(&m, Some(&n), 0, (16, 34));
    assert_eq!(p.offset, PhysicalPosition::new(148, 0));
    assert_eq!(p.size, PhysicalSize::new(1536, 766));
    m.name = "primary".into();
    let p = Normal::fit(&m, Some(&n), 0, (16, 34));
    assert_eq!(p.offset, PhysicalPosition::new(74, 0));
}

#[test]
fn dpi_changes_rescale_custom_rect_but_presets_stay_physical() {
    let mut m = screen();
    let mut n = Normal::fit(&m, None, 0, (0, 0));
    n.maximized = true;
    m.size = PhysicalSize::new(3840, 2160);
    m.scale = 1.5;
    let p = Normal::fit(&m, Some(&n), 0, (16, 40));
    assert_eq!(p.size, PhysicalSize::new(2304, 1296));
    assert_eq!(p.offset, PhysicalPosition::new(288, 162));
    assert!(p.maximized);
    for (i, &(w, h)) in PRESETS.iter().enumerate() {
        let p = Normal::fit(&m, Some(&n), i + 1, (0, 0));
        assert_eq!(p.size, PhysicalSize::new(w, h));
        assert!(!p.maximized);
    }
}

#[test]
fn reject_invalid_window_files() {
    let m = screen();
    assert!(Normal::read(b"bad").is_none());
    for (field, value) in [("width", -1), ("height", 0), ("scale", 0), ("x", i64::MAX)] {
        let mut v = Normal::fit(&m, None, 0, (0, 0)).json();
        v[field] = json!(value);
        assert!(Normal::read(v.to_string().as_bytes()).is_none());
    }
}

#[test]
fn second_save_replaces_the_first_without_losing_restore_bounds() {
    let root = std::env::temp_dir().join(format!(
        "observer-placement-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut p = Placement {
        root,
        screens: vec![screen()],
        normal: Normal::fit(&screen(), None, 0, (16, 40)),
        tracking: true,
        pending: false,
    };
    p.store().unwrap();
    p.normal.maximized = true;
    p.store().unwrap();
    let path = p.root.join("window.json");
    let restored = Normal::read(&fs::read(&path).unwrap()).unwrap();
    fs::remove_file(path).unwrap();
    fs::remove_dir(&p.root).unwrap();
    assert_eq!(restored, p.normal);
    assert_eq!(p.names(), ["Automatic", "1  1920x1080"]);
}
