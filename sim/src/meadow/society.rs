//! Autonomous household choices in the street simulation, plus regional councils.
//! Historical projections keep local route, job and stock snapshots frozen.
use super::*;
use services::Kind;
#[path = "households.rs"]
mod households;
use households::Needs;
#[path = "population.rs"]
mod population;
pub(in crate::meadow) use population::Party;
pub use population::Passport;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Charter,
    Border,
    Welcome,
    Compact,
    Tension,
    Relief,
    Training,
    Vote,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Event {
    Arrival,
    Applicant,
    Departure,
    Strike,
    Reopen,
    Friendship,
    Apprentice,
    Election,
    Truce,
    Dispute,
    Donation,
    PayrollFund,
    Transfer,
    Prosperity,
}
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Circle {
    friend: Option<Id>,
    confidence: u32,
    skill: u32,
    wealth: i64,
    distress: u16,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Society {
    population: population::Population,
    needs: BTreeMap<Id, Needs>,
    grants: bool,
    circles: BTreeMap<Id, Circle>,
    arrivals: BTreeMap<Id, u64>,
    applicant: Option<(Id, u64)>,
    closed: BTreeMap<Id, u64>,
    news: VecDeque<(u64, Event, Id)>,
    elected: bool,
    open_border: bool,
    tension: bool,
    train: bool,
    pub(super) relief: bool,
    representative: Option<Id>,
    trust: u32,
    affinity: u32,
    role_changes: u64,
    pacts: u64,
    next_vote: u64,
    strikes: u64,
    moves: u64,
    /// Cumulative guest arrivals and returns. A displaced guest loses the
    /// host address but still counts toward the original arrival balance.
    #[serde(default)]
    pub(super) haven_traffic: [u64; 2],
    last_tick: u64,
}
impl Default for Society {
    fn default() -> Self {
        Self {
            population: Default::default(),
            needs: BTreeMap::new(),
            grants: false,
            circles: BTreeMap::new(),
            arrivals: BTreeMap::new(),
            applicant: None,
            closed: BTreeMap::new(),
            news: VecDeque::new(),
            elected: true,
            open_border: true,
            tension: false,
            train: false,
            relief: true,
            representative: None,
            trust: 65,
            affinity: 55,
            role_changes: 0,
            pacts: 0,
            next_vote: 7,
            strikes: 0,
            moves: 0,
            haven_traffic: [0; 2],
            last_tick: 0,
        }
    }
}
impl Society {
    pub(super) fn embargo(&self) -> bool {
        self.tension && self.affinity < 30
    }
    pub fn arrival(&self, id: Id) -> u32 {
        u32::from(self.arrivals.contains_key(&id))
    }
    pub fn open(&self, id: Id) -> bool {
        !self.closed.contains_key(&id)
    }
    pub(super) fn retain_sites(&mut self, sites: &BTreeMap<Id, Use>) {
        self.needs.retain(|id, _| sites.get(id) == Some(&Homes));
        self.applicant = self
            .applicant
            .filter(|(id, _)| sites.get(id) == Some(&Homes));
        if !self.arrivals.is_empty() {
            self.arrivals.retain(|id, _| sites.get(id) == Some(&Homes))
        }
        if !self.closed.is_empty() {
            self.closed
                .retain(|id, _| matches!(sites.get(id), Some(Industry | Commerce)))
        }
    }
    // A regular can introduce a guest to their household network. Preserve
    // the first friendship until it becomes inaccessible.
    pub(super) fn introduce(&mut self, home: Id, other: Id, day: u64) {
        if !self.circles.contains_key(&other) {
            return;
        }
        if let Some(circle) = self.circles.get_mut(&home) {
            if circle.friend.is_none() {
                circle.friend = Some(other);
                self.post(day, Event::Friendship, home);
            } else if circle.friend == Some(other) {
                circle.confidence = (circle.confidence + 1).min(100);
            }
        }
    }
    fn post(&mut self, d: u64, e: Event, id: Id) {
        if self.news.len() >= 32 {
            self.news.pop_front();
        }
        self.news.push_back((d, e, id));
    }
    pub(super) fn resolve(&mut self, d: u64, politics: &mut politics::Politics) {
        self.representative = politics.ballot(
            d,
            self.elected,
            self.circles
                .iter()
                .map(|(&id, c)| (id, c.wealth, c.confidence, c.skill)),
        );
        if let Some(id) = self.representative {
            self.post(d, Event::Election, id)
        }
        self.next_vote = d + 30;
    }
}
impl City {
    pub fn society_action(&mut self, a: Action) -> Result<&'static str, String> {
        use Action::*;
        let day = self.day();
        if a == Compact
            && (self.world.realms.founded.is_none()
                || self
                    .world
                    .realms
                    .treaties
                    .last()
                    .is_some_and(|t| t.day >= day)
                || self.world.lineage.mandate < 10
                || self.world.lineage.leader().is_none())
        {
            return Err("Needs an active leader, 10 mandate and a free treaty day.".into());
        }
        if a == Vote && self.world.society.circles.is_empty() {
            return Err("No registered households. Wait for the next week.".into());
        }
        self.checkpoint();
        if a == Compact {
            self.decide(Decision::Treaty);
        }
        let s = &mut self.world.society;
        let msg = match a {
            Charter => {
                s.elected = !s.elected;
                s.resolve(day, &mut self.world.politics);
                if s.elected {
                    "Council gives priority to poor households."
                } else {
                    "Merchant guild gives priority to payroll rescue."
                }
            }
            Welcome => {
                s.grants = !s.grants;
                if s.grants {
                    "Each new host receives 40 crowns if funded."
                } else {
                    "Settling grants paused."
                }
            }
            Border => {
                s.open_border = !s.open_border;
                if !s.open_border {
                    s.applicant = None
                }
                "Existing residents keep their homes."
            }
            Compact => {
                s.affinity = (s.affinity + 24).min(100);
                s.pacts += 1;
                s.post(day, Event::Truce, SIZE);
                "New charter signed with Haven."
            }
            Tension => {
                s.tension = !s.tension;
                if !s.tension {
                    s.affinity = s.affinity.max(50)
                }
                if s.tension {
                    "Below 30% relations, exports and immigration pause."
                } else {
                    "Peace restored. Trade restrictions lifted."
                }
            }
            Relief => {
                s.relief = !s.relief;
                if s.relief {
                    "Mutual aid on. Friends and affluent homes can share savings."
                } else {
                    "Voluntary aid paused."
                }
            }
            Training => {
                s.train = !s.train;
                if s.train {
                    "20 crowns per class. Skilled workers can earn bonuses."
                } else {
                    "Public classes paused. Jobs still build skills."
                }
            }
            Vote => {
                s.resolve(day, &mut self.world.politics);
                "Government convened."
            }
        };
        Ok(msg)
    }
    fn regional_council(&mut self, d: u64) {
        let w = &mut self.world;
        if w.realms.founded.is_none() {
            return;
        }
        let s = &mut w.society;
        let aid = w.realms.treaties.last().is_some_and(|t| t.aid);
        if s.tension && !aid {
            s.affinity = s.affinity.saturating_sub(13);
            if s.affinity <= 24 && w.realms.negotiate(d) {
                s.pacts += 1;
                s.post(d, Event::Dispute, SIZE)
            }
        } else {
            s.affinity = (s.affinity + if aid { 8 } else { 2 }).min(100);
            if aid && s.tension && s.affinity >= 64 && w.realms.negotiate(d) {
                s.pacts += 1;
                s.post(d, Event::Truce, SIZE);
            }
        }
    }
    // An unexpected visitor may take a mat. Do not place a second guest
    // with a family already struggling to make permanent sleeping space.
    fn can_welcome_guest(&self, home: Id) -> bool {
        let residents = self.family(home).0;
        residents < self.household_limit(home)
            && residents <= self.room(home)
            && self.crowding(home).0 == 0
    }
    fn applications(&mut self, day: u64) {
        if self.world.independent {
            return;
        }
        let w = &self.world;
        let s = &w.society;
        if !s.open_border || s.embargo() || w.realms.haven_population <= 25 || s.applicant.is_some()
        {
            return;
        }
        let candidate = w
            .finance
            .households
            .iter()
            .filter(|(id, a)| {
                !s.arrivals.contains_key(id)
                    && self.can_welcome_guest(**id)
                    && (a.cash >= 30 || (s.grants && w.finance.available() >= 40))
                    && s.needs.get(id).is_some_and(Needs::willing)
                    && self.district(**id).is_some()
            })
            .max_by_key(|(id, a)| {
                let score = s.circles.get(id).map_or(50, |h| h.confidence + h.skill);
                i64::from(score + s.needs[*id].joy + self.appeal(**id))
                    - i64::from(self.family(**id).0 >= self.room(**id)) * 40
                    + a.wages.min(24)
                    + i64::from(!self.hungry(**id)) * 20
            })
            .map(|(&id, _)| id);
        if let Some(home) = candidate {
            self.world.society.applicant = Some((home, day));
            self.world.society.post(day, Event::Applicant, home)
        }
    }
    fn visiting_family(&mut self, d: u64) -> bool {
        let w = &self.world;
        let s = &w.society;
        let depart = s.arrivals.iter().find_map(|(&home, &rid)| {
            let r = w.economy.residents.get(&rid)?;
            ((s.circles.get(&home)?.distress >= 2
                || s.needs.get(&home).is_some_and(|h| h.strain >= 3))
                && r.job.is_none()
                && r.basket == 0)
                .then_some((home, rid))
        });
        if let Some((home, rid)) = depart {
            if !self.on_duty(rid)
                && self.institution_job(rid).is_none()
                && !self.estate_workers().contains(&rid)
            {
                let w = &mut self.world;
                w.economy.residents.remove(&rid);
                w.society.arrivals.remove(&home);
                w.realms.haven_population = (w.realms.haven_population + 1).min(600);
                w.society.haven_traffic[1] += 1;
                w.society.post(d, Event::Departure, home);
                w.society.moves += 1;
                return true;
            }
            return false;
        }
        if !s.open_border
            || s.affinity < 30
            || w.realms.haven_population <= 25
            || w.economy.next_id >= u64::MAX / 2
        {
            return false;
        }
        let Some((home, since)) = s.applicant else {
            return false;
        };
        if since + 2 > d {
            return false;
        }
        self.world.society.applicant = None;
        let Some(net) = self.district(home) else {
            return false;
        };
        let grant = self.world.society.grants && self.world.finance.available() >= 40;
        if self
            .world
            .society
            .needs
            .get(&home)
            .is_none_or(|n| !n.willing())
            || self
                .world
                .finance
                .households
                .get(&home)
                .is_none_or(|a| a.cash < 30 && !grant)
            || !self.can_welcome_guest(home)
            || self
                .world
                .society
                .circles
                .get(&home)
                .is_none_or(|h| h.confidence < 45)
        {
            return false;
        }
        // The visitor enters at a connected approach and walks to the host.
        let front = self.world.plots[&home].front;
        let at = self
            .world
            .lots
            .iter()
            .filter_map(|(&id, l)| {
                (l.kind.road() && self.network[id as usize] == net && floor(id) == floor(home))
                    .then_some(id)
            })
            .max_by_key(|i| (i % SIDE).abs_diff(front % SIDE) + (i / SIDE).abs_diff(front / SIDE))
            .unwrap_or(front);
        let ancestry = self.arriving_roots(
            home,
            self.world.economy.next_id + 1,
            self.world.economy.all_peoples,
        );
        let w = &mut self.world;
        w.economy.next_id += 1;
        let rid = w.economy.next_id;
        w.economy.residents.insert(
            rid,
            Resident {
                ancestry,
                home,
                job: None,
                at,
                next: at,
                shopping: false,
                target: Some(home),
                blocked: false,
                basket: 0,
                leisure: false,
                leisure_day: 0,
                leisure_visits: 0,
            },
        );
        if grant {
            if w.finance.unlimited {
                w.finance.outside -= 40;
            } else {
                w.finance.cash -= 40;
            }
            w.finance.households.get_mut(&home).unwrap().cash += 40;
        }
        w.society.arrivals.insert(home, rid);
        w.realms.haven_population -= 1;
        w.society.moves += 1;
        w.society.haven_traffic[0] += 1;
        w.society.post(d, Event::Arrival, home);
        true
    }

    fn weekly_households(&mut self, d: u64) {
        let paid = self.world.society.train
            && self.world.finance.available() >= 20
            && !self.world.finance.households.is_empty();
        if paid {
            self.finance_charge(20);
        }
        let mut classes = BTreeMap::<Id, u32>::new();
        for site in self.world.services.sites.values().filter(|s| s.served != 0) {
            let Some(road) = site.road else { continue };
            let district = self.network[road as usize];
            if district != SIZE {
                *classes.entry(district).or_default() += match site.kind {
                    Kind::University => 3,
                    Kind::Guild => 2,
                    Kind::Library => 1,
                    _ => 0,
                }
            }
        }
        for (&net, district) in &self.districts {
            if net != SIZE && district.staffed[4] > 0 {
                *classes.entry(net).or_default() += 1
            }
        }
        let mut districts = BTreeMap::<Id, Vec<Id>>::new();
        let mut active = BTreeMap::new();
        for &id in self.world.finance.households.keys() {
            if !self
                .world
                .lots
                .get(&id)
                .is_some_and(|l| l.built() && l.kind == Homes)
            {
                continue;
            }
            let net = self.district(id).unwrap_or(SIZE);
            if net != SIZE {
                districts.entry(net).or_default().push(id)
            }
            active.insert(id, (net, !self.hungry(id)));
        }
        let w = &mut self.world;
        let s = &mut w.society;
        let mut relations = BTreeMap::new();
        for houses in districts.values() {
            if houses.len() < 2 {
                continue;
            }
            for (i, &home) in houses.iter().enumerate() {
                relations.insert(home, houses[(i + 1) % houses.len()]);
            }
        }
        let mut next = BTreeMap::new();
        for (id, (net, food)) in active {
            let a = &w.finance.households[&id];
            let mut circle = s.circles.remove(&id).unwrap_or_default();
            if circle.wealth < 200 && a.cash >= 200 {
                s.post(d, Event::Prosperity, id)
            }
            circle.wealth = a.cash;
            let friend = circle
                .friend
                .filter(|friend| {
                    net != SIZE
                        && w.finance.households.contains_key(friend)
                        && w.plots
                            .get(friend)
                            .is_some_and(|plot| self.network[plot.front as usize] == net)
                        && w.lots
                            .get(friend)
                            .is_some_and(|lot| lot.kind == Homes && lot.built())
                })
                .or_else(|| relations.get(&id).copied());
            if friend.is_some() && friend != circle.friend {
                s.post(d, Event::Friendship, id)
            }
            circle.friend = friend;
            let kin = w
                .lineage
                .owner(id)
                .and_then(|i| w.lineage.people.get(&i))
                .is_some_and(|p| p.heir.is_some() || p.spouse.is_some());
            // Inherited, maintained estates can sway a close council election.
            let standing = w
                .finance
                .housing
                .as_ref()
                .map_or(0, |m| m.prestige(id) + m.patron_bonus(id));
            let factors = 24
                + standing
                + u32::from(net != SIZE) * 18
                + u32::from(food) * 14
                + u32::from(a.cash > 30) * 16
                + u32::from(kin) * 6
                + u32::from(friend.is_some()) * 8
                + w.ambitions.happiness / 5;
            circle.confidence = factors
                .saturating_sub(w.finance.tax + u32::from(w.finance.arrears > 0) * 12)
                .min(100);
            if let Some(profile) = s.needs.get(&id).filter(|n| n.day > 0) {
                circle.confidence = (circle.confidence * 2 + profile.joy) / 3;
            }
            circle.distress = if circle.confidence < 30 {
                circle.distress.saturating_add(1)
            } else {
                0
            };
            let before = circle.skill;
            circle.skill = (circle.skill
                + u32::from(a.wages > 0) * 3
                + classes.get(&net).copied().unwrap_or_default().min(7)
                + u32::from(paid) * 4)
                .min(100);
            if before < 20 && circle.skill >= 20 {
                s.post(d, Event::Apprentice, id)
            }
            next.insert(id, circle);
        }
        s.circles = next;
        if s.circles.is_empty() {
            s.representative = None;
            return;
        }
        s.trust = s.circles.values().map(|h| h.confidence).sum::<u32>() / s.circles.len() as u32;
        if d >= s.next_vote
            || s.representative
                .is_none_or(|id| !s.circles.contains_key(&id))
        {
            s.resolve(d, &mut w.politics)
        }
        if s.relief {
            // Under a merchant charter, the chair saves one struggling
            // workshop per session before workers decide whether to walk out.
            if !s.elected {
                if let Some(chair) = s.representative {
                    let donor = w.finance.households.get_mut(&chair).unwrap();
                    if donor.cash >= 150 {
                        if let Some((&firm, account)) =
                            w.finance.firms.iter_mut().find(|(_, a)| a.cash < 11)
                        {
                            donor.cash -= 77;
                            account.cash += 77;
                            s.post(d, Event::PayrollFund, firm)
                        }
                    }
                }
            }
            // Friends grant aid from their own funds. In a council charter an
            // elected representative can appeal beyond the immediate circle.
            let mut donations = 0;
            for (&id, h) in &s.circles {
                if h.wealth > 25 {
                    continue;
                }
                let donor = h
                    .friend
                    .filter(|other| w.finance.households[other].cash >= 85)
                    .or_else(|| {
                        s.representative
                            .filter(|i| s.elected && w.finance.households[i].cash >= 85)
                    });
                if let Some(friend) = donor {
                    w.finance.households.get_mut(&friend).unwrap().cash -= 10;
                    w.finance.households.get_mut(&id).unwrap().cash += 10;
                    donations += 1;
                }
            }
            if donations > 0 {
                s.post(d, Event::Donation, s.representative.unwrap_or(SIZE))
            }
        }
    }
    fn workplaces(&mut self, d: u64) -> bool {
        let w = &mut self.world;
        let s = &mut w.society;
        let mut changed = false;
        if let Some((&id, _)) = s.closed.iter().find(|(_, until)| **until <= d) {
            s.closed.remove(&id);
            s.post(d, Event::Reopen, id);
            changed = true
        } else if let Some((&id, _)) = w.finance.firms.iter().find(|(id, a)| {
            s.open(**id)
                && w.enterprises.open(**id)
                && a.cash < 11
                && a.sales == 0
                && w.lots
                    .get(id)
                    .is_some_and(|l| matches!(l.kind, Industry | Commerce))
        }) {
            s.closed.insert(id, d + 14);
            s.post(d, Event::Strike, id);
            s.strikes += 1;
            changed = true
        }
        for r in w.economy.residents.values() {
            let Some(firm) = r.job.and_then(|id| w.finance.firms.get_mut(&id)) else {
                continue;
            };
            let Some(circle) = s.circles.get(&r.home) else {
                continue;
            };
            let bonus = i64::from(circle.skill / 10);
            if bonus > 0 && firm.cash > bonus * 2 {
                let Some(home) = w.finance.households.get_mut(&r.home) else {
                    continue;
                };
                firm.cash -= bonus;
                firm.wages += bonus;
                home.cash += bonus;
                home.wages += bonus;
                w.finance.wages += bonus;
            }
        }
        // Exchange willing workers inside the same road district if both gain
        // at least two squares of travel. No destination changes while shopping.
        let mut waiting = BTreeMap::new();
        let mut pair = None;
        let dist = |a: Id, b: Id| (a % SIDE).abs_diff(b % SIDE) + (a / SIDE).abs_diff(b / SIDE);
        for (&rid, r) in &w.economy.residents {
            let Some(j) = r.job else { continue };
            if r.leisure || r.shopping || r.basket > 0 || !s.open(j) {
                continue;
            }
            let Some(p) = w.plots.get(&j) else { continue };
            let net = self.network[p.front as usize];
            if net == SIZE {
                continue;
            }
            if let Some((other, home, job)) = waiting.insert(net, (rid, r.home, j)) {
                if dist(home, j) + 2 <= dist(home, job) && dist(r.home, job) + 2 <= dist(r.home, j)
                {
                    pair = Some((other, rid, home, job, j));
                    break;
                }
            }
        }
        if let Some((a, b, home, x, y)) = pair {
            for (rid, job) in [(a, y), (b, x)] {
                let r = w.economy.residents.get_mut(&rid).unwrap();
                r.job = Some(job);
                r.target = Some(r.home)
            }
            s.post(d, Event::Transfer, home);
            s.role_changes += 2;
            changed = true
        }
        changed
    }
    pub fn society_day(&mut self) {
        let day = self.day();
        if day.is_multiple_of(30) {
            self.regional_council(day)
        }
        let live = self.world.society.last_tick != self.world.ticks;
        self.world.society.last_tick = self.world.ticks;
        if live {
            if self.world.ticks % 720 == 480 {
                self.enterprises_day();
                self.textile_day();
                self.justice_day();
                self.housing_day();
                self.wealth_day();
                self.cycles_day();
                self.cultures_day();
                self.rites_day();
                self.neighbors_day();
                self.alliances_day();
                self.frontier_day();
                self.seasons_day();
                self.crises_day();
                self.politics_day();
                self.association_day();
                if ((self.world.ticks + 240) / 720).is_multiple_of(7) {
                    self.guild_review();
                    self.muster_week();
                }
                self.objectives_day();
            }
            self.review_needs(day);
            self.population_day();
            self.careers_day();
        }
        if live && day % 7 == 2 {
            self.applications(day)
        }
        let interval = if live || day <= 120 { 7 } else { 360 };
        if !day.is_multiple_of(interval) {
            return;
        }
        self.weekly_households(day);
        if !live {
            return;
        }
        let changed = self.workplaces(day);
        if self.visiting_family(day) || changed {
            self.rebuild();
            self.service_staff();
        }
    }
    pub fn valid_society(&self) -> bool {
        let s = &self.world.society;
        let e = &self.world.economy;
        self.valid_population()
            && self.valid_needs()
            && s.trust <= 100
            && s.affinity <= 100
            && s.last_tick <= self.world.ticks
            && s.news.len() <= 32
            && s.applicant.is_none_or(|(id, d)| {
                d <= self.day()
                    && self
                        .world
                        .lots
                        .get(&id)
                        .is_some_and(|l| l.built() && l.kind == Homes)
            })
            && s.news
                .iter()
                .all(|&(d, _, id)| d > 0 && d <= self.day() && id <= SIZE)
            && s.representative
                .is_none_or(|id| s.circles.contains_key(&id))
            && s.circles.iter().all(|(&id, h)| {
                id < SIZE
                    && h.confidence <= 100
                    && h.skill <= 100
                    && h.friend
                        .is_none_or(|i| i != id && s.circles.contains_key(&i))
            })
            && s.arrivals
                .iter()
                .all(|(&home, id)| e.residents.get(id).is_some_and(|r| r.home == home))
            && s.closed.keys().all(|id| {
                self.world
                    .lots
                    .get(id)
                    .is_some_and(|l| l.built() && matches!(l.kind, Commerce | Industry))
            })
    }
    pub fn society_lines(&self, selected: Option<Id>) -> Vec<String> {
        let s = &self.world.society;
        let state = |b| if b { "on" } else { "off" };
        let label = |id: Option<Id>| id.map_or_else(|| "-".into(), |i| i.to_string());
        let mut lines = vec![
            format!(
                "{}  /  Trust {}%",
                if s.elected {
                    "Council"
                } else {
                    "Merchant guild"
                },
                s.trust
            ),
            format!(
                "Chair {}   Vote Day {}",
                label(s.representative),
                s.next_vote
            ),
            format!("Haven {}%    Pacts {}", s.affinity, s.pacts),
            format!(
                "Disputes {}   Arrivals {}",
                state(s.tension),
                state(s.open_border)
            ),
            format!("Guest homes {}   Moves {}", s.arrivals.len(), s.moves),
            format!("Relief {}   Training {}", state(s.relief), state(s.train)),
            format!("Job swaps {}   Strikes {}", s.role_changes / 2, s.strikes),
        ];
        if let Some(id) = selected
            .filter(|&i| i < SIZE)
            .map(|i| self.root(i))
            .filter(|i| s.circles.contains_key(i))
            .or(s.representative)
        {
            let h = &s.circles[&id];
            let money = self
                .world
                .finance
                .households
                .get(&id)
                .map_or(h.wealth, |a| a.cash);
            lines.push(format!("Home {}    Friend {}", id, label(h.friend)));
            lines.push(if h.distress > 0 {
                format!("Skill {}   Hardship {} reviews", h.skill, h.distress)
            } else {
                format!("Skill {}   Confidence {}%", h.skill, h.confidence)
            });
            lines.push(format!(
                "Savings {}   {}",
                money,
                if money < 25 {
                    "Struggling"
                } else if money < 200 {
                    "Stable"
                } else {
                    "Prosperous"
                }
            ));
            if let Some(owner) = self.world.lineage.owner(id) {
                let p = &self.world.lineage.people[&owner];
                lines.push(format!(
                    "Owner {}   Heir {}",
                    lineage::Lineage::label(owner),
                    p.heir.map_or_else(|| "-".into(), lineage::Lineage::label)
                ));
            }
        } else {
            lines.push("Households meet every seven days.".into())
        }
        if !s.closed.is_empty() {
            lines.push(format!("{} firms closed for low pay", s.closed.len()))
        } else if let Some((id, day)) = s.applicant {
            lines.push(format!("Applicant Day {day}   Host {id}"));
        } else {
            lines.push(
                if s.tension && s.affinity < 30 {
                    "Exports and arrivals suspended."
                } else {
                    "Migration uses live weeks."
                }
                .into(),
            )
        }
        for (d, e, i) in s.news.iter().rev().take(4) {
            lines.push(format!(
                "Day {d}   {e:?}   {}",
                if *i == SIZE {
                    "Haven".into()
                } else {
                    format!("site {i}")
                }
            ))
        }
        lines
    }
}

