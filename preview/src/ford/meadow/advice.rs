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
    Page(usize),
}
use Command::*;

#[derive(Default)]
pub(super) struct Advisor {
    file: Option<PathBuf>,
    mode: u8,
    seen: u32,
    acknowledged: u32,
    resolved: u32,
    page: usize,
    poll: f32,
    active: u32,
    age: [f32; 24],
    retry: [f32; 24],
    cooldown: f32,
    households: u32,
    settled_for: f32,
    muted: u32,
    error: bool,
    pub(super) open: bool,
    current: Option<usize>,
    wait: f32,
    reminded: u32,
}

// Append only. Indices are saved as individual bits, independent of display order.
const TOPICS: [(&str, &str, &str, &str); 24] = [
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
    (
        "Vacant homes",
        "Wohnland",
        "Check frontage and plot depth before adding more homes.",
        "Pruefe Strassenzugang und Tiefe der Wohngrundstuecke.",
    ),
    (
        "Zone rules",
        "Zonenregeln",
        "Check who can build here. Open admits all communities.",
        "Pruefe Baurechte. Offen erlaubt alle Gruppen.",
    ),
    (
        "Missing road",
        "Strassenanschluss",
        "Reconnect the entrance. Dirt costs 2 cr per tile.",
        "Eingang verbinden. Erdwege kosten 2 cr je Feld.",
    ),
    (
        "Jobs and staff",
        "Arbeitsmarkt",
        "Compare job openings with adults seeking work.",
        "Vergleiche freie Stellen und Arbeitssuchende.",
    ),
    (
        "Civic staffing",
        "Personal",
        "Check access and staffing before adding another site.",
        "Pruefe Zugang und Personal vor dem naechsten Bau.",
    ),
    (
        "Bonus potential",
        "Mehr Bonus",
        "Check local conditions and staff mix in Inspect.",
        "Pruefe die Umgebung und das Team in der Ansicht.",
    ),
    (
        "Trade balance",
        "Handelsbilanz",
        "Flax costs exceed coat receipts. Check local demand.",
        "Flachs kostet mehr als Exporte einbringen. Pruefe Bedarf.",
    ),
    (
        "Full inventory",
        "Lager voll",
        "A textile store is full. Check the next buyer and route.",
        "Textillager voll. Pruefe Abnehmer und Lieferweg.",
    ),
    (
        "Housing",
        "Wohnungsnot",
        "Families need space. Zone homes near connected jobs.",
        "Familien brauchen Platz. Plane Wohnungen nahe der Arbeit.",
    ),
    (
        "Succession",
        "Erbfolge",
        "Follow the deed to see how a family passed on a home.",
        "Folge der Urkunde und pruefe den Erbgang der Familie.",
    ),
    (
        "Research",
        "Forschung",
        "Check research and culture for signature buildings.",
        "Pruefe Forschung und Kultur fuer besondere Bauten.",
    ),
    (
        "Living goals",
        "Stadtziele",
        "Five homes unlock a living goal. Check your progress.",
        "Fuenf Haushalte schalten ein Ziel frei. Pruefe den Stand.",
    ),
    (
        "Danger",
        "Gefahr",
        "Check threats and guards before your company retreats.",
        "Pruefe Gefahr und Wachen vor dem Rueckzug.",
    ),
];
const DANGER: usize = 23;
fn location(city: &City, i: usize) -> Option<Id> {
    let w = &city.world;
    match i {
        11..=13 => w.lots.iter().find_map(|(&id, l)| {
            let vacant = city.root(id) == id
                && l.progress == 0
                && matches!(l.kind, Homes | Industry | Commerce | Farms);
            match i {
                11 if vacant && l.kind == Homes && city.door(id).is_some() => Some(id),
                12 if vacant && city.zone_rule(id).mode == 2 => Some(id),
                13 if !l.kind.road() && city.door(id).is_none() && (l.built() || vacant) => {
                    Some(id)
                }
                _ => None,
            }
        }),
        15 => w
            .services
            .sites
            .iter()
            .find_map(|(&id, s)| (s.progress == 6 && s.staff < s.kind.required()).then_some(id)),
        16 => city.bonus_opportunity(),
        18 => city.stockpile_at_limit(),
        20 => w
            .lineage
            .titles
            .iter()
            .find_map(|(&id, v)| (v.len() > 1 && w.lots.contains_key(&id)).then_some(id)),
        _ => None,
    }
}
fn relevant(city: &City, i: usize) -> bool {
    let w = &city.world;
    let t = &city.total;
    match i {
        0 => w.economy.relief.missed > 0,
        1 => w.finance.arrears > 0,
        DANGER => {
            w.defense.active
                || city.threats_enabled()
                    && w.wilds
                        .ruins
                        .iter()
                        .any(|r| r.returned.is_none() && r.pressure >= 5)
        }
        11..=13 | 16 | 18 | 20 => location(city, i).is_some(),
        19 => city.short_on_housing(),
        _ if t.people == 0 => false,
        2 => t.staffed[0] == 0 && w.economy.relief.imported == 0,
        3 => t.staffed[1] == 0,
        4 | 5 => city.organic_focus((i - 3) as Id).is_some(),
        6 => advice(city) == 5,
        7 => city.day() >= 2,
        8 => !w.wilds.ruins.is_empty(),
        9 => city.day() >= 30,
        10 => w.neighbors.circuit.trips > 0,
        14 => {
            (0..3).any(|j| t.open[j] > t.staffed[j])
                || w.economy.residents.iter().any(|(&id, r)| {
                    r.job.is_none()
                        && city.working_age(id)
                        && city.institution_job(id).is_none()
                        && city.castle_job(id).is_none()
                        && !city.is_guard(id)
                })
        }
        15 => (3..5).any(|j| t.open[j] > t.staffed[j]) || location(city, i).is_some(),
        17 => city.textile_trade_deficit() > 0,
        21 => w.services.research > 0,
        22 => t.households >= 5,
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
        8 | DANGER => Button::Breach(breach::Command::Page(breach::Tab::Frontiers)),
        9 => Button::Tray(40),
        10 => Button::Tray(30),
        11..=13 | 16 => Button::Tool(Inspect),
        14 => Button::Tray(19),
        15 => Button::Tray(5),
        17 => Button::Tray(23),
        18 => Button::Tray(22),
        19 => Button::Tray(18),
        20 => Button::History(history::Action::Toggle),
        21 => Button::Tray(7),
        22 => Button::Tray(36),
        _ => Button::Ignore,
    }
}
fn priority(i: usize) -> u8 {
    match i {
        0 | 1 | DANGER => 0,
        2 | 3 | 11..=15 | 17..=19 => 1,
        _ => 2,
    }
}
fn interval(priority: u8, speed: u32) -> f32 {
    match (priority, speed) {
        (0, 12..) => 3.,
        (0, 4..) => 4.,
        (0, _) => 5.,
        (1, 12..) => 30.,
        (1, 4..) => 36.,
        (1, _) => 45.,
        (_, 12..) => 60.,
        (_, 4..) => 75.,
        _ => 90.,
    }
}
impl Advisor {
    fn save(&mut self) {
        let Some(path) = &self.file else { return };
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let payload = serde_json::to_vec(&(
            self.mode,
            self.seen,
            self.muted,
            self.acknowledged,
            self.resolved,
        ))
        .unwrap();
        self.error = fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| fs::write(&tmp, payload))
            .and_then(|_| fs::rename(tmp, path))
            .is_err();
    }
    fn candidate(&self, speed: u32) -> Option<usize> {
        (0..TOPICS.len())
            .filter(|&i| {
                let p = priority(i);
                let bit = 1 << i;
                let interval = interval(p, speed);
                self.active & bit != 0
                    && self.mode < 2
                    && (self.mode == 0 || p == 0)
                    && self.retry[i] <= 0.
                    && (!matches!(i, 11 | 12) || self.settled_for >= 20.)
                    && (self.muted | self.acknowledged | self.reminded) & bit == 0
                    && self.age[i]
                        >= if p == 0 {
                            interval
                        } else if p == 1 {
                            8.
                        } else {
                            15.
                        }
                    && (p == 0 || self.cooldown >= interval)
            })
            .min_by_key(|&i| (priority(i), i))
    }
    // Time in menus or while dragging does not consume the reading window.
    fn advance(&mut self, city: &City, speed: u32, dt: f32) -> bool {
        self.cooldown += dt;
        self.poll -= dt;
        self.wait -= dt;
        if self.poll > 0. && (self.wait > 0. || self.current.is_none()) {
            return false;
        }
        let elapsed = 0.5 - self.poll;
        self.poll = 0.5;
        // Let newly zoned plots fill before diagnosing a vacancy or a restrictive rule.
        if city.total.households > self.households {
            self.settled_for = 0.;
        } else {
            self.settled_for += elapsed;
        }
        self.households = city.total.households;
        let old = self.current;
        let previous = (self.seen, self.resolved, self.acknowledged);
        for i in 0..TOPICS.len() {
            self.retry[i] -= elapsed;
            let bit = 1 << i;
            if self.mode == 2
                || (self.mode == 1 && priority(i) != 0)
                || self.muted & bit != 0
                || (priority(i) == 2 && self.acknowledged & bit != 0)
            {
                self.age[i] = 0.;
                self.active &= !bit;
                continue;
            }
            if relevant(city, i) {
                self.active |= bit;
                self.age[i] += elapsed;
                if self.resolved & bit != 0 && priority(i) != 2 {
                    self.acknowledged &= !bit;
                    self.reminded &= !bit;
                    self.retry[i] = 0.;
                    self.resolved &= !bit;
                }
            } else {
                self.active &= !bit;
                self.age[i] = 0.;
                if priority(i) != 2 {
                    self.resolved |= self.seen & bit;
                }
            }
        }
        if old.is_some_and(|i| self.wait <= 0. || self.active & (1 << i) == 0) {
            self.current = None;
            self.cooldown = 0.;
        }
        if let Some(i) = self.candidate(speed) {
            if self
                .current
                .is_none_or(|j| priority(j) > 0 && priority(i) == 0)
            {
                let bit = 1 << i;
                if self.seen & bit != 0 && self.resolved & bit == 0 && priority(i) != 0 {
                    self.reminded |= bit;
                }
                self.seen |= bit;
                self.current = Some(i);
                self.wait = 16.;
                self.retry[i] = if priority(i) == 0 { 60. } else { 150. };
            }
        }
        if previous != (self.seen, self.resolved, self.acknowledged) {
            self.save();
        }
        old != self.current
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
        let (mode, seen, muted, acknowledged, resolved) = path
            .metadata()
            .ok()
            .filter(|m| m.len() <= 128)
            .and_then(|_| fs::read(&path).ok())
            .and_then(|s| {
                serde_json::from_slice::<(u8, u32, u32, u32, u32)>(&s)
                    .ok()
                    .or_else(|| {
                        serde_json::from_slice::<(u8, u32, u32)>(&s)
                            .ok()
                            .map(|(m, h, u)| (m, h, u, 0, 0))
                    })
            })
            .filter(|r| r.0 <= 2)
            .unwrap_or_default();
        self.access.advisor = Advisor {
            file: Some(path),
            mode,
            seen,
            muted,
            acknowledged,
            resolved,
            cooldown: 90.,
            poll: 0.5,
            ..Default::default()
        };
    }
    pub(in crate::ford::meadow) fn advisor_tick(&mut self, dt: f32) {
        if self.access.advisor.file.is_none() || !eligible(self) {
            return;
        }
        let speed = if self.paused { 1 } else { self.speed };
        self.hud |= self.access.advisor.advance(&self.city, speed, dt);
    }
    pub(super) fn advisor_action(&mut self, cmd: Command) {
        self.access.focus = None;
        let a = &mut self.access.advisor;
        let old = a.current.take();
        if old.is_some() {
            a.cooldown = 0.;
        }
        match cmd {
            Open => {
                a.page = old.map_or(0, |i| ORDER.iter().position(|&j| j == i).unwrap() / 8);
                a.open = true;
                self.access.help = true;
                return;
            }
            Back => {
                a.open = false;
                return;
            }
            Page(page) => {
                a.page = page.min(2);
                return;
            }
            Mode(m) if m <= 2 => a.mode = m,
            Reset => {
                a.seen = 0;
                a.reminded = 0;
                a.resolved = 0;
                a.acknowledged = 0;
                a.retry.fill(0.);
                a.cooldown = 90.;
            }
            Later => {
                if let Some(i) = old {
                    a.acknowledged |= 1 << i;
                }
            }
            Mute(i) if i < TOPICS.len() => a.muted ^= 1 << i,
            Show(i) if i < TOPICS.len() => {
                if self.lesson.is_some() {
                    return;
                }
                a.seen |= 1 << i;
                a.acknowledged |= 1 << i;
                a.save();
                a.open = false;
                self.access.help = false;
                if let Some(id) = location(&self.city, i) {
                    self.act(Button::Tool(Inspect));
                    self.selected = Some(id);
                    self.focus_property(id, false);
                    if !matches!(i, 18 | 20) {
                        return;
                    }
                }
                let button = if i == DANGER && self.city.world.defense.active {
                    Button::Breach(breach::Command::Page(breach::Tab::Defense))
                } else {
                    target(i)
                };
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

const ORDER: [usize; 24] = [
    0, 1, DANGER, 2, 3, 13, 15, 19, 11, 12, 14, 16, 17, 18, 10, 6, 4, 5, 7, 8, 9, 20, 21, 22,
];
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
                "Urgent alerts first. Dismissed problems return if they recur.",
                "Dringende Hinweise zuerst. Wiederkehrende Probleme werden erneut gemeldet.",
            ),
            1 => tr(
                "Only missed meals, arrears and danger.",
                "Nur Hunger, Schulden und Gefahr.",
            ),
            _ => tr(
                "Automatic tips off. You can still open topics here.",
                "Automatische Tipps aus. Themen bleiben hier erreichbar.",
            ),
        },
        SOFT,
    );
    for (n, label) in [
        tr("Needs and risks", "Risiken"),
        tr("Homes and trade", "Wohnen und Handel"),
        tr("Life and legacy", "Leben und Erbe"),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [192. + 300. * n as f32, 180., 294., 34.],
            label,
            Access(Advice(Page(n))),
            a.page == n,
        );
    }
    for (row, &i) in ORDER[a.page * 8..a.page * 8 + 8].iter().enumerate() {
        let (en, ger, text, hint) = TOPICS[i];
        let y = 225. + row as f32 * 43.;
        let bit = 1 << i;
        let muted = a.muted & bit != 0;
        let (status, color) = if a.resolved & bit != 0 {
            (tr("Resolved", "Geloest"), SOFT)
        } else if a.acknowledged & bit != 0 {
            (tr("Read", "Gelesen"), SOFT)
        } else if a.seen & bit != 0 {
            (tr("Shown", "Gezeigt"), GOLD)
        } else {
            ("-", SOFT)
        };
        c.button(
            [192., y, 161., 37.],
            tr(en, ger),
            Access(Advice(Show(i))),
            false,
        );
        c.text(365., y + 9., 0, tr(text, hint), WHITE);
        c.text(904., y + 9., 0, status, color);
        c.button(
            [991., y, 96., 37.],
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
                "Select a topic to review it. Reset clears history and keeps muted topics.",
                "Thema waehlen. Reset loescht den Verlauf und behaelt stumme Themen.",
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
        17 => format!("{title}    /    -{} cr", g.city.textile_trade_deficit()),
        0 => format!("{title}    /    {}", g.city.world.economy.relief.missed),
        1 => format!("{title}    /    {} cr", g.city.world.finance.arrears),
        _ => title.to_string(),
    };
    c.text(
        745.,
        112.,
        0,
        match (priority(i), de) {
            (0, false) => "URGENT",
            (0, true) => "DRINGEND",
            (1, false) => "CHECK",
            (1, true) => "PRUEFEN",
            (_, false) => "TIP",
            _ => "TIPP",
        },
        GOLD,
    );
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
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, None);
    g.access_action(Advice(Reset));
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, Some(1));
    g.access_action(Advice(Mute(1)));
    g.load_advice(&root);
    g.advisor_tick(60.);
    assert_eq!(g.access.advisor.current, None);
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
            assert!(crate::ford::ui::width(0, s) < 535., "{s}");
        }
    }
}

