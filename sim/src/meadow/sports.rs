//! Weekly local fixtures. All times are local minutes since midnight.
use super::*;
pub mod competition;
pub mod regional;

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
    pub fn favorite(id: u64) -> Self {
        Self::ALL[(id.wrapping_mul(0x9e3779b97f4a7c15).rotate_left(19) % 5) as usize]
    }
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

impl Sport {
    pub fn kind(self) -> services::Kind {
        use services::Kind::*;
        match self {
            Self::Skyball => Arena,
            Self::Drake => RaceTrack,
            Self::Rune => RuneField,
            Self::Moonbow => Archery,
            Self::Craft => Pavilion,
        }
    }
    pub fn from_kind(k: services::Kind) -> Option<Self> {
        if k == services::Kind::Stadium {
            return Some(Self::Skyball);
        }
        Self::ALL.into_iter().find(|s| s.kind() == k)
    }
}
impl City {
    pub fn sport_at(&self, id: Id) -> Option<Sport> {
        let site = self.world.services.sites.get(&id)?;
        Sport::from_kind(site.kind).filter(|_| site.progress == 6)
    }
    pub fn sport_open(&self, id: Id) -> bool {
        self.sport_at(id).is_some()
            && self.world.services.sites[&id].staff > 0
            && self.service_road(id).is_some()
    }
    pub fn next_sport(&self, sport: Sport, after: Option<Id>) -> Option<Id> {
        let mut ids = self
            .world
            .services
            .sites
            .keys()
            .copied()
            .filter(|&i| self.sport_at(i) == Some(sport));
        let first = ids.next()?;
        Some(
            std::iter::once(first)
                .chain(ids)
                .find(|&i| after.is_none_or(|j| j < i))
                .unwrap_or(first),
        )
    }
    pub fn sport_status(&self, id: Id) -> String {
        let Some(sport) = self.sport_at(id) else {
            return "Under construction".into();
        };
        if self.service_road(id).is_none() {
            return "Needs road access".into();
        }
        if !self.sport_open(id) {
            return "Needs staff".into();
        }
        let (_, start, end) = sport.schedule();
        let d = sport.next_day(self.day(), self.minute())
            + 7 * u64::from(sport.live(self.day(), self.minute()) && !self.fixture_live(id));
        if self.fixture_live(id) {
            format!("Live until {:02}:00", end / 60)
        } else {
            format!("Day {d}   {:02}:00 to {:02}:00", start / 60, end / 60)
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
