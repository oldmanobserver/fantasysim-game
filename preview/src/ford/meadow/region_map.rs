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
}
impl Meadow {
    pub(super) fn region_map_action(&mut self, op: Op) {
        let Some(size) = self.city.region_size() else {
            return;
        };
        self.hud = true;
        match op {
            Op::Open => {
                if self.in_district || self.realm.is_some() || self.guided() {
                    return;
                }
                self.finish_observing(true);
                self.pan = false;
                self.orbit = false;
                self.stroke = None;
                self.flight.held = [false; 6];
                self.regional_selection = Some(self.city.district_number());
            }
            Op::Close => self.regional_selection = None,
            Op::Select(k) if k < size.side().pow(2) => self.regional_selection = Some(k),
            Op::Select(_) => {}
            Op::Send => {
                if let Some(k) = self.regional_selection {
                    if let Err(e) = self.city.send_grain(k) {
                        self.message = e.into();
                    }
                }
            }
            Op::Enter => {
                let Some(k) = self.regional_selection.take() else {
                    return;
                };
                if k == self.city.district_number() {
                    return;
                }
                if let Err(err) = self.city.enter_district(k) {
                    self.message = err;
                    return;
                }
                let empty = City::new(self.city.world.seed, self.city.capacity);
                let town = std::mem::replace(&mut self.city, empty);
                self.replace_town(town, false);
                self.paused = true;
                self.tool = Inspect;
                self.message = format!("District {}  /  Click the map button to return", k + 1);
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
    for w in city.wagons() {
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
        90.,
        2,
        &format!("{km:.1} km across   /   {:.2} sq km", km * km),
        WHITE,
    );
    c.text(
        l,
        133.,
        1,
        &format!("Districts opened  {count}    /    Residents  {population}"),
        GOLD,
    );
    c.text(
        l,
        169.,
        0,
        "Each square spans 640 m. Select a square to inspect.",
        SOFT,
    );
    c.text(
        l,
        200.,
        0,
        "Gold is your location. White marks other settlements.",
        SOFT,
    );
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
    c.text(l + 10., 265., 2, &survey.name, GOLD);
    c.text(
        l + 10.,
        307.,
        0,
        &format!(
            "Column {}   Row {}     /     {}",
            k % n + 1,
            k / n + 1,
            survey.terrain.label()
        ),
        SOFT,
    );
    let other = city.regional_city(k);
    if let Some(t) = other {
        c.text(
            l + 10.,
            345.,
            1,
            &format!(
                "{} residents   /   {} homes",
                t.total.people, t.total.households
            ),
            WHITE,
        );
        c.text(
            l + 10.,
            383.,
            0,
            &format!(
                "Treasury {}     Local day {}",
                t.world.finance.cash,
                t.day()
            ),
            SOFT,
        );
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
    if other.is_some() && k != city.district_number() {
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
        if k == city.district_number() {
            "Return to town"
        } else if other.is_some() {
            "Enter district"
        } else {
            "Found settlement"
        },
        Button::RegionMap(Op::Enter),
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
    c.text(
        l,
        641.,
        0,
        "Time pauses while the regional map is open.",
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
