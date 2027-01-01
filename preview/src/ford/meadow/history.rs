//! Free Build history. Living advances execute every street tick in cancellable slices.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use lineage::Lineage;
use Action::*;
use Button::History;

#[derive(Default)]
pub(super) struct Menu {
    pub(super) page: u8,
    pub(super) remaining: u64,
    ledger_only: bool,
    restore_point: Option<Vec<u8>>,
    start: Option<(u64, u32, i64)>,
    wedding: Option<u64>,
    offset: usize,
    relic: usize,
    earlier: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Toggle,
    Page(u8),
    NextHome,
    NextRelic,
    Locate,
    Ancestors,
    Review(u64),
    Jump(u64),
    Mode,
    Rewind,
    Wedding,
    Cancel,
    Issue(Decision),
    Pin,
    Fork,
    Return,
}

fn recovered(g: &Meadow) -> impl Iterator<Item = &Ruin> {
    g.city
        .world
        .wilds
        .ruins
        .iter()
        .filter(|r| r.returned.is_some())
}

fn property(g: &Meadow) -> Option<Id> {
    let titles = &g.city.world.lineage.titles;
    if let Some(i) = g.selected {
        let home = g.city.root(i);
        if titles.contains_key(&home) {
            return Some(home);
        }
    }
    titles
        .keys()
        .find(|&&h| floor(h) == g.layer)
        .copied()
        .or_else(|| titles.keys().next().copied())
}

