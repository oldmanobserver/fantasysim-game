//! Daily snapshots of living street residents. IDs are never recycled.
//! Historical projections hold the last street sample and inventories fixed.
use super::*;

const KEEP: usize = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Event {
    Home(Id),
    FormerHome(Id),
    Job(Id),
    Left(Id),
    Friend(u64),
    Farewell(u64),
    Hungry,
    Fed,
    Gave(u64),
    Received(u64),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    home: Id,
    job: Option<Id>,
    hungry: bool,
    friend: Option<u64>,
    events: VecDeque<(u64, Event)>,
}
impl Page {
    fn note(&mut self, day: u64, event: Event) {
        if self.events.len() == KEEP {
            self.events.pop_front();
        }
        self.events.push_back((day, event));
    }
    fn record(&mut self, day: u64, job: Option<Id>, hungry: bool) {
        if self.job != job {
            if let Some(id) = self.job {
                self.note(day, Event::Left(id));
            }
            if let Some(id) = job {
                self.note(day, Event::Job(id));
            }
            self.job = job;
        }
        if self.hungry != hungry {
            self.note(day, if hungry { Event::Hungry } else { Event::Fed });
            self.hungry = hungry;
        }
    }
}

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journals {
    last_tick: u64,
    pages: BTreeMap<u64, Page>,
    shared: u64,
}

impl Journals {
    pub(super) fn moved(&mut self, id: u64, dest: Id, day: u64) {
        if let Some(page) = self.pages.get_mut(&id) {
            for (_, event) in &mut page.events {
                if let Event::Home(old) = *event {
                    *event = Event::FormerHome(old);
                }
            }
            page.home = dest;
            page.note(day, Event::Home(dest));
        }
    }
    pub(super) fn entries(&self) -> usize {
        self.pages.len()
    }
}
fn memory(event: Event) -> String {
    use Event::*;
    let text = match event {
        FormerHome(h) => format!("Former home {h}"),
        Home(h) => format!("Home {h}"),
        Job(j) => format!("Started at {j}"),
        Left(j) => format!("Left post {j}"),
        Friend(f) => format!("Met {}", name(f)),
        Farewell(f) => format!("Lost touch #{f}"),
        Hungry => "Short of food".into(),
        Fed => "Pantry refilled".into(),
        Gave(f) => format!("Fed {}", name(f)),
        Received(f) => format!("Meal from #{f}"),
    };
    text
}
fn name(id: u64) -> String {
    let given = [
        "Aster", "Rowan", "Sage", "Pip", "Elm", "Juno", "Ivy", "Finch", "Otis", "Ash", "Bram",
        "Rue", "Lark", "Nell", "Kit", "Sorrel",
    ];
    format!("{} #{id}", given[id as usize % given.len()])
}

