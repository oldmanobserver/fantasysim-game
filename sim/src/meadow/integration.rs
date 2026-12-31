//! Follow each rehousing episode separately from the shorter job priority period.
use super::*;
#[derive(Clone, Default, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FollowUp {
    pub days: u8,
    pub(super) worked: u8,
    pub idle: u8,
    pub(super) streak: u8,
    pub arrival: bool,
}
#[derive(Clone, Default, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Outcomes {
    pub completed: u64,
    pub stable: u64,
    pub interrupted: u64,
    arrivals: u64,
    integrated: u64,
    later_days: u64,
    later_jobs: u64,
    prolonged: u64,
    tension: u8,
    tension_days: u64,
}
impl FollowUp {
    pub(super) fn valid(&self) -> bool {
        self.days < 90
            && self.worked <= self.days
            && self.streak <= self.worked
            && self.idle <= self.days - self.worked
            && (self.streak == 0 || self.idle == 0)
    }
    pub(super) fn observe(&mut self, job: bool, clear: bool, out: &mut Outcomes) -> bool {
        self.days += 1;
        if job {
            self.streak += 1;
            self.idle = 0;
            self.worked += 1;
        } else {
            self.idle += 1;
            self.streak = 0;
        }
        if self.days > 30 {
            out.later_days += 1;
            out.later_jobs += u64::from(job);
        }
        if self.days < 90 {
            return true;
        }
        let stable = self.worked >= 60 && self.streak >= 14 && clear;
        out.completed += 1;
        out.stable += u64::from(stable);
        if self.arrival {
            out.arrivals += 1;
            out.integrated += u64::from(stable);
        }
        false
    }
}
impl Outcomes {
    pub(super) fn valid(&self) -> bool {
        self.stable <= self.completed
            && self.integrated <= self.arrivals
            && self.integrated <= self.stable
            && self.arrivals <= self.completed
            && self.tension <= 14
            && self.later_jobs <= self.later_days
    }
    pub(super) fn strain(&mut self, waiting: usize, idle: usize) {
        self.prolonged += waiting as u64;
        let burden = waiting + idle;
        self.tension = if burden == 0 {
            self.tension.saturating_sub(2)
        } else {
            (self.tension + burden.min(2) as u8).min(14)
        };
        self.tension_days += u64::from(self.tension >= 7);
    }
}
impl Society {
    pub(in crate::meadow) fn social_strain(&self) -> u8 {
        self.population.housing.outcomes.tension
    }
    #[cfg(test)]
    pub(in crate::meadow) fn integration_totals(&self) -> [u64; 9] {
        let o = &self.population.housing.outcomes;
        [
            o.completed,
            o.stable,
            o.interrupted,
            o.arrivals,
            o.integrated,
            o.later_days,
            o.later_jobs,
            o.prolonged,
            o.tension_days,
        ]
    }
}
#[test]
fn integration_stability_needs_recent_work_and_clear_bills() {
    let mut totals = Outcomes::default();
    for (miss, clear) in [(0, true), (77, true), (0, false)] {
        let mut r = FollowUp {
            arrival: true,
            ..Default::default()
        };
        for day in 1..=90 {
            assert!(r.valid());
            assert_eq!(r.observe(day != miss, clear, &mut totals), day < 90);
        }
    }
    assert_eq!(
        (totals.integrated, totals.arrivals, totals.later_days),
        (1, 3, 180)
    );
    for _ in 0..7 {
        totals.strain(1, 0);
    }
    assert_eq!(totals.tension, 7);
    for _ in 0..4 {
        totals.strain(0, 0);
    }
    assert_eq!(totals.tension, 0);
    assert!(totals.valid());
}
