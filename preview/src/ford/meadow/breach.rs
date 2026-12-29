use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use Button::Breach;
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Tab {
    Expedition,
    Defense,
}
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Command {
    Toggle,
    Page(Tab),
    Party(ExpeditionAction),
    Order(DefenseAction),
    Watch,
    Look,
}
use Command::*;
pub(super) struct Menu {
    pub tab: Option<Tab>,
    pub look: bool,
    party: ExpeditionAction,
    defense: DefenseAction,
}
impl Default for Menu {
    fn default() -> Self {
        Self {
            tab: None,
            look: false,
            party: ExpeditionAction::Survey,
            defense: DefenseAction::Rally,
        }
    }
}
impl Menu {
    pub fn hint(&self) -> &'static str {
        match self.tab {
            Some(Tab::Expedition) => "F7 opens the mine. Follow party returns to your explorers.",
            _ => "Start a response with a staffed castle or mark your own roads.",
        }
    }
}
impl Meadow {
    pub(super) fn breach_command(&mut self, cmd: Command) {
        self.follow = None;
        self.build = None;
        self.tool = Inspect;
        let m = &mut self.breach;
        m.look = false;
        match cmd {
            Toggle if m.tab.is_some() => *m = Menu::default(),
            Toggle => m.tab = Some(Tab::Expedition),
            Page(tab) => {
                m.tab = Some(tab);
                m.look = true;
            }
            Look => m.look = true,
            Watch => {
                m.look = true;
                if let Some(i) = self.city.party_at() {
                    self.follow = Some(Focus::Party);
                    self.layer = floor(i);
                    self.camera.target = point(i);
                    self.zoom = 13.;
                } else {
                    self.message = "Sponsor an expedition first".into();
                }
            }
            Party(k) => {
                m.party = k;
                if !matches!(k, ExpeditionAction::Survey | ExpeditionAction::Beneficiary) {
                    m.look = true;
                    if let Err(e) = self.city.expedition_action(self.selected.unwrap_or(0), k) {
                        self.message = e;
                    }
                }
            }
            Order(k) => {
                m.defense = k;
                if !matches!(
                    k,
                    DefenseAction::Rally | DefenseAction::Shelter | DefenseAction::Depot
                ) {
                    m.look = true;
                    if let Err(e) = self.city.defense_action(0, k) {
                        self.message = e;
                    }
                }
            }
        }
        self.refresh()
    }
    pub(super) fn breach_commit(&mut self, a: Id, _b: Id) {
        let m = &mut self.breach;
        self.selected = Some(a);
        if !m.look {
            let r = match m.tab.unwrap() {
                Tab::Expedition => self.city.expedition_action(a, m.party),
                Tab::Defense => self.city.defense_action(a, m.defense),
            };
            if let Err(e) = r {
                self.message = e;
            } else {
                m.look = true;
            }
        }
        self.refresh()
    }
    pub(super) fn capture_breach(&mut self, name: &str) {
        self.paused = true;
        self.clock = 0.;
        self.camera = home();
        self.flight = Default::default();
        self.layer = 0;
        self.follow = None;
        if name == "breach_party" {
            self.city = expedition_fixture();
            self.city.defense_action(0, DefenseAction::Threats).unwrap();
            for _ in 0..6 {
                self.city.step();
            }
            let id = self.city.party_at().unwrap();
            self.layer = 1;
            self.selected = Some(id);
            self.camera.target = point(id) - V::X * 4.4;
            self.camera.radius = 19.;
            self.act(Breach(Page(Tab::Expedition)));
        } else {
            self.city = City::new(46, self.city.capacity);
            let at = |x, z| tile(x, z).unwrap();
            let road = at(48, 50);
            self.act(Button::Tool(Road));
            self.commit(at(28, 50), at(68, 50));
            self.act(Button::Tool(Homes));
            self.commit(at(38, 51), at(56, 52));
            self.act(Button::Tool(Commerce));
            self.commit(at(43, 43), at(51, 49));
            for (x, z, k) in [
                (40, 48, CastleKind::Keep),
                (57, 47, CastleKind::Refuge),
                (48, 46, CastleKind::Citadel),
            ] {
                self.act(Button::Estate(k));
                self.commit(at(x, z), at(x, z));
                assert!(self.city.estate_at(at(x, z)).is_some());
            }
            if name != "breach_plan" {
                for _ in 0..36 {
                    self.city.step();
                }
            }
            self.camera.target = point(at(48, 46)) + V::Y * 1.7 + V::X;
            self.camera.radius = 38.;
            self.camera.pitch = 0.83;
            self.camera.yaw = 0.16;
            self.act(Button::Tool(Inspect));
            self.selected = Some(at(48, 46));
            match name {
                "breach_loft" => {
                    self.act(Button::Level(3));
                    self.camera.radius = 17.;
                    self.camera.pitch = 1.03;
                }
                "breach_defense" => {
                    self.act(Breach(Page(Tab::Defense)));
                    self.act(Breach(Order(DefenseAction::Start)));
                    assert!(self.city.world.defense.active);
                    for _ in 0..4 {
                        self.city.step();
                    }
                    self.camera.target = point(road) + V::Y * 2. + V::X * 4.;
                    self.camera.radius = 69.;
                }
                "breach_castle" => {
                    self.camera.target += V::X * 4.;
                    self.camera.radius = 68.;
                    self.camera.yaw = 0.065;
                }
                _ => {}
            }
        }
        self.zoom = self.camera.radius;
        self.refresh();
    }
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let m = &g.breach;
    let Some(tab) = m.tab else {
        c.button(
            [512., 164., 240., 33.],
            "C   Expeditions & defense",
            Breach(Toggle),
            false,
        );
        if g.city.party_at().is_some() {
            c.button(
                [758., 164., 148., 33.],
                g.city.party_state(),
                Breach(Page(Tab::Expedition)),
                false,
            );
        }
        return;
    };
    c.button([248., 164., 117., 33.], "C   Exit", Breach(Toggle), false);
    for (i, (label, t)) in [("Expedition", Tab::Expedition), ("Defense", Tab::Defense)]
        .into_iter()
        .enumerate()
    {
        c.button(
            [371. + i as f32 * 270., 164., 264., 33.],
            label,
            Breach(Page(t)),
            tab == t,
        );
    }
    for area in [[16., 82., 217., 539.], [926., 82., 338., 539.]] {
        c.panel(area, BG);
        c.buttons.push((area, Button::Ignore));
    }
    c.text(30., 100., 1, "THE BREACH", GOLD);
    let mut y = 132.;
    let mut tool = |label: &str, cmd, sel| {
        c.button([26., y, 197., 32.], label, Breach(cmd), sel);
        y += 36.;
    };
    let id = g.selected.unwrap_or(0);
    let (title, lines, tips) = match tab {
        Tab::Expedition => {
            for &(a, label) in EXPEDITION_ACTIONS {
                let cost;
                let label = if a == ExpeditionAction::Sponsor {
                    cost = format!("Sponsor   {} cr", g.city.sponsorship_cost());
                    &cost
                } else {
                    label
                };
                tool(label, Party(a), !m.look && a == m.party);
            }
            tool("Follow party", Watch, g.follow == Some(Focus::Party));
            tool(
                if g.city.threats_enabled() {
                    "Threats   ON"
                } else {
                    "Threats   OFF"
                },
                Order(DefenseAction::Threats),
                g.city.threats_enabled(),
            );
            (
                "Expedition log",
                g.city.expedition_info(id),
                if m.party == ExpeditionAction::Beneficiary && !m.look {
                    [
                        "Click an enrolled home to name",
                        "a resident as heir. Click again",
                        "to restore Nia. Choose before",
                        "sending the party.",
                    ]
                } else if g.city.breach_at().is_none() {
                    [
                        "Build stairs on F7, then survey.",
                        "Exit with C and dig to the mark.",
                        "Resume time, then sponsor a party.",
                        "Study healing to prepare revival.",
                    ]
                } else {
                    [
                        "20 supplies + 40 first purse.",
                        "Study healing before danger.",
                        "Revive at camp before expiry.",
                        "Purse passes once to the heir.",
                    ]
                },
            )
        }
        Tab::Defense => {
            for &(a, label) in DEFENSE_ACTIONS {
                let label = if a == DefenseAction::Threats {
                    if g.city.threats_enabled() {
                        "Threats   ON"
                    } else {
                        "Threats   OFF"
                    }
                } else {
                    label
                };
                tool(
                    label,
                    Order(a),
                    if a == DefenseAction::Threats {
                        g.city.threats_enabled()
                    } else {
                        !m.look && a == m.defense
                    },
                );
            }
            (
                "Command post",
                g.city.defense_info(),
                [
                    "Staffed castles choose routes.",
                    "Threats off runs a peaceful drill.",
                    "Keep the refuge route open.",
                    "Stand down releases residents.",
                ],
            )
        }
    };
    c.button([26., 570., 197., 36.], "Inspect", Breach(Look), m.look);
    c.text(942., 99., 2, title, GOLD);
    let position = g.selected.map_or("Overview".into(), |i| {
        format!("Tile {}, {}", i % SIDE, i % PLANE / SIDE)
    });
    c.text(
        942.,
        131.,
        0,
        &format!("{}     /     Tick {}", position, g.city.world.ticks),
        SOFT,
    );
    for (i, s) in lines.iter().take(13).enumerate() {
        c.text(942., 162. + 23. * i as f32, 0, s, WHITE);
    }
    for (i, s) in tips.iter().enumerate() {
        c.text(942., 492. + 27. * i as f32, 0, s, SOFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        Meadow::new(&t)
    }
    #[test]
    fn castle_on_player_map() {
        for &(kind, _) in CASTLES {
            let mut g = empty();
            let a = tile(48, 48).unwrap();
            g.act(Button::Tool(Homes));
            g.commit(a - 3 * SIDE - 3, a + 3 * SIDE + 3);
            let paint = g.city.world.clone();
            g.act(Button::Estate(kind));
            g.commit(a, a + SIDE);
            assert_eq!(g.city.estate_at(a), Some(a));
            assert_eq!(g.city.world.castle.estates.len(), 1);
            g.act(Button::Undo);
            assert_eq!(g.city.world, paint);
            g.act(Button::Redo);
            assert_eq!(g.city.estate_at(a), Some(a));
            g.act(Button::Tool(Erase));
            g.commit(a + 1, a + 1);
            assert!(g.city.world.castle.estates.is_empty());
            g.act(Button::Undo);
            assert_eq!(g.city.estate_at(a), Some(a));
            assert!(g.estate.is_none() && g.breach.tab.is_none() && !g.in_district);
        }
    }
    #[test]
    fn observe_a_patrol_without_changing_the_city() {
        let mut g = empty();
        g.capture("breach_castle");
        let root = tile(40, 48).unwrap();
        g.selected = Some(root);
        panel::draw(&mut g);
        let focus = Focus::Patrol(root);
        assert!(g
            .buttons
            .iter()
            .any(|(_, cmd)| *cmd == Button::Follow(focus)));
        let mut off = g.city.clone();
        g.act(Button::Follow(focus));
        g.act(Button::Play);
        for _ in 0..8 {
            g.tick(1.);
            off.step();
        }
        assert!(g.follow == Some(focus));
        assert_eq!(g.city.world, off.world);
        g.act(Button::Tool(Erase));
        g.commit(root, root);
        assert!(g.follow.is_none() && g.city.estate_at(root).is_none());
    }
    #[test]
    fn camera_and_construction_during_a_breach() {
        for threats in [true, false] {
            let mut g = empty();
            g.city = breach_town(threats).unwrap();
            g.act(Breach(Page(Tab::Expedition)));
            g.act(Breach(Watch));
            g.act(Button::Play);
            for _ in 0..6 {
                g.tick(1.);
            }
            assert_eq!(g.city.party_state(), "Encounter");
            assert_eq!(g.layer, 1);
            let mut off = empty();
            off.city = City::new(g.city.world.seed, g.city.capacity);
            off.city.restore(&g.city.encode().unwrap()).unwrap();
            off.act(Button::Level(0));
            off.act(Button::Turn(1));
            off.act(Button::Speed);
            for city in [&mut g, &mut off] {
                city.act(Button::Level(0));
                city.act(Button::Tool(Road));
                city.commit(20, 26);
            }
            g.act(Breach(Page(Tab::Expedition)));
            g.act(Breach(Watch));
            for _ in 0..12 {
                for _ in 0..4 {
                    g.tick(1.);
                }
                off.tick(1.);
                assert_eq!(g.city.world, off.city.world);
            }
            assert!(g.city.world.lots.contains_key(&26));
            assert_eq!(g.city.party_state(), "Home");
        }
    }
}
