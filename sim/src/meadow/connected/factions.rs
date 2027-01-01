//! Council survey. Each address votes once regardless of family size.
use super::*;
#[derive(Default, Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Survey {
    pub support: [u32; 3],
    pub guild: u32,
    pub forge: u32,
    pub grove: u32,
    pub exchange: u32,
    pub hearth: u32,
    pub roots: u8,
    #[serde(default)]
    pub traditions: u8,
}
impl Survey {
    pub(super) fn valid(&self) -> bool {
        let total = self.support.iter().map(|&n| u64::from(n)).sum::<u64>();
        total <= u64::from(SIZE)
            && self.traditions <= 15
            && [
                self.guild,
                self.forge,
                self.grove,
                self.exchange,
                self.hearth,
            ]
            .iter()
            .all(|&n| u64::from(n) <= total)
    }
    fn ballot(&mut self, cash: i64, wages: i64, customs: u8, faith: bool) {
        let guild = customs & 1 != 0;
        let forge = customs & 2 != 0;
        let grove = customs & 4 != 0;
        let exchange = customs & 8 != 0;
        self.guild += u32::from(guild);
        self.forge += u32::from(forge);
        self.grove += u32::from(grove);
        self.exchange += u32::from(exchange);
        self.hearth += u32::from(faith);
        // Need comes first. At modest incomes civic institutions compete
        // for support. A tied household keeps its economic preference.
        let mut choice = if cash < 8 {
            0
        } else if wages == 0 {
            1
        } else {
            2
        };
        if (8..44).contains(&cash) {
            let mut scores = [
                u8::from(faith) + u8::from(grove),
                u8::from(forge),
                u8::from(guild) + u8::from(exchange),
            ];
            scores[choice] += u8::from(wages == 0);
            for i in 0..3 {
                if scores[i] > scores[choice] {
                    choice = i;
                }
            }
        }
        self.support[choice] += 1;
    }
    pub(super) fn collect(c: &City) -> Self {
        let mut result = Self {
            traditions: c.world.associations.traditions(),
            ..Default::default()
        };
        for (&id, a) in &c.world.finance.households {
            result.ballot(
                a.cash,
                a.wages,
                c.world.cultures.participation(id),
                c.world.rites.joy(id) > 0,
            );
        }
        for r in c.world.economy.residents.values() {
            result.roots |= r.ancestry;
        }
        result
    }
    pub fn identity(&self) -> String {
        let mut labels = Vec::new();
        for (bit, label) in [(1, "Human"), (2, "Dwarven"), (4, "Elven")] {
            if self.roots & bit != 0 {
                labels.push(label)
            }
        }
        // A survey aggregates entire households. Empty means no census and
        // every bit of a nonempty mask is a resident ancestry.
        for bit in [8, 16, 32, 64, 128] {
            if self.roots & bit != 0 {
                labels.push(heritage_label(bit));
            }
        }
        if labels.is_empty() {
            "No census".into()
        } else {
            labels.join(" / ")
        }
    }
    pub(super) fn affinity(&self, peer: &Self) -> u32 {
        let common = (self.roots & peer.roots).count_ones();
        let exchange = self.exchange > 0 || peer.exchange > 0;
        (self.traditions & peer.traditions).count_ones()
            + u32::from(common > 0)
            + u32::from(exchange && self.roots != peer.roots)
            + [
                (self.guild, peer.guild),
                (self.forge, peer.forge),
                (self.grove, peer.grove),
                (self.hearth, peer.hearth),
            ]
            .iter()
            .filter(|&&(a, b)| a > 0 && b > 0)
            .count() as u32
    }
}
#[test]
fn local_institutions_compete() {
    let mut s = Survey::default();
    s.ballot(12, 3, 2, false);
    s.ballot(12, 3, 0, true);
    s.ballot(1, 3, 1, false);
    s.ballot(12, 0, 9, false);
    assert_eq!(s.support, [2, 1, 1]);
    assert!(s.valid());
    s.roots = 1;
    let other = Survey {
        roots: 2,
        ..Default::default()
    };
    assert_eq!(s.affinity(&other), 1);
    s.exchange = 0;
    assert_eq!(s.affinity(&other), 0);
}

#[test]
fn extended_census_keeps_every_ancestry_and_the_separate_customs_mask() {
    let mut survey = Survey::default();
    assert_eq!(survey.identity(), "No census");
    for roots in 1..=u8::MAX {
        survey.roots = roots;
        assert!(survey.valid());
        assert_eq!(
            survey.identity().split(" / ").count(),
            roots.count_ones() as usize
        );
        assert_eq!(survey.affinity(&survey), 1);
    }
    survey.traditions = 16;
    assert!(!survey.valid());
}
