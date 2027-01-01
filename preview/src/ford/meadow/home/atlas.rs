use super::*;
use observer_sim::meadow::connected::Supply;
mod cabinet;
mod frontiers;
mod government;
#[cfg(test)]
mod playtest;
mod prosperity;
use crate::ford::ui::{Canvas, GOLD, SOFT, WHITE};
use observer_sim::meadow::connected::{Cargo, Key, Policy, Realm, DAY};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Open,
    Frontiers,
    Migration,
    Opportunity,
    AutoHomes,
    Planning,
    GrowTown,
    Crews,
    Markets,
    SupplyMode(Supply),
    Cabinet,
    GovernmentPage,
    Elections,
    Prosperity,
    Crises,
    EventMode,
    Mutual,
    Dividend,
    Specialize,
    Land(Policy),
    Look,
    Trade(Key),
    TrackRealm(Key),
    HistoryPage(usize),
    Revise(usize, i32),
    NewMap,
    Link(usize),
    Visit(usize),
    Remove(usize),
    Recover,
    SaveAll,
}
use Op::*;
pub(super) struct Saving {
    worker: std::thread::JoinHandle<Result<observer_sim::meadow::connected::Book, String>>,
}
impl Meadow {
    fn start_save(&mut self, visit: Option<usize>) -> Result<(), String> {
        if self.menu.saving.is_some() {
            return Err("Save in progress".into());
        }
        let root = self.menu.root.clone();
        if root.as_os_str().is_empty() {
            return Err("No profile folder".into());
        }
        let snapshot = self
            .realm
            .as_ref()
            .ok_or("No connected map")?
            .checkpoint(&self.city, visit)?;
        let worker = std::thread::Builder::new()
            .name("realm-save".into())
            .spawn(move || snapshot.write(&root))
            .map_err(|e| format!("Save worker: {e}"))?;
        self.enter(Atlas);
        self.menu.saving = Some(Saving { worker });
        Ok(())
    }
    pub(super) fn poll_save(&mut self, wait: bool) {
        let Some(s) = &self.menu.saving else { return };
        if !wait && !s.worker.is_finished() {
            return;
        }
        let s = self.menu.saving.take().unwrap();
        let result = s
            .worker
            .join()
            .unwrap_or_else(|_| Err("Save worker stopped".into()));
        match result {
            Ok(book) => {
                let old = self.realm.as_ref().unwrap().book.active;
                let index = book.active;
                self.realm.as_mut().unwrap().book = book;
                if old != index {
                    self.finish_switch(old, index);
                    return;
                }
                self.enter(Closed);
                self.message = "All connected maps saved".into();
            }
            Err(error) => {
                self.enter(Atlas);
                self.menu.note = error;
            }
        }
    }
}
#[test]
fn deferred_save_keeps_live_town() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let dir = std::env::temp_dir().join(format!("defer-{}", getrandom::u64().unwrap()));
    let mut w = Realm::create(42);
    w.add(g.city.clone(), None)?;
    w.add(g.city.clone(), None)?;
    let (w, c) = w.activate(0)?;
    g.city = c;
    g.realm = Some(Box::new(w));
    g.menu.root = dir.clone();
    g.menu.playing = true;
    let before = g.city.encode()?;
    g.realm_op(SaveAll);
    assert!(g.menu.saving.is_some());
    assert!(g.start_save(None).is_err());
    g.choose_home(Back);
    assert!(g.menu_open());
    g.poll_save(true);
    assert!(!g.menu_open());
    assert_eq!(g.city.encode()?, before);
    let loaded = Realm::load(&dir, &g.city, false)?.unwrap();
    assert_eq!(loaded.book.generation, 1);
    assert_eq!(loaded.town(&g.city, 0).encode()?, before);
    g.realm_op(Visit(1));
    assert_eq!(g.realm.as_ref().unwrap().book.active, 0);
    g.poll_save(true);
    assert_eq!(g.realm.as_ref().unwrap().book.active, 1);
    assert_eq!(Realm::load(&dir, &g.city, false)?.unwrap().book.active, 1);
    let before_failure = g.city.encode()?;
    g.menu.root = dir.join("realms-a.sav");
    g.realm_op(Visit(0));
    g.poll_save(true);
    assert!(g.menu_open() && !g.menu.note.is_empty());
    assert_eq!(g.realm.as_ref().unwrap().book.generation, 2);
    assert_eq!(g.realm.as_ref().unwrap().book.active, 1);
    assert_eq!(g.city.encode()?, before_failure);
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
impl Op {
    pub(super) fn prompt(self) -> String {
        match self {
            Land(Policy::Freedom) => "Grant village independence?".into(),
            Land(Policy::Release) => "Give up this claim and outpost?".into(),
            Link(i) => format!("Copy slot {} into the world?", i + 1),
            NewMap => "Add a new empty map?".into(),
            Remove(_) => "Export and disconnect this map?".into(),
            Recover => "Restore ALL maps together?".into(),
            _ => "Leave the current town?".into(),
        }
    }
}
impl Meadow {
    fn frontier_example(&mut self) {
        self.title_scene();
        // The first charter needs an established town. Add homes on the
        // opposite side of the road without relying on crowded cottages.
        let corner = tile(44, 45).unwrap();
        self.city.edit(corner - SIDE, corner + 6, Homes);
        for _ in 0..64 {
            self.city.step();
        }
        assert!(self.city.total.people >= 18);
    }
    pub(in crate::ford::meadow) fn capture_frontier(&mut self, name: &str) {
        self.frontier_example();
        let mut w = Realm::create(123);
        w.add(self.city.clone(), None).unwrap();
        let (mut w, mut c) = w.activate(0).unwrap();
        for action in [
            Policy::Find,
            Policy::Survey,
            Policy::Claim,
            Policy::Outpost,
            Policy::Charter,
            Policy::Grant,
            Policy::Delegate,
        ] {
            w.policy(&mut c, action).unwrap();
            let ticks = match action {
                Policy::Survey => 180,
                Policy::Charter => 240,
                _ => 0,
            };
            for _ in 0..ticks {
                w.step(&mut c);
            }
        }
        self.install(c, false);
        self.realm = Some(Box::new(w));
        self.menu.frontier_open = true;
        self.enter(Atlas);
        self.menu.planning_open = name == "lf_planning";
        if name == "lf_village" {
            let site = self.registry().unwrap().book.members[0]
                .frontier
                .site()
                .unwrap();
            self.camera.target = point(site.anchor + 7 + 2 * SIDE);
            self.camera.radius = 31.;
            self.zoom = 31.;
            self.enter(Closed);
            self.hud = false;
        }
    }
    pub(in crate::ford::meadow) fn capture_atlas(&mut self, editor: bool) {
        self.title_scene();
        let mut w = Realm::create(12);
        for _ in 0..6 {
            w.add(self.city.clone(), None).unwrap();
        }
        let k = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Grain,
        };
        w.book.adjust(k, 0, 80).unwrap();
        w.book.adjust(k, 2, 50).unwrap();
        w.book.adjust(k, 1, 2).unwrap();
        let (mut w, mut city) = w.activate(1).unwrap();
        w.book.adjust(k, 0, 100).unwrap();
        w.step(&mut city);
        self.install(city, false);
        self.realm = Some(Box::new(w));
        self.enter(Atlas);
        if editor {
            self.menu.agreement = Some(k);
        }
    }
    pub(super) fn registry(&self) -> Option<&Realm> {
        self.realm.as_deref().or(self.menu.preview.as_deref())
    }
    pub(in crate::ford::meadow) fn save_realm(&mut self) -> Result<(), String> {
        let result = self
            .realm
            .as_mut()
            .ok_or("No connected map")?
            .save(&self.menu.root, &self.city);
        log_event(format_args!("realm save success={}", result.is_ok()));
        result
    }
    pub(super) fn realm_op(&mut self, op: Op) {
        let result = if op == SaveAll {
            self.start_save(None)
        } else if let Visit(i) = op {
            if self.realm.as_ref().is_some_and(|w| w.book.active != i) {
                self.start_save(Some(i))
            } else {
                self.realm_change(op)
            }
        } else {
            self.realm_change(op)
        };
        if let Err(e) = result {
            self.enter(Atlas);
            self.menu.note = e;
        }
    }
    fn finish_switch(&mut self, old: usize, index: usize) {
        let mut world = self.realm.take().unwrap();
        let next = world.towns[index].take().unwrap();
        world.park(old, self.replace_town(next, false));
        self.message = format!(
            "Connected Realms   /   Map {}   /   Paused",
            world.book.members[index].id
        );
        self.realm = Some(world);
        self.paused = true;
    }
    fn realm_change(&mut self, op: Op) -> Result<(), String> {
        let root = self.menu.root.clone();
        if root.as_os_str().is_empty() {
            return Err("No profile folder".into());
        }
        if op == Cabinet {
            self.menu.cabinet_open = true;
            self.menu.focus = None;
            return Ok(());
        }
        if op == GovernmentPage {
            self.menu.cabinet_open = false;
            self.menu.government_open = true;
            self.menu.focus = None;
            return Ok(());
        }
        if op == Elections {
            self.realm
                .as_mut()
                .ok_or("Load a connected town")?
                .toggle_government();
            return Ok(());
        }
        if op == Prosperity {
            self.menu.crisis_open = true;
            self.menu.focus = None;
            return Ok(());
        }
        if op == Crises {
            let book = &self.realm.as_ref().ok_or("Load a connected town")?.book;
            let id = book.members[book.active].id;
            if self.city.world.finance.market.is_none() {
                self.city.finance_action(finance::Action::Markets)?;
            }
            let m = self.city.world.finance.market.as_mut().unwrap();
            if m.cycle.take().is_none() {
                let mut cycle = observer_sim::meadow::crisis::Cycle::new(id);
                cycle.toggle_events(id);
                m.cycle = Some(cycle);
            }
            return Ok(());
        }
        if op == EventMode {
            let book = &self.realm.as_ref().ok_or("Load a connected town")?.book;
            self.city
                .cycle_mut()
                .ok_or("Start crises first")?
                .toggle_events(book.members[book.active].id);
            return Ok(());
        }
        if op == Mutual {
            let c = self.city.cycle_mut().ok_or("Start crises first")?;
            c.aid = !c.aid;
            return Ok(());
        }
        if let SupplyMode(policy) = op {
            let book = &mut self.realm.as_mut().ok_or("Load a connected town")?.book;
            let m = &mut book.members[book.active];
            m.supply = policy;
            m.bulletin.clear();
            return Ok(());
        }
        if op == Markets {
            self.city.finance_action(finance::Action::Markets)?;
            return Ok(());
        }
        if op == Crews {
            self.city.finance_action(finance::Action::Hiring)?;
            return Ok(());
        }
        if op == Planning {
            self.menu.planning_open = true;
            return Ok(());
        }
        if matches!(op, GrowTown | Dividend | Specialize) {
            let w = self.realm.as_mut().ok_or("Load a map")?;
            let plan = &mut w.book.members[w.book.active].frontier.plan;
            if op == Specialize {
                plan.specialty = plan.specialty.next();
                return Ok(());
            }
            if op == Dividend {
                plan.dividend = !plan.dividend;
                return Ok(());
            }
            plan.growth = !plan.growth;
            plan.note.clear();
            return Ok(());
        }
        if op == Frontiers {
            self.menu.planning_open = false;
            self.menu.frontier_open = true;
            self.enter(Atlas);
            return Ok(());
        }
        if let Land(action) = op {
            if matches!(action, Policy::Freedom | Policy::Release) {
                self.enter(Atlas);
            }
            self.menu.note.clear();
            let w = self.realm.as_mut().ok_or("Load a map first")?;
            return w.policy(&mut self.city, action);
        }
        if op == Look {
            let w = self.registry().ok_or("Load a map first")?;
            let site = w.book.members[w.book.active]
                .frontier
                .site()
                .ok_or("Find land first")?;
            let target = point(site.anchor + 7 + 2 * SIDE);
            self.camera = home();
            self.camera.target = target;
            self.zoom = 32.;
            self.camera.radius = self.zoom;
            self.layer = 0;
            self.flight.goal = height(0);
            self.flight.y = height(0);
            self.region = Default::default();
            self.watching = None;
            self.follow = None;
            self.ride = None;
            self.menu.frontier_open = false;
            self.enter(Closed);
            self.world = true;
            self.actors = true;
            self.mark = true;
            self.message = "Frontier boundaries   /   Open World Atlas to manage".into();
            return Ok(());
        }
        if matches!(op, Migration | Opportunity | AutoHomes) {
            let w = self.realm.as_mut().ok_or("Load a map first")?;
            let f = &mut w.book.members[w.book.active].frontier;
            if op == Migration {
                f.migration = !f.migration;
            } else if op == AutoHomes {
                f.auto_homes = !f.auto_homes;
            } else {
                f.voluntary = !f.voluntary;
            }
            self.menu.note.clear();
            return Ok(());
        }
        self.menu.frontier_open = false;
        if let HistoryPage(n) = op {
            self.menu.history_offset = n;
            return Ok(());
        }
        if let TrackRealm(k) = op {
            self.enter(Closed);
            self.menu.agreement = None;
            self.watching = Some(k);
            self.follow = None;
            self.ride = None;
            self.region = Default::default();
            self.camera = home();
            self.zoom = 15.;
            self.layer = 0;
            self.flight.goal = height(0);
            self.flight.y = height(0);
            self.track_region();
            self.message = "Realm cart   /   Drag the map to stop following".into();
            self.world = true;
            self.actors = true;
            self.hud = true;
            return Ok(());
        }
        if let Trade(k) = op {
            self.menu.history_offset = 0;
            self.enter(Atlas);
            self.menu.agreement = Some(k);
            return Ok(());
        }
        if let Revise(field, delta) = op {
            self.menu.history_offset = 0;
            let k = self.menu.agreement.ok_or("Select a partner")?;
            self.realm
                .as_mut()
                .ok_or("Load a map")?
                .book
                .adjust(k, field, delta)?;
            return Ok(());
        }
        self.menu.agreement = None;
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
        // Keep the live world installed until its checkpoint succeeds. A visit
        // changes only the active member and its report, so no staging copy is needed.
        if let Visit(index) = op {
            if let Some(w) = self.realm.as_mut() {
                let old = w.book.active;
                if index == old {
                    self.enter(Closed);
                    return Ok(());
                }
                if !w.towns.get(index).is_some_and(Option::is_some) {
                    return Err("Missing member".into());
                }
                let saved = w.book.clone();
                w.visit(index);
                if let Err(e) = w.save(&root, &self.city) {
                    w.book = saved;
                    return Err(e);
                }
                self.finish_switch(old, index);
                return Ok(());
            }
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
                let mut town = w
                    .towns
                    .get_mut(i)
                    .and_then(Option::take)
                    .ok_or("Map missing")?;
                w.detach(i)?;
                town.consolidate_village();
                town.save_verified(&slot_path(&root, dest))?;
                0
            }
            _ => return Ok(()),
        };
        if index >= w.towns.len() {
            return Err("Missing member".into());
        }
        w.visit(index);
        if !matches!(op, Visit(_)) || self.realm.is_some() {
            w.save(&root, &self.city)?;
        }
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
    fn commerce(&self, c: &mut Canvas<Action>, w: &Realm, k: Key) {
        let me = w.book.members[w.book.active].id;
        let buy = me == k.to;
        let l = w.book.line(k);
        let btn = |c: &mut Canvas<Action>, r, label: &str, op| {
            c.button(
                r,
                label,
                RealmOp(op),
                self.menu.focus == Some(c.buttons.len()),
            );
        };
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(
            86.,
            58.,
            2,
            &format!(
                "{}   /   Map {} to Map {}   /   r{}",
                k.goods(),
                k.from,
                k.to,
                l.revision
            ),
            GOLD,
        );
        btn(
            c,
            [776., 56., 180., 40.],
            if buy { "Edit exports" } else { "Edit imports" },
            Trade(Key {
                from: k.to,
                to: k.from,
                ..k
            }),
        );
        btn(
            c,
            [970., 56., 201., 40.],
            &format!("Show {}", k.cargo.next().name()),
            Trade(Key {
                cargo: k.cargo.next(),
                ..k
            }),
        );
        c.text(
            86.,
            121.,
            1,
            &format!(
                "Map {me}   /   Your {}",
                if buy { "order" } else { "offer" }
            ),
            WHITE,
        );
        let labels = if buy {
            ["Request", "Max price", "Budget", "Days apart"]
        } else {
            ["Export cap", "Min price", "Keep home", ""]
        };
        for (i, label) in labels.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
            let y = 171. + i as f32 * 54.;
            c.text(86., y + 7., 1, label, SOFT);
            c.text(302., y + 7., 1, &l.terms(buy)[i].to_string(), WHITE);
            let step = [10, 1, if buy { 50 } else { 10 }, 1][i];
            for (j, delta) in [-step, step].into_iter().enumerate() {
                btn(
                    c,
                    [397. + j as f32 * 88., y, 80., 39.],
                    &format!("{delta:+}"),
                    Revise(i, delta),
                );
            }
        }
        btn(
            c,
            [86., 402., 273., 40.],
            if l.paused[buy as usize] {
                "Resume orders"
            } else {
                "Pause orders"
            },
            Revise(4, 0),
        );
        {
            btn(
                c,
                [329., 108., 232., 40.],
                &format!(
                    "Auto {} / {}",
                    k.goods().to_lowercase(),
                    if l.adaptive[buy as usize] {
                        "On"
                    } else {
                        "Off"
                    }
                ),
                Revise(5, 0),
            );
        }
        btn(
            c,
            [532., 56., 225., 40.],
            if self.city.world.finance.market.is_some() {
                "Markets / On"
            } else {
                "Markets / Off"
            },
            Markets,
        );
        c.text(
            608.,
            121.,
            1,
            if l.negotiated {
                "Delegated / one trip"
            } else {
                "Shared agreement"
            },
            GOLD,
        );
        for (i, msg) in [
            format!(
                "Seller   {} @ {}   /   keep {}",
                l.offer[0], l.offer[1], l.offer[2]
            ),
            format!(
                "Buyer   {} @ up to {}   /   budget {}",
                l.order[0], l.order[1], l.order[2]
            ),
            if l.negotiated {
                "Edits reset both sides for manual trade".to_owned()
            } else {
                match w.next_price(&self.city, &l) {
                    Some(price) => {
                        format!(
                            "Every {} days   /   Spot {} crowns per unit",
                            l.order[3], price
                        )
                    }
                    None => format!("Every {} days   /   Seller price", l.order[3]),
                }
            },
            if l.negotiated {
                "Fresh terms needed for every shipment".to_owned()
            } else {
                match l.check_terms() {
                    Err(why) => format!("Next order: {why}"),
                    Ok(()) => format!("Next review in {} ticks", l.due.saturating_sub(w.book.tick)),
                }
            },
            if l.load.is_none() && l.check_terms().is_err() {
                format!("Map {me} treasury: {} crowns", self.city.world.finance.cash)
            } else {
                l.status.clone()
            },
            l.load.as_ref().map_or("No cargo in transit".into(), |x| {
                format!(
                    "r{}   {} units   /   {} crowns held",
                    x.revision, x.qty, x.cost
                )
            }),
        ]
        .iter()
        .enumerate()
        {
            c.text(608., 173. + i as f32 * 41., 0, msg, WHITE);
        }
        if let Some(x) = &l.load {
            c.text(
                608.,
                417.,
                0,
                &format!(
                    "{}   /   {} travel ticks left",
                    x.leg(),
                    DAY - u64::from(x.elapsed)
                ),
                GOLD,
            );
            if x.road(k, me).is_some() {
                btn(c, [376., 402., 185., 40.], "Follow cart", TrackRealm(k));
            }
        } else {
            c.text(
                608.,
                417.,
                0,
                "Two customs gates use roads. Otherwise, timed.",
                SOFT,
            );
        }
        let start = self.menu.history_offset;
        let n = w.book.events.iter().filter(|e| e.key == k).count();
        c.text(86., 470., 1, &format!("History   /   {} entries", n), GOLD);
        if start > 0 {
            btn(
                c,
                [782., 456., 173., 37.],
                "Newer",
                HistoryPage(start.saturating_sub(3)),
            );
        }
        if n > start + 3 {
            btn(c, [966., 456., 173., 37.], "Older", HistoryPage(start + 3));
        }
        for (i, e) in w
            .book
            .events
            .iter()
            .rev()
            .filter(|e| e.key == k)
            .skip(start)
            .take(3)
            .enumerate()
        {
            c.text(
                86.,
                513. + i as f32 * 30.,
                0,
                &format!("Day {} +{}    {}", 1 + e.tick / DAY, e.tick % DAY, e.detail),
                WHITE,
            );
        }
        c.text(86., 600., 0, &w.inventory_line(&self.city, &l, buy), GOLD);
        c.text(
            86.,
            633.,
            0,
            match (k.cargo,buy){
                (Cargo::Grain,true)=>"Auto grain buys shortfalls, counts incoming carts and keeps 50 crowns.",
                (Cargo::Grain,false)=>"Auto grain protects local meals. Keep home remains the minimum.",
                (Cargo::Tools,true)=>"Auto tools covers farm use until the next delivery, including incoming carts.",
                (Cargo::Tools,false)=>"Auto tools reserves two days of local use and scales output to orders.",
                (Cargo::Coats,_)=>"Coats move from retailers to households through the receiving market.",
                (Cargo::Wares,_)=>"Finished goods move from workshops and shops to the receiving market.",
                _=>"Raw inputs need a matching extractor and a workshop on the market freight network."
            },
            SOFT,
        );
        c.button(
            [964., 609., 200., 43.],
            "World Atlas",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
    pub(super) fn atlas_draw(&self, c: &mut Canvas<Action>) {
        if self.menu.government_open {
            if let Some(w) = self.realm.as_deref() {
                if self.menu.cabinet_open {
                    return self.cabinet_draw(c, w);
                }
                return self.government_draw(c, w);
            }
        }
        if self.menu.crisis_open {
            if let Some(w) = self.realm.as_deref() {
                return self.prosperity_draw(c, w);
            }
        }
        if self.menu.frontier_open {
            if let Some(w) = self.realm.as_deref() {
                return self.frontier_draw(c, w);
            }
        }
        if let (Some(k), Some(r)) = (self.menu.agreement, self.realm.as_deref()) {
            return self.commerce(c, r, k);
        }
        let w = self.registry();
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(88., 61., 3, "Connected Realms", GOLD);
        if let Some(realm) = self.realm.as_deref() {
            let m = &realm.book.members[realm.book.active];
            c.text(424., 68., 1, &format!("Map {} supply", m.id), GOLD);
            for (i, (mode, label)) in [
                (Supply::Manual, "Manual"),
                (Supply::Guard, "Reserves"),
                (Supply::Delegate, "Delegate"),
            ]
            .into_iter()
            .enumerate()
            {
                let text = if m.supply == mode {
                    format!("{label} / On")
                } else {
                    label.to_owned()
                };
                c.button(
                    [625. + i as f32 * 185., 55., 174., 39.],
                    &text,
                    RealmOp(SupplyMode(mode)),
                    self.menu.focus == Some(c.buttons.len()),
                );
            }
            let detail=match m.supply{
                Supply::Manual=>"Manual follows your orders. Choose Reserves to protect stock or Delegate to arrange one-trip deals.",
                Supply::Guard=>"Reserve local supplies before export. Review shortages daily.",
                Supply::Delegate=>"New deals with delegates only. Daily purchase limit 200 crowns.",
            };
            c.text(88., 109., 0, detail, WHITE);
            if m.supply != Supply::Manual {
                c.text(
                    732.,
                    109.,
                    0,
                    if m.bulletin.is_empty() {
                        "Review due at day end"
                    } else {
                        &m.bulletin
                    },
                    GOLD,
                );
            }
        } else {
            c.text(88.,108.,0,"One shared world   /   Linking copies a saved town. Original slots stay independent.",WHITE);
        }
        c.text(88., 154., 1, "World Atlas", GOLD);
        if let Some(w) = w {
            c.text(
                271.,
                157.,
                0,
                &format!(
                    "Day {}   /   checkpoint {}   /   {} loads",
                    1 + w.book.tick / DAY,
                    w.book.generation,
                    w.book.lines.iter().filter(|l| l.load.is_some()).count()
                ),
                WHITE,
            );
        }
        c.text(810., 154., 1, "Link a saved map", GOLD);
        let control = |c: &mut Canvas<Action>, r, label: &str, action| {
            c.button(r, label, action, self.menu.focus == Some(c.buttons.len()));
        };
        if let Some(w) = w {
            for (i, m) in w.book.members.iter().enumerate() {
                let y = 193. + i as f32 * 55.;
                let city = w.town(&self.city, i);
                let active = w.book.members[w.book.active].id;
                let line = w
                    .book
                    .lines
                    .iter()
                    .filter(|l| l.key.includes(active) && l.key.includes(m.id))
                    .max_by_key(|l| (l.load.is_some(), l.revision));
                c.text(
                    88.,
                    y,
                    0,
                    &format!(
                        "Map {} / {} / {} people",
                        m.id,
                        match m.supply {
                            Supply::Manual => format!("Day {}", city.day()),
                            Supply::Guard => "Reserves".into(),
                            Supply::Delegate => "Delegate".into(),
                        },
                        city.total.people
                    ),
                    WHITE,
                );
                let info = if m.id == active || line.is_none() {
                    format!(
                        "{} grain   /   {} tools",
                        Realm::available(city),
                        city.world.economy.spares
                    )
                } else {
                    line.map(|l| {
                        format!(
                            "{} {}>{}  {}",
                            l.key.goods(),
                            l.key.from,
                            l.key.to,
                            l.status
                        )
                    })
                    .unwrap_or_default()
                };
                c.text(
                    88.,
                    y + 21.,
                    0,
                    &info.chars().take(34).collect::<String>(),
                    SOFT,
                );
                let label = if i == w.book.active && self.realm.is_some() {
                    "Resume"
                } else {
                    "Load"
                };
                control(c, [417., y, 102., 37.], label, RealmOp(Visit(i)));
                if self.realm.is_some() && i != w.book.active {
                    control(
                        c,
                        [527., y, 116., 37.],
                        "Trade",
                        RealmOp(Trade(line.map(|l| l.key).unwrap_or(Key {
                            from: m.id,
                            to: w.book.members[w.book.active].id,
                            cargo: Cargo::Grain,
                        }))),
                    );
                }
                if w.towns.len() > 1 {
                    control(c, [652., y, 143., 37.], "Disconnect", RealmOp(Remove(i)));
                }
            }
            if self.realm.is_some() {
                control(
                    c,
                    [750., 610., 200., 42.],
                    "Government",
                    RealmOp(GovernmentPage),
                );
                control(
                    c,
                    [649., 538., 247., 42.],
                    "Living Frontiers",
                    RealmOp(Frontiers),
                );
                control(
                    c,
                    [915., 538., 256., 42.],
                    "Prosperity",
                    RealmOp(Prosperity),
                );
            }
            let report = &w.book.members[w.book.active].report;
            if report.ticks > 0 {
                c.text(88.,513.,0,&format!("While away: {} ticks   /   grew {}   used {}   /   in {}   out {}   /   earned {}   held {}",report.ticks,report.produced,report.consumed,report.incoming,report.outgoing,report.earned,report.spent),SOFT);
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
                let mut parts = slot.summary.split("    ");
                c.text(928., y, 0, parts.next().unwrap_or_default(), WHITE);
                c.text(928., y + 19., 0, parts.next().unwrap_or_default(), SOFT);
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
    let dir = std::env::temp_dir().join(format!("crowns-ui-{}", getrandom::u64().unwrap()));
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
    let k = Key {
        from: 2,
        to: 1,
        cargo: Cargo::Grain,
    };
    g.realm_change(Open)?;
    g.choose_home(RealmOp(Trade(k)));
    g.choose_home(RealmOp(Revise(0, 10)));
    g.choose_home(Back);
    assert!(g.menu.agreement.is_none());
    g.realm_change(Visit(1))?;
    assert_eq!(g.registry().unwrap().book.line(k).order[0], 10);
    g.realm_change(Trade(k))?;
    g.realm_change(Revise(0, 20))?;
    g.realm_change(Visit(0))?;
    assert_eq!(g.registry().unwrap().book.line(k).offer[0], 20);
    g.realm_change(Recover)?;
    assert_eq!(g.registry().unwrap().book.line(k).offer[0], 0);
    g.realm_change(Remove(1))?;
    assert_eq!(g.registry().unwrap().towns.len(), 1);
    for i in 0..3 {
        assert_eq!(original, snapshot(i));
    }
    assert!(slot_path(&dir, 3).exists());
    std::fs::remove_dir_all(dir).unwrap();
    Ok(())
}
