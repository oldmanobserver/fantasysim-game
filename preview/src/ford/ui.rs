use super::*;
use std::sync::OnceLock;
type Color = [f32; 3];
pub(super) const BG: Color = [0.013, 0.021, 0.032];
pub(super) const PANEL: Color = [0.024, 0.037, 0.049];
pub(super) const GREEN: Color = [0.047, 0.071, 0.094];
pub(super) const GOLD: Color = [0.90, 0.596, 0.197];
pub(super) const WHITE: Color = [0.98, 0.925, 0.74];
pub(super) const SOFT: Color = [0.72, 0.712, 0.621];
pub(super) const RED: Color = [1., 0.301, 0.119];
struct Glyph {
    advance: f32,
    runs: &'static [u8],
}
fn glyph(font: usize, c: u8) -> &'static Glyph {
    static ATLAS: OnceLock<Vec<Glyph>> = OnceLock::new();
    let v = ATLAS.get_or_init(|| {
        let mut data = &include_bytes!("glyphs.bin")[..];
        let mut g = Vec::new();
        while !data.is_empty() {
            let n = u16::from_le_bytes([data[1], data[2]]) as usize;
            g.push(Glyph {
                advance: data[0] as f32,
                runs: &data[3..3 + n],
            });
            data = &data[3 + n..]
        }
        g
    });
    &v[font * 95 + (c.clamp(32, 126) - 32) as usize]
}
pub(super) fn width(f: usize, text: &str) -> f32 {
    text.bytes().map(|c| glyph(f, c).advance).sum()
}
type Box2 = [f32; 4];
pub(super) struct Canvas<A = Action> {
    pub(super) mesh: Vec<[f32; 6]>,
    pub(super) buttons: Vec<(Box2, A)>,
    sx: f32,
    sy: f32,
    z: f32,
    bg: Color,
}
impl<A> Canvas<A> {
    pub(super) fn new(sx: f32, sy: f32) -> Self {
        Self {
            buttons: vec![],
            mesh: vec![],
            sx,
            sy,
            z: 0.08,
            bg: BG,
        }
    }
    pub(super) fn triangle(&mut self, points: [[f32; 2]; 3], c: Color) {
        self.z -= 0.0000003;
        for [a, b] in points {
            self.mesh.push([
                (a - 640.) * self.sx,
                (360. - b) * self.sy,
                self.z,
                -4. - c[0],
                c[1],
                c[2],
            ])
        }
    }
    pub(super) fn rect(&mut self, [x, y, w, h]: Box2, c: Color) {
        self.z -= 0.0000003;
        for (a, b) in [
            (x, y),
            (x + w, y),
            (x, y + h),
            (x + w, y),
            (x, y + h),
            (x + w, y + h),
        ] {
            self.mesh.push([
                (a - 640.) * self.sx,
                (360. - b) * self.sy,
                self.z,
                -4. - c[0],
                c[1],
                c[2],
            ])
        }
    }
    pub(super) fn panel(&mut self, b: Box2, c: Color) {
        self.rect(b, c);
        self.bg = c;
    }
    pub(super) fn text(&mut self, x: f32, y: f32, f: usize, text: &str, c: Color) {
        let mut x = x.round();
        for ch in text.bytes() {
            let g = glyph(f, ch);
            for r in g.runs.as_chunks::<4>().0 {
                let k = r[3] as f32 / 5.;
                self.rect(
                    [x + r[0] as f32, y.round() + r[1] as f32, r[2] as f32, 1.],
                    std::array::from_fn(|i| c[i] * k + self.bg[i] * (1. - k)),
                )
            }
            x += g.advance;
        }
    }
    pub(super) fn fitted(&mut self, x: f32, y: f32, limit: f32, f: usize, text: &str, c: Color) {
        let span = width(f, text);
        let start = self.mesh.len();
        self.text(x, y, f, text, c);
        if span > limit {
            let left = (x.round() - 640.) * self.sx;
            for vertex in &mut self.mesh[start..] {
                vertex[0] = left + (vertex[0] - left) * limit / span;
            }
        }
    }
    pub(super) fn center(&mut self, x: f32, y: f32, f: usize, s: &str, c: Color) {
        self.text(x - width(f, s) * 0.5, y, f, s, c)
    }
    pub(super) fn button(&mut self, b: Box2, title: &str, action: A, selected: bool) {
        self.buttons.push((b, action));
        let [x, y, w, h] = b;
        let bg = self.bg;
        self.rect(b, if selected { GOLD } else { [0.17, 0.135, 0.09] });
        self.panel(
            [x + 1., y + 1., w - 2., h - 2.],
            if selected { GOLD } else { GREEN },
        );
        self.rect(
            [x + 1., y + 1., w - 2., 1.],
            if selected { WHITE } else { [0.12, 0.14, 0.16] },
        );
        let font = if h < 31. || width(2, title) > w - 6. {
            0
        } else {
            2
        };
        let limit = (w - 6.).max(1.);
        self.fitted(
            x + (w - width(font, title).min(limit)) * 0.5,
            y + h * 0.5 - if h < 31. { 8. } else { 10. },
            limit,
            font,
            title,
            if selected { BG } else { WHITE },
        );
        self.bg = bg
    }
}
pub fn draw(g: &mut Game) -> Vec<[f32; 6]> {
    use Action::*;
    let mut c = Canvas::<Action> {
        mesh: vec![],
        buttons: vec![],
        sx: 2. * g.scale() / g.width as f32,
        sy: 2. * g.scale() / g.height as f32,
        z: 0.08,
        bg: BG,
    };
    let t = if g.page == Page::Map {
        g.preview.as_ref().unwrap_or(&g.town)
    } else {
        &g.town
    };
    let f = &t.charter;
    let title = |c: &mut Canvas| {
        c.panel([0., 0., 1280., 66.], BG);
        c.rect([0., 64., 1280., 2.], GOLD);
        c.text(24., 5., 3, "East Ford", WHITE);
        c.text(26., 39., 0, "ALDER BASIN     /     YEAR 812", GOLD);
    };
    match g.page {
        Page::Review => {
            c.panel([38., 44., 428., 630.], BG);
            c.rect([38., 44., 428., 4.], GOLD);
            c.text(68., 78., 0, "FANTASY OBSERVER     /     NEW FRONTIER", GOLD);
            c.text(65., 107., 4, "East Ford", WHITE);
            c.text(68., 166., 1, "Alder Basin    /    Spring, Year 812", SOFT);
            c.rect([68., 209., 368., 1.], GREEN);
            for (i, (a, b)) in [
                ("Founders", "24 people   /   8 families"),
                ("Peoples", "Human and dwarf"),
                ("Camp", "12 household spaces"),
                ("Provisions", "30 days of food"),
                ("Treasury", "1,000 crowns"),
                ("Reserved", "600 for the first works"),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 228. + i as f32 * 31.;
                c.text(68., y, 1, a, SOFT);
                let b = match i {
                    2 => format!("{} household spaces", f.shelters),
                    3 => format!("{} days of food", f.food / 24),
                    4 => format!("{} crowns", f.crowns),
                    5 => format!("{} for the first works", f.hold),
                    _ => b.to_owned(),
                };
                c.text(211., y, 2, &b, WHITE)
            }
            c.text(68., 432., 0, "YOUR FIRST TASK", GOLD);
            c.text(68., 457., 1, "Draw a road from camp to the store.", WHITE);
            c.text(
                68.,
                480.,
                1,
                "Drag zones beside it. Families build homes.",
                WHITE,
            );
            c.button(
                [68., 526., 368., 48.],
                "Found settlement    [Enter]",
                Start,
                true,
            );
            c.button([68., 585., 178., 38.], "Families  [F]", Families, false);
            c.button([256., 585., 180., 38.], "Load  [Insert]", Load, false);
            c.text(
                68.,
                639.,
                0,
                if g.notice.is_empty() {
                    "S   Skip arrival                 F2   Village preview"
                } else {
                    &g.notice
                },
                SOFT,
            );
        }
        Page::Arrival => {
            title(&mut c);
            c.panel([340., 610., 600., 73.], BG);
            c.text(362., 626., 2, "The founding party arrives", WHITE);
            c.rect([362., 659., 335. * g.progress, 4.], GOLD);
            c.button([726., 626., 191., 40.], "Skip   [Space]", Skip, true)
        }
        Page::Families | Page::Ledger => {
            c.panel([266., 63., 748., 588.], BG);
            c.rect([266., 63., 748., 4.], GOLD);
            c.text(300., 93., 0, "EAST FORD     /     SETTLEMENT RECORDS", GOLD);
            if g.page == Page::Families {
                c.text(299., 126., 3, "Founding families", WHITE);
                c.text(822., 134., 0, "FOUNDER IDs", GOLD);
                for (i, family) in f.families.iter().enumerate() {
                    let y = 185. + i as f32 * 45.;
                    c.rect([300., y - 6., 672., 1.], PANEL);
                    if g.return_to == Page::Map {
                        c.button(
                            [296., y, 155., 32.],
                            family,
                            Track(i as u8),
                            t.city.families[i].favorite,
                        )
                    } else {
                        c.text(300., y + 5., 2, family, WHITE);
                    }
                    c.text(
                        857.,
                        y + 7.,
                        0,
                        &format!("{:02} - {:02}", i * 3 + 1, i * 3 + 3),
                        SOFT,
                    );
                    c.text(463., y + 5., 1, if i < 5 { "Human" } else { "Dwarf" }, GOLD);
                    c.text(
                        566.,
                        y + 5.,
                        1,
                        &FIRST[i * 3..i * 3 + 3].join("    /    "),
                        SOFT,
                    );
                }
            } else {
                c.text(299., 125., 3, "Charter and orders", WHITE);
                c.text(
                    300.,
                    177.,
                    1,
                    "Charter rights     Public roads on the meadow and the well gate.",
                    SOFT,
                );
                c.text(
                    300.,
                    205.,
                    1,
                    &format!(
                        "Food   {} person-days      Treasury   {}      Held   {}",
                        t.food,
                        f.crowns + t.city.income - t.city.spent,
                        f.hold + t.city.held()
                    ),
                    WHITE,
                );
                c.text(300.,226.,0,&format!("Works held {}    /    Paid {}    /    Sales {}    /    Timber left {}    /    Stone {}",t.city.held(),t.city.spent,t.city.income,24-t.city.timber_used,t.city.stone),SOFT);
                c.text(300., 251., 0, "MOST RECENT ORDERS", GOLD);
                if t.history.is_empty() && t.pending.is_empty() {
                    c.text(
                        300.,
                        282.,
                        1,
                        "No orders yet. Select a road and click two endpoints.",
                        WHITE,
                    )
                }
                for (i, r) in t.history.iter().chain(&t.pending).rev().take(8).enumerate() {
                    let y = 274. + i as f32 * 33.;
                    c.text(300., y, 1, &format!("#{}     Tick {}", r.id, r.tick), SOFT);
                    c.text(518., y, 2, r.order.label(), WHITE);
                    c.text(
                        822.,
                        y,
                        1,
                        if r.tick > t.tick {
                            "Pending"
                        } else {
                            "Committed"
                        },
                        GOLD,
                    );
                }
            }
            c.button([300., 574., 675., 44.], "Back   [Esc]", Back, true)
        }
        Page::Map => {
            title(&mut c);
            let clock = (480 + t.tick % DAY * 12) % 1440;
            for (i, (l, v)) in [
                (
                    "SPRING",
                    format!(
                        "Day {}   {:02}:{:02}",
                        1 + (t.tick + 40) / DAY,
                        clock / 60,
                        clock % 60
                    ),
                ),
                ("FOUNDERS", "24   /   8 families".into()),
                ("CAMP FOOD", format!("{} days", t.food / 24)),
                ("AVAILABLE", format!("{} crowns", t.available())),
            ]
            .into_iter()
            .enumerate()
            {
                let x = [250., 424., 610., 732.][i];
                c.text(x, 10., 0, l, GOLD);
                c.text(
                    x,
                    32.,
                    2,
                    &v,
                    if i == 2 && t.food < 120 { RED } else { WHITE },
                )
            }
            c.button(
                [881., 13., 114., 39.],
                if g.paused { "Resume" } else { "Pause" },
                Pause,
                g.paused,
            );
            c.button(
                [1002., 13., 68., 39.],
                &format!("{}x", g.speed),
                Speed,
                false,
            );
            c.button([1077., 13., 88., 39.], "Save F5", Save, false);
            c.button([1172., 13., 90., 39.], "Load Ins", Load, false);
            city_panel(&mut c, g);
            c.panel([0., 609., 1280., 111.], BG);
            let mut x = 17.;
            for (action, label, w) in [
                (Dirt, "1   Dirt", 113.),
                (Stone, "2   Cobblestone", 175.),
                (Close, "3   Close / open", 167.),
                (
                    Gate,
                    if t.gate {
                        "G   Shut gate"
                    } else {
                        "G   Open gate"
                    },
                    157.,
                ),
                (Send, "C   Send scout", 160.),
                (Families, "F   Families", 131.),
                (Ledger, "L   Orders", 126.),
                (Reset, "R   Reset view", 155.),
            ] {
                c.button([x, 622., w, 40.], label, action, g.tool == action);
                x += w + 8.;
            }
            let hint = if g.anchor.is_some() {
                if g.path().is_empty() {
                    "Route leaves the charter. Try another endpoint.".into()
                } else {
                    format!(
                        "{} m    /    Click the endpoint to build. Right-click cancels.",
                        g.path().len() * 2
                    )
                }
            } else if !g.notice.is_empty() {
                g.notice.clone()
            } else if g.family.is_some() {
                "Click a name to follow that resident. R returns to the map.".into()
            } else if g.tool == Plan(Kind::Pave) {
                format!(
                    "Drag along dirt to pave. Each tile costs {} crowns.",
                    t.charter.works[3]
                )
            } else if matches!(g.tool, Plan(_)) {
                "Drag beside a road. Private builders start when demand allows.".into()
            } else if g.tool == Erase {
                "Drag to erase unused zones. Existing projects stay in place.".into()
            } else if g.tool == Inspect {
                "Click a building or work site. F opens the family register.".into()
            } else if g.tool == Close {
                "Click a road tile to close or reopen it.".into()
            } else if t.open(CAMP) && t.city.zones.is_empty() {
                "Drag Homes, Farms and Commerce beside the road to grow East Ford.".into()
            } else if t.scout.is_some() {
                if t.path(t.scout.unwrap(), if t.inspected { STORE } else { WELL })
                    .is_none()
                {
                    "Scout waiting. Restore the route or open the gate.".into()
                } else {
                    "Scout inspecting the route from camp to well to store.".into()
                }
            } else if t.visits > 0 && t.connected() {
                "Route verified! Try closing and reopening a road tile.".into()
            } else if t.path(CAMP, STORE).is_none() {
                "Click the gold camp tile, then the gold store tile.".into()
            } else if !t.open(WELL)
                || !t.gate && {
                    let mut o = t.clone();
                    o.gate = true;
                    o.path(CAMP, WELL).is_none()
                }
            {
                "Connect the middle of the road to the gold well tile.".into()
            } else if !t.gate {
                "The wall blocks the well. Open its gate with G.".into()
            } else if !t.connected() {
                "Join all three entrances with a three-way junction.".into()
            } else {
                "Roads connected. Send the scout with C.".into()
            };
            c.text(
                20.,
                681.,
                2,
                &hint.chars().take(76).collect::<String>(),
                WHITE,
            );
            c.text(
                816.,
                683.,
                0,
                &format!(
                    "STORE   {}       WELL   {}       ORDERS   {}",
                    if t.path(CAMP, STORE).is_some() {
                        "LINKED"
                    } else {
                        "CUT OFF"
                    },
                    if t.path(CAMP, WELL).is_some() {
                        "LINKED"
                    } else {
                        "CUT OFF"
                    },
                    t.pending.len()
                ),
                GOLD,
            );
        }
    }
    g.buttons = c.buttons;
    c.mesh
}
fn city_panel(c: &mut Canvas, g: &Game) {
    use Action::*;
    let t = g.preview.as_ref().unwrap_or(&g.town);
    let city = &t.city;
    c.panel([16., 78., 792., 51.], BG);
    c.buttons.push(([16., 78., 792., 51.], Ignore));
    for (i, (k, w, x, color)) in [
        (Kind::Home, 139., 23., [0.055, 0.68, 0.29]),
        (Kind::Farm, 127., 169., GOLD),
        (Kind::Market, 169., 303., [0.07, 0.47, 0.98]),
        (Kind::Pave, 126., 479., SOFT),
    ]
    .into_iter()
    .enumerate()
    {
        let count = if k == Kind::Pave {
            t.charter.works[3]
        } else {
            t.demand(k) as u32
        };
        c.button(
            [x, 85., w, 34.],
            &format!("{}   {}   {}", i + 4, k.zone(), count),
            Plan(k),
            g.tool == Plan(k),
        );
        c.rect([x, 120., w, 3.], color);
    }
    c.button([612., 85., 86., 34.], "E  Erase", Erase, g.tool == Erase);
    c.button(
        [705., 85., 96., 34.],
        "I  Inspect",
        Inspect,
        g.tool == Inspect && g.family.is_none(),
    );
    if matches!(g.tool, Plan(Kind::Home | Kind::Farm | Kind::Market) | Erase) && g.family.is_none()
    {
        c.panel([974., 78., 290., 172.], BG);
        c.buttons.push(([974., 78., 290., 172.], Ignore));
        c.text(992., 93., 0, "LAND DEMAND   /   EAST FORD", GOLD);
        for (j, k) in [Kind::Home, Kind::Farm, Kind::Market]
            .into_iter()
            .enumerate()
        {
            let y = 121. + j as f32 * 29.;
            c.text(992., y, 2, k.zone(), WHITE);
            let n = t.demand(k);
            c.text(
                1130.,
                y,
                1,
                &if n == 0 {
                    "Met".into()
                } else {
                    format!("{n} needed")
                },
                if n == 0 { SOFT } else { GOLD },
            );
        }
        let homes = city.families.iter().filter(|h| h.home.is_some()).count();
        c.text(
            992.,
            218.,
            0,
            &format!("{} / 8 housed     {} building", homes, city.due.len()),
            SOFT,
        );
    }
    let blocked = city.shipment.as_ref().is_some_and(|d| d.blocked);
    let alert = if blocked {
        "Cart stranded  /  restore access"
    } else if city.missed > 0 {
        "Missed meals  /  check roads"
    } else if city
        .sites
        .values()
        .any(|s| s.phase == 2 && matches!(s.kind, Kind::Market | Kind::Farm) && !t.staffed(s))
    {
        "Worker cannot reach shift"
    } else if city.stock == 0 && city.site(Kind::Market).is_some() && city.shipment.is_none() {
        "No supply  /  check farm or store"
    } else {
        ""
    };
    if !alert.is_empty() {
        c.panel([16., 132., 280., 34.], BG);
        c.text(28., 139., 2, alert, RED);
    }
    let x = 992.;
    if let Some(i) = g.family {
        let h = &city.families[i as usize];
        c.panel([974., 78., 290., 258.], BG);
        c.buttons.push(([974., 78., 290., 258.], Ignore));
        c.text(x, 94., 0, "HOUSEHOLD   /   EAST FORD", GOLD);
        c.text(x, 117., 3, &t.charter.families[i as usize], WHITE);
        for j in 0..3 {
            let n = i * 3 + j;
            c.buttons
                .push(([x, 154. + j as f32 * 22., 251., 22.], Member(j)));
            let job = city
                .sites
                .values()
                .find(|s| s.worker == Some(n))
                .map_or("Home", |s| s.kind.name());
            c.text(
                x,
                156. + j as f32 * 22.,
                1,
                &format!("#{:02}    {}    /    {}", n + 1, FIRST[n as usize], job),
                if j == g.member { GOLD } else { SOFT },
            );
        }
        c.text(
            x,
            226.,
            0,
            &format!(
                "{}    /    {} market meals",
                h.home.map_or("Camp".into(), |v| format!("Lot {v}")),
                h.meals
            ),
            GOLD,
        );
        c.button([x, 252., 120., 32.], "Overhead", View(false), false);
        c.button([1120., 252., 124., 32.], "Street", View(true), false);
        c.button(
            [x, 291., 252., 32.],
            if h.favorite {
                "Remove favorite"
            } else {
                "Mark favorite"
            },
            Issue(Order::Favorite(i)),
            h.favorite,
        );
    } else if let Some((id, s)) = g.lot.and_then(|id| city.sites.get(&id).map(|s| (id, s))) {
        c.panel([974., 78., 290., 255.], BG);
        c.buttons.push(([974., 78., 290., 255.], Ignore));
        c.text(
            x,
            94.,
            0,
            &format!(
                "LOT {}    /    {}",
                id,
                ["RESERVED", "FOUNDATIONS", "OPEN"][s.phase as usize]
            ),
            GOLD,
        );
        c.text(x, 118., 3, s.kind.name(), WHITE);
        let label = if let Some(f) = s.family {
            format!("{} family", t.charter.families[f as usize])
        } else if let Some(w) = s.worker {
            format!(
                "{}   /   {}",
                FIRST[w as usize],
                if t.staffed(s) { "On duty" } else { "Blocked" }
            )
        } else if city.zones.contains_key(&id) {
            "Private development".into()
        } else {
            "Public works".into()
        };
        c.text(x, 158., 2, &label, SOFT);
        if s.phase < 2 {
            c.text(
                x,
                183.,
                1,
                &format!(
                    "Held {}    /    Paid {}",
                    s.held,
                    t.charter.works[s.kind as usize] - s.held
                ),
                WHITE,
            );
            let note = if t.path(CAMP, s.door).is_none() {
                "Waiting for road access".into()
            } else if let Some(next) = city.due.get(&id) {
                format!(
                    "{}   /   {} ticks",
                    if city.zones.contains_key(&id) {
                        "Private"
                    } else {
                        "Public"
                    },
                    next.saturating_sub(t.tick)
                )
            } else {
                "Resumes on next tick".into()
            };
            c.text(x, 222., 2, &note, GOLD);
            c.button(
                [x, 267., 106., 39.],
                "Cancel",
                Issue(Order::Cancel(id)),
                false,
            );
            if s.stone && !city.zones.contains_key(&id) {
                c.button(
                    [1106., 267., 138., 39.],
                    "Sell stone +4",
                    Issue(Order::Sell(id)),
                    false,
                )
            }
        } else {
            c.text(
                x,
                193.,
                1,
                &format!(
                    "Farm {}     Market {}     Store {}",
                    city.farm, city.stock, city.supplier
                ),
                WHITE,
            );
            c.text(
                x,
                220.,
                0,
                &format!(
                    "{} deliveries    /    {} imported",
                    city.loads, city.imports
                ),
                GOLD,
            );
            if let Some(i) = s.family {
                c.button([x, 262., 252., 42.], "Find family", Track(i), true)
            } else if let Some(d) = &city.shipment {
                c.text(
                    x,
                    263.,
                    2,
                    &format!(
                        "{} food   /   {}",
                        d.units,
                        if d.blocked {
                            "Waiting"
                        } else if d.loaded {
                            "In transit"
                        } else {
                            "Reserved"
                        }
                    ),
                    if blocked { RED } else { WHITE },
                );
                c.text(x, 292., 0, &format!("Cart at tile {}", d.tile), SOFT);
            } else {
                c.text(
                    x,
                    267.,
                    2,
                    &format!("Next meal in {} ticks", DAY - t.tick % DAY),
                    SOFT,
                );
            }
        }
    } else if let Some((id, &k)) = g.lot.and_then(|id| city.zones.get(&id).map(|k| (id, k))) {
        c.panel([974., 78., 290., 135.], BG);
        c.buttons.push(([974., 78., 290., 135.], Ignore));
        c.text(x, 93., 0, &format!("PARCEL {id}   /   ZONED"), GOLD);
        c.text(x, 117., 3, k.zone(), WHITE);
        c.text(
            x,
            164.,
            1,
            t.reason(id, k).unwrap_or("Waiting for an applicant"),
            SOFT,
        );
    }
}

