//! Founder influence persists through address changes. Some heads diverge.
use super::*;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Taste {
    Frugal,
    Ambitious,
    Extravagant,
    Charitable,
    Traditional,
    PowerHungry,
}
use Taste::*;
impl Taste {
    fn choose(founder: u64, head: u64, seed: u32) -> Self {
        let mix = |id: u64| (id ^ u64::from(seed)).wrapping_mul(0x9e3779b97f4a7c15) >> 32;
        let source = if mix(head).is_multiple_of(3) {
            head
        } else {
            founder
        };
        [
            Frugal,
            Ambitious,
            Extravagant,
            Charitable,
            Traditional,
            PowerHungry,
        ][(mix(source) % 6) as usize]
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Frugal => "Frugal",
            Ambitious => "Ambitious",
            Extravagant => "Extravagant",
            Charitable => "Charitable",
            Traditional => "Traditional",
            PowerHungry => "Power-hungry",
        }
    }
    pub(super) fn reserves(self, g: u8) -> i64 {
        if g < 2 {
            return 0;
        }
        match self {
            Frugal => 300,
            Ambitious | Extravagant => 0,
            Traditional => 80,
            Charitable => 150,
            PowerHungry => 100,
        }
    }
    pub(super) fn garden_fund(self) -> i64 {
        match self {
            Frugal => 1400,
            Extravagant => 280,
            Traditional => 500,
            _ => 700,
        }
    }
    pub(super) fn donation(self, spare: i64) -> i64 {
        (spare
            / match self {
                Charitable => 15,
                PowerHungry => 25,
                Frugal => 50,
                _ => 45,
            })
        .min(30)
    }
}
impl City {
    pub(super) fn taste(&self, id: Id) -> Taste {
        let (founder, head, _, _) = self.dynasty(id).unwrap_or((id.into(), id.into(), 0, 0));
        Taste::choose(founder, head, self.world.seed)
    }
}
#[test]
fn inheritance_allows_independent_spending() {
    let original = Taste::choose(1, 1, 46);
    let same = (2..102)
        .filter(|&h| Taste::choose(1, h, 46) == original)
        .count();
    assert!((50..95).contains(&same));
    assert!(Frugal.reserves(3) > Ambitious.reserves(3));
    assert!(Charitable.donation(250) > PowerHungry.donation(250));
    assert!(Extravagant.garden_fund() < Traditional.garden_fund());
}
