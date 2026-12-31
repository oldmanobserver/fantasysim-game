//! Weekly local fixtures. All times are local minutes since midnight.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sport {
    Skyball,
    Moonbow,
    Rune,
    Craft,
    Drake,
}
impl Sport {
    pub const ALL: [Self; 5] = [
        Self::Skyball,
        Self::Moonbow,
        Self::Rune,
        Self::Craft,
        Self::Drake,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Skyball => "Skyball",
            Self::Moonbow => "Moonbow archery",
            Self::Rune => "Rune capture",
            Self::Craft => "Craft trials",
            Self::Drake => "Drake racing",
        }
    }
    pub fn schedule(self) -> (u64, u16, u16) {
        match self {
            Self::Skyball => (1, 1080, 1260),
            Self::Moonbow => (2, 1140, 1260),
            Self::Rune => (3, 1020, 1200),
            Self::Craft => (5, 720, 1020),
            Self::Drake => (6, 840, 1080),
        }
    }
    pub fn next_day(self, day: u64, minute: u16) -> u64 {
        let (weekday, _, end) = self.schedule();
        let offset = (weekday + 7 - day % 7) % 7;
        day + if offset == 0 && minute >= end {
            7
        } else {
            offset
        }
    }
    pub fn live(self, day: u64, minute: u16) -> bool {
        let (_, start, end) = self.schedule();
        self.next_day(day, minute) == day && (start..end).contains(&minute)
    }
    pub fn round(self, day: u64, minute: u16) -> Option<u16> {
        let (_, start, end) = self.schedule();
        let interval = (end - start) / 15;
        if self.live(day, minute) && (minute - start).is_multiple_of(interval) {
            Some(1 + (minute - start) / interval)
        } else {
            None
        }
    }
}
#[test]
fn weekly_fixtures_have_fifteen_rounds_at_simulation_speed() {
    for s in Sport::ALL {
        let (d, start, end) = s.schedule();
        for day in [d, d + 7] {
            assert_eq!(s.next_day(day, start - 2), day);
            assert_eq!(s.next_day(day, end), day + 7);
            assert_eq!(
                (0..1440)
                    .step_by(2)
                    .filter_map(|m| s.round(day, m))
                    .collect::<Vec<_>>(),
                (1..=15).collect::<Vec<_>>()
            );
            assert!(!s.live(day + 1, start));
        }
    }
}
