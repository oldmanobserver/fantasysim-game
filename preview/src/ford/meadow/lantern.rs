use super::super::{
    ui::{Canvas, BG, GOLD, SOFT, WHITE},
    valley::block,
};
use super::*;
use Button::Lantern;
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
    utility: UtilityAction,
    pub look: bool,
    pub editing: bool,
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
            utility: UtilityAction::Source,
            look: false,
            editing: false,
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
            return false;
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
        menu.editing = matches!(cmd, Street(_) | Trade(_) | Utility(_));
        menu.look = matches!(cmd, Look | Locate | FindHome | FindMiss);
        menu.query = None;
        match cmd {
            Regional => unreachable!(),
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
                menu.street = a;
                menu.phase = None;
            }
            Trade(a) => menu.trade = a,
            Utility(a) => menu.utility = a,
            Phase(m) => {
                menu.phase = m;
                menu.look = true;
            }
            ReliefOrder(policy) => {
                self.city.world.economy.relief.policy = policy;
                self.message = "Food policy updated for the next meal.".into();
            }
            Paving(sell) => {
                menu.look = true;
                self.message = self.city.paving_order(sell).unwrap_or_else(|e| e);
            }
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
        self.selected = Some(a);
        if self.lantern.editing {
            let result = match self.lantern.tab.unwrap() {
                Tab::Food => {
                    self.selected = Some(self.city.root(a));
                    self.refresh();
                    return;
                }
                Tab::Street => self.city.street_action(a, b, self.lantern.street),
                Tab::Trade => self.city.trade_action(a, self.lantern.trade),
                Tab::Utilities => self.city.utility_action(a, self.lantern.utility),
            };
            match result {
                Err(e) => self.message = e,
                Ok(()) => {
                    self.message = "Updated. Inspect a tile or choose the next tool.".into();
                    self.lantern.editing = false;
                    self.lantern.look = true;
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
        self.act(Lantern(Look));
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
    let city = &g.city;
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
    let mut n = 0;
    let mut tool = |label: &str, cmd, active: bool| {
        if !map {
            c.button(
                [
                    245. + (n % 2) as f32 * 320.,
                    178. + (n / 2) as f32 * 55.,
                    310.,
                    46.,
                ],
                label,
                Lantern(cmd),
                active,
            );
            n += 1;
        }
    };
    let id = g
        .selected
        .or_else(|| city.lantern())
        .unwrap_or(tile(48, 48).unwrap());
    let (title, lines, tips) = match tab {
        Tab::Food => {
            let e = &city.world.economy;
            let r = &e.relief;
            for (label, policy) in [
                ("Local food only", FoodPolicy::Local),
                ("Import up to 24 portions", FoodPolicy::SafetyNet),
                ("Import up to 96 portions", FoodPolicy::Emergency),
            ] {
                tool(label, ReliefOrder(policy), policy == r.policy);
            }
            tool("Next home needing food", FindHome, false);
            tool("Find past missed meals", FindMiss, false);
            let home = city.root(id);
            let mut lines = vec![
                format!("Homes short now   {}", city.short_homes().len()),
                format!("Last meal   {} went without", r.missed),
                format!(
                    "Next meal   {}",
                    clock(
                        (city.minute()
                            + 2 * (MEAL_INTERVAL - city.world.ticks % MEAL_INTERVAL) as u16)
                            % 1440
                    )
                ),
                format!("Last order   {} meals", r.ordered),
                import_warning(city),
                format!("Total imports   {} meals", r.imported),
                format!("Total cost   {} crowns", r.paid),
                if city.world.finance.unlimited {
                    "Unlimited funds".into()
                } else {
                    format!("Treasury   {} crowns", city.world.finance.cash)
                },
                if r.last_shortage.is_empty() {
                    "No past shortages".into()
                } else {
                    format!("Last shortage   {} sites", r.last_shortage.len())
                },
                if let Some(n) = r.last_shortage.get(&id) {
                    format!("Site {id}   {n} missed")
                } else if r.shortage_tick > 0 {
                    format!(
                        "{} minutes ago   Cycle sites",
                        2 * (city.world.ticks - r.shortage_tick)
                    )
                } else {
                    String::new()
                },
            ];
            if city
                .world
                .lots
                .get(&home)
                .is_some_and(|l| l.kind == Homes && l.built())
            {
                lines.push(format!(
                    "Home {}   /   {} of {} meals",
                    home,
                    e.stock[&home],
                    city.family(home).0
                ));
                lines.push(city.food_status(home));
            } else {
                lines.push("Select a home to check supply.".into());
            }
            (
                "Food supply",
                lines,
                [
                    "Orders repeat after each meal.",
                    "Staffed markets import shortages.",
                    "Residents need roads to collect food.",
                    "Choose local only to stop imports.",
                ],
            )
        }
        Tab::Street => {
            for &(a, label) in STREET_ACTIONS.iter() {
                tool(label, Street(a), menu.street == a);
            }
            let m = menu.phase.unwrap_or_else(|| city.minute());
            let s = city.street_status(id, m);
            let mut lines = if s.designated {
                vec![
                    format!("{}   /   {}", clock(m), s.phase),
                    format!(
                        "Width   {} metres     Historic   {}",
                        s.width,
                        if s.locked { "Yes" } else { "No" }
                    ),
                    format!(
                        "Stalls   {} / {}     Sales   {}",
                        s.occupied, s.pitches, s.sales
                    ),
                    format!("Noise   {}     Repair   {} minutes", s.noise, s.repair),
                    format!("Flour delivered   {}   /   Stock   {}", s.flour, s.stock),
                    format!(
                        "Crew   {}     Packing   {}",
                        if s.crew { "On site" } else { "Away" },
                        s.pack
                    ),
                ]
            } else {
                vec![
                    "Drag along an existing surface road.".into(),
                    "Inspect a section to see its schedule.".into(),
                ]
            };
            lines.push(city.paving_report());
            c.button(
                [942., 460., 149., 29.],
                "Sell spare 2",
                Lantern(Paving(true)),
                false,
            );
            c.button(
                [1097., 460., 149., 29.],
                "Cancel works",
                Lantern(Paving(false)),
                false,
            );
            c.text(942., 353., 1, "COMPARE HOURS", GOLD);
            for (i, m) in [None, Some(480), Some(600), Some(1200)]
                .into_iter()
                .enumerate()
            {
                c.button(
                    [
                        942. + (i % 2) as f32 * 155.,
                        382. + (i / 2) as f32 * 40.,
                        149.,
                        34.,
                    ],
                    &m.map_or("Live".into(), clock),
                    Lantern(Phase(m)),
                    menu.phase == m,
                );
            }
            (
                "Street section",
                lines,
                [
                    "08:58   Wagon fault",
                    "09:00   Clear carts for the market",
                    "18:00   Reopen after packing",
                    "20:00   Evening entertainment",
                ],
            )
        }
        Tab::Trade if city.region_independent() => {
            tool("Open regional map", Regional, false);
            (
                "Regional trade",
                vec!["Trade connects towns in this region.".into()],
                ["Open the map to view routes.", "", "", ""],
            )
        }
        Tab::Trade => {
            for &(a, label) in TRADE_ACTIONS.iter() {
                tool(label, Trade(a), menu.trade == a);
            }
            tool("Find cargo", Locate, false);
            tool("Search receipts", Search, false);
            if let Some(query) = &menu.query {
                let hits = city.world.trade.lookup_trade(query);
                let mut lines = vec![
                    format!("Search   {query}_"),
                    format!("{} records    Offset {}", hits.len(), menu.offset),
                ];
                for line in hits.iter().rev().skip(menu.offset).take(5) {
                    let (a, b) =
                        line.split_at(line[..line.len().min(39)].rfind(" / ").unwrap_or(0));
                    lines.push(a.to_string());
                    lines.push(b.trim_start_matches(" / ").to_string());
                }
                (
                    "Receipt history",
                    lines,
                    [
                        "Type a name, entry, gate or treaty.",
                        "Use Up and Down to scroll.",
                        "Newest assessments appear first.",
                        "Enter or Esc returns to the ledger.",
                    ],
                )
            } else {
                (
                    "Customs ledger",
                    city.trade_info(id),
                    [
                        "Set a road gate and a road depot.",
                        "Choose a built shop, then dispatch.",
                        "Buy or sell a forge on Industry.",
                        "Inspect to check title and cargo.",
                    ],
                )
            }
        }
        Tab::Utilities => {
            for &a in UTILITY_TOOLS.iter() {
                tool(a.label(), Utility(a), menu.utility == a);
            }
            (
                "Utility network",
                city.utility_info(id),
                [
                    "Click a road to change its services.",
                    "Lift reserve costs 5 crowns per start.",
                    "Oil sheds lamp load. Widen adds 30.",
                    "Inspect the main after a storm.",
                ],
            )
        }
    };
    if tab == Tab::Food && !map {
        c.text(245., 360., 0, "Import cost per order", GOLD);
        if city.world.finance.unlimited {
            c.text(245., 387., 0, "Unlimited funds", WHITE);
        } else {
            for (i, line) in [
                "2 crowns per portion",
                "24 portions / 48 crowns",
                "96 portions / 192 crowns",
                "Pay for imports used.",
            ]
            .iter()
            .enumerate()
            {
                c.fitted(245., 387. + 26. * i as f32, 420., 0, line, WHITE);
            }
        }
    }
    c.text(942., 100., 2, title, GOLD);
    c.text(
        942.,
        132.,
        0,
        &format!(
            "{}    /    {} , {}",
            if menu.phase.is_some() {
                "PREVIEW"
            } else if g.selected.is_some() {
                "SELECTED"
            } else {
                "OVERVIEW"
            },
            id % SIDE,
            id % PLANE / SIDE
        ),
        SOFT,
    );
    for (i, line) in lines.iter().take(12).enumerate() {
        c.fitted(922., 162. + 24. * i as f32, 328., 0, line, WHITE);
    }
    for (i, line) in tips.iter().enumerate() {
        c.text(942., 491. + 21. * i as f32, 0, line, SOFT);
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
        g.commit(a, a);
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
