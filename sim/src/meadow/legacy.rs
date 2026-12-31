//! Further studies and voluntary civic legacies. Sites contribute from their
//! daily staffing snapshot. A pledge may run alongside every other pledge.
use super::*;
use services::Kind;
#[path = "ages.rs"]
mod ages;

const STUDIES: [&str; 6] = [
    "Irrigation",
    "Trade law",
    "Clockwork",
    "Sanitation",
    "Printing",
    "Astronomy",
];
const BASE: [&str; 6] = [
    "Agriculture",
    "Agriculture",
    "Metallurgy",
    "Medicine",
    "Metallurgy",
    "All three base fields",
];
const SOURCE: [&str; 6] = [
    "farm",
    "market",
    "workshop",
    "clinic",
    "school",
    "university or academy",
];
const BONUS: [u32; 5] = [9, 4, 5, 8, 6];
const WONDERS: [&str; 3] = ["Hanging Gardens", "Hall of Guilds", "Moon Observatory"];
const LORE: [&str; 3] = [
    "Farms and clinics gain 10 places",
    "Markets and workshops gain 8",
    "Schools gain 12 and study +2",
];
const PREREQ: [[usize; 2]; 3] = [[0, 3], [1, 2], [4, 5]];
const SERVICE: [Kind; 3] = [Kind::Temple, Kind::Guild, Kind::Academy];
const YEARS: [u32; 3] = [8, 16, 24];
const TITLES: [&str; 5] = [
    "Breadbasket of Haven",
    "Free Borough",
    "Scholar Republic",
    "Peace Weavers",
    "Beacon of the Vale",
];
const CONDITIONS: [&str; 5] = [
    "Deliver 120 meals on live roads",
    "No debt or arrears, tax <= 10%",
    "Staff a school and a library",
    "Two treaties and no conquest",
    "60 happiness and 50 prosperity",
];
const DAYS: [u32; 5] = [1, 90, 180, 360, 360];
const STUDY: u32 = 360;
const HEADER: [&str; 5] = ["Farm", "Market", "Workshop", "Clinic", "School"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Tradition,
    NextStudy,
    Fund,
    NextWonder,
    Commission,
    Pace,
    NextGoal,
    Pledge,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    start: u64,
    score: u32,
    end: u64,
}
impl Record {
    fn open(self) -> bool {
        self.start > 0 && self.end == 0
    }
    fn advance(&mut self, d: u64, n: u32, limit: u32) {
        if n == 0 || self.end > 0 {
            return;
        }
        if self.start == 0 {
            self.start = d;
        }
        self.score = (self.score + n).min(limit);
        if self.score == limit {
            self.end = d
        }
    }
    fn valid(self, d: u64, limit: u32) -> bool {
        self.start <= d
            && self.end <= d
            && self.score <= limit
            && (self.score == limit) == (self.end > 0)
            && (self.start != 0 || self.score == 0)
            && (self.end == 0 || self.end >= self.start)
    }
    fn row(self, name: &str, limit: u32) -> String {
        if self.end > 0 {
            format!("{name}   Day {}", self.end)
        } else if self.start == 0 {
            name.into()
        } else {
            format!("{name}  {}/{}", self.score, limit)
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Legacy {
    ages: ages::Ages,
    field: usize,
    wonder: usize,
    goal: usize,
    studies: [Record; 6],
    grants: [bool; 6],
    monuments: [Record; 3],
    pace: [Pace; 3],
    paid: [u64; 3],
    pledges: [Record; 5],
    delivered: u64,
    through: u64,
}

const BASE_COST: i64 = 10;
const RUSH_COST: i64 = 30;
const FLOOR: i64 = 1000;
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Pace {
    #[default]
    Regular,
    Rush,
    Paused,
}

impl Legacy {
    pub fn wonder_spent(&self) -> u64 {
        self.paid.iter().sum()
    }
    pub fn honors(&self) -> impl Iterator<Item = (u64, &'static str)> + '_ {
        self.studies
            .iter()
            .zip(STUDIES)
            .chain(self.monuments.iter().zip(WONDERS))
            .chain(self.pledges.iter().zip(TITLES))
            .filter_map(|(r, name)| (r.end > 0).then_some((r.end, name)))
            .chain(self.ages.honors())
    }
    pub fn wonder_count(&self) -> usize {
        self.monuments.iter().filter(|m| m.end > 0).count()
    }
    pub fn prestige(&self) -> u32 {
        self.monuments.iter().filter(|r| r.end > 0).count() as u32 * 50
            + self.pledges.iter().filter(|r| r.end > 0).count() as u32 * 15
            + self.ages.prestige()
    }
    pub fn capacity(&self, i: usize) -> u32 {
        let (wonder, bonus) = match i {
            0 | 3 => (0, 10),
            1 | 2 => (1, 8),
            4 => (2, 12),
            _ => return 0,
        };
        self.ages.capacity(i)
            + BONUS[i] * u32::from(self.studies[i].end > 0)
            + bonus * u32::from(self.monuments[wonder].end > 0)
    }
}

impl City {
    /// One permanent civic seat per kind. If lost, the lowest remaining
    /// built parcel of the same kind inherits the public collection.
    pub fn wonder_seats(&self) -> [Option<Id>; 3] {
        std::array::from_fn(|i| {
            if self.world.legacy.monuments[i].end == 0 {
                return None;
            }
            self.world
                .services
                .sites
                .iter()
                .find_map(|(&id, s)| (s.kind == SERVICE[i] && s.progress == 6).then_some(id))
        })
    }
    fn daily_study(&self) -> [u32; 6] {
        let a = &self.world.ambitions;
        let l = &self.world.legacy;
        let base = [
            a.agriculture(),
            a.agriculture(),
            a.metallurgy(),
            a.medicine(),
            a.metallurgy(),
            a.agriculture() && a.metallurgy() && a.medicine(),
        ];
        std::array::from_fn(|i| {
            if !base[i] || l.studies[i].end > 0 {
                return 0;
            }
            let n = if i == 5 {
                (self.staffed_count(Kind::University) + self.staffed_count(Kind::Academy)) as u32
            } else {
                self.total.staffed[i]
            };
            if n == 0 {
                return 0;
            }
            n.min(4) + 2 * u32::from(l.grants[i]) + 2 * u32::from(l.monuments[2].end > 0)
        })
    }
    fn builders(&self, i: usize) -> u32 {
        let f = &self.world.finance;
        let l = &self.world.legacy;
        if (!f.unlimited && f.arrears > 0) || PREREQ[i].iter().any(|&n| l.studies[n].end == 0) {
            return 0;
        }
        self.staffed_count(SERVICE[i]).min(3) as u32
    }
    // Pay regular crews before buying any second shifts. Rotate first
    // access to the budget when several sites share the last few crowns.
    pub(super) fn wonder_budget(&self, day: u64) -> [(u32, i64); 3] {
        let l = &self.world.legacy;
        let mut funds = (self.world.finance.available() - FLOOR).max(0);
        let mut result = [(0, 0); 3];
        let crews: [u32; 3] = std::array::from_fn(|i| {
            if self.total.people > 0
                && l.monuments[i].open()
                && l.monuments[i].start < day
                && l.pace[i] != Pace::Paused
            {
                self.builders(i)
            } else {
                0
            }
        });
        for price in [BASE_COST, RUSH_COST] {
            for offset in 0..3 {
                let i = (day as usize + offset) % 3;
                if price == RUSH_COST && l.pace[i] != Pace::Rush {
                    continue;
                }
                let remaining = YEARS[i] * 360 - l.monuments[i].score - result[i].0;
                let work = crews[i].min(remaining).min((funds / price).min(3) as u32);
                let bill = price * i64::from(work);
                result[i].0 += work;
                result[i].1 += bill;
                funds -= bill;
            }
        }
        result
    }
    fn pledge_status(&self) -> [bool; 5] {
        let w = &self.world;
        [
            w.economy.received.saturating_sub(w.legacy.delivered) >= 120,
            w.finance.debt == 0
                && w.finance.bonds == 0
                && w.finance.arrears == 0
                && w.finance.tax <= 10,
            self.total.staffed[4] > 0 && self.staffed_count(Kind::Library) > 0,
            w.realms.treaties.len() >= 2 && w.archive.conquest.is_none(),
            w.ambitions.happiness >= 60 && w.ambitions.prosperity >= 50,
        ]
    }
    pub fn legacy_day(&mut self) {
        let d = self.day();
        if d <= self.world.legacy.through {
            return;
        }
        self.age_day();
        let rates = self.daily_study();
        let crews = self.wonder_budget(d);
        let f = &mut self.world.finance;
        if !f.unlimited {
            for (paid, (_, bill)) in self.world.legacy.paid.iter_mut().zip(crews) {
                *paid += bill as u64;
                f.cash -= bill;
                f.outside += bill;
                f.spending += bill;
                f.net -= bill;
            }
        }
        let status = if self.world.legacy.pledges.iter().any(|r| r.open()) {
            self.pledge_status()
        } else {
            [false; 5]
        };
        let l = &mut self.world.legacy;
        l.through = d;
        for (i, p) in l.pledges.iter_mut().enumerate() {
            if !p.open() || p.start >= d {
                continue;
            }
            if !status[i] || self.total.people == 0 {
                p.score = 0;
                continue;
            }
            p.advance(d, 1, DAYS[i]);
            if p.end == d && self.world.lineage.leader().is_some() {
                self.world.lineage.mandate = (self.world.lineage.mandate + 15).min(100)
            }
        }
        if self.total.people == 0 {
            return;
        }
        for (r, n) in l.studies.iter_mut().zip(rates) {
            r.advance(d, n, STUDY)
        }
        for ((r, (n, _)), years) in l.monuments.iter_mut().zip(crews).zip(YEARS) {
            if r.open() && r.start < d {
                r.advance(d, n, years * 360)
            }
        }
    }
    pub fn legacy_action(&mut self, action: self::Action) -> Result<&'static str, String> {
        use self::Action::*;
        let d = self.day();
        let l = &self.world.legacy;
        let (i, j, k) = (l.field, l.wonder, l.goal);
        let cost = match action {
            Fund if l.grants[i] || self.daily_study()[i] == 0 => {
                return Err(
                    "Choose an active unfunded field. Check staff and prerequisites.".into(),
                )
            }
            Fund => 120,
            Pace if !l.monuments[j].open() => {
                return Err("Commission this wonder before changing shifts.".into())
            }
            Commission if l.monuments[j].start > 0 || self.builders(j) == 0 => {
                return Err("Check discoveries, staff, existing orders and arrears.".into())
            }
            Commission if self.world.finance.available() < FLOOR + 800 => {
                return Err("Keep 1000 crowns after the 800 commission.".into())
            }
            Commission => 800,
            Pledge if l.pledges[k].start > 0 || self.total.people == 0 => {
                return Err("Choose a new pledge in a populated city.".into())
            }
            _ => 0,
        };
        if cost > 0 && cost > self.world.finance.available() {
            return Err("Insufficient funds".into());
        }
        if matches!(action, Fund | Commission | Pledge | Pace) {
            self.checkpoint()
        }
        if cost > 0 {
            self.finance_charge(cost);
        }
        let l = &mut self.world.legacy;
        Ok(match action {
            Tradition => return l.ages.choose(),
            NextStudy => {
                l.field = (i + 1) % 6;
                "Review another advanced field."
            }
            Fund => {
                l.grants[i] = true;
                "Funded. Active study gains two points per day."
            }
            Pace => {
                use self::Pace as Shift;
                l.pace[j] = match l.pace[j] {
                    Shift::Regular => Shift::Rush,
                    Shift::Rush => Shift::Paused,
                    Shift::Paused => Shift::Regular,
                };
                "Wonder schedule updated for tomorrow."
            }
            NextWonder => {
                l.wonder = (j + 1) % 3;
                "Review another wonder."
            }
            Commission => {
                l.monuments[j].start = d;
                "Commissioned. Each staffed crew costs 10 crowns per working day."
            }
            NextGoal => {
                l.goal = (k + 1) % 5;
                "Review another pledge."
            }
            Pledge => {
                l.pledges[k].start = d;
                if k == 0 {
                    l.delivered = self.world.economy.received
                };
                "Pledged. Progress counts from tomorrow."
            }
        })
    }

    pub fn legacy_lines(&self, page: u8) -> Vec<String> {
        let w = &self.world;
        let l = &w.legacy;
        match page {
            0 => {
                let i = l.field;
                let r = l.studies[i];
                let mut out = vec![
                    STUDIES[i].into(),
                    format!("Needs {}", BASE[i]),
                    format!("Staff {}", SOURCE[i]),
                    if i == 5 {
                        "Unlocks the Moon Observatory".into()
                    } else {
                        format!("{} places +{} per site", HEADER[i], BONUS[i])
                    },
                    format!("{} / {STUDY}    +{} daily", r.score, self.daily_study()[i]),
                    if r.end > 0 {
                        "Discovery complete".into()
                    } else if l.grants[i] {
                        "Funded   +2 while staffed".into()
                    } else {
                        "Fund once for +2 while staffed".into()
                    },
                    "All fields advance together".into(),
                ];
                for (r, name) in l.studies.iter().zip(STUDIES) {
                    out.push(r.row(name, STUDY))
                }
                out
            }
            1 => {
                let i = l.wonder;
                let r = l.monuments[i];
                let (work, bill) = self.wonder_budget(self.day() + 1)[i];
                let [a, b] = PREREQ[i];
                let mut out = vec![
                    WONDERS[i].into(),
                    LORE[i].into(),
                    format!("{} and {}", STUDIES[a], STUDIES[b]),
                    format!("Staff {}", SERVICE[i].label()),
                    format!("{} site years   Up to 3 crews", YEARS[i]),
                    format!("{} / {} work days", r.score, 360 * YEARS[i]),
                    if r.end > 0 {
                        format!("Completed day {}", r.end)
                    } else if r.open() {
                        format!("{:?}  +{work} work / {bill} crowns", l.pace[i])
                    } else {
                        "Awaiting commission".into()
                    },
                    "Regular 10 crowns per crew per day".into(),
                    "Rush adds 1 shift for 30 more".into(),
                    "Reserve   1,000 crowns".into(),
                    "Arrears halt work.".into(),
                    format!("Crew spending   {} crowns", l.paid[i]),
                    "Every wonder earns 50 fame".into(),
                ];
                if r.end > 0 {
                    out.push(self.wonder_seats()[i].map_or_else(
                        || "Rebuild a host for display".into(),
                        |id| format!("Hosted at parcel {id}"),
                    ));
                }
                for ((r, name), years) in l.monuments.iter().zip(WONDERS).zip(YEARS) {
                    out.push(r.row(name, years * 360))
                }
                out
            }
            _ => {
                let i = l.goal;
                let r = l.pledges[i];
                let mut out = vec![
                    TITLES[i].into(),
                    CONDITIONS[i].into(),
                    if r.end > 0 {
                        format!("Earned day {}", r.end)
                    } else if r.start == 0 {
                        "Optional   Not pledged".into()
                    } else {
                        format!("Pledged day {}", r.start)
                    },
                    if i == 0 {
                        format!(
                            "{} / 120 delivered",
                            if r.start == 0 {
                                0
                            } else {
                                w.economy.received.saturating_sub(l.delivered).min(120)
                            }
                        )
                    } else {
                        format!("Hold {} / {} days", r.score, DAYS[i])
                    },
                    "Several pledges may run at once".into(),
                    "Earn 15 fame and 15 mandate".into(),
                    "Mandate needs a leader".into(),
                ];
                for ((r, name), days) in l.pledges.iter().zip(TITLES).zip(DAYS) {
                    out.push(r.row(name, days))
                }
                out
            }
        }
    }
    pub fn valid_legacy(&self) -> bool {
        let l = &self.world.legacy;
        let d = self.day();
        l.ages.valid(d)
            && l.field < 6
            && l.wonder < 3
            && l.goal < 5
            && l.through == self.world.archive.through
            && l.delivered <= self.world.economy.received
            && (l.pledges[0].start != 0 || l.delivered == 0)
            && l.studies.iter().all(|r| {
                r.valid(d, STUDY)
                    && (r.start == 0 || r.score > 0)
                    && (r.score as u64) <= 8 * (d - r.start + 1)
            })
            && l.monuments.iter().enumerate().all(|(i, r)| {
                r.valid(d, YEARS[i] * 360)
                    && u64::from(r.score) <= 6 * (d - r.start)
                    && l.paid[i] <= u64::from(r.score) * RUSH_COST as u64
                    && l.paid[i].is_multiple_of(BASE_COST as u64)
                    && (r.start != 0 || l.pace[i] == Pace::Regular)
                    && (r.start == 0
                        || PREREQ[i]
                            .iter()
                            .all(|&n| (1..=r.start).contains(&l.studies[n].end)))
            })
            && l.pledges.iter().zip(DAYS).all(|(p, days)| {
                p.valid(d, days)
                    && u64::from(p.score) <= d - p.start
                    && (p.end == 0 || p.end - p.start >= u64::from(days))
            })
    }
}

pub fn legacy_trial() -> Result<City, String> {
    use self::Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = |x, z| tile(x + 36, z).unwrap();
    c.edit(at(5, 12), at(60, 12), Road);
    c.edit(at(5, 13), at(54, 15), Homes);
    c.edit(at(6, 8), at(9, 11), Farms);
    c.edit(at(10, 10), at(11, 11), Commerce);
    c.edit(at(12, 10), at(13, 11), Industry);
    c.edit(at(44, 8), at(53, 11), Farms);
    c.edit(at(54, 10), at(59, 11), Commerce);
    c.edit(at(16, 11), at(16, 11), Clinic);
    c.edit(at(20, 11), at(20, 11), School);
    for (x, k) in [
        (25, Kind::Academy),
        (30, Kind::Guild),
        (35, Kind::Temple),
        (40, Kind::Library),
    ] {
        c.place_service(at(x, 12 - i32::from(k.size())), k)?;
    }
    for _ in 0..140 {
        c.step();
    }
    if c.legacy_action(Commission).is_ok() {
        return Err("Premature wonder".into());
    }
    for _ in 0..2 {
        c.legacy_action(NextGoal)?;
        c.legacy_action(Pledge)?;
    }
    c.project(100, None);
    let cash = c.world.finance.cash;
    c.legacy_action(Fund)?;
    if c.world.finance.cash != cash - 120 {
        return Err("Grant cost missing".into());
    }
    c.finance_action(finance::Action::TaxUp)?;
    c.finance_action(finance::Action::FundingDown)?;
    if c.legacy_action(Fund).is_ok() {
        return Err("Duplicate grant".into());
    }
    c.project(380, None);
    if c.world.legacy.studies.iter().any(|r| r.end == 0)
        || c.world.legacy.pledges[1..3].iter().any(|p| p.end == 0)
    {
        return Err(format!(
            "Studies or pledge incomplete {:?} {:?}",
            c.total.staffed, c.world.legacy
        ));
    }
    for _ in 0..3 {
        c.legacy_action(Commission)?;
        c.legacy_action(NextWonder)?;
    }
    c.project(130, None);
    let checkpoint = c.encode()?;
    c.project(360 * 24, None);
    let expected = c.encode()?;
    c.restore(&checkpoint)?;
    c.project(360 * 24, None);
    if !c.valid_legacy()
        || c.encode()? != expected
        || c.world.legacy.monuments.iter().any(|m| m.end == 0)
        || c.world.legacy.ages.honors().count() != 4
        || c.world.legacy.capacity(0) != 43
        || c.wonder_seats().contains(&None)
    {
        return Err("Legacy replay or wonder bonus failed".into());
    }
    Ok(c)
}

pub fn legacy_check() -> Result<serde_json::Value, String> {
    let c = legacy_trial()?;
    Ok(
        serde_json::json!({"replay":true,"fields":6,"wonders":3,"prestige":c.world.legacy.prestige(),"history":c.world.legacy.honors().collect::<Vec<_>>()}),
    )
}

#[test]
fn research_and_wonders_replay() {
    legacy_check().unwrap();
}
#[test]
fn reject_spurious_completion() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    assert!(c.legacy_action(self::Action::Pledge).is_err());
    c.world.legacy.monuments[2] = Record {
        start: 1,
        score: YEARS[2] * 360,
        end: 1,
    };
    assert!(!c.valid_legacy());
}

#[test]
fn pledge_streak_breaks_and_resumes() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let p = tile(40, 40).unwrap();
    c.author(creator::Action::Village, p, p).unwrap();
    for _ in 0..100 {
        c.step();
    }
    c.legacy_action(self::Action::NextGoal).unwrap();
    c.legacy_action(self::Action::Pledge).unwrap();
    c.project(10, None);
    assert_eq!(c.world.legacy.pledges[1].score, 10);
    c.world.finance.tax = 15;
    c.project(1, None);
    assert_eq!(c.world.legacy.pledges[1].score, 0);
    c.world.finance.tax = 10;
    c.project(90, None);
    assert_eq!(c.world.legacy.pledges[1].end, c.day());
    for page in 0..3 {
        for _ in 0..6 {
            let lines = c.legacy_lines(page);
            assert!(
                lines.len() <= 17 && lines.iter().all(|line| line.len() <= 34),
                "{lines:?}"
            );
            c.legacy_action(
                [
                    self::Action::NextStudy,
                    self::Action::NextWonder,
                    self::Action::NextGoal,
                ][page as usize],
            )
            .unwrap();
        }
    }
}
