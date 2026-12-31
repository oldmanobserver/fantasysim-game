//! Permanent civic traditions earned over successive periods of stability.
use super::*;
const AGES: [&str; 5] = [
    "Settlement",
    "Borough",
    "Chartered city",
    "Regional capital",
    "Civilization",
];
const TERMS: [u32; 4] = [7, 30, 180, 730];
const PATHS: [&str; 3] = ["Stewardship", "Guilds", "Learning"];
const REWARDS: [&str; 3] = [
    "+6 farm and clinic places",
    "+6 shop and workshop places",
    "+12 school places",
];
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ages {
    track: usize,
    days: u32,
    earned: Vec<(u64, usize)>,
}
impl Ages {
    pub(super) fn valid(&self, d: u64) -> bool {
        if self.track >= 3 || self.earned.len() > 4 {
            return false;
        }
        let mut prior = 0;
        for (i, &(date, path)) in self.earned.iter().enumerate() {
            if date < prior + u64::from(TERMS[i]) || date > d || path >= 3 {
                return false;
            }
            prior = date;
        }
        self.days < TERMS.get(self.earned.len()).copied().unwrap_or(1)
            && u64::from(self.days) <= d - prior
    }
    pub(super) fn capacity(&self, service: usize) -> u32 {
        let path = match service {
            0 | 3 => 0,
            1 | 2 => 1,
            4 => 2,
            _ => return 0,
        };
        self.earned.iter().filter(|(_, p)| *p == path).count() as u32
            * if path == 2 { 12 } else { 6 }
    }
    pub(super) fn prestige(&self) -> u32 {
        self.earned.len() as u32 * 20
    }
    pub(super) fn honors(&self) -> impl Iterator<Item = (u64, &'static str)> + '_ {
        self.earned
            .iter()
            .enumerate()
            .map(|(i, &(date, _))| (date, AGES[i + 1]))
    }
    pub(super) fn choose(&mut self) -> Result<&'static str, String> {
        if self.earned.len() == 4 {
            return Err("All four traditions are permanent.".into());
        }
        self.track = (self.track + 1) % 3;
        Ok(REWARDS[self.track])
    }
}
impl City {
    fn age_checks(&self) -> [(bool, &'static str); 4] {
        let w = &self.world;
        [
            (
                self.total.people >= 8 && self.total.staffed[0] > 0 && self.total.staffed[1] > 0,
                "8 people, farm and shop",
            ),
            (
                self.total.staffed[3] > 0
                    && self.total.staffed[4] > 0
                    && (w.finance.unlimited || w.finance.arrears == 0)
                    && w.finance.hardship as usize * 4 <= w.finance.households.len(),
                "Clinic, school, bills, risk",
            ),
            (
                w.legacy.studies.iter().any(|s| s.end > 0)
                    && w.legacy.pledges.iter().any(|p| p.end > 0),
                "Advanced study and pledge",
            ),
            (
                w.legacy.wonder_count() > 0
                    && w.legacy.studies.iter().filter(|s| s.end > 0).count() >= 3,
                "Wonder and three studies",
            ),
        ]
    }
    pub(super) fn age_day(&mut self) {
        let n = self.world.legacy.ages.earned.len();
        if n == 4 {
            return;
        }
        let ok = self.age_checks()[..=n].iter().all(|r| r.0);
        let day = self.day();
        let a = &mut self.world.legacy.ages;
        if !ok {
            a.days = a.days.saturating_sub(1);
            return;
        }
        a.days += 1;
        if a.days == TERMS[n] {
            a.earned.push((day, a.track));
            a.days = 0;
        }
    }
    pub fn age_lines(&self) -> Vec<String> {
        let a = &self.world.legacy.ages;
        let n = a.earned.len();
        let mut lines = vec![format!("{}   /   {} prestige", AGES[n], a.prestige())];
        for (i, &(d, t)) in a.earned.iter().enumerate() {
            lines.push(format!("Day {d}  {}  {}", AGES[i + 1], PATHS[t]));
        }
        if n == 4 {
            lines.push("The city has come of age.".into());
            lines.push("All traditions endure.".into());
        } else {
            lines.push(format!(
                "Next   {}  {}/{} days",
                AGES[n + 1],
                a.days,
                TERMS[n]
            ));
            for (met, label) in self.age_checks().into_iter().take(n + 1) {
                lines.push(format!("{}   {label}", if met { "Met" } else { "Need" }));
            }
            if n > 0 {
                lines.push(format!(
                    "At risk {} / {} allowed",
                    self.world.finance.hardship,
                    self.world.finance.households.len() / 4
                ));
            }
            lines.push("Setbacks cost one day at a time.".into());
            lines.push(format!("Next tradition   {}", PATHS[a.track]));
            lines.push(REWARDS[a.track].into());
        }
        if n != 3 {
            lines.push("Permanent gains per staffed site".into());
        }
        for (i, s) in HEADER.iter().enumerate() {
            lines.push(format!("{s}   +{}", a.capacity(i)));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn household_hardship_blocks_charters() {
        let mut c = neighborhood(46, [36, 12, 16, 30, 24]);
        for _ in 0..100 {
            c.step();
        }
        c.project(8, None);
        assert!(c.age_checks()[1].0);
        c.world.finance.hardship = c.total.households / 4 + 1;
        assert!(!c.age_checks()[1].0);
        c.world.finance.hardship -= 1;
        assert!(c.age_checks()[1].0);
    }
    #[test]
    fn a_road_cut_delays_promotion_and_a_charter_endures() {
        let mut c = neighborhood(46, [36, 12, 16, 30, 24]);
        for _ in 0..100 {
            c.step();
        }
        c.project(5, None);
        let mut save = c.encode().unwrap();
        assert_eq!(c.world.legacy.ages.days, 5);
        let farms: Vec<_> = c
            .world
            .plots
            .keys()
            .copied()
            .filter(|id| c.world.lots[id].kind == Farms)
            .collect();
        for farm in farms {
            c.edit(farm, farm, Erase);
        }
        c.project(1, None);
        assert_eq!(c.world.legacy.ages.days, 4);
        c.restore(&save).unwrap();
        c.legacy_action(Action::Tradition).unwrap();
        c.project(2, None);
        let a = &c.world.legacy.ages;
        assert_eq!(a.earned, vec![(8, 1)]);
        assert_eq!(a.capacity(1), 6);
        assert_eq!(a.capacity(0), 0);
        save = c.encode().unwrap();
        c.restore(&save).unwrap();
        c.legacy_action(Action::Tradition).unwrap();
        assert_eq!(c.world.legacy.ages.capacity(1), 6);
        c.world.legacy.ages.earned.push((8, 1));
        assert!(!c.valid_legacy());
    }
}
