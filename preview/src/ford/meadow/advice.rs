//! Profile-wide first encounters. Only explicit clicks open a panel or move the camera.
use super::*;
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Command {
    Open,
    Back,
    Mode(u8),
    Show(usize),
    Mute(usize),
    Later,
    Reset,
}
use Command::*;

#[derive(Default)]
pub(super) struct Advisor {
    file: Option<PathBuf>,
    mode: u8,
    seen: u32,
    muted: u32,
    error: bool,
    pub(super) open: bool,
    current: Option<usize>,
    wait: f32,
}

// Append only. Indices are saved as individual bits, independent of display order.
const TOPICS: [(&str, &str, &str, &str); 11] = [
    (
        "Missed meals",
        "Hunger",
        "Trace missed meals before importing food at 2 cr each.",
        "Pruefe Ausfaelle vor Importen fuer 2 cr pro Mahlzeit.",
    ),
    (
        "Arrears",
        "Schulden",
        "Check unpaid bills before funding another service.",
        "Pruefe offene Rechnungen vor dem naechsten Bau.",
    ),
    (
        "Local food",
        "Ernte",
        "Farm idle? Check road access and local workers.",
        "Hof unbesetzt? Pruefe Strassen und Arbeitskraefte.",
    ),
    (
        "Markets",
        "Markt",
        "Homes need shops. Check the route from farm to market.",
        "Haushalte brauchen Laeden. Pruefe den Weg zum Markt.",
    ),
    (
        "Dwarven halls",
        "Zwergenhalle",
        "Visit a hall below its plot. Press Home to return.",
        "Besuche eine Halle unter der Erde. Pos1 fuehrt nach oben.",
    ),
    (
        "Treehouses",
        "Baumhaus",
        "Visit the treetops. Hold F to descend to the street.",
        "Besuche die Baumkronen. F senkt die Kamera zur Strasse.",
    ),
    (
        "Civic bonuses",
        "Boni",
        "Compare civic styles and local bonuses before building.",
        "Vergleiche Baustile und lokale Boni vor dem Bau.",
    ),
    (
        "Family journals",
        "Tagebuecher",
        "Follow a resident to see how work shapes family life.",
        "Folge einem Bewohner durch Arbeit und Familienleben.",
    ),
    (
        "Frontier",
        "Grenze",
        "Check ruins and patrols before sending a party.",
        "Pruefe Ruinen und Patrouillen vor einer Expedition.",
    ),
    (
        "Appointments",
        "Aemter",
        "Compare careers before appointing a council advisor.",
        "Pruefe Laufbahnen vor der Ernennung zum Berater.",
    ),
    (
        "Caravans",
        "Karawanen",
        "Follow a trade trip to check goods sold across the border.",
        "Pruefe die Verkaeufe deiner Karawane im Nachbarland.",
    ),
];
fn relevant(city: &City, i: usize) -> bool {
    if city.total.people == 0 {
        return false;
    }
    match i {
        0 => city.world.economy.relief.missed > 0,
        1 => city.world.finance.arrears > 0,
        2 => advice(city) == 1,
        3 => advice(city) == 2,
        4 | 5 => city.organic_focus((i - 3) as Id).is_some(),
        6 => advice(city) == 5,
        7 => city.day() >= 2,
        8 => !city.world.wilds.ruins.is_empty(),
        9 => city.day() >= 30,
        10 => city.world.neighbors.circuit.trips > 0,
        _ => false,
    }
}
fn target(i: usize) -> Button {
    match i {
        0 | 2 | 3 => Button::Lantern(lantern::Command::Page(lantern::Tab::Food)),
        1 => Button::Tray(6),
        4 | 5 => Button::Visit((i - 3) as Id),
        6 => Button::Tray(3),
        7 => Button::Tray(12),
        8 => Button::Breach(breach::Command::Page(breach::Tab::Frontiers)),
        9 => Button::Tray(40),
        10 => Button::Tray(30),
        _ => Button::Ignore,
    }
}
impl Advisor {
    fn save(&mut self) {
        let Some(path) = &self.file else { return };
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let payload = serde_json::to_vec(&(self.mode, self.seen, self.muted)).unwrap();
        self.error = fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| fs::write(&tmp, payload))
            .and_then(|_| fs::rename(tmp, path))
            .is_err();
    }
    fn next(&self, city: &City) -> Option<usize> {
        let count = match self.mode {
            0 => TOPICS.len(),
            1 => 2,
            _ => 0,
        };
        (0..count).find(|&i| (self.seen | self.muted) & (1 << i) == 0 && relevant(city, i))
    }
}
fn eligible(g: &Meadow) -> bool {
    !g.guided()
        && !g.menu_open()
        && !g.in_district
        && !g.access.help
        && !g.access.immersive
        && ribbon::standard(g)
        && g.stroke.is_none()
        && g.ride.is_none()
        && g.tray < 6
        && g.zone.pending.is_none()
        && g.zone.naming.is_none()
        && g.naming.is_none()
        && g.facility.is_none()
}
impl Meadow {
    pub(in crate::ford::meadow) fn load_advice(&mut self, root: &Path) {
        if root.as_os_str().is_empty() {
            return;
        }
        let path = root.join("advice.json");
        let (mode, seen, muted) = path
            .metadata()
            .ok()
            .filter(|m| m.len() <= 128)
            .and_then(|_| fs::read(&path).ok())
            .and_then(|s| serde_json::from_slice::<(u8, u32, u32)>(&s).ok())
            .filter(|v| v.0 <= 2)
            .unwrap_or_default();
        self.access.advisor = Advisor {
            file: Some(path),
            mode,
            seen,
            muted,
            wait: 5.,
            ..Default::default()
        };
    }
    pub(in crate::ford::meadow) fn advisor_tick(&mut self, dt: f32) {
        if self.access.advisor.file.is_none() || !eligible(self) {
            return;
        }
        let a = &mut self.access.advisor;
        a.wait -= dt;
        if let Some(i) = a.current {
            if a.wait <= 0. || !relevant(&self.city, i) {
                a.current = None;
                a.wait = 40.;
                self.hud = true;
            }
        } else if a.wait <= 0. {
            a.wait = 1.;
            if let Some(i) = a.next(&self.city) {
                a.current = Some(i);
                a.seen |= 1 << i;
                a.wait = 16.;
                a.save();
                self.hud = true;
            }
        }
    }
    pub(super) fn advisor_action(&mut self, cmd: Command) {
        self.access.focus = None;
        let a = &mut self.access.advisor;
        a.current = None;
        a.wait = 40.;
        match cmd {
            Open => {
                a.open = true;
                self.access.help = true;
                return;
            }
            Back => {
                a.open = false;
                return;
            }
            Mode(m) if m <= 2 => a.mode = m,
            Reset => {
                a.seen = 0;
                a.wait = 1.;
            }
            Later => return,
            Mute(i) if i < TOPICS.len() => a.muted ^= 1 << i,
            Show(i) if i < TOPICS.len() => {
                if self.lesson.is_some() {
                    return;
                }
                a.open = false;
                self.access.help = false;
                let button = target(i);
                if !matches!(button, Button::Tray(t) if t == self.tray && ribbon::standard(self)) {
                    self.act(button);
                    if i == 0 && !self.city.world.economy.relief.last_shortage.is_empty() {
                        self.act(Button::Lantern(lantern::Command::FindMiss));
                    }
                }
                return;
            }
            _ => return,
        }
        a.save();
    }
}

