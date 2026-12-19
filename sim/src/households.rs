// X05 trial. A delivery is due BEFORE consumption. A fast interval never
// crosses a delivery, a shortage transition or the requested end boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    pub food: u32,
    pub due: u32,
    pub period: u32,
    pub deliveries: u32,
    pub hungry_days: u32,
    pub first_shortage: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct District {
    pub day: u32,
    pub homes: Vec<Household>,
}
impl District {
    pub fn new(seed: u32, count: usize) -> Self {
        let homes = (0..count)
            .map(|i| {
                let v = (i as u32).wrapping_mul(2654435761) ^ seed;
                let period = 13 + v % 30;
                Household {
                    food: 10 + v % 105,
                    due: 1 + (v >> 10) % period,
                    period,
                    deliveries: 0,
                    hungry_days: 0,
                    first_shortage: 0,
                }
            })
            .collect();
        Self { day: 0, homes }
    }
    pub fn daily(&mut self, days: u32) {
        for _ in 0..days {
            self.day += 1;
            for h in &mut self.homes {
                if h.due == self.day {
                    h.food += 96;
                    h.due += h.period;
                    h.deliveries += 1
                }
                if h.food < 4 {
                    h.hungry_days += 1;
                    if h.first_shortage == 0 {
                        h.first_shortage = self.day
                    }
                }
                h.food = h.food.saturating_sub(4);
            }
        }
    }
    pub fn advance(&mut self, days: u32) {
        let end = self.day + days;
        for h in &mut self.homes {
            let mut day = self.day;
            while day < end {
                if h.due == day + 1 {
                    h.food += 96;
                    h.due += h.period;
                    h.deliveries += 1
                }
                let span = (end - day).min(h.due - day - 1);
                let fed = span.min(h.food / 4);
                if fed < span {
                    if h.first_shortage == 0 {
                        h.first_shortage = day + fed + 1
                    }
                    h.hungry_days += span - fed;
                }
                h.food = h.food.saturating_sub(4 * span);
                day += span;
            }
        }
        self.day = end;
    }
}
#[test]
fn split_at_every_kind_of_boundary() {
    for seed in [0, 46, u32::MAX] {
        let mut a = District::new(seed, 1024);
        let mut b = a.clone();
        for n in [0, 1, 2, 12, 28, 31, 73, 213, 720] {
            a.daily(n);
            b.advance(n);
            assert_eq!(a, b)
        }
    }
}
