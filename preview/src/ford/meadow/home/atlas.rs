use super::*;
use crate::ford::ui::{Canvas, GOLD, SOFT, WHITE};
use observer_sim::meadow::connected::Realm;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Open,
    NewMap,
    Link(usize),
    Visit(usize),
    Remove(usize),
    Recover,
    SaveAll,
}
use Op::*;
impl Op {
    pub(super) fn prompt(self) -> String {
        match self {
            Link(i) => format!("Copy slot {} into the world?", i + 1),
            NewMap => "Add a new empty map?".into(),
            Remove(_) => "Export and disconnect this map?".into(),
            Recover => "Restore ALL maps together?".into(),
            _ => "Leave the current town?".into(),
        }
    }
}
impl Meadow {
    fn registry(&self) -> Option<&Realm> {
        self.realm.as_deref().or(self.menu.preview.as_deref())
    }
    pub(in crate::ford::meadow) fn save_realm(&mut self) -> Result<(), String> {
        self.realm
            .as_mut()
            .ok_or("No connected map")?
            .save(&self.menu.root, &self.city)
    }
    pub(super) fn realm_op(&mut self, op: Op) {
        if let Err(e) = self.realm_change(op) {
            self.enter(Atlas);
            self.menu.note = e;
        }
    }
    fn realm_change(&mut self, op: Op) -> Result<(), String> {
        let root = self.menu.root.clone();
        if root.as_os_str().is_empty() {
            return Err("No profile folder".into());
        }
        if op == Open {
            self.scan();
            self.enter(Atlas);
            self.menu.preview = None;
            if self.realm.is_none() {
                self.menu.preview = Realm::load(&root, &self.blank(), false)?.map(Box::new);
            }
            return Ok(());
        }
        if op == SaveAll {
            self.save_realm()?;
            self.enter(Closed);
            self.message = "All connected maps saved".into();
            return Ok(());
        }
        let mut w = if op == Recover {
            Realm::load(&root, &self.blank(), true)?.ok_or("No backup")?
        } else if let Some(r) = self.registry() {
            r.stage(&self.city)?
        } else {
            let id = getrandom::u64().map_err(|_| "Cannot create world ID")?;
            Realm::create(id.max(1))
        };
        let index = match op {
            Link(i) => {
                let mut town = self.blank();
                town.load_verified(&slot_path(&root, i))?;
                w.add(town, Some(i))?;
                w.towns.len() - 1
            }
            NewMap => {
                w.add(self.blank(), None)?;
                w.towns.len() - 1
            }
            Visit(i) => i,
            Recover => w.book.active,
            Remove(i) => {
                self.scan();
                let dest = self
                    .menu
                    .slots
                    .iter()
                    .position(|s| !s.occupied)
                    .ok_or("Free a standalone slot first")?;
                let town = w
                    .towns
                    .get_mut(i)
                    .and_then(Option::take)
                    .ok_or("Map missing")?;
                w.detach(i)?;
                town.save_verified(&slot_path(&root, dest))?;
                0
            }
            _ => return Ok(()),
        };
        if index >= w.towns.len() {
            return Err("Missing member".into());
        }
        w.book.active = index;
        w.save(&root, &self.city)?;
        let (w, town) = w.activate(index)?;
        self.install(town, false);
        self.realm = Some(Box::new(w));
        self.paused = true;
        self.message = format!(
            "Connected Realms   /   Map {}   /   Paused",
            self.realm.as_ref().unwrap().book.members[index].id
        );
        Ok(())
    }
    pub(super) fn atlas_draw(&self, c: &mut Canvas<Action>) {
        let w = self.registry();
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(88., 61., 3, "Connected Realms", GOLD);
        c.text(
            88.,
            108.,
            0,
            "One shared world   /   Linking copies a saved town. Original slots stay independent.",
            WHITE,
        );
        c.text(88., 154., 1, "World Atlas", GOLD);
        c.text(810., 154., 1, "Link a saved map", GOLD);
        let control = |c: &mut Canvas<Action>, r, label: &str, action| {
            c.button(r, label, action, self.menu.focus == Some(c.buttons.len()));
        };
        if let Some(w) = w {
            for (i, m) in w.book.members.iter().enumerate() {
                let y = 193. + i as f32 * 55.;
                let city = w.town(&self.city, i);
                c.text(88., y + 10., 1, &format!("Map {}", m.id), WHITE);
                c.text(
                    214.,
                    y + 12.,
                    0,
                    &format!("Day {}   /   {} people", city.day(), city.total.people),
                    SOFT,
                );
                let label = if i == w.book.active && self.realm.is_some() {
                    "Resume"
                } else {
                    "Load"
                };
                control(c, [425., y, 125., 37.], label, RealmOp(Visit(i)));
                if w.towns.len() > 1 {
                    control(c, [565., y, 162., 37.], "Disconnect", RealmOp(Remove(i)));
                }
            }
            if w.book.generation > 1 {
                control(
                    c,
                    [350., 538., 270., 42.],
                    "Restore previous world",
                    RealmOp(Recover),
                );
            }
        } else {
            c.text(
                88.,
                208.,
                0,
                "Start with a blank map or choose a saved town on the right.",
                SOFT,
            );
        }
        for (i, slot) in self.menu.slots.iter().enumerate() {
            let y = 193. + i as f32 * 55.;
            let linked = w.is_some_and(|w| w.book.members.iter().any(|m| m.source == Some(i)));
            if !linked && slot.stamp.is_some() {
                control(
                    c,
                    [810., y, 107., 36.],
                    &format!("Slot {}", i + 1),
                    RealmOp(Link(i)),
                );
                c.text(928., y + 10., 0, &slot.summary, WHITE);
            } else {
                c.text(
                    810.,
                    y + 10.,
                    0,
                    &format!(
                        "Slot {}   /   {}",
                        i + 1,
                        if linked {
                            "Linked"
                        } else if slot.occupied {
                            "Unavailable"
                        } else {
                            "Empty"
                        }
                    ),
                    SOFT,
                );
            }
        }
        control(
            c,
            [88., 538., 236., 42.],
            "New connected map",
            RealmOp(NewMap),
        );
        control(c, [967., 610., 205., 42.], "Back", Back);
        c.text(
            88.,
            619.,
            0,
            if self.menu.note.is_empty() {
                "Switching saves all members. Disconnect exports to an empty slot."
            } else {
                &self.menu.note
            },
            GOLD,
        );
    }
}

#[test]
fn link_switch_export() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!("cr-ui-{}", getrandom::u64().unwrap()));
    std::fs::create_dir_all(&dir).unwrap();
    g.menu.root = dir.clone();
    g.title_scene();
    for i in 0..3 {
        g.city.save_verified(&slot_path(&dir, i))?;
    }
    let snapshot = |i| {
        let mut t = City::new(46, [36, 12, 16, 30, 24]);
        t.load_verified(&slot_path(&dir, i)).unwrap();
        t.encode().unwrap()
    };
    let original = snapshot(0);
    g.realm_change(Open)?;
    g.realm_change(Link(0))?;
    g.realm_change(Link(1))?;
    g.realm_change(Visit(0))?;
    g.realm_change(Remove(1))?;
    assert_eq!(g.registry().unwrap().towns.len(), 1);
    for i in 0..3 {
        assert_eq!(original, snapshot(i));
    }
    assert!(slot_path(&dir, 3).exists());
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
