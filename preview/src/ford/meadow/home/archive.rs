use super::super::super::ui::{Canvas, GOLD, SOFT, WHITE};
use super::*;
use observer_sim::meadow::exchange::OldSlot;

#[derive(Default)]
pub(super) struct Notice {
    old: Vec<(usize, OldSlot)>,
    protected: Vec<usize>,
    failed: bool,
}
fn labels(ids: impl Iterator<Item = usize>) -> String {
    ids.map(|i| {
        if i == 6 {
            "Autosave".into()
        } else {
            format!("Slot {}", i + 1)
        }
    })
    .collect::<Vec<_>>()
    .join("  /  ")
}
impl Meadow {
    pub(super) fn check_old_maps(&mut self) {
        let mut n = Notice::default();
        let m = &mut self.menu;
        for (i, slot) in m
            .slots
            .iter()
            .chain(std::iter::once(&m.autosave))
            .enumerate()
        {
            if slot.occupied && slot.stamp.is_none() {
                if let Some(old) = OldSlot::inspect(&slot_path(&m.root, i)) {
                    n.old.push((i, old));
                } else {
                    n.protected.push(i);
                }
            }
        }
        self.hud = true;
        m.notice = (!n.old.is_empty() || !n.protected.is_empty()).then_some(n);
    }
    pub(super) fn resolve_notice(&mut self, remove: bool) {
        let Some(mut n) = self.menu.notice.take() else {
            return;
        };
        self.enter(Root);
        if !remove {
            return;
        }
        for (i, old) in n.old.drain(..) {
            if old.retire(&slot_path(&self.menu.root, i)).is_err() {
                n.failed = true;
                n.protected.push(i);
            }
        }
        self.scan();
        if n.failed {
            self.menu.notice = Some(n);
        }
    }
}
impl Notice {
    pub(super) fn draw(&self, c: &mut Canvas<Action>, focus: Option<usize>) {
        c.rect([230., 150., 820., 420.], GOLD);
        c.rect([232., 152., 816., 416.], [0.012, 0.048, 0.053]);
        let offer = !self.old.is_empty();
        c.center(
            640.,
            186.,
            3,
            if offer {
                "Older maps found"
            } else {
                "Unavailable maps"
            },
            WHITE,
        );
        if offer {
            c.center(
                640.,
                250.,
                1,
                "This version cannot open these older maps.",
                SOFT,
            );
            c.center(640., 286., 1, &labels(self.old.iter().map(|x| x.0)), GOLD);
            c.center(
                640.,
                332.,
                1,
                "Remove frees their slots and keeps a recovery copy",
                WHITE,
            );
            c.center(
                640.,
                360.,
                1,
                "in an old-map folder beside each save.",
                WHITE,
            );
        }
        if !self.protected.is_empty() {
            c.center(
                640.,
                408.,
                1,
                if self.failed {
                    "Could not remove every map. Check the save folders."
                } else {
                    "Unverified saves will stay in place."
                },
                SOFT,
            );
            c.center(640., 438., 1, &labels(self.protected.iter().copied()), GOLD);
        }
        c.button(
            [if offer { 310. } else { 490. }, 490., 300., 48.],
            if offer { "Keep files" } else { "OK" },
            Back,
            focus == Some(0),
        );
        if offer {
            c.button(
                [630., 490., 340., 48.],
                "Remove older maps",
                RemoveOld,
                focus == Some(1),
            );
        }
    }
}
#[test]
fn startup_keeps_or_archives_only_recognized_old_maps() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!("vale-archive-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    g.menu.root = dir.clone();
    g.title_scene();
    let mut old = g.blank().encode().unwrap();
    old[7] = b'F';
    let file = dir.join("meadow.sav");
    fs::write(&file, &old).unwrap();
    let auto = dir.join("autosave");
    fs::create_dir(&auto).unwrap();
    fs::write(auto.join("meadow.sav"), b"unknown").unwrap();
    g.scan();
    g.check_old_maps();
    assert_eq!(g.menu.notice.as_ref().unwrap().old.len(), 1);
    g.home_draw();
    assert!(g.menu.buttons[0].1 == Back && g.menu.buttons[1].1 == RemoveOld);
    g.hud = false;
    g.choose_home(Back);
    assert!(g.hud);
    assert_eq!(fs::read(&file).unwrap(), old);
    g.check_old_maps();
    g.choose_home(RemoveOld);
    assert!(!file.exists() && !g.menu.slots[0].occupied);
    assert_eq!(fs::read(auto.join("meadow.sav")).unwrap(), b"unknown");
    assert!(fs::read_dir(&dir).unwrap().flatten().any(|f| f
        .file_name()
        .to_string_lossy()
        .starts_with("old-map-")
        && fs::read(f.path().join("meadow.sav")).unwrap() == old));
    fs::remove_dir_all(dir).unwrap();
}
