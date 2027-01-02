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
    Snooze(u16),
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
    snooze: f32,
    severity: [u64; COUNT],
    idle: f32,
    cursor: (f32, f32),
    active: u32,
    age: [f32; COUNT],
    retry: [f32; COUNT],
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

#[path = "advice/topics.rs"]
mod topics;
use topics::*;

fn job_seeker(city: &City) -> Option<u64> {
    city.world.economy.residents.iter().find_map(|(&id, r)| {
        (r.job.is_none()
            && city.working_age(id)
            && city.institution_job(id).is_none()
            && city.castle_job(id).is_none()
            && !city.is_guard(id))
        .then_some(id)
    })
}

// Only search for a specific work site on a click. The toast uses the city totals.
fn location(city: &City, i: usize) -> Option<Id> {
    let w = &city.world;
    match i {
        2 | 3 | 14 => {
            let workers: std::collections::BTreeSet<_> =
                w.economy.residents.values().filter_map(|r| r.job).collect();
            w.plots.keys().copied().find(|id| {
                let lot = w.lots[id];
                let wanted = match i {
                    2 => lot.kind == Farms,
                    3 => lot.kind == Commerce,
                    _ => matches!(lot.kind, Farms | Commerce | Industry),
                };
                wanted && lot.built() && !workers.contains(id)
            })
        }
        19 if w.society.waiting_families() == 0 => w.plots.keys().copied().find(|&id| {
            let lot = w.lots[&id];
            lot.kind == Homes && lot.built() && city.family(id).0 > city.household_room(id)
        }),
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
// Warn only for a missing link. A farm or shop that has already been
// zoned gets time to develop before the separate staffing checks fire.
fn missing_food_site(city: &City) -> bool {
    let mut home = city.total.people > 0;
    let mut farm = city.total.open[0] + city.total.pending[0] > 0;
    let mut shop = city.total.open[1] + city.total.pending[1] > 0;
    for lot in city.world.lots.values() {
        match lot.kind {
            Homes if lot.progress > 0 => home = true,
            Commerce => shop = true,
            Farms => farm = true,
            _ => {}
        }
        if farm && shop {
            return false;
        }
    }
    home && if city.world.works.is_some() {
        !(farm || shop && city.world.economy.relief.policy.cap() > 0)
    } else {
        !shop || !farm && city.world.economy.relief.policy.cap() == 0
    }
}

fn relevant(city: &City, i: usize) -> bool {
    let w = &city.world;
    let t = &city.total;
    match i {
        0 => w.economy.relief.missed > 0,
        1 => w.finance.arrears > 0,
        FOOD_PLAN => w.economy.relief.missed == 0 && missing_food_site(city),
        LOW_RESERVES => {
            let f = &w.finance;
            !f.unlimited && f.arrears == 0 && f.net < 0 && f.cash <= f.net.saturating_mul(-7)
        }
        DANGER => {
            w.defense.active
                || city.threats_enabled()
                    && w.wilds
                        .ruins
                        .iter()
                        .any(|r| r.returned.is_none() && r.pressure >= 5)
        }
        11 if city.world.settlement_source.is_some() && !city.short_on_housing() => false,
        11..=13 | 16 | 18 | 20 => location(city, i).is_some(),
        19 => city.short_on_housing(),
        _ if t.people == 0 => false,
        2 => t.staffed[0] == 0 && w.economy.relief.imported == 0,
        3 => {
            t.staffed[1] == 0
                && (w.works.is_none() || t.open[1] > 0 || w.economy.relief.policy.cap() > 0)
        }
        4 | 5 => city.organic_focus((i - 3) as Id).is_some(),
        6 => advice(city) == 5,
        7 => city.day() >= 2,
        8 => !w.wilds.ruins.is_empty(),
        9 => city.day() >= 30,
        10 => w.neighbors.circuit.trips > 0,
        14 => (0..3).any(|j| t.open[j] > t.staffed[j]) || job_seeker(city).is_some(),
        15 => (3..5).any(|j| t.open[j] > t.staffed[j]) || location(city, i).is_some(),
        17 => city.textile_trade_deficit() > 0,
        21 => w.services.research > 0,
        22 => t.households >= 5,
        _ => false,
    }
}
fn target(i: usize) -> Button {
    match i {
        FOOD_PLAN => Button::Tray(2),
        2 | 3 | 19 => Button::Tray(5),
        0 => Button::Lantern(lantern::Command::Page(lantern::Tab::Food)),
        1 | LOW_RESERVES => Button::Tray(6),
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
        20 => Button::History(history::Action::Toggle),
        21 => Button::Tray(7),
        22 => Button::Tray(36),
        _ => Button::Ignore,
    }
}

fn track_caravan(g: &Meadow) -> bool {
    !g.city.region_independent() && regions::caravan(g).is_some()
}

fn action_label(g: &Meadow, i: usize) -> (&'static str, &'static str) {
    let total = &g.city.total;
    match i {
        0 => ("Check meals", "Mahlzeiten"),
        1 => ("Review bills", "Rechnungen"),
        2 if total.open[0] > total.staffed[0] => ("Inspect farm", "Hof ansehen"),
        3 if total.open[1] > total.staffed[1] => ("Inspect market", "Markt ansehen"),
        2 | 3 => ("Food needs", "Versorgung"),
        4 => ("Visit hall", "Halle besuchen"),
        5 => ("Visit treetops", "Baumhaus"),
        6 => ("Compare buildings", "Bauten ansehen"),
        7 => ("Open journals", "Tagebuecher"),
        8 => ("View frontier", "Grenze ansehen"),
        9 => ("Review nominees", "Kandidaten"),
        10 if track_caravan(g) => ("Track caravan", "Karawane folgen"),
        10 => ("Review trips", "Reisen ansehen"),
        11 | 12 => ("Inspect plot", "Land ansehen"),
        13 => ("Find entrance", "Eingang suchen"),
        14 if (0..3).any(|k| total.open[k] > total.staffed[k]) => {
            ("Inspect workplace", "Betrieb ansehen")
        }
        14 => ("Find job seeker", "Arbeitssuche"),
        15 => ("Check staffing", "Personal"),
        16 => ("Inspect bonus", "Bonus ansehen"),
        17 => ("Review trade", "Handel ansehen"),
        18 => ("Check stock", "Lager ansehen"),
        19 if g.city.world.society.waiting_families() > 0 => ("Housing needs", "Wohnbedarf"),
        19 => ("Inspect home", "Haus ansehen"),
        20 => ("View history", "Chronik"),
        21 => ("View signatures", "Sonderbauten"),
        22 => ("View goals", "Stadtziele"),
        DANGER if g.city.world.defense.active => ("City defense", "Verteidigung"),
        DANGER => ("Check frontier", "Grenze pruefen"),
        FOOD_PLAN
            if g.city.world.works.is_some()
                || g.city.world.lots.values().any(|l| l.kind == Commerce) =>
        {
            ("Zone farms", "Hoefe planen")
        }
        FOOD_PLAN => ("Zone markets", "Laeden planen"),
        LOW_RESERVES => ("Review budget", "Haushalt"),
        _ => unreachable!(),
    }
}

fn priority(i: usize) -> u8 {
    match i {
        0 | 1 | DANGER => 0,
        FOOD_PLAN | LOW_RESERVES | 2 | 3 | 11..=15 | 17..=19 => 1,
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
        (_, 12..) => 90.,
        (_, 4..) => 105.,
        _ => 120.,
    }
}
fn severity(city: &City, i: usize) -> u64 {
    let w = &city.world;
    match i {
        0 => u64::from(w.economy.relief.missed),
        1 => w.finance.arrears.unsigned_abs(),
        DANGER => {
            if w.defense.active {
                2
            } else {
                1
            }
        }
        LOW_RESERVES => {
            if w.finance.cash <= w.finance.net.saturating_neg() {
                2
            } else {
                1
            }
        }
        _ => 0,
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
        if self.snooze > 0. {
            return None;
        }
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
                    && (p != 2 || self.idle >= 4.)
                    && self.age[i]
                        >= match i {
                            DANGER | FOOD_PLAN | LOW_RESERVES => 0.,
                            0 | 1 => interval,
                            _ if p == 1 => 20.,
                            _ => 15.,
                        }
                    && (p == 0
                        || matches!(i, FOOD_PLAN | LOW_RESERVES)
                        || self.cooldown >= interval)
            })
            .min_by_key(|&i| {
                (
                    priority(i),
                    !matches!(i, DANGER | FOOD_PLAN | LOW_RESERVES),
                    i,
                )
            })
    }
    // Time in menus or while dragging does not consume the reading window.
    fn advance(&mut self, city: &City, speed: u32, dt: f32, running: bool) -> bool {
        self.cooldown += dt;
        self.poll -= dt;
        self.wait -= dt;
        if self.poll > 0. && (self.wait > 0. || self.current.is_none()) {
            return false;
        }
        let elapsed = 0.5 - self.poll;
        self.poll = 0.5;
        // Let newly zoned plots fill before diagnosing a vacancy or a restrictive rule.
        if city.total.households == 0
            || city.total.households > self.households
            || city
                .world
                .lots
                .values()
                .any(|l| l.kind == Homes && (1..6).contains(&l.progress))
        {
            self.settled_for = 0.;
        } else if running {
            self.settled_for += elapsed;
        }
        self.households = city.total.households;
        let old = self.current;
        let previous = (self.seen, self.resolved, self.acknowledged);
        let food_plan = self.mode == 0 && relevant(city, FOOD_PLAN);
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
            let present = if i == FOOD_PLAN {
                food_plan
            } else {
                relevant(city, i)
            };
            if present
                && (!matches!(i, 11 | 12) || self.settled_for >= 20.)
                && (!matches!(i, 2 | 3) || !food_plan && city.world.economy.relief.missed == 0)
            {
                self.active |= bit;
                if running || priority(i) == 0 {
                    self.age[i] += elapsed;
                }
                let level = severity(city, i);
                // An acknowledged alert can return only after a new incident
                // or a substantial deterioration, never on a timer alone.
                if self.severity[i] > 0
                    && level >= self.severity[i].saturating_mul(2)
                    && self.acknowledged & bit != 0
                {
                    self.acknowledged &= !bit;
                    self.reminded &= !bit;
                    self.retry[i] = 0.;
                }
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
            if self.current.is_none_or(|j| {
                (priority(j) > 0 && priority(i) == 0)
                    || (i == DANGER && j != DANGER)
                    || (matches!(i, FOOD_PLAN | LOW_RESERVES) && priority(j) == 2)
            }) {
                let bit = 1 << i;
                if self.seen & bit != 0 && self.resolved & bit == 0 && priority(i) != 0 {
                    self.reminded |= bit;
                }
                self.severity[i] = severity(city, i);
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
            cooldown: 0.,
            poll: 0.5,
            ..Default::default()
        };
    }
    pub(in crate::ford::meadow) fn advisor_tick(&mut self, dt: f32) {
        if self.access.advisor.file.is_none() || self.guided() {
            return;
        }
        let a = &mut self.access.advisor;
        if a.snooze > 0. {
            let before = a.snooze.ceil();
            a.snooze = (a.snooze - dt).max(0.);
            self.hud |= a.open && before != a.snooze.ceil();
        }
        if self.stroke.is_some() || self.pan || self.cursor != a.cursor {
            a.idle = 0.;
            a.cursor = self.cursor;
        } else {
            a.idle += dt;
        }
        if !eligible(self) {
            return;
        }
        let speed = if self.paused { 1 } else { self.speed };
        self.hud |= self
            .access
            .advisor
            .advance(&self.city, speed, dt, !self.paused);
    }
    pub(in crate::ford::meadow) fn advice_mode(&self) -> u8 {
        self.access.advisor.mode
    }
    pub(in crate::ford::meadow) fn set_advice_mode(&mut self, m: u8) {
        self.advisor_action(Mode(m))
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
                a.page = old.map_or(0, |i| ORDER.iter().position(|&j| j == i).unwrap() / 9);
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
            Mode(m) if m <= 2 => {
                a.mode = m;
                a.snooze = 0.;
            }
            Snooze(minutes @ (0 | 5 | 15)) => {
                a.snooze = f32::from(minutes) * 60.;
                return;
            }
            Reset => {
                a.seen = 0;
                a.reminded = 0;
                a.resolved = 0;
                a.acknowledged = 0;
                a.retry.fill(0.);
                a.cooldown = 0.;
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
                if i == 14 {
                    if let Some(id) = job_seeker(&self.city) {
                        self.act(Button::Journal(id));
                        return;
                    }
                }
                if i == 10 && track_caravan(self) {
                    self.act(Button::Region(2));
                    return;
                }
                if i == FOOD_PLAN {
                    self.act(Button::Tool(
                        if self.city.world.works.is_some()
                            || self.city.world.lots.values().any(|l| l.kind == Commerce)
                        {
                            Farms
                        } else {
                            Commerce
                        },
                    ));
                    return;
                }
                let button = if i == DANGER && self.city.world.defense.active {
                    Button::Breach(breach::Command::Page(breach::Tab::Defense))
                } else {
                    target(i)
                };
                if !matches!(button, Button::Tray(t) if t == self.tray && ribbon::standard(self)) {
                    self.act(button);
                }
                match i {
                    0 if !self.city.world.economy.relief.last_shortage.is_empty() => {
                        self.act(Button::Lantern(lantern::Command::FindMiss))
                    }
                    9 => {
                        self.act(Button::Desk(0));
                        self.act(Button::AllNominees);
                    }
                    21 => self.act(Button::Civic(civic::Action::Catalogue(true))),
                    _ => {}
                }
                return;
            }
            _ => return,
        }
        a.save();
    }
}

