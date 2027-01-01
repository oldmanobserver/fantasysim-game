use super::super::{
    ui::{Canvas, GOLD, SOFT, WHITE},
    valley::block,
};
use super::*;
use Button::Lantern;
#[cfg(test)]
mod checks;
mod food;
mod street;
mod trade;
mod utilities;
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Tab {
    Street,
    Trade,
    Utilities,
    Food,
}
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Command {
    Toggle,
    Regional,
    FreightBook,
    PaveRange(Id, Id),
    Apply,
    Cancel,
    Page(Tab),
    Street(StreetAction),
    Trade(TradeAction),
    Utility(UtilityAction),
    Phase(Option<u16>),
    Look,
    Locate,
    ReliefOrder(FoodPolicy),
    FindHome,
    Paving(bool),
    FindMiss,
    Search,
}
use Command::*;
pub(super) struct Menu {
    pub tab: Option<Tab>,
    pub street: StreetAction,
    pub phase: Option<u16>,
    trade: TradeAction,
    utility_target: Option<(Id, bool)>,
    pub look: bool,
    pub editing: bool,
    pending: Option<Command>,
    focus: Option<Command>,
    query: Option<String>,
    offset: usize,
}
impl Default for Menu {
    fn default() -> Self {
        Self {
            tab: None,
            street: StreetAction::Designate,
            phase: None,
            trade: TradeAction::Gate,
            utility_target: None,
            look: false,
            editing: false,
            pending: None,
            focus: None,
            query: None,
            offset: 0,
        }
    }
}
fn clock(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
impl Meadow {
    pub(super) fn ledger_key(&mut self, key: KeyCode, text: Option<&str>) -> bool {
        let Some(query) = self.lantern.query.as_mut() else {
            let Some(page) = self.lantern.tab else {
                return false;
            };
            if self.guided()
                || self.access.help
                || self.atlas.open
                || self.regional_selection.is_some()
            {
                return false;
            }
            let choices: Vec<_> = self
                .buttons
                .iter()
                .filter_map(|(_, b)| {
                    if let Lantern(cmd) = b {
                        Some(*cmd)
                    } else {
                        None
                    }
                })
                .collect();
            let focused = choices
                .iter()
                .position(|cmd| Some(*cmd) == self.lantern.focus);
            match key {
                KeyCode::Tab if !choices.is_empty() => {
                    let n = choices.len();
                    let i = if self.shift {
                        (focused.unwrap_or(0) + n - 1) % n
                    } else {
                        focused.map_or(0, |i| (i + 1) % n)
                    };
                    self.lantern.focus = Some(choices[i]);
                    self.hud = true;
                }
                KeyCode::Enter => {
                    let Some(i) = focused else { return false };
                    self.act(Lantern(choices[i]));
                }
                KeyCode::Escape if self.lantern.pending.is_some() => self.act(Lantern(Cancel)),
                KeyCode::Escape if self.lantern.look || self.lantern.editing => {
                    self.act(Lantern(Page(page)))
                }
                _ => return false,
            }
            return true;
        };
        self.hud = true;
        use KeyCode::*;
        match key {
            Escape | Enter => self.lantern.query = None,
            ArrowDown => {
                let n = self.city.world.trade.lookup_trade(query).len();
                self.lantern.offset = (self.lantern.offset + 1).min(n.saturating_sub(5));
            }
            ArrowUp => self.lantern.offset = self.lantern.offset.saturating_sub(1),
            Backspace => {
                query.pop();
                self.lantern.offset = 0;
            }
            _ => {
                if let Some(s) = text {
                    for ch in s.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ') {
                        if query.len() < 22 {
                            query.push(ch);
                            self.lantern.offset = 0;
                        }
                    }
                }
            }
        }
        true
    }
    pub fn hour(&self) -> f32 {
        if self.city.lantern().is_some() || self.lantern.tab.is_some() {
            self.lantern.phase.unwrap_or_else(|| self.city.minute()) as f32 / 60.
        } else {
            self.city.minute() as f32 / 60.
        }
    }
    pub(super) fn lantern_command(&mut self, cmd: Command) {
        if cmd == FreightBook && self.city.region_independent() {
            self.lantern = Menu::default();
            for op in [atlas::Op::Toggle, atlas::Op::Region, atlas::Op::Freight] {
                self.atlas_action(op);
            }
            return;
        }
        if cmd == Regional {
            self.lantern = Menu::default();
            self.region_map_action(region_map::Op::Open);
            return;
        }
        if self.city.region_independent() && matches!(cmd, Trade(_) | Locate | Search) {
            self.message = "Open the regional map for trade.".into();
            return;
        }
        self.tool = Inspect;
        self.build = None;
        self.follow = None;
        let menu = &mut self.lantern;
        menu.focus = None;
        let pending = menu.pending.take();
        menu.editing = matches!(cmd, Street(_) | Trade(_));
        menu.look = matches!(cmd, Look | Locate | FindHome | FindMiss);
        menu.query = None;
        match cmd {
            Regional | FreightBook | PaveRange(..) => return,
            Search => {
                menu.look = false;
                menu.query = Some(String::new());
                menu.offset = 0;
            }
            Toggle if menu.tab.is_some() => *menu = Menu::default(),
            Toggle => menu.tab = Some(Tab::Street),
            Page(tab) => {
                menu.tab = Some(tab);
                menu.phase = None;
            }
            Street(a) => {
                use StreetAction::*;
                if matches!(a, Repair | Procession | Emergency | Resume) {
                    menu.editing = false;
                    self.message = self
                        .city
                        .street_action(0, 0, a)
                        .map(|_| "Street schedule updated.".to_owned())
                        .unwrap_or_else(|e| e);
                }
                menu.street = a;
                menu.phase = None;
            }
            Trade(a) => {
                use TradeAction::*;
                menu.trade = a;
                if matches!(a, Dispatch | Border | Treaty | Sell) {
                    menu.editing = false;
                    menu.pending = Some(cmd);
                }
            }
            Utility(a) => {
                menu.utility_target = self
                    .selected
                    .and_then(|id| self.city.utility_enabled(id, a).map(|state| (id, state)));
                if menu.utility_target.is_some() {
                    menu.pending = Some(cmd)
                } else {
                    self.message = "Inspect a suitable road first.".into();
                }
            }
            Phase(m) => {
                menu.phase = m;
            }
            Cancel => {}
            ReliefOrder(policy) => {
                menu.pending = Some(ReliefOrder(policy));
            }
            Apply => match pending {
                Some(PaveRange(a, b)) => {
                    self.message = self
                        .city
                        .street_action(a, b, StreetAction::Pave)
                        .map(|_| "Paving started.".to_owned())
                        .unwrap_or_else(|e| e)
                }
                Some(Paving(sell)) => {
                    self.message = self.city.paving_order(sell).unwrap_or_else(|e| e)
                }
                Some(Trade(a)) => {
                    self.message = self
                        .city
                        .trade_action(self.selected.unwrap_or_default(), a)
                        .map(|_| "Customs updated.".to_owned())
                        .unwrap_or_else(|e| e)
                }
                Some(Utility(a)) => {
                    if let Some((id, before)) =
                        menu.utility_target.take().filter(|&(id, before)| {
                            self.selected == Some(id)
                                && self.city.utility_enabled(id, a) == Some(before)
                        })
                    {
                        self.message = self
                            .city
                            .utility_action(id, a)
                            .map(|()| {
                                if before {
                                    "Service disabled.".into()
                                } else {
                                    "Service enabled.".into()
                                }
                            })
                            .unwrap_or_else(|e| e);
                    } else {
                        self.message = "Road changed. Review the service again.".into();
                    }
                }
                Some(ReliefOrder(policy)) => {
                    self.city.world.economy.relief.policy = policy;
                    // The narrated lesson uses its exit cue to confirm and return to building.
                    if self.lesson.is_some() {
                        *menu = Menu::default();
                    }
                    self.message = "Food policy updated for the next meal.".into();
                }
                _ => {}
            },
            Paving(_) => menu.pending = Some(cmd),
            FindMiss => {
                let r = &self.city.world.economy.relief;
                if let Some((&h, n)) = r
                    .last_shortage
                    .iter()
                    .find(|&(&h, _)| self.selected.is_none_or(|s| h > s))
                    .or_else(|| r.last_shortage.first_key_value())
                {
                    self.layer = floor(h);
                    self.camera.target = point(h);
                    self.selected = Some(h);
                    self.message = format!("Last shortage at site {h}   {n} missed portions");
                } else {
                    self.message = "No missed meals recorded.".into();
                }
            }
            FindHome => {
                let homes = self.city.short_homes();
                if let Some(&h) = homes
                    .iter()
                    .find(|&&h| self.selected.is_none_or(|s| h > s))
                    .or_else(|| homes.first())
                {
                    self.layer = floor(h);
                    self.camera.target = point(h);
                    self.selected = Some(h);
                    self.message = self.city.food_status(h);
                } else {
                    self.message = "Every home has enough for the next meal.".into();
                }
            }
            Look => {}
            Locate => {
                if let Some(id) = self.city.world.trade.porter.or(self.city.world.trade.wagon) {
                    self.layer = floor(id);
                    self.camera.target = point(id);
                    self.selected = Some(id);
                } else {
                    self.message = "No shipment in transit".into();
                }
            }
        }
        self.refresh()
    }
    pub(super) fn lantern_commit(&mut self, a: Id, b: Id) {
        if self.lantern.pending.is_some() {
            return;
        }
        self.selected = Some(a);
        if self.lantern.editing {
            let result = match self.lantern.tab.unwrap() {
                Tab::Food => return,
                Tab::Street if self.lantern.street == StreetAction::Pave => {
                    self.lantern.pending = Some(PaveRange(a, b));
                    self.lantern.editing = false;
                    self.refresh();
                    return;
                }
                Tab::Trade if self.lantern.trade == TradeAction::Buy => {
                    self.lantern.pending = Some(Trade(TradeAction::Buy));
                    self.lantern.editing = false;
                    self.refresh();
                    return;
                }
                Tab::Street => self.city.street_action(a, b, self.lantern.street),
                Tab::Trade => self.city.trade_action(a, self.lantern.trade),
                Tab::Utilities => return,
            };
            match result {
                Err(e) => self.message = e,
                Ok(()) => {
                    self.message = "Updated. Inspect a tile or choose the next tool.".into();
                    self.lantern.editing = false;
                    self.lantern.look = false;
                }
            }
        }
        self.refresh()
    }
    pub(super) fn capture_lantern(&mut self, name: &str) {
        self.city = lantern_town().expect("Lantern Street integration");
        let mut tab = Tab::Street;
        let mut id = tile(48, 48).unwrap();
        match name {
            "lantern_food" => {
                tab = Tab::Food;
                self.city.world.economy.relief.policy = FoodPolicy::SafetyNet;
                while self.city.world.ticks < 96 {
                    self.city.step();
                }
                id = self.city.short_homes().first().copied().unwrap_or(id);
            }
            "lantern_cargo" => {
                for _ in 0..64 {
                    if self.city.world.trade.porter.is_some() {
                        break;
                    }
                    self.city.step();
                }
                let stop = self.city.world.trade.porter.expect("Porter at the depot");
                self.flight = Default::default();
                self.layer = 0;
                self.paused = true;
                self.clock = 0.;
                self.access.immersive = true;
                self.selected = None;
                self.camera = Camera {
                    target: point(stop) + V::Y * 0.364,
                    yaw: -1.33,
                    pitch: 0.193,
                    radius: 2.96,
                };
                self.zoom = self.camera.radius;
                self.refresh();
                return;
            }
            "lantern_trade" => {
                tab = Tab::Trade;
                for _ in 0..8 {
                    self.city.step();
                }
            }
            "lantern_utilities" => {
                tab = Tab::Utilities;
                for _ in 0..12 {
                    self.city.step();
                }
            }
            "lantern_night" => {
                while self.city.minute() != 540 {
                    self.city.step();
                }
                self.city
                    .street_action(id, id, StreetAction::Repair)
                    .unwrap();
                self.city.utility_action(id, UtilityAction::Oil).unwrap();
                while self.city.minute() != 1200 {
                    self.city.step();
                }
            }
            _ => {
                while self.city.minute() != 600 {
                    self.city.step();
                }
            }
        }
        self.flight = Default::default();
        self.layer = 0;
        self.paused = true;
        self.clock = 0.;
        self.camera = home();
        self.camera.target = point(tile(46, 48).unwrap()) + V::X * 0.65;
        self.camera.radius = if tab == Tab::Street { 14. } else { 20. };
        self.camera.pitch = 0.81;
        self.camera.yaw = 0.33;
        self.zoom = self.camera.radius;
        self.selected = Some(id);
        self.act(Lantern(Page(tab)));
    }
}
fn import_warning(city: &City) -> String {
    let cap = i64::from(city.world.economy.relief.policy.cap()) * 2;
    let f = &city.world.finance;
    if cap == 0 {
        return "Local only / no import costs".into();
    }
    if f.unlimited {
        return "No import charge".into();
    }
    if f.cash < 2 {
        return "Too few crowns to import".into();
    }
    if f.cash < cap {
        return "Less than one full order left".into();
    }
    format!("Full orders affordable   {}", f.cash / cap)
}
#[test]
fn import_limits_warn_before_depletion() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.economy.relief.policy = FoodPolicy::Emergency;
    c.world.finance.cash = 192;
    assert_eq!(import_warning(&c), "Full orders affordable   1");
    c.world.finance.cash = 190;
    assert!(import_warning(&c).starts_with("Less"));
    c.world.finance.cash = 1;
    assert!(import_warning(&c).starts_with("Too few"));
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let menu = &g.lantern;
    let Some(tab) = menu.tab else { return };
    let map = menu.look || menu.editing;
    ribbon::belt(c, g);
    ribbon::frame(c, [12., 64., 203., 524.]);
    ribbon::frame(c, [905., 64., 362., 524.]);
    ribbon::frame(c, [226., 64., 668., if map { 96. } else { 524. }]);
    c.text(25., 80., 1, "Lantern Street", GOLD);
    for (i, (label, page)) in [
        ("Street", Tab::Street),
        ("Trade", Tab::Trade),
        ("Utilities", Tab::Utilities),
        ("Food", Tab::Food),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [24., 112. + i as f32 * 44., 179., 40.],
            label,
            Lantern(Page(page)),
            tab == page,
        );
    }
    c.button(
        [24., 460., 179., 43.],
        if map {
            "Back to controls"
        } else {
            "Inspect map"
        },
        Lantern(if map { Page(tab) } else { Look }),
        menu.look,
    );
    c.button([24., 524., 179., 42.], "L   Exit", Lantern(Toggle), false);
    let (heading, hint) = match tab {
        Tab::Street => (
            "Street management",
            "Choose a street tool or inspect a road to see its schedule.",
        ),
        Tab::Trade => ("Trade", "Review shipments and manage trade between towns."),
        Tab::Utilities => (
            "Utility network",
            "Inspect a road to review its services and network.",
        ),
        Tab::Food => (
            "Food supply",
            "Check household needs and set a recurring import limit.",
        ),
    };
    c.text(245., 82., 2, heading, GOLD);
    c.fitted(
        245.,
        130.,
        630.,
        0,
        if menu.editing {
            "Select a target on the map. Back to controls cancels."
        } else if menu.look {
            "Select a site to inspect it. Return to controls to make changes."
        } else {
            hint
        },
        WHITE,
    );
    if menu.look && tab == Tab::Food {
        c.button(
            [488., 77., 183., 38.],
            "Next short home",
            Lantern(FindHome),
            false,
        );
        c.button(
            [678., 77., 199., 38.],
            "Past missed meal",
            Lantern(FindMiss),
            false,
        );
    }
    match tab {
        Tab::Food => food::draw(c, g),
        Tab::Street => street::draw(c, g),
        Tab::Trade => trade::draw(c, g),
        Tab::Utilities => utilities::draw(c, g),
    }
    if let Some([x, y, w, h]) = menu.focus.and_then(|cmd| {
        c.buttons
            .iter()
            .find(|(_, b)| *b == Lantern(cmd))
            .map(|v| v.0)
    }) {
        for r in [
            [x, y, w, 3.],
            [x, y + h - 3., w, 3.],
            [x, y, 3., h],
            [x + w - 3., y, 3., h],
        ] {
            c.rect(r, WHITE);
        }
    }
}
pub(super) fn actors(g: &Meadow, m: &mut Mesh) {
    let t = &g.city.world.trade;
    for (i, id) in [t.gate, t.depot, t.wagon, t.porter].into_iter().enumerate() {
        if let Some(id) = id.filter(|&id| floor(id) == g.layer) {
            let p = point(id);
            if i < 2 {
                let horizontal = adjacent(id).any(|a| {
                    a.abs_diff(id) == 1 && g.city.world.lots.get(&a).is_some_and(|l| l.kind.road())
                });
                let side = if horizontal { V::Z } else { V::X };
                let trim = if i == 0 {
                    [0.714, 0.175, 0.041]
                } else {
                    [0.031, 0.351, 0.352]
                };
                let oak = [0.16, 0.061, 0.028];
                let span = |m: &mut Mesh, h: f32, w: f32, d: f32, c| {
                    let (x, z) = if horizontal { (d, 1.924) } else { (1.924, d) };
                    block(m, p + V::Y * h, x, w, z, c);
                };
                for sign in [-1., 1.] {
                    let base = p + side * 0.864 * sign;
                    block(m, base, 0.14, 1.43, 0.14, oak);
                    block(m, base, 0.227, 0.247, 0.227, [0.37, 0.35, 0.29]);
                    for h in [0.241, 1.03, 1.225] {
                        block(
                            m,
                            base + V::Y * h,
                            0.197,
                            0.053,
                            0.197,
                            [0.88, 0.495, 0.109],
                        );
                    }
                    m.ring(
                        (base + V::Y * 1.557).to_array(),
                        0.087,
                        0.,
                        0.174,
                        7,
                        [0.93, 0.51, 0.06],
                    );
                    let lamp = base - side * sign * 0.179 + V::Y * 0.94;
                    block(m, lamp, 0.125, 0.209, 0.125, [1., 0.52, 0.088]);
                    block(m, lamp + V::Y * 0.207, 0.166, 0.084, 0.166, oak);
                }
                span(m, 1.229, 0.131, 0.168, oak);
                span(m, 1.36, 0.148, 0.212, trim);
                span(m, 1.507, 0.057, 0.227, [0.96, 0.51, 0.089]);
            } else {
                view::exchange(g, m, id, i == 3);
            }
        }
    }
    if g.lantern.tab == Some(Tab::Utilities) {
        for (id, col) in g.city.utility_marks() {
            if floor(id) == g.layer {
                m.ring(
                    (point(id) + V::Y * 0.18).to_array(),
                    0.04,
                    0.65,
                    0.76,
                    12,
                    col,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        Meadow::new(&t)
    }
    #[test]
    fn food_policy_and_location_work_while_paused() {
        let mut g = start();
        g.capture_lantern("lantern_food");
        g.act(Lantern(ReliefOrder(FoodPolicy::Emergency)));
        assert_eq!(g.city.world.economy.relief.policy, FoodPolicy::SafetyNet);
        g.act(Lantern(Cancel));
        g.act(Lantern(Apply));
        assert_eq!(g.city.world.economy.relief.policy, FoodPolicy::SafetyNet);
        g.act(Lantern(ReliefOrder(FoodPolicy::Emergency)));
        let cash = g.city.world.finance.cash;
        g.act(Lantern(Apply));
        assert_eq!(g.city.world.finance.cash, cash);
        g.act(Lantern(FindHome));
        assert_eq!(g.city.world.economy.relief.policy, FoodPolicy::Emergency);
        assert!(g.city.hungry(g.selected.unwrap()));
        assert_eq!(g.city.world.ticks, 96);
    }
    #[test]
    fn revisit_shortage_after_the_meal() {
        let mut g = start();
        g.capture_lantern("lantern_food");
        for _ in 0..MEAL_INTERVAL * 10 {
            g.city.step();
            if g.city.world.economy.relief.missed > 0 {
                break;
            }
        }
        assert!(!g.city.world.finance.unlimited);
        let sites = g.city.world.economy.relief.last_shortage.clone();
        assert!(!sites.is_empty());
        g.selected = None;
        for &h in sites.keys() {
            g.act(Lantern(FindMiss));
            assert_eq!(g.selected, Some(h));
        }
        g.act(Lantern(FindMiss));
        assert_eq!(g.selected, sites.keys().next().copied());
    }
    #[test]
    fn street_is_a_normal_free_build_edit() {
        let mut g = start();
        let a = tile(40, 48).unwrap();
        g.commit(a, a + 8);
        g.act(Lantern(Toggle));
        g.commit(a, a + 4);
        assert!(g.city.lantern().is_none());
        g.act(Lantern(Street(StreetAction::Designate)));
        g.commit(a, a + 4);
        assert_eq!(g.city.lantern(), Some(a));
        g.act(Lantern(Phase(Some(600))));
        assert_eq!(g.hour(), 10.);
        assert!(g.city.cart_open(a));
        g.act(Lantern(Page(Tab::Utilities)));
        g.commit(a, a);
        assert!(g.city.utility_marks().is_empty());
        g.act(Lantern(Utility(UtilityAction::Source)));
        assert!(g.city.utility_marks().is_empty());
        g.act(Lantern(Cancel));
        g.act(Lantern(Apply));
        assert!(g.city.utility_marks().is_empty());
        g.act(Lantern(Utility(UtilityAction::Source)));
        g.act(Lantern(Apply));
        assert!(!g.city.utility_marks().is_empty());
        g.act(Button::Undo);
        assert!(g.city.utility_marks().is_empty());
        g.act(Button::Redo);
        g.act(Lantern(Toggle));
        assert!(!g.in_district && g.lantern.tab.is_none() && g.paused);
        assert_eq!(g.city.world.ticks, 0);
    }
    #[test]
    fn regional_trade_cannot_arm_customs() {
        let mut g = start();
        g.city.found_region(province::Extent::Village);
        g.act(Lantern(Page(Tab::Trade)));
        g.act(Lantern(Trade(TradeAction::Gate)));
        assert!(!g.lantern.editing);
        g.act(Lantern(Regional));
        assert!(g.lantern.tab.is_none());
    }
    #[test]
    fn customs_changes_do_not_need_a_map_click() {
        let mut g = start();
        g.act(Lantern(Page(Tab::Trade)));
        let closed = g.city.world.trade.border_closed();
        g.act(Lantern(Trade(TradeAction::Border)));
        assert!(!g.lantern.editing);
        g.act(Lantern(Cancel));
        assert_eq!(closed, g.city.world.trade.border_closed());
        g.act(Lantern(Trade(TradeAction::Border)));
        g.act(Lantern(Apply));
        assert_ne!(closed, g.city.world.trade.border_closed());
    }
    #[test]
    fn trade_boundaries_survive_view_and_speed() {
        let mut live = start();
        live.city = lantern_town().unwrap();
        live.act(Lantern(Page(Tab::Trade)));
        live.act(Button::Play);
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..80 {
            live.tick(1.);
            let info = live.city.trade_info(0);
            for phase in ["Assessed", "Paid", "Unloaded", "HalfSold"] {
                if info.iter().any(|s| s.ends_with(phase)) && seen.insert(phase) {
                    let mut copy = start();
                    copy.city = City::new(live.city.world.seed, live.city.capacity);
                    copy.city.restore(&live.city.encode().unwrap()).unwrap();
                    copy.city.restore(&copy.city.encode().unwrap()).unwrap();
                    copy.act(Button::Turn(1));
                    copy.act(Button::Level(1));
                    copy.act(Button::Speed);
                    let mut reference = live.city.clone();
                    for _ in 0..5 {
                        copy.tick(1.);
                        for _ in 0..4 {
                            reference.step();
                        }
                    }
                    assert_eq!(copy.city.world, reference.world);
                }
            }
        }
        assert_eq!(seen.len(), 4);
        live.act(Lantern(Search));
        assert!(live.ledger_key(KeyCode::KeyM, Some("Mira")));
        assert_eq!(live.city.world.trade.lookup_trade("Mira").len(), 1);
        assert!(!panel::draw(&mut live).is_empty());
    }
}
