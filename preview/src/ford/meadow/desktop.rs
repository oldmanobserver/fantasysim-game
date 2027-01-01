//! The desktop scheduler advances one city edge per event-loop turn. This
//! keeps accumulated work out of presentation and yields between slow steps.
use super::*;
use std::time::{Duration, Instant};

impl Meadow {
    pub(crate) fn pump(&mut self, base: &mut Instant, now: Instant, drawing: bool) -> bool {
        let due = self.step_due(*base);
        if !drawing && due.is_none_or(|at| at > now) {
            return false;
        }
        // A late wake must not dispatch a whole batch of city steps before
        // returning control to the window. Keep unpaid time for the next wake.
        // Preserve normal interpolation past the edge. Only split a batch
        // when a second whole step would otherwise be processed here.
        let end = match due {
            Some(at) => {
                let elapsed = now.saturating_duration_since(*base).as_secs_f32();
                if self.clock + elapsed * self.speed as f32 >= 2.0 {
                    at.min(now).min(*base + Duration::from_millis(500))
                } else {
                    now.min(*base + Duration::from_millis(500))
                }
            }
            None => now,
        };
        let elapsed = end.saturating_duration_since(*base);
        *base = end;
        self.tick(elapsed.as_secs_f32().min(0.5));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn street() -> Meadow {
        let mut m = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
        m.paused = false;
        m.speed = 12;
        m
    }
    #[test]
    fn delayed_display_yields_between_steps_and_replays_all_history() {
        let mut m = street();
        let mut reference = street();
        let mut base = Instant::now();
        // One ms past the ninth deadline to avoid an exact f32 tie.
        let now = base + Duration::from_millis(751);
        let first = m.city.world.ticks;
        for edge in 1..=9 {
            assert!(m.pump(&mut base, now, edge == 1));
            assert_eq!(m.city.world.ticks, first + edge);
            reference.tick(1. / 12.);
        }
        assert!(!m.pump(&mut base, now, false));
        assert_eq!(m.city.encode().unwrap(), reference.city.encode().unwrap());
        assert!((m.clock - 0.012).abs() < 0.0001);
    }
    #[test]
    fn draw_deadline_advances_interpolation_once_and_menu_holds_time() {
        let mut m = street();
        let mut base = Instant::now();
        let now = base + Duration::from_millis(25);
        assert!(!m.pump(&mut base, now, false));
        assert!(m.pump(&mut base, now, true));
        let clock = m.clock;
        assert!((clock - 0.3).abs() < 0.00001);
        m.start_home();
        let later = now + Duration::from_secs(4);
        assert!(m.pump(&mut base, later, true));
        assert_eq!(base, later);
        assert_eq!(m.clock, clock);
    }
    #[test]
    fn frequent_and_sparse_draws_agree_at_all_speeds() {
        for speed in [1, 4, 12] {
            let mut dense = street();
            let mut sparse = street();
            dense.speed = speed;
            sparse.speed = speed;
            let start = Instant::now();
            let (mut a, mut b) = (start, start);
            for ms in 1..=1010 {
                let now = start + Duration::from_millis(ms);
                dense.pump(&mut a, now, ms % 7 == 0);
                sparse.pump(&mut b, now, ms % 300 == 0);
            }
            assert_eq!(dense.city.world.ticks, speed as u64);
            assert_eq!(dense.city.encode().unwrap(), sparse.city.encode().unwrap());
        }
    }
}