impl City {
    pub(super) fn journals_day(&mut self) {
        let ticks = self.world.ticks;
        if ticks % 720 != 480 || ticks <= self.world.journals.last_tick {
            return;
        }
        let day = self.day();
        let mut journal = std::mem::take(&mut self.world.journals);
        journal.last_tick = ticks;
        let people = &self.world.economy.residents;
        let civic: BTreeMap<_, _> = self
            .world
            .services
            .sites
            .iter()
            .flat_map(|(&site, s)| s.workers.iter().map(move |&id| (id, site)))
            .collect();
        journal.pages.retain(|id, _| people.contains_key(id));
        // Each street tile has a single waiting contact. Pairing considers at
        // most five tiles per walker even in crowded markets.
        let mut waiting = BTreeMap::<(Id, Id), u64>::new();
        for (&id, r) in people {
            let page = journal.pages.entry(id).or_insert_with(|| Page {
                home: r.home,
                job: None,
                hungry: false,
                friend: None,
                events: VecDeque::from([(day, Event::Home(r.home))]),
            });
            page.record(
                day,
                r.job.or_else(|| civic.get(&id).copied()),
                self.hungry(r.home),
            );
            if let Some(peer) = page.friend {
                if people.contains_key(&peer) {
                    continue;
                }
                page.note(day, Event::Farewell(peer));
                page.friend = None;
            }
            let Some(net) = self.district(r.home) else {
                continue;
            };
            if self.network[r.at as usize] != net || self.on_duty(id) {
                continue;
            }
            let met = std::iter::once(r.at).chain(adjacent(r.at)).find_map(|at| {
                let &other = waiting.get(&(net, at))?;
                (people[&other].home != r.home).then_some((at, other))
            });
            if let Some((at, other)) = met {
                waiting.remove(&(net, at));
                for (a, b) in [(id, other), (other, id)] {
                    let page = journal.pages.get_mut(&a).unwrap();
                    page.friend = Some(b);
                    page.note(day, Event::Friend(b));
                }
            } else {
                waiting.entry((net, r.at)).or_insert(id);
            }
        }
        if self.world.society.relief {
            let pairs: Vec<_> = journal
                .pages
                .iter()
                .filter_map(|(&a, p)| p.friend.filter(|&b| a < b).map(|b| (a, b)))
                .collect();
            for (a, b) in pairs {
                let (giver, taker) = if journal.pages[&a].hungry {
                    (b, a)
                } else {
                    (a, b)
                };
                let from = journal.pages[&giver].home;
                let to = journal.pages[&taker].home;
                if !self.hungry(to)
                    || self.district(from).is_none()
                    || self.district(from) != self.district(to)
                    || self.world.economy.stock[&from] <= self.family(from).0
                {
                    continue;
                }
                *self.world.economy.stock.get_mut(&from).unwrap() -= 1;
                *self.world.economy.stock.get_mut(&to).unwrap() += 1;
                journal.shared = journal.shared.saturating_add(1);
                journal
                    .pages
                    .get_mut(&giver)
                    .unwrap()
                    .note(day, Event::Gave(taker));
                journal
                    .pages
                    .get_mut(&taker)
                    .unwrap()
                    .note(day, Event::Received(giver));
            }
        }
        self.world.journals = journal;
    }
    pub fn valid_journals(&self) -> bool {
        let j = &self.world.journals;
        let next = self.world.economy.next_id;
        // Demolition can leave yesterday's entry until the next live midnight.
        j.last_tick <= self.world.ticks
            && (j.last_tick == 0 && j.pages.is_empty() || j.last_tick % 720 == 480)
            && j.pages.len() <= SIZE as usize * 6
            && j.pages.iter().all(|(&id, p)| {
                let peer = |n| n > 0 && n <= next && n != id;
                id > 0
                    && id <= next
                    && p.home < SIZE
                    && p.job.is_none_or(|s| s < SIZE)
                    && self
                        .world
                        .economy
                        .residents
                        .get(&id)
                        .is_none_or(|r| r.home == p.home)
                    && p.friend.is_none_or(|f| {
                        peer(f)
                            && j.pages
                                .get(&f)
                                .is_some_and(|q| q.friend == Some(id) && q.home != p.home)
                    })
                    && (1..=KEEP).contains(&p.events.len())
                    && p.events.iter().map(|e| e.0).is_sorted()
                    && p.events.iter().all(|&(day, event)| {
                        day > 0
                            && day <= self.day()
                            && match event {
                                Event::Home(site) => site == p.home,
                                Event::FormerHome(site) | Event::Job(site) | Event::Left(site) => {
                                    site < SIZE
                                }
                                Event::Friend(f)
                                | Event::Farewell(f)
                                | Event::Gave(f)
                                | Event::Received(f) => peer(f),
                                _ => true,
                            }
                    })
            })
    }