impl Meadow {
    pub(super) fn history_action(&mut self, a: Action) {
        self.hud = true;
        self.follow = None;
        self.estate = None;
        self.build = None;
        self.tool = Inspect;
        self.breach = Default::default();
        self.lantern = Default::default();
        self.message.clear();
        self.history.remaining = 0;
        self.history.wedding = None;
        match a {
            Toggle => {
                self.paused = true;
                self.history = Menu {
                    page: u8::from(self.history.page == 0),
                    ..Default::default()
                };
                self.refresh();
            }
            Page(i) => {
                self.history.page = i;
                self.history.earlier = 0;
            }
            NextRelic => {
                let total = recovered(self).count();
                self.history.relic = (self.history.relic + 1) % total.max(1);
            }
            Locate => {
                let at = recovered(self).nth(self.history.relic).map(|r| r.at);
                if let Some(id) = at {
                    self.selected = Some(id);
                    self.focus_property(id, true);
                }
            }
            NextHome => {
                let keys = &self.city.world.lineage.titles;
                if let Some(&id) = keys
                    .keys()
                    .find(|&&id| Some(id) > property(self))
                    .or_else(|| keys.keys().next())
                {
                    self.layer = floor(id);
                    self.selected = Some(id);
                    self.camera.target = point(id);
                    self.history.offset = 0;
                    self.refresh()
                }
            }
            Ancestors => {
                let l = &self.city.world.lineage;
                if let Some(id) = property(self).and_then(|h| l.owner(h)) {
                    let n = self.history.offset + 4;
                    self.history.offset = if l.ancestors(id, n, 1).is_empty() {
                        0
                    } else {
                        n
                    };
                }
            }
            Review(n) => {
                self.history.earlier = n;
            }
            Mode => {
                self.history.ledger_only = !self.history.ledger_only;
                self.message = if self.history.ledger_only {
                    "Fast ledger projection. Streets and residents held."
                } else {
                    "Living time. All households, supplies and events advance."
                }
                .into();
            }
            Rewind => {
                self.paused = true;
                if let Some(data) = &self.history.restore_point {
                    match self.city.restore(data) {
                        Ok(()) => {
                            self.history.start = None;
                            self.history.relic = 0;
                            self.trends.rows.clear();
                            self.history.restore_point = None;
                            self.history.earlier = 0;
                            self.selected = None;
                            self.clock = 0.;
                            self.refresh();
                            self.message = "Returned to the start of the jump.".into();
                        }
                        Err(e) => self.message = e,
                    }
                } else {
                    self.message = "No jump in this history session.".into();
                }
            }
            Jump(n) => {
                self.paused = true;
                if !fits(&self.city, n) {
                    self.message =
                        "Projected archive exceeds 150k people. Try a shorter jump.".into();
                    return;
                }
                self.history.remaining = n;
                self.history.earlier = 0
            }
            Wedding => {
                let l = &self.city.world.lineage;
                if let Some(id) = property(self).and_then(|h| l.founder(h)) {
                    if let Some(d) = l.people[&id].married {
                        self.message = format!("Founder married on day {d}");
                        return;
                    }
                    self.paused = true;
                    if !fits(&self.city, 360) {
                        self.message = "Archive full. Try a smaller settlement.".into();
                        return;
                    }
                    self.history.remaining = 360;
                    self.history.wedding = Some(id);
                } else {
                    self.message = "First register a household by advancing a day.".into()
                }
            }
            Cancel => self.message = "Stopped at the current time.".into(),
            Issue(d) => {
                self.history.earlier = 0;
                self.message = if self.city.decide(d) {
                    "Recorded in this timeline."
                } else {
                    match d {
                        Decision::Era => "Generate up to six eras before the first live tick.",
                        Decision::Recover => {
                            "Needs a visited ruin and ten mandate before reclamation."
                        }
                        Decision::Governor | Decision::Treaty => {
                            "Requires a leader, active towns and ten mandate."
                        }
                        _ => "Unavailable today. Check the record.",
                    }
                }
                .into()
            }
            Pin | Fork | Return => {
                self.paused = true;
                self.clock = 0.;
                let result = if a == Pin {
                    self.city.pin_history(&directory()).map(|()| false)
                } else {
                    self.city.restore_history(&directory(), a == Return)
                };
                self.message = match result {
                    Err(s) => s,
                    Ok(_) if a == Pin => {
                        format!("Pinned day {} in the history slot.", self.city.day())
                    }
                    Ok(recovered) => {
                        self.trends.rows.clear();
                        self.history.restore_point = None;
                        self.history.start = None;
                        self.selected = None;
                        self.history.offset = 0;
                        self.history.relic = 0;
                        self.history.earlier = 0;
                        self.refresh();
                        if recovered && a == Fork {
                            "Forked previous verified pin. Return restores source."
                        } else if recovered {
                            "Recovered previous verified source."
                        } else if a == Fork {
                            "New branch. Return restores the source timeline."
                        } else {
                            "Source restored."
                        }
                        .into()
                    }
                };
            }
        }
        if self.history.remaining > 0 {
            match self.city.encode() {
                Ok(data) => {
                    self.history.restore_point = Some(data);
                    self.history.start = Some((
                        self.city.day(),
                        self.city.total.people,
                        self.city.world.finance.cash,
                    ));
                    self.clock = 0.;
                }
                Err(e) => {
                    self.history.remaining = 0;
                    self.message = e;
                }
            }
        }
    }
    pub(super) fn history_tick(&mut self) {
        if self.history.page == 0 || self.history.remaining == 0 {
            return;
        }
        let h = &mut self.history;
        self.paused = true;
        self.hud = true;
        let before = self.city.day();
        if !h.ledger_only {
            let started = std::time::Instant::now();
            let mut hit = false;
            loop {
                let d = self.city.day();
                self.city.step();
                if self.city.day() != d {
                    self.trends.record(&self.city);
                    h.remaining -= 1;
                    hit = h
                        .wedding
                        .is_some_and(|id| self.city.world.lineage.wed_on(id, self.city.day()));
                    if hit || h.remaining == 0 {
                        break;
                    }
                }
                if started.elapsed().as_millis() >= 12 {
                    break;
                }
            }
            if hit || h.remaining == 0 {
                let d = self.city.day();
                self.message = if hit {
                    format!("Wedding on day {d}")
                } else if h.wedding.is_some() {
                    "No wedding within a year.".into()
                } else {
                    format!("Living advance complete on day {d}.")
                };
                h.remaining = 0;
                h.wedding = None;
            }
            self.refresh();
            return;
        }
        // Bound daily settlements per frame so large jumps remain cancellable.
        let homes = u64::from(self.city.total.households.max(1));
        let batch = (90_000 / homes).clamp(1, 730);
        let hit = self.city.project(h.remaining.min(batch), h.wedding);
        let after = self.city.day();
        self.world |= after != before;
        h.remaining -= after - before;
        if hit || after == before || h.remaining == 0 {
            self.message = if hit {
                format!("Wedding on day {after}")
            } else if after == before {
                "Archive limit reached.".into()
            } else if h.wedding.is_some() {
                "No wedding within a year.".into()
            } else {
                format!("Projection complete on day {after}.")
            };
            h.remaining = 0;
            h.wedding = None;
        }
    }
}

pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let h = &g.history;
    let day = g.city.day();
    let w = &g.city.world;
    let l = &w.lineage;
    for (i, title) in ["H   Exit", "Households", "Realms", "Museum"]
        .iter()
        .enumerate()
    {
        c.button(
            [248. + i as f32 * 166., 164., 160., 33.],
            title,
            History(if i == 0 { Toggle } else { Page(i as u8) }),
            h.page as usize == i,
        )
    }
    for area in [[16., 82., 206., 539.], [927., 82., 337., 539.]] {
        c.panel(area, BG);
        c.buttons.push((area, Button::Ignore))
    }
    c.button(
        [27., 91., 184., 33.],
        if h.ledger_only {
            "Mode   Ledger"
        } else {
            "Mode   Living"
        },
        History(Mode),
        false,
    );
    c.text(
        29.,
        130.,
        0,
        if h.ledger_only {
            "Street time held"
        } else {
            "All systems live"
        },
        GOLD,
    );
    let controls = [
        ("One day", Jump(1)),
        (
            if h.ledger_only {
                "Century"
            } else {
                "One month"
            },
            Jump(if h.ledger_only { 36000 } else { 30 }),
        ),
        (
            if h.ledger_only {
                "Millennium"
            } else {
                "One year"
            },
            Jump(if h.ledger_only { 360000 } else { 360 }),
        ),
        ("Ten years", Jump(3600)),
        ("To wedding", Wedding),
        ("Stop", Cancel),
        ("Rewind jump", Rewind),
        ("Pin today", Pin),
        ("Fork pinned", Fork),
        ("Return to source", Return),
    ];
    for (i, (title, a)) in controls.into_iter().enumerate() {
        c.button(
            [27., 154. + i as f32 * 37., 184., 33.],
            title,
            History(a),
            a == Cancel && h.remaining > 0,
        );
    }
    if let Some((start, pop, cash)) = h.start {
        c.text(
            29.,
            530.,
            0,
            &format!("Day {start}   {} left", h.remaining),
            GOLD,
        );
        c.text(
            29.,
            555.,
            0,
            &format!(
                "People {:+}",
                i64::from(g.city.total.people) - i64::from(pop)
            ),
            WHITE,
        );
        c.text(
            29.,
            580.,
            0,
            &format!("Cash {:+}", w.finance.cash - cash),
            WHITE,
        );
    } else {
        c.text(29., 530., 0, &format!("Day {day}"), GOLD);
        c.text(
            29.,
            555.,
            0,
            &w.archive.parent.map_or_else(
                || "Original timeline".into(),
                |(_, d)| format!("Forked at day {d}"),
            ),
            SOFT,
        );
        c.text(29., 580., 0, "Pin before exit", SOFT);
    }
    let at = if h.earlier == 0 {
        day
    } else {
        h.earlier.min(day)
    };
    let (title, lines) = match h.page {
        1 => {
            let mut lines = vec![];
            let home = property(g);
            if let Some(id) = home {
                lines = l.summary(id, day);
                if let Some(date) = view::roof_date(&g.city, id) {
                    lines.insert(1, format!("Roof retiled on day {date}"));
                }
                if let Some(owner) = l.owner(id) {
                    let mut ancestors = l.ancestors(owner, h.offset, 4);
                    if ancestors.is_empty() {
                        ancestors = l.ancestors(owner, 0, 4)
                    }
                    if !ancestors.is_empty() {
                        lines.push("Ancestors by deed".into())
                    }
                    for p in ancestors {
                        let person = &l.people[&p];
                        lines.push(format!(
                            "{}   Day {}   {}",
                            Lineage::label(p),
                            person.since,
                            if person.adopted {
                                "Adopted"
                            } else if person.long_lived {
                                "Witness"
                            } else {
                                ""
                            }
                        ))
                    }
                }
            } else {
                lines.push("Settle homes and advance one day.".into())
            }
            // A teaching name only. Owners, adoption and dates are live register data.
            if g.training.number == 8 && g.selected.is_some() {
                if let Some(id) = home {
                    let deeds = &l.titles[&id];
                    lines.clear();
                    lines.push(format!("Birch family   /   {} deeds", deeds.len()));
                    let household = ["Rowan", "Ash", "Ivy", "Fern", "Hazel", "Reed"];
                    lines.push(format!(
                        "Today   {}   Year {}",
                        household[deeds.len().saturating_sub(1).min(5)],
                        day / 360
                    ));
                    let earlier = h.offset != 0;
                    lines.push(if earlier {
                        "First generations".into()
                    } else {
                        "Latest generations".into()
                    });
                    let first = if earlier {
                        0
                    } else {
                        deeds.len().saturating_sub(4)
                    };
                    for (index, &p) in deeds.iter().enumerate().skip(first).take(4) {
                        let person = &l.people[&p];
                        let role = if index == 0 {
                            "Founder"
                        } else if person.adopted {
                            "Adopted heir"
                        } else {
                            "Inherited"
                        };
                        let year = person.acquired.unwrap_or(person.since) / 360;
                        lines.push(format!(
                            "Year {year}   {}   {role}",
                            household[index.min(5)]
                        ));
                    }
                    lines.push(format!(
                        "{} transfers in {} years",
                        deeds.len().saturating_sub(1),
                        day / 360
                    ));
                    if h.ledger_only {
                        lines.push("Ledger projects the register.".into());
                        lines.push("Street clock held still.".into());
                    } else {
                        lines.push("Living runs streets and trade.".into());
                        lines.push("Daily events shape the town.".into());
                    }
                }
            }
            (
                home.map_or_else(
                    || "HOUSEHOLDS".into(),
                    |id| format!("PROPERTY   {}    /    LEVEL {}", id % PLANE, floor(id) + 1),
                ),
                lines,
            )
        }
        2 => {
            let mut lines = w.realms.lines();
            if let Some(d) = w.archive.conquest {
                lines.push(format!("Conquest on day {d}"))
            }
            ("REGIONAL RECORD".into(), lines)
        }
        4 => {
            let mut lines = Vec::new();
            let total = recovered(g).count();
            if let Some(r) = recovered(g).nth(h.relic) {
                lines.push(format!("{}   /   {} of {total}", r.relic(), h.relic + 1));
                lines.push(
                    r.former
                        .map_or("Ancient ruin".into(), |k| format!("Former {k:?}")),
                );
                lines.push(format!("Location {}, {}", r.at % SIDE, r.at / SIDE));
                lines.push(format!("Ruin recorded on day {}", r.founded));
                if let Some(i) = r.company {
                    lines.push(COMPANIES[i as usize].into());
                }
                if let Some(day) = r.found {
                    lines.push(format!("Found on day {day}"));
                }
                if let Some(day) = r.returned {
                    lines.push(format!("Returned on day {day}"));
                }
                lines.push(format!("+{} research", r.reward()));
            } else {
                lines.push("No relics recovered yet.".into());
                lines.push("Scout ruins in Defense.".into());
                lines.push("Keep the trail home clear.".into());
            }
            ("RECOVERED RELICS".into(), lines)
        }
        _ => (format!("MUSEUM   /   DAY {at}"), w.evidence.lines(at)),
    };
    c.text(944., 99., 0, &title, GOLD);
    for (i, line) in lines.iter().take(11).enumerate() {
        c.text(
            944.,
            130. + i as f32 * 24.,
            0,
            line,
            if i == 0 || i == 6 { GOLD } else { WHITE },
        );
    }
    let mut right = |y, label: &str, a| c.button([942., y, 307., 34.], label, History(a), false);
    match h.page {
        1 => {
            right(489., "Next household", NextHome);
            right(529., "Earlier ancestors", Ancestors);
            right(569., "To founder wedding", Wedding);
            let label = |id: Option<u64>| id.map_or_else(|| "Vacant".into(), Lineage::label);
            c.text(
                944.,
                415.,
                0,
                &format!("Leader {}    Mandate {}", label(l.leader()), l.mandate),
                GOLD,
            );
            c.text(
                944.,
                442.,
                0,
                &format!("Advisor {}", label(l.advisor)),
                SOFT,
            );
        }
        2 => {
            right(415., "Generate earlier era", Issue(Decision::Era));
            right(455., "Replace governor   -10", Issue(Decision::Governor));
            right(495., "Change treaty   -10", Issue(Decision::Treaty));
            right(535., "Reclaim castle   -10", Issue(Decision::Recover));
            c.text(
                944.,
                585.,
                0,
                &format!("Mandate {}   /   100", l.mandate),
                GOLD,
            );
        }
        4 => {
            let total = recovered(g).count();
            if total > 0 {
                right(418., "Visit site", Locate);
            }
            if total > 1 {
                right(458., "Next relic", NextRelic);
            }
            right(498., "Museum", Page(3));
        }
        _ => {
            right(418., "Recovered relics", Page(4));
            right(458., "Commemorate", Issue(Decision::Memorial));
            right(498., "Destroy library", Issue(Decision::Library));
            let loss = w.evidence.lost.unwrap_or(day);
            for (i, (label, d)) in [
                ("Before", loss.saturating_sub(1).max(1)),
                ("After", loss.saturating_add(1).min(day)),
                ("Today", 0),
            ]
            .iter()
            .enumerate()
            {
                c.button(
                    [942. + i as f32 * 104., 570., 99., 34.],
                    label,
                    History(Review(*d)),
                    h.earlier == *d,
                );
            }
            c.text(944., 545., 0, "Compare library records", GOLD);
        }
    }
}

