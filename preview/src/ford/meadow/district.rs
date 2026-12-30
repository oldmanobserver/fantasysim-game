use super::super::ui::{Canvas, BG, GOLD, RED, SOFT, WHITE};
use super::*;
use observer_sim::heights::*;
use Button::District;
use Command::*;
use LandAction::*;
use Layer::*;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Command {
    Switch,
    Select(Id),
    Level(Layer),
    Work(LandAction),
    Track(u8),
    Stairs,
    Lift,
    Bridge,
    Ride,
    Center,
    Population,
}
pub(super) struct Lab {
    pub town: Heights,
    forecast: Travel,
    layer: Layer,
    id: Id,
    pub follow: u8,
    camera: Camera,
    clock: f32,
    speed: u32,
    large: bool,
    other: Option<Heights>,
    naming: Option<String>,
}
fn overlook() -> Camera {
    Camera {
        target: point(STACK),
        yaw: 0.23,
        pitch: 0.88,
        radius: 22.,
    }
}
impl Lab {
    fn new() -> Self {
        Self {
            town: Heights::new(false),
            forecast: Travel::default(),
            layer: Surface,
            id: STACK,
            follow: 0,
            camera: overlook(),
            clock: 0.,
            speed: 1,
            large: false,
            other: None,
            naming: None,
        }
    }
    fn save(&self) -> Result<(), String> {
        let dir = directory();
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let tmp = dir.join("tiers.part");
        fs::write(&tmp, self.town.encode()?)
            .and_then(|_| {
                fs::rename(
                    tmp,
                    dir.join(if self.large {
                        "tiers-large.sav"
                    } else {
                        "tiers.sav"
                    }),
                )
            })
            .map_err(|e| e.to_string())
    }
    fn load(&mut self) -> Result<(), String> {
        use std::io::Read;
        let mut data = vec![];
        fs::File::open(directory().join(if self.large {
            "tiers-large.sav"
        } else {
            "tiers.sav"
        }))
        .and_then(|f| f.take(8_000_001).read_to_end(&mut data))
        .map_err(|_| "No district save")?;
        self.town = Heights::decode(&data)?;
        Ok(())
    }
}
impl Meadow {
    pub(super) fn tree_key(&mut self, key: KeyCode, text: Option<&str>) -> bool {
        let lab = self.district.as_mut().unwrap();
        let Some(name) = &mut lab.naming else {
            return false;
        };
        self.hud = true;
        match key {
            KeyCode::Escape => {
                lab.naming = None;
                self.message.clear();
                return true;
            }
            KeyCode::Enter => {
                if !name.trim().is_empty() {
                    if let Some(tree) = lab.town.land.trees.get_mut(&lab.id) {
                        tree.name = name.trim().into();
                        self.message = format!("Named {}", tree.name);
                    }
                    lab.naming = None;
                    return true;
                }
            }
            KeyCode::Backspace => {
                name.pop();
            }
            _ => {
                for c in text.unwrap_or("").chars() {
                    if (c.is_ascii_alphanumeric() || " -'".contains(c)) && name.len() < 18 {
                        name.push(c);
                    }
                }
            }
        }
        self.message = format!("Tree name   {name}_     Enter to keep    Esc to cancel");
        true
    }
    pub(super) fn district_key(&mut self, b: Button) {
        match b {
            Button::Tool(k) => match k {
                Road => self.district_action(Level(Mine)),
                Stone => self.district_action(Level(Surface)),
                Homes => self.district_action(Level(Upstairs)),
                Commerce => self.district_action(Level(Canopy)),
                _ => self.district_action(Track(0)),
            },
            Button::Reset => self.district_action(Center),
            Button::Save | Button::Load => {
                self.district.as_mut().unwrap().naming = None;
                let lab = self.district.as_mut().unwrap();
                let result = if b == Button::Save {
                    lab.save().map(|_| "District saved")
                } else {
                    lab.load().map(|_| {
                        self.clock = 0.;
                        self.paused = true;
                        lab.follow = 0;
                        "District restored"
                    })
                };
                self.message = match result {
                    Ok(text) => text.into(),
                    Err(e) => e,
                };
                self.refresh();
            }
            _ => {}
        }
    }
    pub(super) fn district_action(&mut self, cmd: Command) {
        self.message.clear();
        self.stroke = None;
        let lab = self.district.get_or_insert_with(|| Box::new(Lab::new()));
        lab.naming = None;
        let tr = &mut lab.town.travel;
        match cmd {
            Switch => {
                self.in_district = !self.in_district;
                std::mem::swap(&mut self.camera, &mut lab.camera);
                std::mem::swap(&mut self.clock, &mut lab.clock);
                std::mem::swap(&mut self.speed, &mut lab.speed);
                self.zoom = self.camera.radius;
                self.paused = true;
                self.refresh();
                return;
            }
            Center => {
                lab.id = STACK;
                lab.follow = 0;
                self.camera = overlook();
                self.zoom = self.camera.radius;
            }
            Select(id) => {
                lab.id = id;
                lab.follow = 0;
            }
            Level(l) => {
                if l == Upstairs && lab.id == STACK {
                    self.camera.target = point(STACK);
                    self.zoom = 8.;
                } else if lab.layer == Upstairs {
                    self.zoom = 22.;
                }
                lab.layer = l;
                lab.follow = 0;
            }
            Track(n) => {
                lab.follow = if n == lab.follow { 0 } else { n };
            }
            Ride => {
                tr.riding = !tr.riding;
                lab.follow = 1;
            }
            Bridge => tr.canopy = !tr.canopy,
            Lift => tr.lift = !tr.lift,
            Stairs => tr.stairs = !tr.stairs,
            Population => {
                lab.large = !lab.large;
                let next = lab.other.take().unwrap_or_else(|| Heights::new(lab.large));
                lab.other = Some(std::mem::replace(&mut lab.town, next));
                lab.follow = 0;
                lab.id = STACK;
                lab.layer = Surface;
                self.clock = 0.;
                self.camera = overlook();
                self.zoom = self.camera.radius;
                if lab.large {
                    self.zoom = 32.;
                    lab.id = tile(48, 56).unwrap();
                    self.camera.target = point(lab.id);
                }
                self.paused = true;
            }
            Work(Name) if lab.layer == Surface && lab.town.land.trees.contains_key(&lab.id) => {
                lab.follow = 0;
                lab.naming = Some(String::new());
                self.paused = true;
                self.message = "Type a tree name, then press Enter. Esc cancels.".into();
            }
            Work(a) => {
                lab.follow = 0;
                self.message = match lab.town.land.apply(lab.id, lab.layer, a) {
                    Ok(()) => format!("{a:?} completed at {}, {}", lab.id % SIDE, lab.id / SIDE),
                    Err(e) => e,
                };
            }
        }
        self.world = true;
        self.hud = true;
        self.tick_district(0.);
    }
    pub(super) fn tick_district(&mut self, dt: f32) {
        let lab = self.district.as_mut().unwrap();
        if !self.paused {
            self.clock += dt * self.speed as f32 * 2.;
            while self.clock >= 1. {
                self.clock -= 1.;
                lab.town.step();
                self.world = true;
                self.hud = true;
            }
        }
        if self.world {
            lab.forecast = lab.town.travel.clone();
            lab.forecast.step(&mut lab.town.land.clone());
        }
        let t = &lab.town.travel;
        let actor = match lab.follow {
            1 => &t.worker,
            2 => &t.cart,
            3 => &t.wagon,
            _ => return,
        };
        lab.layer = actor.layer;
        lab.id = actor.at;
        let next = match lab.follow {
            1 => &lab.forecast.worker,
            2 => &lab.forecast.cart,
            _ => &lab.forecast.wagon,
        };
        self.camera.target = super::heights_view::position(actor, next, lab.id, self.clock);
    }
    pub(super) fn render_district(&mut self, g: &mut Gpu) {
        let lab = self.district.as_ref().unwrap();
        if self.base {
            for i in 0..5 {
                g.layer(i, &Mesh::default());
            }
        }
        let p = self.camera.target;
        let center = tile(
            ((p.x + 124.) / 2.).floor().clamp(0., 123.) as i32,
            ((p.z + 124.) / 2.).floor().clamp(0., 123.) as i32,
        )
        .unwrap();
        g.layer(
            3,
            &super::heights_view::travelers(
                &lab.town.travel,
                &lab.forecast,
                lab.layer,
                center,
                self.clock,
            ),
        );
        if self.base || self.world || self.actors {
            g.board(&super::heights_view::scene(
                &lab.town, lab.layer, lab.id, center,
            ));
            self.world = false;
            self.actors = false;
            self.base = false;
        }
        if self.hud {
            let hud = self.district_panel();
            g.overlay(&hud);
            self.hud = false;
        }
    }
    pub(super) fn district_capture(&mut self, name: &str) {
        self.district = Some(Box::new(Lab::new()));
        self.in_district = true;
        self.paused = true;
        self.clock = 0.;
        self.camera = overlook();
        self.zoom = self.camera.radius;
        self.refresh();
        self.district_action(match name {
            "tier_mine" => Level(Mine),
            "tier_upstairs" => Level(Upstairs),
            "tier_canopy" => Level(Canopy),
            "tier_seam" => Track(3),
            "tier_crowd" => Population,
            _ => Level(Surface),
        });
        if name == "tier_crowd" {
            for _ in 0..15 {
                self.district.as_mut().unwrap().town.step();
            }
            self.camera.radius = self.zoom;
        }
        if name == "tier_upstairs" {
            self.camera.radius = self.zoom;
        }
        if name == "tier_seam" {
            self.paused = false;
            self.tick_district(1.);
            self.paused = true;
        }
    }

