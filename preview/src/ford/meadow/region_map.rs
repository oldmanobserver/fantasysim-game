//! Region navigation. Selecting land previews it without creating a town.
use super::super::ui::{Canvas, GOLD, SOFT, WHITE};
use super::*;
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Op {
    Open,
    Close,
    Select(u16),
    Enter,
    Send,
    Extend,
    Sponsor(bool),
    Family,
    Grant,
    Team,
    Recall,
    Aid,
    SellHorse,
    RoadGrant,
    Rename,
}
impl Meadow {
    fn refresh_charter(&mut self, k: u16) {
        self.proposals = if self.city.region_independent()
            && self.city.regional_city(k).is_none()
            && self.city.founding_arrival(k).is_none()
            && (self.city.town_sponsor() || self.city.world.camp.is_some())
        {
            Some((
                k,
                [false, true].map(|light| self.city.preview_charter(k, light, self.charter)),
            ))
        } else {
            None
        };
    }
    pub(super) fn region_map_action(&mut self, op: Op) {
        let Some(size) = self.city.region_size() else {
            return;
        };
        self.hud = true;
        if op != Op::Rename {
            self.menu.town_name_draft = None;
        }
        match op {
            Op::RoadGrant => {
                if let Some(k) = self.regional_selection {
                    self.message = match self.city.fund_road_crew(k) {
                        Ok(()) => "Road crew funded. Resume to see repairs.".into(),
                        Err(e) => e,
                    };
                }
            }
            Op::Aid => {
                if let Some(k) = self.regional_selection {
                    self.message = match self.city.send_camp_aid(k) {
                        Ok(()) => "Relief wagon dispatched".into(),
                        Err(e) => e,
                    };
                    self.regional_selection = None;
                }
            }
            Op::Recall => {
                if let Some(k) = self.regional_selection {
                    self.message = match self.city.recall_expedition(k) {
                        Ok(()) => "Expedition returning with remaining stores".into(),
                        Err(e) => e,
                    };
                }
            }
            Op::Family | Op::Grant | Op::Team => {
                if let Some(k) = self.regional_selection {
                    match op {
                        Op::Family => {
                            let families = self.city.charter_candidates(self.charter);
                            self.charter.family = if let Some(id) = self.charter.family {
                                families
                                    .iter()
                                    .position(|e| e.0 == id)
                                    .and_then(|i| families.get(i + 1))
                                    .map(|v| v.0)
                            } else {
                                families.first().map(|v| v.0)
                            };
                        }
                        Op::Grant => {
                            self.charter.percent = match self.charter.percent {
                                None => Some(0),
                                Some(p) if p < 30 => Some(p + 5),
                                _ => None,
                            }
                        }
                        _ => {
                            self.charter.wagon = match self.charter.wagon {
                                None => Some(false),
                                Some(false) => Some(true),
                                _ => None,
                            }
                        }
                    }
                    self.refresh_charter(k);
                }
            }
            Op::Sponsor(light) => {
                if let Some(k) = self.regional_selection {
                    self.regional_selection = None;
                    self.message = match self.city.send_charter(k, light, self.charter) {
                        Ok(()) => "Expedition sent. Close the region and resume time.".into(),
                        Err(e) => e,
                    };
                }
            }
            Op::SellHorse => {
                if let Some(k) = self.regional_selection {
                    self.message = match self.city.sell_horse(k) {
                        Ok(()) => "Horse sale dispatched".into(),
                        Err(reason) => reason.into(),
                    };
                }
            }
            Op::Rename => {
                let Some(k) = self.regional_selection else {
                    return;
                };
                if !self.city.region_independent() || self.city.regional_city(k).is_none() {
                    return;
                }
                if let Some(name) = self.menu.town_name_draft.as_ref() {
                    if self.city.rename_settlement(k, name) {
                        self.menu.town_name_draft = None;
                    }
                } else {
                    self.menu.town_name_draft = Some(String::new());
                }
            }
            Op::Open => {
                if self.in_district || self.realm.is_some() || self.guided() {
                    return;
                }
                self.finish_observing(true);
                self.pan = false;
                self.orbit = false;
                self.stroke = None;
                self.flight.held = [false; 6];
                self.charter = Default::default();
                self.proposals = None;
                self.regional_selection = Some(self.city.district_number());
            }
            Op::Close => self.regional_selection = None,
            Op::Select(k) if k < size.side().pow(2) => {
                self.regional_selection = Some(k);
                self.survey_credit();
                self.refresh_charter(k);
            }
            Op::Select(_) => {}
            Op::Send => {
                if self.city.region_independent() {
                    return;
                }
                if let Some(k) = self.regional_selection {
                    if let Err(e) = self.city.send_grain(k) {
                        self.message = e.into();
                    }
                }
            }
            Op::Enter | Op::Extend => {
                let Some(k) = self.regional_selection.take() else {
                    return;
                };
                if k == self.city.district_number() {
                    return;
                }
                let result = if op == Op::Extend {
                    self.city.extend_town(k)
                } else {
                    self.city.enter_district(k)
                };
                if let Err(err) = result {
                    self.message = err;
                    return;
                }
                let empty = City::new(self.city.world.seed, self.city.capacity);
                let town = std::mem::replace(&mut self.city, empty);
                self.replace_town(town, false);
                self.paused = true;
                self.tool = Inspect;
                self.message = format!("District {}  /  Click the map button to return", k + 1);
                if self.city.region_independent() {
                    if let Some((other, i, _)) = self
                        .city
                        .border_roads(k)
                        .into_iter()
                        .find(|(_, _, built)| !*built)
                    {
                        self.camera.target = point(i);
                        self.message = format!(
                            "Build a road by the amber post to meet district {}",
                            other + 1
                        );
                    }
                }
                self.refresh();
            }
        }
    }
    pub(super) fn map_event(&mut self, e: &WindowEvent) -> bool {
        if self.regional_selection.is_none() {
            return false;
        }
        match e {
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat =>
            {
                if let Some(draft) = self.menu.town_name_draft.as_mut() {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::Escape) => self.menu.town_name_draft = None,
                        PhysicalKey::Code(KeyCode::Enter) => self.region_map_action(Op::Rename),
                        PhysicalKey::Code(KeyCode::Backspace) => {
                            draft.pop();
                        }
                        _ => {
                            if let Some(text) = event.text.as_deref() {
                                for ch in text
                                    .chars()
                                    .filter(|ch| ch.is_ascii_alphanumeric() || " -'".contains(*ch))
                                {
                                    if draft.len() < 22 {
                                        draft.push(ch);
                                    }
                                }
                            }
                        }
                    }
                    return true;
                }
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Escape) => self.region_map_action(Op::Close),
                    PhysicalKey::Code(KeyCode::Enter) => self.region_map_action(Op::Enter),
                    _ => {}
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                let sc = self.scale();
                self.cursor = (
                    640. + (position.x as f32 - self.size.0 as f32 / 2.) / sc,
                    360. + (position.y as f32 - self.size.1 as f32 / 2.) / sc,
                );
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } if state.is_pressed() => {
                if let Some(Button::RegionMap(op)) = self.button() {
                    self.region_map_action(op);
                }
            }
            _ => {}
        }
        true
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow, k: u16) {
    let city = &g.city;
    let size = city.region_size().unwrap();
    let n = size.side();
    let cell = 580. / f32::from(n);
    let (count, population) = city.region_totals();
    c.rect([-1200., -1000., 3700., 2800.], [0.048, 0.085, 0.106]);
    ribbon::frame(c, [48., 70., 600., 600.]);
    c.text(
        52.,
        22.,
        3,
        &format!("{}   /   Regional map", size.label()),
        GOLD,
    );
    let pos = |i: u16| (58. + f32::from(i % n) * cell, 80. + f32::from(i / n) * cell);
    for i in 0..n * n {
        let (x, z) = pos(i);
        let color = match city.district_terrain(i).unwrap() {
            Landform::Vale => [0.29, 0.46, 0.28],
            Landform::Ridges => [0.46, 0.47, 0.43],
            Landform::Lowlands => [0.22, 0.42, 0.45],
        };
        c.rect([x, z, cell - 0.55, cell - 0.55], color);
        let b = [x, z, cell, cell];
        c.buttons.push((b, Button::RegionMap(Op::Select(i))));
        if let Some(t) = city.regional_city(i) {
            let r = (cell * 0.55).clamp(4., 24.);
            let center = [x + cell * 0.5, z + cell * 0.5];
            c.rect(
                [center[0] - r / 2., center[1] - r / 2., r, r],
                if i == city.district_number() {
                    GOLD
                } else {
                    WHITE
                },
            );
            if cell > 18. {
                c.rect(
                    [
                        center[0] - r * 0.30,
                        center[1] - r * 0.27,
                        r * 0.6,
                        r * 0.55,
                    ],
                    [0.28, 0.14, 0.07],
                );
            }
            if cell > 56. {
                c.center(
                    center[0],
                    z + cell * 0.72,
                    0,
                    &t.total.people.to_string(),
                    WHITE,
                );
            }
        }
    }
    if city.region_independent() {
        let h = cell * 0.5;
        for (from, _, to, _) in city.regional_links() {
            let (x, z) = pos(from);
            let (u, v) = pos(to);
            c.rect([x + h - 1., z + h - 1., u - x + 2., v - z + 2.], GOLD);
        }
        for (from, to) in city.regional_water_links() {
            let (x, z) = pos(from);
            let (_, v) = pos(to);
            c.rect(
                [x + h + 1., z.min(v) + h, 2., (z - v).abs()],
                [0.2, 0.84, 1.],
            );
        }
        for (x, z) in city.regional_markers() {
            c.rect([55. + 580. * x, 77. + 580. * z, 6., 6.], [1., 0.48, 0.18]);
        }
    }
    for w in city.wagons().iter().filter(|_| !city.region_independent()) {
        let (a, b) = pos(w.from);
        let (d, e) = pos(w.to);
        let h = cell / 2.;
        c.rect([a.min(d) + h, b + h, (a - d).abs() + 1., 1.], GOLD);
        c.rect([d + h, b.min(e) + h, 1., (b - e).abs() + 1.], GOLD);
        let dx = (d - a).abs();
        let step = w.progress(city.region_tick()) * (dx + (b - e).abs());
        let x = a + (d - a).signum() * step.min(dx);
        let z = b + (e - b).signum() * (step - dx).max(0.);
        c.rect([x + h - 3., z + h - 3., 6., 6.], WHITE);
    }
    let (x, y) = pos(k);
    for b in [
        [x, y, cell, 2.],
        [x, y, 2., cell],
        [x, y + cell - 2., cell, 2.],
        [x + cell - 2., y, 2., cell],
    ] {
        c.rect(b, GOLD);
    }
    let l = 690.;
    let km = size.metres() as f32 / 1000.;
    c.text(
        l,
        18.,
        2,
        &format!("{km:.1} km across   /   {:.2} sq km", km * km),
        WHITE,
    );
    c.text(
        l,
        58.,
        1,
        &format!("Districts opened  {count}    /    Residents  {population}"),
        GOLD,
    );
    let journeys = city.traffic_lines();
    if city.region_independent() && !journeys.is_empty() {
        let info = city.crew_report(k);
        for (j, line) in journeys
            .iter()
            .take(if info.is_some() { 3 } else { 5 })
            .enumerate()
        {
            c.text(l, 89. + j as f32 * 23., 0, line, WHITE);
        }
        if let Some([driver, team]) = info {
            c.text(l, 160., 0, &driver, GOLD);
            c.text(l, 183., 0, &team, SOFT);
        }
    } else {
        c.text(
            l,
            111.,
            0,
            "Each square spans 640 m. Select a square to inspect.",
            SOFT,
        );
        c.text(
            l,
            144.,
            0,
            "Gold is your location. White marks other settlements.",
            SOFT,
        );
        if city.region_independent() {
            c.text(
                l,
                177.,
                0,
                "Gold roads meet at edges. Blue links show docks.",
                GOLD,
            );
        }
    }
    for (j, (label, tint)) in [
        ("Vale", [0.29, 0.46, 0.28]),
        ("Ridges", [0.46, 0.47, 0.43]),
        ("Lowlands", [0.22, 0.42, 0.45]),
    ]
    .into_iter()
    .enumerate()
    {
        let x = l + j as f32 * 158.;
        c.rect([x, 222., 13., 13.], tint);
        c.text(x + 21., 220., 0, label, WHITE);
    }
    ribbon::frame(c, [678., 244., 546., 295.]);
    let survey = city.survey(k).unwrap();
    let name = city.town_name(k).unwrap_or_else(|| survey.name.clone());
    let draft = g.menu.town_name_draft.as_ref().map(|s| format!("{s}_"));
    c.text(l + 10., 265., 2, draft.as_deref().unwrap_or(&name), GOLD);
    c.text(
        l + 10.,
        307.,
        0,
        &format!(
            "Col {}  Row {}  /  {}  /  {}",
            k % n + 1,
            k / n + 1,
            survey.terrain.label(),
            city.regional_resource(k).unwrap_or("")
        ),
        SOFT,
    );
    let other = city.regional_city(k);
    if let Some(t) = other {
        c.text(
            l + 10.,
            327.,
            0,
            &city.fleet_summary(k).unwrap_or_default(),
            SOFT,
        );
        c.text(
            l + 10.,
            345.,
            1,
            &format!(
                "{} residents   /   {} homes",
                t.settlement_population(),
                t.total.households
            ),
            WHITE,
        );
        c.text(
            l + 10.,
            370.,
            0,
            &format!(
                "Treasury {}   Day {}   Trust {}",
                t.world.finance.cash,
                t.day(),
                city.trade_standing(k)
            ),
            SOFT,
        );
        c.text(
            l + 10.,
            389.,
            0,
            &city.regional_stores(k).unwrap_or_default(),
            SOFT,
        );
    } else if let Some(left) = city.founding_arrival(k) {
        c.text(
            l + 10.,
            345.,
            0,
            &city.expedition_report(k).unwrap_or_default(),
            GOLD,
        );
        c.text(
            l + 10.,
            383.,
            0,
            &format!("{left} min left. Close the map to advance."),
            WHITE,
        );
    } else if city.region_independent() && (city.world.camp.is_some() || city.town_sponsor()) {
        for (light, y) in [(false, 334.), (true, 369.)] {
            let mode = if light { "Light" } else { "Full" };
            match g.proposals.as_ref().filter(|e| e.0 == k).map_or_else(
                || city.preview_charter(k, light, g.charter),
                |e| e.1[usize::from(light)].clone(),
            ) {
                Ok(line) => c.button(
                    [l + 10., y, 495., 33.],
                    &format!("{mode}  {line}"),
                    Button::RegionMap(Op::Sponsor(light)),
                    false,
                ),
                Err(e) => c.text(l + 10., y + 7., 0, &format!("{mode}  {e}"), SOFT),
            }
        }
    } else {
        c.text(l + 10., 345., 1, "Unsettled land", WHITE);
        c.text(
            l + 10.,
            383.,
            0,
            "Open a new district with its own treasury.",
            SOFT,
        );
    }
    if city.region_independent() {
        if let Some((wards, people, _)) = city.settlement_totals(k) {
            let editing = g.menu.town_name_draft.is_some();
            c.button(
                [l + 10., 409., 155., 41.],
                if editing { "Save name" } else { "Rename" },
                Button::RegionMap(Op::Rename),
                false,
            );
            let line = if editing {
                "Type letters or digits. Esc cancels".to_string()
            } else {
                format!("Town  {wards} wards / {people} people")
            };
            if let Some((_, days)) = (!editing).then(|| city.road_grant_offer(k)).flatten() {
                c.button(
                    [l + 173., 409., 325., 41.],
                    &format!("Fund road crew / {} cr", days * 4),
                    Button::RegionMap(Op::RoadGrant),
                    false,
                );
            } else if !editing
                && k != city.district_number()
                && other
                    .and_then(|t| t.world.camp.as_ref())
                    .is_some_and(|camp| !camp.people.is_empty())
            {
                c.button(
                    [l + 173., 409., 325., 41.],
                    "Send 8 relief meals",
                    Button::RegionMap(Op::Aid),
                    false,
                );
            } else if let Some(price) = (!editing).then(|| city.horse_quote(k).ok()).flatten() {
                c.button(
                    [l + 173., 409., 325., 41.],
                    &format!("Sell trained horse +{price}"),
                    Button::RegionMap(Op::SellHorse),
                    false,
                );
            } else {
                c.text(l + 173., 422., 0, &line, GOLD);
            }
        } else if city.founding_arrival(k).is_some() {
            if city.expedition_outbound(k) {
                c.button(
                    [l + 10., 409., 495., 41.],
                    "Recall expedition",
                    Button::RegionMap(Op::Recall),
                    false,
                );
            }
        } else if city.can_extend(k) {
            c.button(
                [l + 10., 409., 495., 41.],
                "Extend current town",
                Button::RegionMap(Op::Extend),
                false,
            );
        } else {
            c.text(l + 10., 422., 0, "Extend only into adjacent land.", GOLD);
        }
    } else if other.is_some() && k != city.district_number() {
        if let Some(w) = city
            .wagons()
            .iter()
            .find(|w| w.from == city.district_number() && w.to == k)
        {
            let remaining = w.due.saturating_sub(city.region_tick()) * 2;
            let note = if remaining == 0 {
                "Waiting for market road".into()
            } else {
                format!("8 grain in transit   /   {remaining} min left")
            };
            c.text(l + 10., 424., 0, &note, GOLD);
        } else {
            match city.quote_grain(k) {
                Ok(w) => c.button(
                    [l + 10., 409., 495., 43.],
                    &format!(
                        "Sell 8 grain    +{}    {} min",
                        w.price,
                        (w.due - w.start) * 2
                    ),
                    Button::RegionMap(Op::Send),
                    false,
                ),
                Err(e) => c.text(l + 10., 424., 0, e, SOFT),
            }
        }
    }
    c.button(
        [l + 10., 463., 495., 49.],
        if city.founding_arrival(k).is_some() {
            "Close map"
        } else if k == city.district_number() {
            "Return to town"
        } else if other.is_some() {
            "Enter district"
        } else {
            "Found settlement"
        },
        Button::RegionMap(if city.founding_arrival(k).is_some() {
            Op::Close
        } else {
            Op::Enter
        }),
        true,
    );
    c.button(
        [l, 567., 241., 46.],
        "Locate capital",
        Button::RegionMap(Op::Select(city.capital_number())),
        false,
    );
    c.button(
        [l + 260., 567., 240., 46.],
        "Close   Esc",
        Button::RegionMap(Op::Close),
        false,
    );
    if g.proposals.as_ref().is_some_and(|e| e.0 == k) {
        {
            let family = match g.charter.family {
                Some(id) if city.town_sponsor() => city.resident_name(id),
                Some(id) => city
                    .expedition_families()
                    .into_iter()
                    .find(|f| f.0 == id)
                    .map_or_else(|| "Unavailable".into(), |f| f.1),
                None if city.town_sponsor() => "Volunteer / Auto".into(),
                None => "Family / Auto".into(),
            };
            c.button(
                [l, 625., 194., 38.],
                &family,
                Button::RegionMap(Op::Family),
                false,
            );
        }
        let funding = g
            .charter
            .percent
            .map_or_else(|| "Grant / Auto".to_string(), |p| format!("Grant {p}%"));
        c.button(
            [l + 200., 625., 148., 38.],
            &funding,
            Button::RegionMap(Op::Grant),
            false,
        );
        c.button(
            [l + 353., 625., 147., 38.],
            match g.charter.wagon {
                None => "Travel / Auto",
                Some(true) => "Wagon",
                Some(false) => "On foot",
            },
            Button::RegionMap(Op::Team),
            false,
        );
        return;
    }
    if city.region_independent() {
        let roads = city.border_roads(k);
        let count = roads.iter().filter(|r| r.2).count();
        c.text(
            l,
            626.,
            0,
            &format!(
                "District {}   /   {count} linked   /   {} to meet",
                k + 1,
                roads.len() - count
            ),
            GOLD,
        );
    }
    c.text(
        l,
        654.,
        0,
        city.last_delivery(k)
            .as_deref()
            .unwrap_or("Time pauses while the regional map is open."),
        SOFT,
    );
}