pub fn society_check() -> Result<serde_json::Value, String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let site = |x, z| tile(x, z).unwrap();
    city.edit(site(10, 48), site(33, 48), Road);
    city.edit(site(10, 49), site(24, 51), Homes);
    city.edit(site(18, 46), site(21, 47), Commerce);
    city.edit(site(10, 44), site(15, 47), Farms);
    city.edit(site(26, 46), site(29, 47), Industry);
    city.society_action(Action::Training)?;
    while city.day() < 6 {
        city.step();
    }
    if city.world.society.applicant.is_none() {
        return Err("Expected regional applicant before arrival".into());
    }
    let past = city.encode()?;
    while city.day() < 7 {
        city.step();
    }
    let mut closed = city.clone();
    closed.restore(&past)?;
    closed.society_action(Action::Border)?;
    while closed.day() < 7 {
        closed.step();
    }
    if city.total.people != closed.total.people + 1 || city.world.society.arrivals.len() != 1 {
        return Err("Haven welcome failed".into());
    }
    if !city
        .world
        .society
        .circles
        .values()
        .any(|h| h.friend.is_some() && h.skill > 0)
    {
        return Err("Neighborhood bonds missing".into());
    }
    let checkpoint = city.encode()?;
    city.restore(&checkpoint)?;
    city.society_action(Action::Tension)?;
    city.project(120, None);
    if !city.world.society.embargo()
        || city
            .world
            .finance
            .firms
            .iter()
            .any(|(id, a)| city.world.lots[id].kind == Industry && a.sales != 0)
    {
        return Err("Disputed trade still exporting".into());
    }
    if city.world.society.pacts == 0 || !city.valid_society() || !city.valid_finance() {
        return Err("Regional negotiation failed".into());
    }
    let expected = city.encode()?;
    city.restore(&checkpoint)?;
    city.society_action(Action::Tension)?;
    city.project(120, None);
    if city.encode()? != expected {
        return Err("Council replay diverged".into());
    }
    city.society_action(Action::Tension)?;
    city.project(31, None);
    if city.world.society.embargo() {
        return Err("Treaty failed to restore trade".into());
    }
    let s = &city.world.society;
    Ok(
        serde_json::json!({"replay":true,"embargo_recovered":true,"arrivals":s.arrivals.len(),"pacts":s.pacts,"trust":s.trust,"district_families":s.circles.len()}),
    )
}
#[test]
fn guest_and_diplomacy() {
    society_check().unwrap();
}
#[test]
fn private_strike_and_return() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = |x, z| tile(x, z).unwrap();
    c.edit(at(1, 5), at(20, 5), Road);
    c.edit(at(1, 6), at(8, 8), Homes);
    c.edit(at(12, 3), at(16, 4), Industry);
    for _ in 0..40 {
        c.step();
    }
    c.project(1, None);
    c.finance_action(finance::Action::Trade).unwrap();
    c.project(41, None);
    let id = *c.world.finance.firms.keys().next().unwrap();
    assert!(c.workplaces(43));
    c.rebuild();
    assert!(!c.staffed(id));
    assert!(c.workplaces(57));
    c.rebuild();
    assert!(c.staffed(id));
}

#[test]
fn merchant_charter_bails_out_an_employer() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(11, 44).unwrap();
    c.edit(a, a + 16, Road);
    c.edit(a + SIDE, a + SIDE * 2 + 8, Homes);
    c.edit(a - SIDE * 2, a - SIDE + 3, Industry);
    for _ in 0..50 {
        c.step();
    }
    c.project(20, None);
    let mut guild = c.clone();
    guild.society_action(Action::Charter).unwrap();
    for city in [&mut c, &mut guild] {
        city.finance_action(finance::Action::Trade).unwrap();
        city.project(36, None);
        assert!(city.valid_finance())
    }
    assert!(guild
        .world
        .society
        .news
        .iter()
        .any(|(_, e, _)| *e == Event::PayrollFund));
    assert!(!c
        .world
        .society
        .news
        .iter()
        .any(|(_, e, _)| *e == Event::PayrollFund));
    assert!(guild.world.finance.firms.values().any(|a| a.cash > 0));
}