pub(super) fn review(c: &mut Canvas<Button>, g: &Meadow) {
    let a = &g.access.advisor;
    let de = g.access.german;
    let tr = |en, ger| if de { ger } else { en };
    c.panel([164., 36., 952., 648.], BG);
    c.rect([164., 36., 952., 3.], GOLD);
    c.text(
        192.,
        58.,
        2,
        tr(
            "ADVISOR    /    FIRST ENCOUNTERS",
            "BERATER    /    ERSTE HINWEISE",
        ),
        GOLD,
    );
    for (i, label) in [
        tr("Contextual", "Kontext"),
        tr("Experienced", "Erfahren"),
        tr("Off", "Aus"),
        tr("Guided chapters", "Lernkapitel"),
    ]
    .iter()
    .enumerate()
    {
        c.button(
            [192. + 226. * i as f32, 96., 218., 40.],
            label,
            Access(if i == 3 {
                Lessons
            } else {
                Advice(Mode(i as u8))
            }),
            i as u8 == a.mode,
        );
    }
    c.text(
        192.,
        151.,
        0,
        match a.mode {
            0 => tr(
                "One tip per topic. Select a subject to review it. A star marks past tips.",
                "Ein Tipp pro Thema. Zum Lesen Thema waehlen. Ein Stern zeigt fruehere Hinweise.",
            ),
            1 => tr(
                "Only missed meals and arrears. A star marks past tips.",
                "Nur Hunger und Schulden. Ein Stern zeigt fruehere Hinweise.",
            ),
            _ => tr(
                "Automatic tips off. You can still open topics here.",
                "Automatische Tipps aus. Themen bleiben hier erreichbar.",
            ),
        },
        SOFT,
    );
    for (i, &(en, ger, text, hint)) in TOPICS.iter().enumerate() {
        let y = 178. + i as f32 * 36.;
        let seen = a.seen & (1 << i) != 0;
        let muted = a.muted & (1 << i) != 0;
        c.button(
            [192., y, 195., 34.],
            &format!("{}{}", if seen { "* " } else { "" }, tr(en, ger)),
            if g.guided() {
                Button::Ignore
            } else {
                Access(Advice(Show(i)))
            },
            false,
        );
        c.text(
            400.,
            y + 8.,
            0,
            tr(text, hint),
            if seen { GOLD } else { WHITE },
        );
        c.button(
            [980., y, 108., 34.],
            if muted {
                tr("Muted", "Stumm")
            } else {
                tr("On", "An")
            },
            Access(Advice(Mute(i))),
            muted,
        );
    }
    c.text(
        192.,
        580.,
        0,
        if a.error {
            tr("Could not save preferences.", "Speichern fehlgeschlagen.")
        } else if g.guided() {
            tr(
                "Topic links are available outside guided play.",
                "Links sind ausserhalb der Lektionen aktiv.",
            )
        } else {
            tr(
                "Mute individual topics here. Reset clears stars and lets tips appear again.",
                "Einzelne Themen stummschalten. Reset loescht Sterne und zeigt Tipps erneut.",
            )
        },
        SOFT,
    );
    c.button(
        [192., 616., 430., 43.],
        tr("Reset tip history", "Hinweise zuruecksetzen"),
        Access(Advice(Reset)),
        false,
    );
    c.button(
        [642., 616., 446., 43.],
        tr("Esc   Back to guide", "Esc   Zurueck"),
        Access(Advice(Back)),
        false,
    );
}
pub(super) fn toast(c: &mut Canvas<Button>, g: &Meadow) {
    let Some(i) = g.access.advisor.current.filter(|_| eligible(g)) else {
        return;
    };
    let (en, ger, text, hint) = TOPICS[i];
    let de = g.access.german;
    ribbon::frame(c, [306., 100., 608., 116.]);
    let title = if de { ger } else { en };
    let heading = match i {
        0 => format!("{title}    /    {}", g.city.world.economy.relief.missed),
        1 => format!("{title}    /    {} cr", g.city.world.finance.arrears),
        _ => title.to_string(),
    };
    c.text(322., 111., 2, &heading, GOLD);
    c.text(322., 141., 0, if de { hint } else { text }, WHITE);
    for (j, (name, label, cmd)) in [
        ("Show me", "Ansehen", Show(i)),
        ("Dismiss", "Schliessen", Later),
        ("Advisor", "Berater", Open),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [322. + 194. * j as f32, 171., 187., 34.],
            if de { label } else { name },
            Access(Advice(cmd)),
            false,
        );
    }
}