#[test]
fn region_pointer_opens_distinct_towns() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.open_province(province::Extent::Kingdom);
    let mut g = Meadow::from_city(city);
    g.size = (1280, 720);
    g.act(Button::RegionMap(Op::Open));
    assert_eq!(g.regional_selection, Some(210));
    panel::draw(&mut g);
    g.cursor = (60., 82.);
    g.act(g.button().unwrap());
    assert_eq!(g.regional_selection, Some(0));
    g.region_map_action(Op::Enter);
    assert_eq!(g.city.district_number(), 0);
    assert!(g.paused);
    assert!(g.city.world.lots.is_empty());
    assert_eq!(g.city.region_totals().0, 2);
    g.region_map_action(Op::Open);
    g.region_map_action(Op::Select(210));
    panel::draw(&mut g);
    g.region_map_action(Op::Send);
    assert!(g.city.wagons().is_empty());
    assert!(g.message.contains("market"));
}

#[test]
fn player_can_extend_rename_and_visit() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.found_region(province::Extent::Village);
    let mut g = Meadow::from_city(city);
    g.size = (1280, 720);
    for op in [Op::Open, Op::Select(13), Op::Extend, Op::Open, Op::Rename] {
        g.region_map_action(op);
    }
    g.menu
        .town_name_draft
        .as_mut()
        .unwrap()
        .push_str("Pine Hill");
    g.region_map_action(Op::Rename);
    assert_eq!(g.city.town_name(12).as_deref(), Some("Pine Hill"));
    panel::draw(&mut g);
    g.region_map_action(Op::Select(12));
    g.region_map_action(Op::Enter);
    assert_eq!(g.city.district_number(), 12);
    assert_eq!(g.city.settlement_totals(12).unwrap().0, 2);
}