pub fn landmarks(g: &Game) -> Mesh {
    if g.page != Page::Map || g.family.is_some() {
        return Mesh::default();
    }
    let t = g.preview.as_ref().unwrap_or(&g.town);
    let mut c = Canvas::<Action> {
        mesh: vec![],
        buttons: vec![],
        sx: 2. * g.scale() / g.width as f32,
        sy: 2. * g.scale() / g.height as f32,
        z: 0.095,
        bg: BG,
    };
    for (id, title, dx, dy) in [
        (CAMP, "CAMP", -83., -14.),
        (STORE, "STORE", 85., -14.),
        (
            WELL,
            if t.gate {
                "WELL  /  OPEN"
            } else {
                "WELL  /  SHUT"
            },
            0.,
            -65.,
        ),
    ] {
        let (x, y) = g.project(id);
        let w = width(0, title) + 26.;
        if x + dx - w / 2. < 0. || x + dx + w / 2. > 1280. || y + dy < 70. || y + dy > 584. {
            continue;
        }
        c.panel([x + dx - w / 2., y + dy, w, 26.], BG);
        c.center(
            x + dx,
            y + dy + 5.,
            0,
            title,
            if t.open(id) && (id != WELL || t.gate) {
                SOFT
            } else {
                GOLD
            },
        );
    }
    Mesh(c.mesh)
}
