//! Situational objectives run together. Dates remain after a setback.
use super::*;
const TITLES: [&str; 6] = [
    "Winter stores",
    "Common stories",
    "Relief watch",
    "Fair council",
    "Open crossings",
    "Sound accounts",
];
const TASKS: [&str; 6] = [
    "No imports or missed meals",
    "Share library seats daily",
    "Clear every active emergency",
    "Keep taxes at 15% or less",
    "Keep both partners trading",
    "Positive net, no debt or bills",
];
const DAYS: [u8; 6] = [90, 14, 7, 21, 28, 30];
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objectives {
    unlocked: [bool; 6],
    streak: [u8; 6],
    dates: [u64; 6],
    pub(super) missed: bool,
    imported: u64,
    day: u64,
    pub(super) assisted: bool,
}
impl Objectives {
    pub fn progress(&self, i: usize) -> (bool, u8, u8, bool) {
        (self.unlocked[i], self.streak[i], DAYS[i], self.dates[i] > 0)
    }
    pub fn cards(&self) -> [(&'static str, &'static str, String); 6] {
        let triggers = [
            "Opens late in the year",
            "Needs a diverse population",
            "Opens after an emergency",
            "High tax or unrest unlocks",
            "Two towns per neighbor",
            "Unlock at 5 households",
        ];
        std::array::from_fn(|i| {
            (
                TITLES[i],
                TASKS[i],
                if self.dates[i] > 0 {
                    format!("Earned on day {}", self.dates[i])
                } else if i == 5 && self.assisted {
                    "Ineligible after assistance".into()
                } else if self.unlocked[i] {
                    format!("{} of {} days", self.streak[i], DAYS[i])
                } else {
                    triggers[i].into()
                },
            )
        })
    }
    pub fn fame(&self) -> u32 {
        self.dates.iter().filter(|&&d| d > 0).count() as u32 * 10
    }
}
impl City {
    pub(super) fn objectives_day(&mut self) {
        let day = self.day();
        let w = &self.world;
        let f = &w.finance;
        let o = &w.objectives;
        let date = (day - 1) % 360;
        let active = w.crises.ongoing();
        let occupied = self.total.people > 0;
        let a = &w.neighbors.states;
        let relief = &w.economy.relief;
        // The food ledger at midnight covers the day that just ended.
        let winter = (day - 2) % seasons::YEAR >= 270;
        let triggers = [
            date >= 240,
            self.total.dwarves.max(self.total.elves) > 0
                && self.total.dwarves.max(self.total.elves) < self.total.people,
            active || w.crises.recovered(),
            w.politics.rebellion() || f.tax >= 25,
            a.iter().all(|s| s.towns >= 2),
            self.total.households >= 5,
        ];
        let met = [
            winter && !o.missed && o.imported == relief.imported && w.economy.consumed > 0,
            w.cultures.exchange > 0,
            !active && w.crises.recovered(),
            !w.politics.rebellion() && f.tax <= 15,
            self.corridor(1)
                && !w.alliances.excluded(1)
                && !w.alliances.excluded(0)
                && a.iter().all(|s| !s.isolated),
            !o.assisted && !f.unlimited && f.net > 0 && f.arrears == 0 && f.debt == 0,
        ];
        let o = &mut self.world.objectives;
        for i in 0..6 {
            if o.dates[i] > 0 {
                continue;
            }
            o.unlocked[i] |= occupied && triggers[i];
            if !o.unlocked[i] {
                continue;
            }
            if !occupied || !met[i] {
                o.streak[i] = 0;
                continue;
            }
            if day != o.day + 1 {
                o.streak[i] = 0;
            }
            o.streak[i] += 1;
            if o.streak[i] == DAYS[i] {
                o.dates[i] = day;
            }
        }
        o.day = day;
        o.missed = false;
        o.imported = self.world.economy.relief.imported;
    }
    pub(super) fn valid_objectives(&self) -> bool {
        let o = &self.world.objectives;
        o.day <= self.day()
            && o.imported <= self.world.economy.relief.imported
            && (0..6).all(|i| {
                o.dates[i] <= o.day
                    && o.streak[i] <= DAYS[i]
                    && (o.dates[i] > 0) == (o.streak[i] == DAYS[i])
                    && (o.unlocked[i] || o.streak[i] == 0)
            })
    }
    pub fn objective_lines(&self) -> Vec<String> {
        let o = &self.world.objectives;
        let mut v = vec![
            format!("Earned {} / 6    Fame +{}", o.fame() / 10, o.fame()),
            "Keep an unbroken run of days".into(),
        ];
        for (i, name) in TITLES.iter().enumerate() {
            if !o.unlocked[i] {
                continue;
            }
            if o.dates[i] > 0 {
                v.push(format!("{name}   Won Day {}", o.dates[i]));
            } else if i == 5 && o.assisted {
                v.push("Sound accounts   Ineligible".into());
            } else {
                v.push(format!("{name}   {} / {}", o.streak[i], DAYS[i]));
                v.push(TASKS[i].into());
            }
        }
        if v.len() == 2 {
            v.push(format!(
                "Households  {} / 5 to unlock",
                self.total.households.min(5)
            ));
            v.push("Review at next midnight".into());
        }
        v.push("New goals follow city events".into());
        v.push("10 fame each   No end date".into());
        v.push("Unlimited locks treasury goal".into());
        v
    }
}
#[test]
fn village_recovers_and_keeps_honors() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 5 {
        c.step();
    }
    assert!(c.world.objectives.unlocked[5] && !c.world.objectives.unlocked[2]);
    c.crisis_action(crises::Action::Trigger)?;
    for _ in 0..720 {
        c.step();
    }
    assert!(c.world.objectives.unlocked[2] && c.world.objectives.streak[2] == 0);
    c.crisis_action(crises::Action::Dispatch)?;
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut copy] {
        while town.day() < 48 {
            town.step();
        }
        assert!(
            town.world.objectives.dates[2] > 0
                && town.world.objectives.fame() >= 20
                && !town.world.finance.unlimited
        );
    }
    assert!(c.world == copy.world);
    Ok(())
}

#[test]
fn full_winter_ends_on_spring_morning() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 5 {
        c.step();
    }
    c.project(270 - c.day(), None);
    c.season_action()?;
    while c.day() < 360 {
        c.step();
    }
    assert_eq!(c.world.objectives.streak[0], 89);
    assert_eq!(c.world.objectives.dates[0], 0);
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.objectives.dates[0], 361);
    assert!(!c.world.finance.unlimited && c.valid_finance());
    Ok(())
}