#[test]
fn vacancy_hints_wait_for_move_ins_to_settle() {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    let mut a = Advisor {
        cooldown: 90.,
        poll: 0.5,
        ..Default::default()
    };
    for (homes, seconds, ready) in [
        (1, 1., false),
        (1, 15., false),
        (2, 6., false),
        (2, 19., false),
        (2, 1., true),
    ] {
        city.total.households = homes;
        a.advance(&city, 12, seconds);
        for i in [11, 12] {
            a.active = 1 << i;
            a.age[i] = 30.;
            assert_eq!(a.candidate(12), ready.then_some(i));
        }
    }
}
#[test]
fn urgent_alerts_interrupt_tips_and_rearm_after_recovery() {
    for (speed, delay) in [(1, 5.), (4, 4.), (12, 3.)] {
        let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
        city.total.people = 1;
        let mut a = Advisor {
            cooldown: 90.,
            poll: 0.5,
            ..Default::default()
        };
        a.advance(&city, speed, 9.);
        assert_eq!(a.current, Some(2));
        city.world.finance.arrears = 10;
        a.advance(&city, speed, delay - 0.5);
        assert_eq!(a.current, Some(2));
        a.advance(&city, speed, 0.5);
        assert_eq!(a.current, Some(1));
        assert_eq!(a.acknowledged, 0);
        a.advance(&city, speed, 16.);
        assert_eq!(a.current, None);
        assert_eq!(a.acknowledged, 0);
        a.advance(&city, speed, 44.);
        assert_eq!(a.current, Some(1));
        a.acknowledged |= 2;
        city.world.finance.arrears = 0;
        a.advance(&city, speed, 0.5);
        assert_eq!(a.resolved & 2, 2);
        city.world.finance.arrears = 5;
        a.advance(&city, speed, delay);
        assert_eq!(a.current, Some(1));
        assert_eq!(a.resolved & 2, 0);
        assert_eq!(a.acknowledged & 2, 0);
    }
}
#[test]
fn advisor_topics_have_controls_and_destinations() {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    for german in [false, true] {
        g.access.german = german;
        g.access_action(Advice(Open));
        let mut mask = 0;
        for page in 0..3 {
            g.access_action(Advice(Page(page)));
            panel::draw(&mut g);
            for &i in &ORDER[page * 8..page * 8 + 8] {
                mask |= 1 << i;
                assert!(target(i) != Button::Ignore);
                for cmd in [Show(i), Mute(i)] {
                    let ([x, y, w, h], b) = g
                        .buttons
                        .iter()
                        .find(|(_, b)| *b == Access(Advice(cmd)))
                        .unwrap();
                    g.cursor = (*x + *w / 2., *y + *h / 2.);
                    assert!(g.button() == Some(*b));
                }
            }
        }
        assert_eq!(mask, (1 << TOPICS.len()) - 1);
    }
}
