use super::*;
use std::sync::OnceLock;
type Color = [f32; 3];
const BG: Color = [0.009, 0.035, 0.031];
const PANEL: Color = [0.019, 0.068, 0.058];
const GREEN: Color = [0.038, 0.238, 0.158];
const GOLD: Color = [0.97, 0.615, 0.193];
const WHITE: Color = [0.98, 0.925, 0.74];
const SOFT: Color = [0.53, 0.739, 0.606];
const RED: Color = [1., 0.301, 0.119];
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
fn width(f: usize, text: &str) -> f32 {
    text.bytes().map(|c| glyph(f, c).advance).sum()
}
type Box2 = [f32; 4];
struct Canvas {
    mesh: Vec<[f32; 6]>,
    buttons: Vec<(Box2, Action)>,
    sx: f32,
    sy: f32,
    z: f32,
    bg: Color,
}
impl Canvas {
    fn rect(&mut self, [x, y, w, h]: Box2, c: Color) {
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
    fn panel(&mut self, b: Box2, c: Color) {
        self.rect(b, c);
        self.bg = c;
    }
    fn text(&mut self, x: f32, y: f32, f: usize, text: &str, c: Color) {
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
    fn center(&mut self, x: f32, y: f32, f: usize, s: &str, c: Color) {
        self.text(x - width(f, s) * 0.5, y, f, s, c)
    }
    fn button(&mut self, b: Box2, title: &str, action: Action, selected: bool) {
        self.buttons.push((b, action));
        let [x, y, w, h] = b;
        let bg = self.bg;
        self.panel(b, if selected { GOLD } else { GREEN });
        self.center(
            x + w * 0.5,
            y + h * 0.5 - 10.,
            2,
            title,
            if selected { BG } else { WHITE },
        );
        self.bg = bg
    }
}
pub fn draw(g: &mut Game) -> Vec<[f32; 6]> {
    use Action::*;
    let mut c = Canvas {
        mesh: vec![],
        buttons: vec![],
        sx: 2. * g.scale() / g.width as f32,
        sy: 2. * g.scale() / g.height as f32,
        z: 0.08,
        bg: BG,
    };
    let t = &g.town;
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
            c.text(
                68.,
                457.,
                1,
                "Join the camp to the storehouse and well.",
                WHITE,
            );
            c.text(68., 480., 1, "The well is behind a closed gate.", WHITE);
            c.button(
                [68., 526., 368., 48.],
                "Found settlement    [Enter]",
                Start,
                true,
            );
            c.button([68., 585., 178., 38.], "Families  [F]", Families, false);
            c.button([256., 585., 180., 38.], "Load  [F9]", Load, false);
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
                    c.text(300., y + 5., 2, family, WHITE);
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
                        t.food, f.crowns, f.hold
                    ),
                    WHITE,
                );
                c.text(300., 244., 0, "MOST RECENT ORDERS", GOLD);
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
                ("FOOD", format!("{} days", t.food / 24)),
                ("AVAILABLE", format!("{} crowns", f.crowns - f.hold)),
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
            c.button([1172., 13., 90., 39.], "Load F9", Load, false);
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
                if x + dx - w / 2. < 0. || x + dx + w / 2. > 1280. || y + dy < 70. || y + dy > 584.
                {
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
            } else if g.tool == Close {
                "Click a road tile to close or reopen it.".into()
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