// Include an incoming generation and the first census of unregistered homes.
fn fits(city: &City, days: u64) -> bool {
    let homes = city
        .world
        .economy
        .residents
        .values()
        .map(|p| p.home)
        .collect::<std::collections::BTreeSet<_>>()
        .len() as u64;
    city.world.lineage.people.len() as u64 + homes * 2 * (days.div_ceil(30 * 360) + 1) <= 150_000
}

#[test]
fn living_history_keeps_households_and_the_full_street_clock() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let a = tile(44, 46).unwrap();
    g.city.author(creator::Action::Village, a, a).unwrap();
    while g.city.day() < 4 {
        g.city.step();
    }
    let original = g.city.world.clone();
    let mut reference = g.city.clone();
    g.act(History(Toggle));
    g.act(History(Jump(360)));
    while g.history.remaining > 0 {
        g.history_tick();
    }
    while reference.day() < 364 {
        reference.step();
    }
    assert_eq!(g.city.day(), 364);
    assert!(g.city.world == reference.world && !g.city.world.finance.unlimited);
    assert!(g.city.world.economy.conserved() && g.city.valid_finance());
    let data = g.city.encode().unwrap();
    reference.restore(&data).unwrap();
    assert!(reference.world == g.city.world);
    g.act(History(Rewind));
    assert!(g.city.world == original);
}
#[test]
fn history_stops_and_cancels() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.act(History(Toggle));
    g.act(History(Issue(Decision::Era)));
    assert_eq!(g.city.world.realms.eras.len(), 1);
    g.city
        .edit(tile(41, 48).unwrap(), tile(51, 48).unwrap(), Road);
    g.city
        .edit(tile(43, 49).unwrap(), tile(47, 50).unwrap(), Homes);
    for _ in 0..30 {
        g.city.step();
    }
    g.act(History(Jump(1)));
    while g.history.remaining > 0 {
        g.history_tick();
    }
    g.act(History(Wedding));
    while g.history.remaining > 0 {
        g.history_tick();
    }
    assert_eq!(g.city.day(), 9);
    assert_eq!(g.history.remaining, 0);
    assert_eq!(g.city.world.ticks, 480 + 7 * 720);
    g.act(History(Rewind));
    assert_eq!(g.city.day(), 2);
    let saved = g.city.world.ticks;
    g.act(History(Mode));
    g.act(History(Jump(36000)));
    g.history_tick();
    assert!(g.history.remaining > 0);
    g.act(History(Cancel));
    let day = g.city.day();
    g.history_tick();
    assert_eq!(day, g.city.day());
    assert!(g.paused);
    assert_eq!(g.city.world.ticks, saved);
}

#[test]
fn museum_visits_only_returned_relics_without_changing_the_town() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let street = tile(44, 48).unwrap();
    g.city.edit(street, street + 18, Road);
    g.city.edit(street + SIDE, street + SIDE + 18, Homes);
    for _ in 0..32 {
        g.city.step();
    }
    for _ in 0..2 {
        g.city.scout_ruin().unwrap();
    }
    g.act(History(Toggle));
    g.act(History(Page(4)));
    g.act(History(Locate));
    assert!(g.selected.is_none());
    for _ in 0..400 {
        g.city.step();
    }
    let ids: Vec<_> = recovered(&g).map(|r| r.at).collect();
    assert_eq!(ids.len(), 2);
    let original = g.city.world.clone();
    for site in [ids[0], ids[1], ids[0]] {
        g.act(History(Locate));
        assert_eq!(g.selected, Some(site));
        g.act(History(NextRelic));
    }
    assert!(original == g.city.world);
}