    pub fn street_story(&self, id: u64) -> Option<(String, Option<String>)> {
        self.world.economy.residents.get(&id)?;
        let last = self
            .world
            .journals
            .pages
            .get(&id)
            .and_then(|p| p.events.back())
            .map(|&(day, event)| format!("D{day}  {}", memory(event)));
        Some((name(id), last))
    }
    pub fn journal_id(&self, home: Option<Id>, index: usize) -> Option<u64> {
        let residents = &self.world.economy.residents;
        let home = home.filter(|&h| h < SIZE).map(|h| self.root(h));
        if let Some(h) = home {
            let ids: Vec<_> = residents
                .iter()
                .filter_map(|(&id, r)| (r.home == h).then_some(id))
                .collect();
            if !ids.is_empty() {
                return Some(ids[index % ids.len()]);
            }
        }
        if residents.is_empty() {
            return None;
        }
        residents.keys().nth(index % residents.len()).copied()
    }
    pub fn journal_lines(&self, home: Option<Id>, index: usize) -> Vec<String> {
        let Some(id) = self.journal_id(home, index) else {
            return vec!["Waiting for new residents".into()];
        };
        let r = &self.world.economy.residents[&id];
        let mut lines = vec![
            format!("{}   Home {}", name(id), r.home),
            format!("Now   {}", self.activity(id)),
            if let Some(job) = r.job {
                let hours = economy::shift(id, self.world.economy.short_shifts);
                format!(
                    "{} {job}   {:02}:00 - {:02}:00",
                    match self.world.lots.get(&job).map(|l| l.kind) {
                        Some(Use::Farms) => "Farm",
                        Some(Use::Commerce) => "Market",
                        Some(Use::Industry) => "Workshop",
                        _ => "Post",
                    },
                    hours.start / 60,
                    hours.end / 60
                )
            } else {
                "No regular shift".into()
            },
            format!("Evenings out   {}", r.leisure_visits),
            format!("Extra farm meals   {}", self.world.economy.shift_harvest),
            format!("Meals shared in Vale {}", self.world.journals.shared),
        ];
        lines.splice(1..1, self.life_lines(id, r));
        let Some(p) = self.world.journals.pages.get(&id) else {
            lines.push("Check after a live midnight".into());
            return lines;
        };
        lines.push(p.friend.map_or_else(
            || "No close friend yet".into(),
            |f| format!("Friend {}", name(f)),
        ));
        lines.push(
            p.job
                .map_or_else(|| "No recorded post".into(), |s| format!("Last post {s}")),
        );
        lines.push("Latest memories".into());
        for &(day, event) in p.events.iter().rev() {
            let text = memory(event);
            lines.push(format!("D{day}   {text}"));
        }
        lines
    }
}

pub fn journals_check() -> Result<serde_json::Value, String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let road = tile(14, 35).unwrap();
    c.edit(road, road + 8, Road);
    c.edit(road + SIDE, road + SIDE + 1, Homes);
    while c.world.ticks < 1199 {
        c.step();
    }
    let (&a, page) = c
        .world
        .journals
        .pages
        .iter()
        .find(|(_, p)| p.friend.is_some())
        .ok_or("No street encounter")?;
    let b = page.friend.unwrap();
    let home = page.home;
    let target = c.world.journals.pages[&b].home;
    // Place one surplus meal in the donor pantry and book its source.
    let amount = c.family(home).0 + 1;
    *c.world
        .economy
        .stock
        .get_mut(&home)
        .ok_or("Missing pantry")? += amount;
    c.world.economy.produced += u64::from(amount);
    let save = c.encode()?;
    let mut control = c.clone();
    control.society_action(society::Action::Relief)?;
    control.step();
    let mut cut = c.clone();
    let gate = cut.door(target).ok_or("No front door")?;
    cut.edit(gate, gate, Erase);
    cut.step();
    if control.world.journals.shared != 0 || cut.world.journals.shared != 0 {
        return Err("Sharing crossed a policy or network boundary".into());
    }
    c.step();
    let state = &c.world.journals;
    if state.shared != 1
        || !c.world.economy.conserved()
        || !c.valid_journals()
        || !state.pages[&a].events.contains(&(c.day(), Event::Gave(b)))
        || !state.pages[&b]
            .events
            .contains(&(c.day(), Event::Received(a)))
    {
        return Err("Missing local meal or journal entry".into());
    }
    let expected = c.encode()?;
    c.restore(&save)?;
    c.step();
    if expected != c.encode()? {
        return Err("Individual history replay drift".into());
    }
    let snapshot = c.world.journals.clone();
    c.project(30, None);
    if c.world.journals != snapshot {
        return Err("Street memories advanced in projection".into());
    }
    Ok(
        serde_json::json!({"replay":true,"resident":a,"friend":b,"shared":snapshot.shared,"pages":snapshot.pages.len()}),
    )
}

#[test]
fn contact_meals_are_local_and_replayable() {
    journals_check().unwrap();
}

#[test]
fn bounded_work_and_hardship_changes() {
    let mut p = Page {
        home: 1,
        job: None,
        hungry: false,
        friend: None,
        events: VecDeque::new(),
    };
    for day in 1..40 {
        p.record(day, Some(day as Id + 1), day % 2 == 1);
    }
    assert_eq!(p.events.len(), KEEP);
    assert_eq!(p.events.back(), Some(&(39, Event::Hungry)));
    assert!(p.events.contains(&(39, Event::Left(39))));
    assert!(p.events.contains(&(39, Event::Job(40))));
}