#[test]
fn sponsor_options_dispatch_and_recall_from_the_region_map() -> Result<(), String> {
    use observer_sim::meadow::settlers::{Camp, Scenario};
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(province::Extent::Village);
    c.world.camp = Some(Camp::new(
        Scenario::Wilderness,
        &mut c,
        tile(38, 48).unwrap(),
        1,
    )?);
    for _ in 0..120 {
        c.step();
    }
    let mut g = Meadow::from_city(c);
    g.size = (1280, 720);
    let k = g.city.district_number() + 1;
    g.region_map_action(Op::Open);
    g.region_map_action(Op::Select(k));
    panel::draw(&mut g);
    g.region_map_action(Op::Family);
    g.region_map_action(Op::Grant);
    g.region_map_action(Op::Team);
    assert!(g.charter.family.is_some());
    assert_eq!(g.charter.percent, Some(0));
    assert_eq!(g.charter.wagon, Some(false));
    g.region_map_action(Op::Sponsor(true));
    assert!(g.city.expedition_outbound(k));
    g.city.step();
    g.region_map_action(Op::Open);
    g.region_map_action(Op::Select(k));
    panel::draw(&mut g);
    g.region_map_action(Op::Recall);
    assert!(!g.city.expedition_outbound(k));
    g.city.step();
    assert_eq!(g.city.region_totals(), (1, 6));
    Ok(())
}
