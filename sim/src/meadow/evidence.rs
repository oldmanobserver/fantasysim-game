//! The Black Tor lamp belongs to the regional mine's history. Library access,
//! testimony and museum custody have independent effective dates.
use super::{lineage::Lineage, realms::Realms};
use serde::{Deserialize, Serialize};

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub first: Option<u64>,
    pub miner: Option<u64>,
    observer: Option<u64>,
    pub lost: Option<u64>,
    missing: Option<u64>,
    pub recovered: Option<u64>,
    pub witness: Option<u64>,
    pub displayed: Option<u64>,
    pub festival: Option<u64>,
}
fn by(event: Option<u64>, day: u64) -> bool {
    event.is_some_and(|d| d <= day)
}
impl Evidence {
    pub fn day(&mut self, day: u64, lineage: &Lineage, realms: &Realms) {
        if self.first.is_none() && realms.founded == Some(day) {
            self.observer = lineage.witness(day);
            self.miner = lineage
                .people
                .keys()
                .copied()
                .find(|&id| Some(id) != self.observer)
                .or(self.observer);
            if self.miner.is_some() {
                self.first = Some(day);
            }
        }
        if self.first.is_none() {
            return;
        }
        if realms.ruin == Some(day) {
            self.missing = Some(day);
        }
        if realms.visit == Some(day) && self.missing.is_some() {
            self.recovered = Some(day);
            self.witness = self.observer.filter(|&id| {
                lineage
                    .people
                    .get(&id)
                    .is_some_and(|p| p.died.is_none_or(|d| d > day))
            });
        }
        if self.recovered.is_some_and(|d| day > d) && self.displayed.is_none() {
            self.displayed = Some(day);
        }
    }
    pub fn library(&self, day: u64) -> bool {
        !by(self.lost, day)
    }
    pub fn known(&self, day: u64) -> bool {
        by(self.first, day)
            && (self.library(day) || (by(self.recovered, day) && self.witness.is_some()))
    }
    pub fn lose_library(&mut self, day: u64) -> bool {
        if day == 0 || self.lost.is_some() {
            return false;
        }
        self.lost = Some(day);
        true
    }
    pub fn commemorate(&mut self, day: u64) -> bool {
        if !self.known(day) || self.festival.is_some() {
            return false;
        }
        self.festival = Some(day);
        true
    }
    pub fn lines(&self, day: u64) -> Vec<String> {
        let mut lines = vec![if self.library(day) {
            "Library   register available".into()
        } else {
            "Library lost   copies destroyed".into()
        }];
        let Some(start) = self.first.filter(|&d| d <= day) else {
            lines.push("Awaiting the first miners".into());
            return lines;
        };
        let label = |id: Option<u64>| id.map(Lineage::label).unwrap_or_else(|| "unknown".into());
        lines.push(format!("Day {start}  Tor ore > brass lamp #1"));
        lines.push(format!("Fact   miner {} lit the cut", label(self.miner)));
        lines.push(if self.known(day) {
            format!("Account   {} credited", label(self.miner))
        } else {
            "Account   maker and user unknown".into()
        });
        if by(self.missing, day) {
            lines.push("Mine abandoned   owner unknown".into());
        }
        if let Some(d) = self.recovered.filter(|&d| d <= day) {
            lines.push(format!("Day {d}  New Tor recovered lamp"));
            lines.push(format!("Testimony   {}", label(self.witness)));
        }
        if let Some(d) = self.displayed.filter(|&d| d <= day) {
            lines.push(format!("Day {d}  Museum holds it in trust"));
        }
        if let Some(d) = self.festival.filter(|&d| d <= day) {
            lines.push(format!(
                "Lamp vigil   next Day {}",
                day + (360 - (day - d) % 360) % 360
            ));
        }
        lines.push(if !self.library(day) || by(self.missing, day) {
            "Reconstruction   gaps in record".into()
        } else {
            "Written record   no footage".into()
        });
        lines
    }
    pub fn valid(&self, day: u64) -> bool {
        [
            self.first,
            self.lost,
            self.missing,
            self.recovered,
            self.displayed,
            self.festival,
        ]
        .into_iter()
        .flatten()
        .all(|d| (1..=day).contains(&d))
            && self.first.is_some() == self.miner.is_some()
            && self.missing.is_none_or(|d| by(self.first, d))
            && self.recovered.is_none_or(|d| by(self.missing, d))
            && self.displayed == self.recovered.filter(|&d| d < day).map(|d| d + 1)
            && self.festival.is_none_or(|d| self.known(d))
    }
    pub fn linked(&self, lineage: &Lineage, realms: &Realms) -> bool {
        self.first == realms.founded
            && self.missing == realms.ruin
            && self.recovered == realms.visit
            && self.observer == self.first.and_then(|d| lineage.witness(d))
            && self.miner
                == self.first.and_then(|day| {
                    lineage
                        .people
                        .iter()
                        .find_map(|(&id, p)| {
                            (p.since == day && Some(id) != self.observer).then_some(id)
                        })
                        .or(self.observer)
                })
            && self.witness
                == self.observer.filter(|id| {
                    self.recovered.is_some_and(|d| {
                        lineage
                            .people
                            .get(id)
                            .is_some_and(|p| p.died.is_none_or(|death| death > d))
                    })
                })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn library_loss_does_not_rewrite_history() {
        let mut e = Evidence {
            first: Some(1),
            miner: Some(3),
            observer: Some(7),
            ..Default::default()
        };
        let before = e.lines(9);
        assert!(e.lose_library(10));
        assert!(e.known(9) && !e.known(11));
        assert!(!e.commemorate(11));
        assert!(e.lines(11).iter().any(|s| s.contains("Reconstruction")));
        e.missing = Some(14);
        e.recovered = Some(19);
        e.witness = Some(7);
        e.displayed = Some(20);
        assert!(e.known(19) && !e.known(18));
        assert_eq!(before, e.lines(9));
        assert!(e.commemorate(20));
        assert!(e.valid(20) && !e.valid(19));
        let now = e.lines(21);
        assert!(now.iter().any(|s| s.contains("owner unknown")));
        assert!(now.iter().any(|s| s.contains("Museum")));
        assert!(now.iter().any(|s| s.contains("Day 380")));
    }
}
