//! Conflict pressure belongs to a corridor and its two endpoint populations.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Peace {
    pub weariness: [u8; 2],
}
impl Peace {
    pub(super) fn review_mood(&mut self, mobilized: bool, shortage: [Shortage; 2]) {
        for (w, lack) in self.weariness.iter_mut().zip(shortage) {
            *w = if mobilized {
                (*w + 2).min(100)
            } else if *w > 0 && lack != Shortage::None {
                (*w + 1).min(100)
            } else {
                w.saturating_sub(1)
            };
        }
    }
    pub(super) fn battle(&mut self, s: usize, loss: bool, town: &City) {
        let strain = town.world.finance.arrears > 0 || town.world.finance.cash < 750;
        self.weariness[s] =
            (self.weariness[s] + 22 + 10 * u8::from(loss) + 6 * u8::from(strain)).min(100);
    }
}
impl Survey {
    pub(super) fn seek_relief(&mut self, pressure: u8) {
        // Preserve the number of ballots as voters move from work and trade to care.
        for i in [1, 2] {
            let switch = self.support[i] * u32::from(pressure) / 100;
            self.support[i] -= switch;
            self.support[0] += switch;
        }
    }
}
#[test]
fn muster_weariness_and_ballots() {
    let c = trade::tests::village();
    let mut p = Peace::default();
    p.battle(0, true, &c);
    p.battle(1, false, &c);
    assert!(p.weariness[0] > p.weariness[1]);
    let mut votes = Survey {
        support: [1, 4, 5],
        ..Default::default()
    };
    votes.seek_relief(50);
    assert_eq!(votes.support, [5, 2, 3]);
    for _ in 0..100 {
        p.review_mood(false, [Shortage::None; 2]);
    }
    assert_eq!(p.weariness, [0, 0]);
}
