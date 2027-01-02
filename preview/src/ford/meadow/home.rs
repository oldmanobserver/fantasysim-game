//! Front door and pause menu. A title tableau is never the player's city.
use super::*;
use std::path::Path;
mod archive;
mod atlas;
mod chart;
mod draw;
mod options;
mod preferences;
mod settings;
#[cfg(test)]
mod tests;
mod visits;
use options::Prefs;
use Page::*;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Closed,
    Root,
    Visits,
    Atlas,
    Lessons,
    New,
    ChooseStart,
    Save,
    Load,
    Settings(usize),
    Confirm(Action),
}
#[derive(Clone, Copy, PartialEq)]
enum Action {
    OpenBook,
    RemoveOld,
    RealmOp(atlas::Op),
    Go(PageLink),
    Resume,
    Pick,
    Sponsor(Option<usize>),
    Launch(u8, bool),
    Skip(u8),
    Landscape,
    Peoples,
    MapSize,
    Start(bool),
    LivingStreet,
    Festival,
    HouseWalk,
    GuideStart,
    ContinueSettlers,
    ExpeditionSetup,
    Origin,
    Tradition,
    Campsite,
    Roster,
    Families,
    Packing,
    Train(usize),
    PackTools,
    Depart,
    FieldTrip(usize),
    Architecture,
    Neighbours,
    ExtendedTour,
    FoundingTour,
    Read(usize),
    Write(usize),
    Quit,
    Accept,
    Back,
    Change(usize),
    Bind(usize),
    Adjust(settings::Edit, i32),
}
#[derive(Clone, Copy, PartialEq)]
enum PageLink {
    Catalogue,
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
    name: String,
    sponsor: bool,
    stamp: Option<std::time::SystemTime>,
}
#[derive(Default)]
pub(super) struct Menu {
    notice: Option<archive::Notice>,
    pub(super) example_return: Option<Box<Meadow>>,
    loading: Option<visits::CityLoad>,
    saving: Option<atlas::Saving>,
    pub(super) cabinet_open: bool,
    pub(super) government_open: bool,
    pub(super) crisis_open: bool,
    frontier_open: bool,
    planning_open: bool,
    history_offset: usize,
    agreement: Option<observer_sim::meadow::connected::Key>,
    preview: Option<Box<observer_sim::meadow::connected::Realm>>,
    page: Page,
    back: Page,
    playing: bool,
    review: Option<(Action, u16, u64, u64)>,
    exit: bool,
    buttons: Vec<([f32; 4], Action)>,
    focus: Option<usize>,
    note: String,
    slots: [Slot; 6],
    autosave: Slot,
    chart: Option<chart::Chart>,
    title_elapsed: f32,
    pub(super) activity: u8,
    prefs: Prefs,
    session: settings::Session,
    binding: Option<usize>,
    pub(super) root: PathBuf,
    progress: [tutorial::Progress; 11],
    expedition_setup: bool,