#[test]
fn profile_and_non_interrupting_tips() {
    let root = std::env::temp_dir().join(format!(
        "vale-advice-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut g = Meadow::from_city(City::new(73, [36, 12, 16, 30, 24]));
    g.load_advice(&root);
    g.city.total.people = 1;
    g.city.world.finance.arrears = 40;
    g.access_action(Advice(Mode(2)));
    g.advisor_tick(60.);
    assert!(g.access.advisor.current.is_none());
    g.access_action(Advice(Mode(1)));
    let before = (g.paused, g.tray, g.city.day());
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, Some(1));
    assert_eq!(before, (g.paused, g.tray, g.city.day()));
    g.access_action(Advice(Later));
    g.load_advice(&root);
    assert_eq!(g.access.advisor.mode, 1);
    assert_eq!(g.access.advisor.seen, 2);
    assert_eq!(g.access.advisor.next(&g.city), None);
    g.access_action(Advice(Reset));
    assert_eq!(g.access.advisor.next(&g.city), Some(1));
    g.access_action(Advice(Mute(1)));
    g.load_advice(&root);
    assert_eq!(g.access.advisor.next(&g.city), None);
    g.access_action(Advice(Open));
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| *b == Access(Advice(Show(1)))));
    g.access_action(Advice(Show(1)));
    assert_eq!(g.tray, 6);
    assert!(!g.access.help);
    fs::remove_file(root.join("advice.json")).unwrap();
    fs::remove_dir(root).unwrap();
}

#[test]
fn localized_tips_fit() {
    for (_, _, en, de) in TOPICS {
        for s in [en, de] {
            assert!(crate::ford::ui::width(0, s) < 575., "{s}");
        }
    }
}