const ORDER: [usize; COUNT] = [
    0,
    1,
    DANGER,
    FOOD_PLAN,
    2,
    3,
    13,
    15,
    19,
    LOW_RESERVES,
    11,
    12,
    14,
    16,
    17,
    18,
    10,
    6,
    4,
    5,
    7,
    8,
    9,
    20,
    21,
    22,
];
fn topics(page: usize) -> &'static [usize] {
    &ORDER[page * 9..((page + 1) * 9).min(COUNT)]
}
pub(super) fn review(c: &mut Canvas<Button>, g: &Meadow) {
    let a = &g.access.advisor;
    let de = g.access.german;
    let tr = |en, ger| if de { ger } else { en };
    c.panel([164., 36., 952., 648.], BG);
    c.rect([164., 36., 952., 3.], GOLD);
    c.text(192., 58., 2, tr("ADVISOR", "BERATER"), GOLD);
    if a.mode != 2 {
        if a.snooze > 0. {
            let seconds = a.snooze.ceil() as u32;
            c.text(
                505.,
                58.,
                2,
                &format!(
                    "{}  {}:{:02}",
                    tr("Tips paused", "Tipps pausiert"),
                    seconds / 60,
                    seconds % 60
                ),
                GOLD,
            );
            c.button(
                [807., 48., 281., 38.],
                tr("Resume tips", "Tipps fortsetzen"),
                Access(Advice(Snooze(0))),
                false,
            );
        } else {
            for (x, m) in [(573., 5), (835., 15)] {
                c.button(
                    [x, 48., 252., 38.],
                    &format!("{} {m} minutes", tr("Snooze", "Pause")),
                    Access(Advice(Snooze(m))),
                    false,
                );
            }
        }
    }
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
                "Urgent alerts first. Dismissed issues can return if worse or back.",
                "Dringende Hinweise zuerst. Wiederkehrende Probleme werden erneut gemeldet.",
            ),
            1 => tr(
                "Only missed meals, unpaid expenses and danger.",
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
    for (row, &i) in topics(a.page).iter().enumerate() {
        let (en, ger, text, hint) = TOPICS[i];
        let y = 220. + row as f32 * 39.;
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
    ribbon::frame(c, [306., 62., 608., 116.]);
    let defense = &g.city.world.defense;
    let routine = i == DANGER && defense.active && (!defense.engaged() || !defense.threats);
    let title = match (routine, de) {
        (true, true) if !defense.engaged() => "Einsatz beendet",
        (true, false) if !defense.engaged() => "Response finished",
        (true, true) => "Uebung",
        (true, false) => "Defense drill",
        (_, true) => ger,
        _ => en,
    };
    let heading = match i {
        LOW_RESERVES => format!(
            "{title}    /    {} {}",
            g.city.world.finance.cash.max(0) / g.city.world.finance.net.saturating_neg().max(1),
            if de { "Tage" } else { "days" }
        ),
        17 => format!("{title}    /    -{} crowns", g.city.textile_trade_deficit()),
        0 => format!("{title}    /    {}", g.city.world.economy.relief.missed),
        1 => format!("{title}    /    {} crowns", g.city.world.finance.arrears),
        _ => title.to_string(),
    };
    c.text(
        745.,
        74.,
        0,
        match (if routine { 1 } else { priority(i) }, de) {
            (0, false) => "URGENT",
            (0, true) => "DRINGEND",
            (1, false) => "CHECK",
            (1, true) => "PRUEFEN",
            (_, false) => "TIP",
            _ => "TIPP",
        },
        GOLD,
    );
    c.fitted(322., 73., 413., 2, &heading, GOLD);
    let staffed_shortage = i == 0
        && g.city.world.economy.relief.last_shortage.keys().any(|&h| {
            g.city
                .district(h)
                .and_then(|key| g.city.districts.get(&key))
                .is_some_and(|d| d.staffed[0] > 0 && d.staffed[1] > 0)
        });
    let body = match (i, de) {
        (19, false) if g.city.world.society.waiting_families() == 0 => {
            "Too few beds. Check the family's plan before building."
        }
        (19, true) if g.city.world.society.waiting_families() == 0 => {
            "Zu wenig Betten. Pruefe den Plan der Familie."
        }
        (2, false) if g.city.total.open[0] == 0 => {
            "No open farm. Check farm construction and road access."
        }
        (3, false) if g.city.total.open[1] == 0 => "No open market. Check shops and road access.",
        (14, false) if (0..3).any(|k| g.city.total.open[k] > g.city.total.staffed[k]) => {
            "An open workplace needs staff. Check access to homes."
        }
        (DANGER, true) if routine && !defense.engaged() => "Entlasse die Bewohner aus dem Dienst.",
        (DANGER, true) if routine => "Kontrolliere die Uebung im Kommandoposten.",
        (DANGER, false) if routine && !defense.engaged() => {
            "Response finished. Stand down to release residents."
        }
        (DANGER, false) if routine => "Defense drill. Review the response at the command post.",
        (0, false) if staffed_shortage => "Check farm stores and roads. Shops serve distant homes.",
        (0, true) if staffed_shortage => {
            "Pruefe Hoflager und Wege. Laeden versorgen ferne Haeuser."
        }
        (FOOD_PLAN, false) if g.city.world.works.is_some() => {
            "Zone a farm near homes. Families can collect food there."
        }
        (FOOD_PLAN, false) if !g.city.world.lots.values().any(|l| l.kind == Commerce) => {
            "Before dinner, zone a market on the road to a farm."
        }
        (FOOD_PLAN, false) => "A market needs a farm. Zone one on the same road.",
        _ if de => hint,
        _ => text,
    };
    c.fitted(322., 103., 576., 0, body, WHITE);
    let (action, translated) = action_label(g, i);
    for (j, (name, label, cmd)) in [
        (action, translated, Show(i)),
        ("Dismiss", "Schliessen", Later),
        ("Advisor", "Berater", Open),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [322. + 194. * j as f32, 133., 187., 34.],
            if de { label } else { name },
            Access(Advice(cmd)),
            j == 0,
        );
    }
}

#[cfg(test)]
#[path = "advice/tests.rs"]
mod tests;