    origin: usize,
    tradition: usize,
    campsite: usize,
    roster: bool,
    group: usize,
    extra_seed: bool,
    training: [u8; 9],
    extra_tools: bool,
    landscape: Landform,
    all_peoples: bool,
    extent: province::Extent,
    pub(super) town_name_draft: Option<String>,
    seed: u32,
}
fn slot_path(base: &Path, index: usize) -> PathBuf {
    if index == 6 {
        base.join("autosave")
    } else if index == 0 {
        base.to_owned()
    } else {
        base.join(format!("slot-{}", index + 1))
    }
}
impl Menu {
    fn sponsor(&self) -> Option<usize> {
        self.slots
            .iter()
            .chain(std::iter::once(&self.autosave))
            .enumerate()
            .filter(|(_, s)| s.sponsor)
            .max_by_key(|(_, s)| s.stamp)
            .map(|(i, _)| i)
    }
    fn latest(&self) -> Option<usize> {
        self.slots
            .iter()
            .chain(std::iter::once(&self.autosave))
            .enumerate()
            .filter_map(|(i, s)| s.stamp.map(|t| (t, i)))
            .max()
            .map(|(_, i)| i)
    }
    fn show(&mut self, page: Page) {
        self.page = page;
        self.buttons.clear();
        self.focus = matches!(page, Root | Lessons | Visits | ChooseStart | New).then_some(0);
        self.note.clear();
        self.binding = None;
    }
}
impl Meadow {
    pub(super) fn reviewing_visit(&self) -> bool {
        self.menu.review.is_some() || self.menu.example_return.is_some()
    }
    pub fn menu_open(&self) -> bool {
        self.menu.page != Closed
    }
    pub fn quitting(&self) -> bool {
        self.menu.exit
    }
    #[cfg(test)]
    pub fn fullscreen(&self) -> bool {
        self.menu.prefs.full
    }
    fn prepare_party(&self) -> Result<(City, observer_sim::meadow::settlers::Camp), String> {
        use observer_sim::meadow::settlers::{Camp, Scenario};
        let mut town = self.blank();
        town.world.landform = self.menu.landscape;
        let site = chart::site(self.menu.campsite);
        let mask = if self.menu.tradition == 8 {
            255
        } else {
            1 << self.menu.tradition
        };
        let mut party = Camp::assemble(
            Scenario::ALL[self.menu.origin],
            &mut town,
            site,
            mask,
            [2, 3, 1][self.menu.group],
            self.menu.extra_seed,
        )?;
        use observer_sim::meadow::settlers::Skill::*;
        let trades = [Foraging, Carpentry, Gardening, AnimalCare];
        for (i, p) in party.people.values_mut().enumerate() {
            if let Some(j) = trades.iter().position(|skill| *skill == p.skill) {
                p.skill = trades[(j + usize::from(self.menu.training[i])) % trades.len()];
            }
        }
        if self.menu.extra_tools {
            // Replace three 1kg portions with one 3kg tool per family.
            let qty = party.people.len() as u32 / 3;
            party.cargo.food = party
                .cargo
                .food
                .checked_sub(qty * 3)
                .ok_or("Too few rations for tool exchange")?;
            party.cargo.tools += qty;
        }
        Ok((town, party))
    }
    fn tutorial_party(&self) -> Result<(City, settlers::Camp), String> {
        let mut town = City::new_game(46, self.city.capacity);
        town.civic = self.city.civic;
        let party = settlers::Camp::assemble(
            settlers::Scenario::Homesteaders,
            &mut town,
            tile(41, 48).unwrap(),
            255,
            2,
            false,
        )?;
        Ok((town, party))
    }
    fn blank(&self) -> City {
        let mut city = City::new_game(self.menu.seed, self.city.capacity);
        city.civic = self.city.civic;
        city
    }
    pub(super) fn title_tick(&mut self, dt: f32) {
        if self.menu.playing || self.menu.page != Root || self.access.still {
            return;
        }
        self.menu.title_elapsed += dt.min(0.25);
        if self.menu.title_elapsed >= 0.16 {
            self.menu.title_elapsed -= 0.16;
            self.city.step();
            self.actors = true;
            self.world = true;
        }
    }
    pub(super) fn title_scene(&mut self) {
        self.menu.seed = self.city.world.seed;
        self.trends = Default::default();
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
    #[cfg(test)]
    pub(crate) fn review_options(&mut self, tab: usize) {
        self.enter(Settings(tab))
    }
    pub(super) fn capture_new(&mut self) {
        self.title_scene();
        self.enter(ChooseStart);
    }
    pub(super) fn capture_options(&mut self) {
        self.title_scene();
        self.enter(Settings(3));
    }
    pub fn start_home(&mut self) {
        self.title_scene();
        self.menu.root = directory();
        self.access.bells.level = 2;
        self.read_prefs();
        self.load_advice(&self.menu.root.clone());
        self.scan();
        self.check_old_maps();
    }
    fn scan(&mut self) {
        let mut probe = self.blank();
        let mut inspect = |i| {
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
                    sponsor: probe.region_independent() && probe.town_sponsor(),
                    name: probe
                        .town_name(probe.district_number())
                        .unwrap_or_else(|| probe.world.landform.label().to_owned()),
                    summary: format!(
                        "Day {}   {:02}:{:02}    {} residents{}",
                        probe.day(),
                        probe.minute() / 60,
                        probe.minute() % 60,
                        probe.region_totals().1,
                        if recovered {
                            "    Backup"
                        } else if probe.world.journey.is_some() || probe.world.pioneers.is_some() {
                            "   Guide"
                        } else {
                            ""
                        }
                    ),
                }
            } else {
                Slot {
                    occupied: true,
                    summary: "Unavailable".into(),
                    sponsor: false,
                    name: String::new(),
                    stamp: None,
                }
            }
        };
        self.menu.slots = std::array::from_fn(&mut inspect);
        self.menu.autosave = inspect(6);
    }
    fn enter(&mut self, page: Page) {
        self.pan = false;
        self.orbit = false;
        self.stroke = None;
        self.control = false;
        self.shift = false;
        self.hud = true;
        self.mark = true;
        if !matches!(page, Settings(_)) && self.menu.session.original.is_some() {
            self.rollback()
        }
        if matches!(page, Settings(_)) && self.menu.session.original.is_none() {
            self.begin_options()
        }
        if !matches!(page, Settings(1)) && self.menu.session.sample != 0 {
            self.menu.session.sample = 0;
            self.mix()
        }
        self.menu.session.drag = None;
        self.menu.show(page);
    }
    pub(super) fn resume_original(&mut self) {
        self.menu.playing = true;
        self.enter(Closed);
        if self.guided() {
            self.lesson_action(Button::LeaveLesson);
        }
        self.paused = true;
    }
    pub(super) fn open_menu(&mut self) {
        if self.menu.example_return.is_some() {
            return self.return_from_example();
        }
        self.enter(Root);
    }
    pub(super) fn slots(&mut self, save: bool) {
        if self.menu.example_return.is_some() {
            return self.return_from_example();
        }
        if save && self.realm.is_some() {
            self.realm_op(atlas::Op::SaveAll);
            return;
        }
        self.scan();
        self.enter(if save { Save } else { Load });
    }
    pub(in crate::ford::meadow) fn frame_family_house(&mut self) {
        if let Some(site) = self.city.showcase_home() {
            let plot = &self.city.world.plots[&site];
            let front = (point(plot.front) - point(site)) * 0.5;
            let cells = plot.cells(site);
            self.camera = Camera {
                target: self.room_center(
                    site,
                    (point(cells[0]) + point(*cells.last().unwrap())) * 0.5,
                ) + V::Y * 0.42,
                yaw: front.x.atan2(front.z),
                pitch: 0.93,
                radius: 5.25,
            };
        } else {
            self.camera.target = point(tile(48, 48).unwrap());
            self.camera.radius = 16.;
        }
        self.zoom = self.camera.radius;
    }
    pub(super) fn frame_house_walk(&mut self) {
        self.camera = Camera {
            target: point(tile(45, 44).unwrap()) + V::Y * 0.72,
            yaw: 0.,
            pitch: 0.86,
            radius: 34.,
        };
        self.zoom = self.camera.radius;
    }
    pub(super) fn frame_match(&mut self) {
        if let Some(id) = self.city.next_arena(None) {
            let r = self.city.world.services.sites[&id].kind.size() as f32;
            self.camera = Camera {
                target: point(id) + (V::X + V::Z) * (r - 1.) + V::Y * 0.6,
                yaw: 0.12,
                pitch: 0.97,
                radius: if r > 5. { r * 2.94 } else { r * 3.4 },
            };
            self.zoom = self.camera.radius;
        }
    }
    fn install(&mut self, city: City, guided: bool) {
        self.replace_town(city, guided);
    }
    pub(super) fn replace_town(&mut self, city: City, guided: bool) -> City {
        log_event(format_args!(
            "town opened tick={} guided={guided}",
            city.world.ticks
        ));
        let mut next = Self::from_city(city);
        next.load_advice(&self.menu.root);
        next.menu = std::mem::take(&mut self.menu);
        next.menu.session.elapsed = 0.;
        next.menu.preview = None;
        next.menu.playing = true;
        next.menu.review = None;
        next.menu.show(Closed);
        next.size = self.size;
        next.cursor = self.cursor;
        next.access.bells = std::mem::take(&mut self.access.bells);
        next.access.bells.clear_captions();
        next.access.gray = self.access.gray;
        next.access.large = self.access.large;
        next.access.still = self.access.still;
        next.speed = next.menu.prefs.speed;
        if guided {
            next.start_tutorial();
        }
        std::mem::replace(self, next).city
    }
    pub(super) fn open_chapters(&mut self) {
        self.menu.progress = std::array::from_fn(|i| {
            tutorial::Progress::read(&self.menu.root, i as u8 + 1).unwrap_or_default()
        });
        self.enter(Lessons);
    }
    pub(super) fn launch_chapter(&mut self, n: u8, resume: bool) {
        if self.realm.is_some() {
            if let Err(e) = self.save_realm() {
                self.menu.note = e;
                return;
            }
        }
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
        next.access.bells.clear_captions();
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
        town.access.bells.clear_captions();
        town.size = self.size;
        town.cursor = self.cursor;
        *self = *town;
        self.refresh();
        if self.access.help {
            self.resume_original();
        } else {
            self.open_chapters();
        }
        if failed {
            self.menu.note = "Could not save progress. Check the save folder.".into();
        }
    }
    fn verify_visit_save(&self) -> Result<(), String> {
        let bytes = self.city.encode()?;
        let mut loaded = self.city.clone();
        if loaded.restore(&bytes[..bytes.len() / 2]).is_ok() || loaded.encode()? != bytes {
            return Err("Interrupted load replaced the active town".into());
        }
        loaded.restore(&bytes)?;
        if loaded.encode()? != bytes {
            return Err("Visit changed during reload".into());
        }
        let mut original = self.city.clone();
        original.step();
        loaded.step();
        if loaded.encode()? != original.encode()? {
            return Err("Visit diverged on the first step after reload".into());
        }
        Ok(())
    }
    pub fn visit_check(
        &mut self,
        g: &mut Gpu,
        out: &Path,
        n: usize,
    ) -> Result<(), Box<dyn std::error::Error>> {
        *self = Self::from_city(City::new(46, self.city.capacity));
        self.size = (1280, 720);
        self.enter(Visits);
        if n == 0 {
            let color = g.texture(1280, 720, false);
            let depth = g.texture(1280, 720, true);
            self.render(g, 1280, 720);
            g.draw(
                &color,
                &depth,
                &self.surface_camera(),
                self.hour(),
                self.time(),
            );
            g.save_frame(&color, out, "catalogue")?;
        }
        self.home_draw();
        let ([x, y, w, h], action) = *self.menu.buttons.get(n).ok_or("missing visit")?;
        self.cursor = (x + w * 0.5, y + h * 0.5);
        if self.menu_hit() != Some(n) {
            return Err("unreachable visit button".into());
        }
        self.choose_home(action);
        if matches!(self.menu.page, Confirm(_)) {
            self.choose_home(Accept);
        }
        self.poll_city_visit(true);
        if !self.menu.playing {
            return Err(format!("Visit {n} failed / {}", self.menu.note).into());
        }
        let color = g.texture(1280, 720, false);
        let depth = g.texture(1280, 720, true);
        self.render(g, 1280, 720);
        g.draw(
            &color,
            &depth,
            &self.surface_camera(),
            self.hour(),
            self.time(),
        );
        g.save_frame(&color, out, &format!("visit-{n}"))?;
        self.verify_visit_save()
            .map_err(|e| format!("Visit {n} / {e}"))?;
        if n == 1 {
            // Distinguish mobilized residents from the keep's scheduled watch.
            let road = tile(48, 48).ok_or("missing drill street")?;
            self.city.defense_action(road, DefenseAction::Rally)?;
            self.city.defense_action(road + 9, DefenseAction::Shelter)?;
            self.city.defense_action(0, DefenseAction::Start)?;
            for _ in 0..12 {
                self.city.step();
            }
            self.city.restore(&self.city.encode()?)?;
            let id = *self
                .city
                .world
                .economy
                .residents
                .keys()
                .find(|&&id| self.city.is_guard(id))
                .ok_or("missing responder after reload")?;
            self.tool = Inspect;
            self.camera.target = point(self.city.world.economy.residents[&id].at);
            self.camera.radius = 4.;
            self.select_walker(id);
            self.render(g, 1280, 720);
            if self
                .observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == id)
                .count()
                != 1
            {
                return Err("expected one visible responder after reload".into());
            }
            g.draw(
                &color,
                &depth,
                &self.surface_camera(),
                self.hour(),
                self.time(),
            );
            g.save_frame(&color, out, "local-response")?;
            self.city.defense_action(0, DefenseAction::Release)?;
            if self.city.is_guard(id) || self.observation.selected != Some(id) {
                return Err("lost resident on stand down".into());
            }
        }
        Ok(())
    }
    fn install_visit(&mut self, city: City, action: Action) {
        let e = &city.world.economy;
        let start = (action, city.district_number(), e.received, e.consumed);
        self.install(city, false);
        self.menu.review = Some(start);
    }
    pub(super) fn example(&mut self, i: usize) {
        if self.menu.example_return.is_some() || self.menu.saving.is_some() {
            return;
        }
        let mut visit = Self::from_city(City::new(46, self.city.capacity));
        visit.size = self.size;
        visit.cursor = self.cursor;
        visit.enter(Visits);
        visit.home_draw();
        let Some((_, action)) = visit.menu.buttons.get(i).copied() else {
            return;
        };
        visit.choose_home(action);
        visit.poll_city_visit(true);
        if !visit.menu.playing {
            self.message = visit.menu.note;
            return;
        }
        visit.access.large = self.access.large;
        visit.access.gray = self.access.gray;
        visit.access.still = self.access.still;
        self.paused = true;
        let town = std::mem::replace(self, visit);
        self.menu.example_return = Some(Box::new(town));
        self.refresh();
    }
    pub(super) fn return_from_example(&mut self) {
        if let Some(mut town) = self.menu.example_return.take() {
            town.cursor = self.cursor;
            town.size = self.size;
            *self = *town;
            self.refresh();
        }
    }
    fn choose_home(&mut self, action: Action) {
        if self.menu.page == Root && self.menu.notice.is_some() && action != Quit {
            if matches!(action, Back | RemoveOld) {
                self.resolve_notice(action == RemoveOld);
            }
            return;
        }
        if self.menu.example_return.is_some() {
            return self.return_from_example();
        }
        if self.menu.saving.is_some() {
            return;
        }
        self.hud = true;
        self.access.bells.select();
        if self.menu.loading.take().is_some() {
            self.menu.note.clear();
            if action == Back {
                return;
            }
        }
        let page = self.menu.page;
        if action == Back {
            if self.menu.binding.take().is_some() {
                self.menu.note.clear();
                return;
            }
            if matches!(page, Settings(_)) {
                if self.menu.session.deadline.is_some() {
                    self.edit(settings::Edit::Revert, 1);
                    return;
                }
                self.rollback()
            }
            match page {
                Confirm(_) => self.enter(self.menu.back),
                Atlas if std::mem::take(&mut self.menu.cabinet_open) => self.enter(Atlas),
                Atlas if std::mem::take(&mut self.menu.government_open) => self.enter(Atlas),
                Atlas if std::mem::take(&mut self.menu.crisis_open) => self.enter(Atlas),
                Atlas if std::mem::take(&mut self.menu.frontier_open) => self.enter(Atlas),
                Atlas if self.menu.agreement.take().is_some() => self.enter(Atlas),
                New if std::mem::take(&mut self.menu.expedition_setup) => self.enter(New),
                New => self.enter(ChooseStart),
                Lessons if self.access.help => self.enter(Closed),
                Root if self.menu.playing => self.enter(Closed),
                Root => self.choose_home(Quit),
                _ => self.enter(Root),
            }
            return;
        }
        let confirm = match action {
            Launch(n, false) => self.menu.progress[n as usize - 1].step.is_some(),
            RealmOp(
                atlas::Op::Link(_) | atlas::Op::NewMap | atlas::Op::Recover | atlas::Op::Remove(_),
            ) => true,
            RealmOp(atlas::Op::Land(
                observer_sim::meadow::connected::Policy::Freedom
                | observer_sim::meadow::connected::Policy::Release,
            )) => true,
            RealmOp(atlas::Op::Visit(_)) => self.menu.playing && self.realm.is_none(),
            FieldTrip(_) | Depart | GuideStart | Start(_) | LivingStreet | Festival
            | Neighbours | Architecture | HouseWalk | ExtendedTour | FoundingTour | Read(_) => {
                self.menu.playing
            }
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
        if self.realm.is_some()
            && matches!(
                action,
                FieldTrip(_)
                    | Depart
                    | GuideStart
                    | Start(_)
                    | LivingStreet
                    | Festival
                    | Neighbours
                    | Architecture
                    | HouseWalk
                    | ExtendedTour
                    | FoundingTour
                    | Read(_)
                    | Quit
            )
        {
            if let Err(e) = self.save_realm() {
                self.enter(Atlas);
                self.menu.note = e;
                return;
            }
        }
        match action {
            OpenBook => {
                self.enter(Closed);
                self.open_field_topic(0);
            }
            RemoveOld => (),
            RealmOp(op) => self.realm_op(op),

            Launch(n, resume) => self.launch_chapter(n, resume),
            Skip(n) => {
                let p = &mut self.menu.progress[n as usize - 1];
                p.skipped = true;
                if p.save(&self.menu.root, n).is_err() {
                    p.skipped = false;
                    self.menu.note = "Could not save chapter status.".into();
                }
            }
            ContinueSettlers => {
                let p = self.city.world.pioneers.get_or_insert(PioneerRecord {
                    chapter: 1,
                    ..Default::default()
                });
                p.hidden = false;
                p.folded = false;
                self.guide_index = Some((p.chapter.clamp(1, 40) - 1) / 5);
                self.paused = true;
                self.tray = 0;
                self.access.help = false;
                self.enter(Closed);
            }
            ExpeditionSetup => {
                self.menu.expedition_setup = !self.menu.expedition_setup;
            }
            Origin => {
                self.menu.origin =
                    (self.menu.origin + 1) % observer_sim::meadow::settlers::Scenario::ALL.len()
            }
            Tradition => self.menu.tradition = (self.menu.tradition + 1) % 9,
            Roster => self.menu.roster = !self.menu.roster,
            Families => self.menu.group = (self.menu.group + 1) % 3,
            Packing => self.menu.extra_seed = !self.menu.extra_seed,
            Train(i) => self.menu.training[i] = (self.menu.training[i] + 1) % 4,
            PackTools => self.menu.extra_tools = !self.menu.extra_tools,
            Campsite => self.menu.campsite = (self.menu.campsite + 1) % 3,
            FieldTrip(10) => self.begin_city_visit(),
            FieldTrip(n) => match self.field_trip(n) {
                Ok((city, at, tip)) => {
                    self.install_visit(city, action);
                    self.paused = true;
                    self.tool = Inspect;
                    self.selected = Some(at);
                    self.camera.target = point(at);
                    self.camera.radius = if n == 0 || n == 6 { 18. } else { 28. };
                    self.zoom = self.camera.radius;
                    self.message = tip.into();
                    if n == 9 {
                        self.atlas_action(super::atlas::Op::Toggle);
                        self.atlas_action(super::atlas::Op::Ledger);
                    }
                    if n == 5 || n == 6 {
                        self.atlas_action(super::atlas::Op::Toggle);
                        self.atlas_action(super::atlas::Op::Region);
                    }
                    self.refresh();
                }
                Err(e) => self.menu.note = e,
            },
            GuideStart | Depart => match if action == GuideStart {
                self.tutorial_party()
            } else {
                self.prepare_party()
            } {
                Ok((mut town, camp)) => {
                    let at = camp.site;
                    let manifest = camp.summary();
                    town.world.camp = Some(camp);
                    if action == Depart {
                        if let Err(e) = town.start_frontier() {
                            self.menu.note = e;
                            return;
                        }
                    }
                    if action == GuideStart {
                        town.world.pioneers = Some(PioneerRecord {
                            chapter: 1,
                            ..Default::default()
                        });
                    }
                    town.world.family_plots = true;
                    town.welcome_all_peoples();
                    town.start_residential_growth();
                    town.found_region(if action == GuideStart {
                        province::Extent::Kingdom
                    } else {
                        self.menu.extent
                    });
                    self.install(town, false);
                    self.paused = true;
                    self.tool = Inspect;
                    self.selected = Some(at);
                    self.camera.target = point(at);
                    self.camera.radius = 18.;
                    self.zoom = 18.;
                    self.tray = 0;
                    self.message = manifest;
                    self.refresh();
                }
                Err(e) => self.menu.note = e,
            },
            Go(Catalogue) => self.enter(Visits),
            Go(NewGame) => self.enter(ChooseStart),
            Sponsor(source) => {
                if let Some(i) = source {
                    if self.menu.playing || self.menu.sponsor() != Some(i) {
                        return;
                    }
                    self.choose_home(Read(i));
                    if self.menu_open() {
                        return;
                    }
                } else if self.menu.playing
                    && self.city.region_independent()
                    && self.city.town_sponsor()
                {
                    self.enter(Closed);
                } else {
                    return;
                }
                self.paused = true;
                self.act(Button::RegionMap(region_map::Op::Open));
            }
            Pick => {
                self.menu.roster = false;
                self.menu.origin = 1;
                self.menu.tradition = 8;
                self.menu.expedition_setup = false;
                self.enter(New)
            }
            Go(SaveGame) => self.slots(true),
            Go(LoadGame) => self.slots(false),
            Go(Tab(i)) => self.enter(Settings(i)),
            Resume => self.enter(Closed),
            MapSize => self.menu.extent = self.menu.extent.next(),
            Peoples => self.menu.all_peoples = !self.menu.all_peoples,
            Landscape => {
                self.menu.landscape = match self.menu.landscape {
                    Landform::Vale => Landform::Ridges,
                    Landform::Ridges => Landform::Lowlands,
                    Landform::Lowlands => Landform::Vale,
                }
            }
            Neighbours => match super::atlas::neighbour_visit(self.city.capacity) {
                Ok(city) => {
                    self.install_visit(city, action);
                    self.paused = true;
                    self.tool = Inspect;
                    self.atlas_action(super::atlas::Op::Toggle);
                    self.atlas_action(super::atlas::Op::Region);
                    self.message =
                        "Select Follow coach and resume to ride across the border".into();
                    self.refresh();
                }
                Err(e) => self.menu.note = e,
            },
            Architecture | HouseWalk => match City::house_walk(self.city.capacity) {
                Ok(mut city) => {
                    city.open_province(self.menu.extent);
                    self.install_visit(city, action);
                    self.paused = true;
                    self.tool = Inspect;
                    self.tray = 0;
                    self.frame_house_walk();
                    if action == Architecture {
                        self.atlas_action(super::atlas::Op::Toggle);
                        self.message = "Use backquote to return to Visit Architecture".into();
                    } else {
                        self.walk_stop = Some(0);
                        self.message="House Walk   /   Use < for families making room or > to tour the street".into();
                    }
                    self.refresh();
                }
                Err(error) => self.menu.note = error,
            },
            Festival => match City::league_visit(self.city.capacity, self.menu.extent) {
                Ok(city) => {
                    self.install_visit(city, action);
                    self.paused = true;
                    self.tool = Inspect;
                    self.frame_match();
                    self.message =
                        "Match Day   /   Visiting team   /   Backquote opens the region guide"
                            .into();
                    self.refresh();
                }
                Err(error) => self.menu.note = error,
            },
            LivingStreet => match City::living_street(self.city.capacity) {
                Ok(city) => {
                    self.install_visit(city, action);
                    self.paused = true;
                    self.frame_family_house();
                    self.tool = Inspect;
                    self.message =
                        "Living Street   /   Resume time and double-click a resident".into();
                    self.refresh();
                }
                Err(error) => self.menu.note = error,
            },
            ExtendedTour | FoundingTour => {
                let mut town = City::new_game(46, self.city.capacity);
                town.civic = self.city.civic;
                let at = tile(48, 43).unwrap();
                let party = match settlers::Camp::assemble(
                    settlers::Scenario::Homesteaders,
                    &mut town,
                    at,
                    1,
                    2,
                    false,
                ) {
                    Ok(c) => c,
                    Err(e) => {
                        self.menu.note = e;
                        return;
                    }
                };
                // The families camped overnight before the first building lesson.
                // Simulate a full day so they unload and the camp clock matches 08:00.
                let mut party = party;
                for _ in 0..24 {
                    party.advance_hour(&town);
                }
                town.world.camp = Some(party);
                if action == FoundingTour {
                    town.world.family_plots = true;
                    town.start_residential_growth();
                    if let Err(e) = town.begin_frontier(3) {
                        self.menu.note = e;
                        return;
                    }
                }
                self.install(town, true);
                self.begin_arrival(at);
            }
            Start(guided) => {
                let mut town = self.blank();
                if !guided {
                    town.world.landform = self.menu.landscape;
                    town.world.family_plots = true;
                    if self.menu.all_peoples {
                        town.welcome_all_peoples();
                    }
                    town.start_residential_growth();
                    if let Err(e) = town.start_frontier() {
                        self.menu.note = e;
                        return;
                    }
                    town.found_region(self.menu.extent);
                }
                self.install(town, guided);
                if !guided {
                    self.message="Plan a dirt road and zone homes three tiles deep. Resume to welcome two families.".into();
                }
            }
            Read(i) => {
                let mut city = self.blank();
                let loaded = city.load_verified(&slot_path(&self.menu.root, i));
                log_event(format_args!(
                    "load slot={} success={}",
                    i + 1,
                    loaded.is_ok()
                ));
                match loaded {
                    Ok(msg) => {
                        self.install(city, false);
                        self.message = msg;
                        self.trends = Default::default();
                        self.restore_journey();
                    }
                    Err(e) => {
                        self.slots(false);
                        self.menu.note = e;
                    }
                }
            }
            Write(i)
                if self.menu.review.is_some()
                    && slot_path(&self.menu.root, i).join("meadow.sav").exists() =>
            {
                self.slots(true);
                self.menu.note = "Visit / Choose an empty slot to keep this town".into();
            }
            Write(i) => match self.save_town(&slot_path(&self.menu.root, i)) {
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
            Adjust(op, step) => self.edit(op, step),
            _ => {}
        }
    }
    pub(super) fn home_event(&mut self, event: &WindowEvent) -> bool {
        use KeyCode::*;
        if self.menu.saving.is_some() {
            // Always finish a pending checkpoint before the normal exit prompt.
            if !matches!(event, WindowEvent::CloseRequested) {
                return self.menu_open();
            }
            self.poll_save(true);
        }
        if matches!(event, WindowEvent::CloseRequested) {
            if matches!(self.menu.page, Settings(_)) {
                self.rollback()
            }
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
                self.menu.session.drag = None;
                self.paused = true;
                self.menu.binding = None;
                self.hud = true;
            }
            WindowEvent::CursorMoved { position, .. } => {
                let x = 640. + (position.x as f32 - self.size.0 as f32 / 2.) / self.scale();
                let y = 360. + (position.y as f32 - self.size.1 as f32 / 2.) / self.scale();
                self.cursor = (x, y);
                if let Some(i) = self.menu.session.drag {
                    self.slide(i, x)
                }
                let focus = self.menu_hit().or_else(|| {
                    matches!(self.menu.page, Root | Lessons | ChooseStart | New).then_some(0)
                });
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
                    if let Adjust(settings::Edit::Volume(j), _) = self.menu.buttons[i].1 {
                        self.menu.session.drag = Some(j);
                        self.slide(j, self.cursor.0)
                    } else {
                        self.choose_home(self.menu.buttons[i].1);
                    }
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                ..
            } => self.menu.session.drag = None,
            WindowEvent::KeyboardInput { event: key, .. }
                if key.state.is_pressed() && !key.repeat =>
            {
                if let PhysicalKey::Code(k) = key.physical_key {
                    let n = self.menu.buttons.len();
                    match k {
                        F12 if self.menu.page == Root => self.choose_home(Go(Catalogue)),
                        Escape => self.choose_home(Back),
                        _ if self.menu.binding.is_some() => self.bind_key(k),
                        ArrowLeft | ArrowRight if self.menu.page == Visits => {
                            self.visit_column(k == ArrowRight);
                        }
                        ArrowLeft | ArrowRight => {
                            if let Some(&(_, Adjust(op, _))) =
                                self.menu.focus.and_then(|i| self.menu.buttons.get(i))
                            {
                                if !matches!(
                                    op,
                                    settings::Edit::Apply
                                        | settings::Edit::Cancel
                                        | settings::Edit::Keep
                                        | settings::Edit::Revert
                                        | settings::Edit::Reset
                                        | settings::Edit::ResetTab
                                ) {
                                    self.edit(op, if k == ArrowLeft { -1 } else { 1 })
                                }
                            }
                        }
                        ArrowUp | ArrowDown if self.menu.page == Visits => {
                            self.visit_row(k == ArrowDown)
                        }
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
    fn visit_row(&mut self, down: bool) {
        let rows = visits::NAMES.len();
        let index = self.menu.focus.unwrap_or(0);
        let end = rows * 2;
        // Back remains reachable from either list, and Tab visits both.
        self.menu.focus = Some(if index >= end {
            if down {
                0
            } else {
                end - 1
            }
        } else if down && index % rows == rows - 1 || !down && index.is_multiple_of(rows) {
            end
        } else if down {
            index + 1
        } else {
            index - 1
        });
        self.hud = true;
    }
    fn visit_column(&mut self, right: bool) {
        let rows = visits::NAMES.len();
        let row = self.menu.focus.unwrap_or(0) % rows;
        self.menu.focus = Some(row + if right { rows } else { 0 });
        self.hud = true;
    }
    fn slide(&mut self, i: usize, x: f32) {
        let target = ((x - preferences::TRACK) * 100. / preferences::LENGTH).round() as i32;
        self.edit(
            settings::Edit::Volume(i),
            target.clamp(0, 100) - self.menu.prefs.data.levels[i] as i32,
        )
    }
    fn menu_hit(&self) -> Option<usize> {
        let (x, y) = self.cursor;
        self.menu
            .buttons
            .iter()
            .position(|([a, b, w, h], _)| x >= *a && x < a + w && y >= *b && y < b + h)
    }
}
