//! A clock-based household routine shared by the directory and indoor movement.
//! Movement, duty, illness and purchases always outrank a domestic task.
use super::*;

impl City {
    pub fn daily_action(&self, id: u64) -> &'static str {
        let Some(r) = self.world.economy.residents.get(&id) else {
            return "Away";
        };
        let action = self.activity(id);
        if matches!(action, "At home" | "Sleeping") {
            if self.door(r.home) != Some(r.at) || r.next != r.at {
                return "Returning home";
            }
            return self.daily_action_at(id, self.minute());
        }
        action
    }

    /// Sample the home timetable for transitions without moving the town clock.
    pub fn daily_action_at(&self, id: u64, minute: u16) -> &'static str {
        let e = &self.world.economy;
        let Some(r) = e.residents.get(&id) else {
            return "Away";
        };
        let age = self.live_age(id).unwrap_or_default();
        let child = age < lives::span(r.ancestry).grown;
        let young = age < 4 * lives::YEAR;
        let early = self.working_hours(id).is_some_and(|h| h.start <= 420);
        let wake = if early {
            300
        } else if child {
            390
        } else {
            360
        };
        let bedtime = if young {
            1140
        } else if child {
            1230
        } else if early {
            1260
        } else {
            1320
        };
        if minute < wake || minute >= bedtime || young && (780..870).contains(&minute) {
            return "Sleeping";
        }
        if minute < wake + 12 {
            return "Washing";
        }
        let food = e.stock.get(&r.home).copied().unwrap_or_default() > 0;
        let meal = match minute {
            312..=359 if early => Some((312, "Eating breakfast")),
            402..=477 => Some((402, "Eating breakfast")),
            708..=779 => Some((708, "Eating lunch")),
            1068..=1159 => Some((1068, "Eating supper")),
            1200..=1309
                if self
                    .working_hours(id)
                    .is_some_and(|s| s.end >= 1200 && minute >= s.end) =>
            {
                Some((1200, "Eating supper"))
            }
            _ => None,
        };
        if let Some((begin, name)) = meal.filter(|_| food) {
            if minute < begin + 24 && !child {
                let cook = e.residents.iter().find_map(|(&other, member)| {
                    (member.home == r.home
                        && member.target.is_none()
                        && member.at == r.at
                        && member.at == member.next
                        && !member.blocked
                        && self.can_work(other, member.ancestry)
                        && !self.on_duty(other)
                        && !self.recovering(other)
                        && (begin != 312
                            || self.working_hours(other).is_some_and(|h| h.start <= 420)))
                    .then_some(other)
                });
                if cook == Some(id) {
                    return "Cooking";
                }
            }
            if minute >= begin + 24 {
                return name;
            }
        }
        if minute >= bedtime - 20 {
            return "Washing";
        }
        if young {
            return "Playing";
        }
        let offset = (id.wrapping_mul(13) ^ self.day()) % 4;
        match (u64::from(minute / 48) + offset) % 4 {
            0 if child => "Playing",
            0 => "Tidying up",
            1 if e.residents.iter().any(|(&other, member)| {
                other != id
                    && member.home == r.home
                    && member.target.is_none()
                    && member.at == r.at
                    && member.next == r.at
                    && !member.blocked
                    && !self.on_duty(other)
            }) =>
            {
                "Talking"
            }
            _ => "Reading",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn household_routine_uses_clock_food_and_one_cook() {
        let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
        for _ in 0..75 {
            c.step();
        }
        let (&person, r) = c
            .world
            .economy
            .residents
            .iter()
            .find(|(id, r)| c.can_work(**id, r.ancestry) && !c.on_duty(**id))
            .unwrap();
        let home = r.home;
        let door = c.door(home).unwrap();
        let mut ids = vec![];
        for (&id, r) in &mut c.world.economy.residents {
            if r.home == home {
                r.at = door;
                r.next = door;
                r.target = None;
                r.blocked = false;
                ids.push(id);
            }
        }
        c.world.economy.stock.insert(home, 1);
        assert_eq!(c.daily_action_at(person, 120), "Sleeping");
        assert_eq!(
            ids.iter()
                .filter(|&&i| c.daily_action_at(i, 720) == "Cooking")
                .count(),
            1
        );
        assert_eq!(c.daily_action_at(person, 750), "Eating lunch");
        c.world.economy.stock.insert(home, 0);
        assert_ne!(c.daily_action_at(person, 750), "Eating lunch");
    }
}
