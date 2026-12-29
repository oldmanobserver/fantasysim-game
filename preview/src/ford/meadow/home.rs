//! Front door and pause menu. A title tableau is never the player's city.
use super::*;
use std::path::Path;
mod draw;
mod options;
#[cfg(test)]
mod tests;
use options::Prefs;
use Page::*;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Closed,
    Root,
    Lessons,
    New,
    Save,
    Load,
    Settings(usize),
    Confirm(Action),
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    Go(PageLink),
    Resume,
    Browse,
    Launch(u8, bool),
    Skip(u8),
    Start(bool),
    Read(usize),
    Write(usize),
    Quit,
    Accept,
    Back,
    Change(usize),
    Bind(usize),
    Defaults,
}
#[derive(Clone, Copy, PartialEq)]
enum PageLink {
    NewGame,
    LoadGame,
    SaveGame,
    Tab(usize),
}
use Action::*;
use PageLink::*;

#[derive(Default)]
struct Slot {
    occupied: bool,
    summary: String,
    stamp: Option<std::time::SystemTime>,
}
#[derive(Default)]
pub(super) struct Menu {
    page: Page,
    back: Page,
    playing: bool,
    exit: bool,
    buttons: Vec<([f32; 4], Action)>,
    focus: Option<usize>,
    note: String,
    slots: [Slot; 6],
    prefs: Prefs,
    binding: Option<usize>,
    pub(super) root: PathBuf,
    progress: [tutorial::Progress; 11],
    seed: u32,
}
fn slot_path(base: &Path, index: usize) -> PathBuf {
    if index == 0 {
        base.to_owned()
    } else {
        base.join(format!("slot-{}", index + 1))
    }
}
impl Menu {
    fn latest(&self) -> Option<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.stamp.map(|t| (t, i)))
            .max()
            .map(|(_, i)| i)
    }
    fn show(&mut self, page: Page) {
        self.page = page;
        self.buttons.clear();
        self.focus = matches!(page, Root | Lessons).then_some(0);
        self.note.clear();
        self.binding = None;
    }
}
impl Meadow {
    pub fn menu_open(&self) -> bool {
        self.menu.page != Closed
    }
    pub fn quitting(&self) -> bool {
        self.menu.exit
    }
    pub fn fullscreen(&self) -> bool {
        self.menu.prefs.full
    }
    fn blank(&self) -> City {
        let mut city = City::new_game(self.menu.seed, self.city.capacity);
        city.civic = self.city.civic;
        city
    }
    pub(super) fn title_scene(&mut self) {
        self.menu.seed = self.city.world.seed;
        self.city = self.blank();
        let start = tile(44, 46).unwrap();
        if self
            .city
            .author(creator::Action::Village, start, start)
            .is_ok()
        {
            for _ in 0..64 {
                self.city.step();
            }
        }
        self.tool = Inspect;
        self.flight = Default::default();
        self.layer = 0;
        self.camera = Camera {
            target: point(tile(46, 46).unwrap()) + V::Y * 1.6,
            yaw: 0.48,
            pitch: 0.44,
            radius: 24.,
        };
        self.zoom = self.camera.radius;
        self.menu.show(Root);
        self.refresh();
    }
    pub(super) fn capture_options(&mut self) {
        self.title_scene();
        self.enter(Settings(3));
    }
    pub fn start_home(&mut self) {
        self.title_scene();
        self.menu.root = directory();
        self.read_prefs();
        self.scan();
    }
    fn scan(&mut self) {
        let mut probe = self.blank();
        self.menu.slots = std::array::from_fn(|i| {
            let path = slot_path(&self.menu.root, i);
            let file = path.join("meadow.sav");
            let backup = path.join("meadow.bak");
            if !file.try_exists().unwrap_or(true) && !backup.try_exists().unwrap_or(true) {
                return Slot::default();
            }
            if let Ok(msg) = probe.load_verified(&path) {
                let recovered = msg.starts_with("Recovered");
                let time = if recovered { backup } else { file }
                    .metadata()
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::UNIX_EPOCH);
                Slot {
                    occupied: true,
                    stamp: Some(time),
                    summary: format!(
                        "Day {}   {:02}:{:02}    {} residents{}",
                        probe.day(),
                        probe.minute() / 60,
                        probe.minute() % 60,
                        probe.total.people,
                        if recovered { "    Backup" } else { "" }
                    ),
                }
            } else {
                Slot {
                    occupied: true,
                    summary: "Unavailable".into(),
                    stamp: None,
                }
            }
        });
    }
    fn enter(&mut self, page: Page) {
        self.pan = false;
        self.orbit = false;
        self.stroke = None;
        self.control = false;
        self.shift = false;
        self.hud = true;
        self.mark = true;
        self.menu.show(page);
    }
    pub(super) fn open_menu(&mut self) {
        self.enter(Root);
    }
    pub(super) fn slots(&mut self, save: bool) {
        self.scan();
        self.enter(if save { Save } else { Load });
    }
    fn install(&mut self, city: City, guided: bool) {
        let mut next = Self::from_city(city);
        next.load_advice(&self.menu.root);
        next.menu = std::mem::take(&mut self.menu);
        next.menu.playing = true;
        next.menu.show(Closed);
        next.size = self.size;
        next.cursor = self.cursor;
        next.access.bells = std::mem::take(&mut self.access.bells);
        next.access.gray = self.access.gray;
        next.access.large = self.access.large;
        next.access.still = self.access.still;
        next.speed = next.menu.prefs.speed;
        if guided {
            next.start_tutorial();
        }
        *self = next;
    }
    pub(super) fn open_chapters(&mut self) {
        self.menu.progress = std::array::from_fn(|i| {
            tutorial::Progress::read(&self.menu.root, i as u8 + 1).unwrap_or_default()
        });
        self.enter(Lessons);
    }
    pub(super) fn launch_chapter(&mut self, n: u8, resume: bool) {
        let mut next = Self::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        next.size = self.size;
        if !next.begin_chapter(n, self.menu.progress[n as usize - 1].clone(), resume) {
            self.menu.note = "Cannot restore this lesson. Choose Replay to start again.".into();
            return;
        }
        next.menu = std::mem::take(&mut self.menu);
        next.menu.show(Closed);
        next.cursor = self.cursor;
        next.access.bells = std::mem::take(&mut self.access.bells);
        next.access.gray = self.access.gray;
        next.access.large = self.access.large;
        next.access.still = self.access.still;
        let previous = std::mem::replace(self, next);
        self.training.previous = Some(Box::new(previous));
        self.checkpoint();
    }
    pub(super) fn restore_town(&mut self) {
        let Some(mut town) = self.training.previous.take() else {
            return;
        };
        let failed = self.training.failed;
        town.menu = std::mem::take(&mut self.menu);
        town.access.bells = std::mem::take(&mut self.access.bells);
        town.size = self.size;
        town.cursor = self.cursor;
        *self = *town;
        self.refresh();
        self.open_chapters();
        if failed {
            self.menu.note = "Could not save progress. Check the save folder.".into();
        }
    }
    fn choose_home(&mut self, action: Action) {
        self.hud = true;
        self.access.bells.select();
        let page = self.menu.page;
        if action == Back {
            if self.menu.binding.take().is_some() {
                self.menu.note.clear();
                return;
            }
            match page {
                Confirm(_) => self.enter(self.menu.back),
                Root if self.menu.playing => self.enter(Closed),
                Root => self.choose_home(Quit),
                _ => self.enter(Root),
            }
            return;
        }
        let confirm = match action {
            Launch(n, false) => self.menu.progress[n as usize - 1].step.is_some(),
            Start(_) | Read(_) => self.menu.playing,
            Write(i) => self.menu.slots[i].occupied,
            Quit => true,
            _ => false,
        };
        if confirm {
            self.menu.back = page;
            self.enter(Confirm(action));
            return;
        }
        let action = if let (Accept, Confirm(a)) = (action, page) {
            a
        } else {
            action
        };
        match action {
            Browse => self.open_chapters(),
            Launch(n, resume) => self.launch_chapter(n, resume),
            Skip(n) => {
                let p = &mut self.menu.progress[n as usize - 1];
                p.skipped = true;
                if p.save(&self.menu.root, n).is_err() {
                    p.skipped = false;
                    self.menu.note = "Could not save chapter status.".into();
                }
            }
            Go(NewGame) => self.enter(New),
            Go(SaveGame) => self.slots(true),
            Go(LoadGame) => self.slots(false),
            Go(Tab(i)) => self.enter(Settings(i)),
            Resume => self.enter(Closed),
            Start(guided) => self.install(self.blank(), guided),
            Read(i) => {
                let mut city = self.blank();
                match city.load_verified(&slot_path(&self.menu.root, i)) {
                    Ok(msg) => {
                        self.install(city, false);
                        self.message = msg;
                    }
                    Err(e) => {
                        self.slots(false);
                        self.menu.note = e;
                    }
                }
            }
            Write(i) => match self.city.save_verified(&slot_path(&self.menu.root, i)) {
                Ok(()) => {
                    self.enter(Closed);
                    self.message = format!("Saved to slot {}", i + 1);
                }
                Err(e) => {
                    self.slots(true);
                    self.menu.note = e;
                }
            },
            Quit => self.menu.exit = true,
            Change(i) => self.change_pref(i),
            Bind(i) => self.menu.binding = Some(i),
            Defaults => self.reset_keys(),
            _ => {}
        }
    }
    pub(super) fn home_event(&mut self, event: &WindowEvent) -> bool {
        use KeyCode::*;
        if matches!(event, WindowEvent::CloseRequested) {
            self.checkpoint();
            if self.menu.page == Confirm(Quit) {
                return true;
            }
            if matches!(self.menu.page, Confirm(_)) {
                self.enter(self.menu.back);
            }
            self.choose_home(Quit);
            return true;
        }
        if !self.menu_open() {
            return false;
        }
        match event {
            WindowEvent::Focused(false) => {
                self.paused = true;
                self.menu.binding = None;
                self.hud = true;
            }
            WindowEvent::CursorMoved { position, .. } => {
                let x = 640. + (position.x as f32 - self.size.0 as f32 / 2.) / self.scale();
                let y = 360. + (position.y as f32 - self.size.1 as f32 / 2.) / self.scale();
                self.cursor = (x, y);
                let focus = self
                    .menu_hit()
                    .or_else(|| matches!(self.menu.page, Root | Lessons).then_some(0));
                if focus != self.menu.focus {
                    self.menu.focus = focus;
                    self.hud = true;
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => {
                if let Some(i) = self.menu_hit() {
                    self.choose_home(self.menu.buttons[i].1);
                }
            }
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state.is_pressed() && !key.repeat =>
            {
                if let PhysicalKey::Code(k) = key.physical_key {
                    let n = self.menu.buttons.len();
                    match k {
                        Escape => self.choose_home(Back),
                        _ if self.menu.binding.is_some() => self.bind_key(k),
                        ArrowUp | ArrowDown | Tab if n > 0 => {
                            self.menu.focus = Some(if k == ArrowUp {
                                (self.menu.focus.unwrap_or(0) + n - 1) % n
                            } else {
                                self.menu.focus.map_or(0, |i| (i + 1) % n)
                            });
                            self.hud = true;
                        }
                        Enter => {
                            if let Some(&(_, action)) =
                                self.menu.focus.and_then(|i| self.menu.buttons.get(i))
                            {
                                self.choose_home(action);
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        true
    }
    fn menu_hit(&self) -> Option<usize> {
        let (x, y) = self.cursor;
        self.menu
            .buttons
            .iter()
            .position(|([a, b, w, h], _)| x >= *a && x < a + w && y >= *b && y < b + h)
    }
}
