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
        if let Some(site) = r.job.filter(|&j| {
            r.target == Some(j)
                && !r.shopping
                && !r.leisure
                && !r.blocked
                && r.at == r.next
                && self.door(j) == Some(r.at)
        }) {
            if !self.on_duty(id) && !self.recovering(id) && r.basket == 0 {
                if let Some(hours) = self
                    .working_hours(id)
                    .filter(|h| h.contains(&self.minute()))
                {
                    let elapsed = self.minute() - hours.start;
                    let ending = hours.end - self.minute() <= 24;
                    let role = self.world.lots[&site].kind;
                    if ending {
                        return match role {
                            School => "Marking lessons",
                            Clinic => "Preparing handover",
                            Farms => "Putting tools away",
                            Commerce => "Counting receipts",
                            _ => "Cleaning tools",
                        };
                    }
                    return match role {
                        Farms if self.crop_percent() == 0 => "Maintaining tools",
                        Farms => match self.site_label(site) {
                            "Mushroom farm" => "Tending mushroom beds",
                            "Orchard" => "Tending fruit trees",
                            _ if elapsed < 48 => "Checking fields",
                            _ => "Working the fields",
                        },
                        Industry => match self.site_label(site) {
                            "Ore mine" => "Mining ore",
                            "Quarry" => "Cutting stone",
                            "Resin grove" => "Collecting resin",
                            "Woodcraft studio" => "Shaping wood",
                            "Forge" => "Working the forge",
                            _ if elapsed < 36 => "Preparing a workbench",
                            _ => "Crafting goods",
                        },
                        School if elapsed < 30 => "Preparing lessons",
                        School => "Teaching",
                        Clinic => match self.clinic_wing(site) {
                            Some(services::Wing::Ward) => "Making ward rounds",
                            Some(services::Wing::Trauma) => "Checking trauma supplies",
                            None => "Preparing remedies",
                        },
                        Commerce => match self.venue_kind(site) {
                            "Bakery" => match elapsed % 144 {
                                0..=39 => "Kneading dough",
                                40..=71 => "Preparing trays",
                                72..=119 => "Baking bread",
                                _ => "Cooling loaves",
                            },
                            "Brewery" => "Tending the vats",
                            "Banquet hall" => "Setting tables",
                            "Tea house" => "Brewing tea",
                            "Restaurant" if elapsed < 60 => "Preparing meals",
                            "Market" if elapsed < 36 => "Stocking stalls",
                            "Market" => "Tending a stall",
                            _ => action,
                        },
                        _ => action,
                    };
                }
            }
        }
        action
    }

    // Pair dependent children with available adults in resident order. A
    // caregiver who is away or on duty cannot appear at the table by proxy.
    fn care_task(&self, id: u64, r: &Resident, minute: u16, food: bool) -> Option<&'static str> {
        let (helper, child) = match minute {
            390..=401 => ("Helping a child wash", "Washing with help"),
            426..=451 | 732..=755 | 1092..=1117 if food => ("Feeding a child", "Eating with help"),
            588..=623 | 924..=959 => ("Playing with a child", "Playing together"),
            766..=779 | 1120..=1139 => ("Settling a child", "Getting ready for bed"),
            _ => return None,
        };
        if self.door(r.home) != Some(r.at) {
            return None;
        }
        let mut adult = None;
        let mut infant = None;
        for (&key, other) in &self.world.economy.residents {
            if other.home != r.home
                || other.target.is_some()
                || other.blocked
                || other.at != r.at
                || other.next != r.at
                || self.on_duty(key)
            {
                continue;
            }
            if self.live_age(key).is_some_and(|age| age < 4 * lives::YEAR) {
                infant.get_or_insert(key);
            } else if self.can_work(key, other.ancestry) {
                adult.get_or_insert(key);
            }
            if infant.is_some() && adult.is_some() {
                break;
            }
        }
        match (adult, infant) {
            (Some(a), Some(_)) if a == id => Some(helper),
            (Some(_), Some(i)) if i == id => Some(child),
            _ => None,
        }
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
        let food = e.stock.get(&r.home).copied().unwrap_or_default() > 0;
        if let Some(task) = self.care_task(id, r, minute, food) {
            return task;
        }
        if minute < wake + 12 {
            return "Washing";
        }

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

#[test]
fn a_day_on_living_street_is_observation_independent() -> Result<(), String> {
    let mut town = City::living_street([36, 12, 16, 30, 24])?;
    let mut control = City::living_street(town.capacity)?;
    let mut seen = std::collections::BTreeSet::new();
    for tick in 0..720 {
        for &id in town.world.economy.residents.keys() {
            seen.insert(town.daily_action(id));
        }
        town.step();
        control.step();
        if tick % 120 == 0 {
            let save = town.encode()?;
            assert_eq!(save, control.encode()?);
            town.restore(&save)?;
        }
    }
    println!("Living Street activities {seen:?}");
    assert!(seen.contains("Studying") && seen.contains("Sleeping"));
    assert!(seen.contains("Teaching") && seen.contains("Washing"));
    assert_eq!(town.encode()?, control.encode()?);
    Ok(())
}

#[test]
fn supervised_toddler_stays_home_and_gets_a_real_helper() -> Result<(), String> {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let (&adult, r) = c
        .world
        .economy
        .residents
        .iter()
        .find(|(&id, r)| {
            c.can_work(id, r.ancestry)
                && c.world
                    .economy
                    .residents
                    .iter()
                    .any(|(&other, r2)| other > id && r2.home == r.home)
        })
        .unwrap();
    let home = r.home;
    let door = c.door(home).unwrap();
    let child = *c
        .world
        .economy
        .residents
        .iter()
        .find(|(&id, r)| id > adult && r.home == home)
        .unwrap()
        .0;
    let mut state = serde_json::to_value(&c.world.society).unwrap();
    state["population"]["ages"][child.to_string()] = serde_json::json!(lives::YEAR);
    c.world.society = serde_json::from_value(state).unwrap();
    for (&id, r) in &mut c.world.economy.residents {
        if r.home != home {
            continue;
        }
        r.target = None;
        r.leisure = false;
        r.shopping = false;
        r.basket = 0;
        r.blocked = false;
        r.at = door;
        r.next = door;
        if id == child {
            r.job = None
        }
    }
    c.world.economy.stock.insert(home, 4);
    assert_eq!(c.daily_action_at(adult, 744), "Feeding a child");
    assert_eq!(c.daily_action_at(child, 744), "Eating with help");
    assert_eq!(c.daily_action_at(child, 790), "Sleeping");
    assert_eq!(c.daily_action_at(adult, 930), "Playing with a child");
    c.world.economy.stock.insert(home, 0);
    assert_ne!(c.daily_action_at(adult, 744), "Feeding a child");
    c.world.economy.stock.insert(home, 4);
    for _ in 0..380 {
        c.step();
        let child = &c.world.economy.residents[&child];
        assert_eq!((child.at, child.next, child.target), (door, door, None));
        assert!(!child.shopping && !child.leisure);
    }
    Ok(())
}