    fn district_panel(&mut self) -> Vec<[f32; 6]> {
        let mut c = Canvas::new(
            2. * self.scale() / self.size.0 as f32,
            2. * self.scale() / self.size.1 as f32,
        );
        let lab = self.district.as_ref().unwrap();
        let t = &lab.town.travel;
        let l = &lab.town.land;
        let id = lab.id;
        for area in [
            [0., 0., 1280., 72.],
            [14., 88., 194., 526.],
            [970., 88., 296., 526.],
            [0., 634., 1280., 86.],
        ] {
            c.panel(area, BG);
            c.buttons.push((area, Button::Ignore));
        }
        c.text(21., 8., 3, "Three Neighborhoods", WHITE);
        c.text(
            22.,
            44.,
            0,
            &format!(
                "ALDER VALE     /     {} residents     /     Tick {}",
                l.residents.len(),
                lab.town.ticks
            ),
            GOLD,
        );
        c.button(
            [380., 16., 106., 40.],
            if self.paused { "Resume" } else { "Pause" },
            Button::Play,
            self.paused,
        );
        c.button(
            [493., 16., 56., 40.],
            &format!("{}x", self.speed),
            Button::Speed,
            false,
        );
        c.button(
            [564., 16., 175., 40.],
            if lab.large {
                "Small district"
            } else {
                "1,000 residents"
            },
            District(Population),
            false,
        );
        c.button([754., 16., 115., 40.], "F5   Save", Button::Save, false);
        c.button([876., 16., 115., 40.], "Ins   Load", Button::Load, false);
        c.button(
            [1006., 16., 252., 40.],
            "F4   Return to Free Build",
            District(Switch),
            false,
        );
        c.rect([0., 70., 1280., 2.], GOLD);
        c.text(26., 100., 0, "ISOLATE A LEVEL", GOLD);
        for (i, (layer, name)) in [
            (Canopy, "4    Canopy"),
            (Upstairs, "3    Upstairs"),
            (Surface, "2    Surface"),
            (Mine, "1    Mine"),
        ]
        .into_iter()
        .enumerate()
        {
            c.button(
                [24., 126. + i as f32 * 38., 174., 33.],
                name,
                District(Level(layer)),
                lab.layer == layer,
            );
        }
        c.button(
            [24., 286., 174., 34.],
            "R   Forge address",
            District(Center),
            false,
        );
        c.text(26., 342., 0, "FOLLOW A JOURNEY", GOLD);
        for (i, a) in [&t.worker, &t.cart, &t.wagon].into_iter().enumerate() {
            let key = i as u8 + 1;
            let label = match i {
                0 => "Mira   /   worker",
                1 => "Ore cart   /   lift",
                _ => "Tarin   /   caravan",
            };
            c.button(
                [24., 367. + i as f32 * 51., 174., 31.],
                label,
                District(Track(key)),
                lab.follow == key,
            );
            c.text(
                29.,
                398. + i as f32 * 51.,
                0,
                if a.blocked {
                    "Waiting for access"
                } else {
                    match a.layer {
                        Mine => "Mine",
                        Surface => "Surface",
                        Canopy => "Canopy",
                        Upstairs => "Upstairs",
                    }
                },
                if a.blocked { RED } else { SOFT },
            );
        }
        c.button(
            [24., 538., 174., 35.],
            if t.riding {
                "Dismount Mira"
            } else {
                "Ride with Mira"
            },
            District(Ride),
            t.riding,
        );
        c.text(26., 582., 0, "Pan to stop following", SOFT);
        let x = 984.;
        c.text(
            x,
            101.,
            0,
            &format!(
                "ADDRESS    {} , {}    /    {:?}",
                id % SIDE,
                id / SIDE,
                lab.layer
            ),
            GOLD,
        );
        c.text(x, 125., 1, l.authority(id, lab.layer), WHITE);
        let residents = l
            .residents
            .iter()
            .filter(|r| r.home == id && r.layer == lab.layer)
            .collect::<Vec<_>>();
        let who = if let Some(r) = residents.first() {
            let mixed = residents.iter().any(|m| m.species != r.species);
            let family = if mixed {
                "Human + Dwarf".to_owned()
            } else {
                format!("{:?}", r.species)
            };
            format!(
                "Family {}   /   {}   /   {}",
                r.household,
                residents.len(),
                family
            )
        } else {
            "No resident lease".into()
        };
        c.text(x, 151., 0, &who, SOFT);
        c.text(
            x,
            176.,
            0,
            &format!(
                "Stone {}     /     Wear {}     /     {:?}",
                l.stone,
                l.wear.get(&id).copied().unwrap_or(0),
                l.policy(lab.layer)
            ),
            WHITE,
        );
        if let Some(tree) = l.trees.get(&id) {
            c.text(
                x,
                200.,
                0,
                &format!(
                    "{}   {}",
                    tree.name,
                    if tree.protected {
                        "Protected"
                    } else {
                        "Unprotected"
                    }
                ),
                GOLD,
            );
        }
        c.text(x, 229., 0, "AT THIS ADDRESS", GOLD);
        let mut actions = vec![(Policy, "Change policy"), (Settle, "Lease home")];
        match lab.layer {
            Mine => actions.extend([(Support, "Support"), (Dig, "Excavate")]),
            Canopy => actions.push((Platform, "Build deck")),
            Surface => actions.extend([
                (Name, "Name tree"),
                (Protect, "Protect tree"),
                (Formalize, "Pave path"),
            ]),
            Upstairs => {}
        }
        for (i, (a, label)) in actions.into_iter().enumerate() {
            c.button(
                [
                    x + (i % 2) as f32 * 135.,
                    253. + (i / 2) as f32 * 38.,
                    130.,
                    33.,
                ],
                label,
                District(Work(a)),
                false,
            );
        }
        c.text(x, 381., 0, "TRANSFER LINKS", GOLD);
        for (i, (cmd, label, open)) in [
            (Stairs, "Mine stairs", t.stairs),
            (Lift, "Freight lift", t.lift),
            (Bridge, "Canopy link", t.canopy),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 405. + i as f32 * 39.;
            c.text(x, y + 5., 1, label, WHITE);
            c.button(
                [1130., y, 121., 32.],
                if open { "Open" } else { "Closed" },
                District(cmd),
                !open,
            );
        }
        c.text(
            x,
            532.,
            0,
            &format!(
                "Ore in transit {}    /    Delivered {}",
                t.cargo, t.received
            ),
            SOFT,
        );
        c.text(
            x,
            555.,
            0,
            &format!("Origin {}    /    Crossings {}", t.origin, t.wagon.journeys),
            SOFT,
        );
        c.text(
            x,
            578.,
            0,
            &format!(
                "Admission fees {}    /    Trips {}",
                t.fees, t.worker.journeys
            ),
            SOFT,
        );
        let guide=match lab.follow {
        1 if t.worker.blocked && t.worker.at%SIDE==52=>"Mira needs the canopy link at 52,48. Reopen it to resume this journey.",
        1 if t.worker.blocked=>"Mira is waiting for the stairs. Reopen the passenger route to continue.",
        1=>"Mira travels from the loft to the mine and canopy. Try closing the stairs while the lift runs.",
        2 if t.cart.blocked=>"The lift is closed. The cart keeps its ore until the lift reopens.",
        2=>"Ore travels from the mine via the freight lift to the forge. Watch the delivered total.",
        3=>"Tarin crosses from 123 to 0. The origin shifts while the caravan keeps its single admission.",
        _=>match lab.layer{
 Mine=>"Support 45,48 then excavate 45,47. Protected roots block the cut at 44,47.",
 Surface=>"Select a tile. Try the tree at 52,47 or pave the worn shortcut at 47,48 after Mira walks it.",
 Canopy=>"Extend the deck at 51,47. Close the canopy link and check Mira's route.",
 Upstairs=>"Mira lives above the forge. Follow her to see the mine, surface and canopy transfers."
 }};
        c.text(
            22.,
            650.,
            1,
            if self.message.is_empty() {
                guide
            } else {
                &self.message
            },
            WHITE,
        );
        c.text(22.,685.,0,"Space   Pause / resume      T   Speed      Q / E   Rotate      Right drag   Pan      Middle drag   Tilt      Wheel   Zoom      R   Return to 48,48",GOLD);
        self.buttons = c.buttons;
        c.mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn player() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        Meadow::new(&t)
    }
    #[test]
    fn layer_selection_and_wrapped_follow() {
        let mut g = player();
        let before = g.city.encode().unwrap();
        g.act(District(Switch));
        for (key, level, authority) in [
            (Road, Mine, "Miners guild"),
            (Stone, Surface, "Forge guild"),
            (Homes, Upstairs, "Tenant lease"),
            (Commerce, Canopy, "Canopy wardens"),
        ] {
            g.act(Button::Tool(key));
            let l = g.district.as_ref().unwrap();
            assert_eq!((l.id, l.layer), (STACK, level));
            assert_eq!(l.town.land.authority(l.id, l.layer), authority);
        }
        g.act(District(Track(3)));
        g.act(Button::Play);
        g.tick(1.);
        let lab = g.district.as_ref().unwrap();
        assert_eq!(lab.id, tile(0, 49).unwrap());
        assert_eq!(lab.follow, 3);
        g.act(District(Switch));
        g.tick(9.);
        assert_eq!(g.city.encode().unwrap(), before);
        assert!(g.paused);
        g.act(District(Switch));
        assert_eq!(g.district.as_ref().unwrap().town.ticks, 2);
    }
    #[test]
    fn tree_name_and_separate_populations() {
        let mut g = player();
        g.act(District(Switch));
        let id = tile(52, 47).unwrap();
        g.act(District(Select(id)));
        g.act(District(Work(Name)));
        assert!(g.tree_key(KeyCode::KeyA, Some("Ash Hill")));
        g.tree_key(KeyCode::Enter, None);
        g.act(District(Population));
        assert_eq!(g.district.as_ref().unwrap().town.land.residents.len(), 1000);
        g.act(District(Population));
        let town = &g.district.as_ref().unwrap().town;
        assert_eq!(
            Heights::decode(&town.encode().unwrap()).unwrap().land.trees[&id].name,
            "Ash Hill"
        );
    }
}
