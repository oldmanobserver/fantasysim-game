//! Free Build history. Project in short batches so the UI stays responsive.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use lineage::Lineage;
use std::io::{Read, Write};
use Action::*;
use Button::History;

#[derive(Default)]
pub(super) struct Menu {
    pub(super) page: u8,
    remaining: u64,
    wedding: Option<u64>,
    offset: usize,
    earlier: u64,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Toggle,
    Page(u8),
    NextHome,
    Ancestors,
    Review(u64),
    Jump(u64),
    Wedding,
    Cancel,
    Issue(Decision),
    Pin,
    Fork,
    Return,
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

// Keep pinned history and the source timeline separate from normal quicksaves.
fn snapshot(city: &City, slot: &str) -> Result<(), String> {
    let data = city.encode()?;
    let mut check = City::new(city.world.seed, city.capacity);
    check.civic = city.civic;
    check.restore(&data)?;
    let dir = directory();
    let stage = dir.join("history.part");
    let write = || -> std::io::Result<()> {
        fs::create_dir_all(&dir)?;
        let mut f = fs::File::create(&stage)?;
        f.write_all(&data)?;
        f.sync_all()?;
        drop(f);
        if fs::read(&stage)? != data {
            return Err(std::io::Error::other("Verification failed"));
        }
        fs::rename(stage, dir.join(slot))
    };
    write().map_err(|_| "Could not write history. Check disk space.".to_string())
}
fn load(city: &mut City, source: bool) -> Result<(), String> {
    let file = directory().join(if source { "source.sav" } else { "pinned.sav" });
    let mut data = Vec::new();
    fs::File::open(file)
        .and_then(|f| f.take(64_000_001).read_to_end(&mut data))
        .map_err(|_| "No readable checkpoint in this slot")?;
    let mut next = City::new(city.world.seed, city.capacity);
    next.civic = city.civic;
    if source {
        next.restore(&data)?
    } else {
        next.fork(&data)?;
        snapshot(city, "source.sav")?;
    }
    *city = next;
    Ok(())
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
                    if !fits(&self.city, 365) {
                        self.message = "Archive full. Try a smaller settlement.".into();
                        return;
                    }
                    self.history.remaining = 365;
                    self.history.wedding = Some(id);
                } else {
                    self.message = "First register a household by advancing a day.".into()
                }
            }
            Cancel => self.message = "Stopped at the last complete day.".into(),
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
                    snapshot(&self.city, "pinned.sav")
                } else {
                    load(&mut self.city, a == Return)
                };
                self.message = match result {
                    Err(s) => s,
                    Ok(()) if a == Pin => {
                        format!("Pinned day {} in the history slot.", self.city.day())
                    }
                    Ok(()) => {
                        self.selected = None;
                        self.history.offset = 0;
                        self.history.earlier = 0;
                        self.refresh();
                        if a == Fork {
                            "New branch. Return restores the source timeline."
                        } else {
                            "Source restored."
                        }
                        .into()
                    }
                };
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
    c.text(29., 98., 0, "PROJECT HISTORY", GOLD);
    c.text(29., 121., 0, "Street time held", SOFT);
    for (i, (label, a)) in [
        ("One day", Jump(1)),
        ("Ten years", Jump(3650)),
        ("Century", Jump(36500)),
        ("Millennium", Jump(365000)),
        ("To wedding", Wedding),
        ("Stop", Cancel),
    ]
    .iter()
    .enumerate()
    {
        c.button(
            [27., 146. + i as f32 * 39., 184., 34.],
            label,
            History(*a),
            *a == Cancel && h.remaining > 0,
        )
    }
    c.text(
        29.,
        384.,
        0,
        &if h.remaining > 0 {
            format!("{} days left", h.remaining)
        } else {
            format!("{} days projected", w.archive.projected)
        },
        WHITE,
    );
    c.text(29., 420., 0, "CHECKPOINTS", GOLD);
    c.text(
        29.,
        443.,
        0,
        &w.archive.parent.map_or_else(
            || "Original timeline".into(),
            |(_, d)| format!("Forked at day {d}"),
        ),
        SOFT,
    );
    for (i, (title, a)) in [
        ("Pin today", Pin),
        ("Fork pinned", Fork),
        ("Return to source", Return),
    ]
    .iter()
    .enumerate()
    {
        c.button(
            [27., 469. + i as f32 * 40., 184., 35.],
            title,
            History(*a),
            false,
        );
    }
    c.text(29., 594., 0, "One slot per action", SOFT);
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
        _ => {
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
    city.world.lineage.people.len() as u64 + homes * 2 * (days.div_ceil(30 * 365) + 1) <= 150_000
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
    g.history_tick();
    g.act(History(Wedding));
    g.history_tick();
    assert_eq!(g.city.day(), 9);
    assert_eq!(g.history.remaining, 0);
    g.act(History(Jump(36500)));
    g.history_tick();
    assert!(g.history.remaining > 0);
    g.act(History(Cancel));
    let day = g.city.day();
    g.history_tick();
    assert_eq!(day, g.city.day());
    assert!(g.paused);
    assert_eq!(g.city.world.ticks, 30);
}
