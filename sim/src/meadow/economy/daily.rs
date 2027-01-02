//! A clock-based household routine shared by the directory and indoor movement.
//! Movement, duty, illness and purchases always outrank a domestic task.
use super::*;

// Opening and closing duties follow the same rota that dispatched the
// worker. Probe either side of the minute so night shifts span midnight.
fn service_task(kind: services::Kind, slot: usize, minute: u16, served: u32) -> &'static str {
    use services::Kind::*;
    if !kind.shift(slot, minute) {
        return "Off shift";
    }
    let opening = !kind.shift(slot, (minute + 1440 - 36) % 1440);
    let closing = !kind.shift(slot, (minute + 24) % 1440);
    if !opening && !closing && served > 0 {
        return kind.task();
    }
    let (prepare, finish) = match kind {
        TownHall | Merchants => ("Sorting petitions", "Filing decisions"),
        Bank | Vault | Mint => ("Checking the vault", "Closing the ledgers"),
        Granary => ("Checking grain bins", "Inspecting the storehouse"),
        Hospital => ("Reviewing patient notes", "Handing over the ward"),
        University | Academy | Engineering => {
            ("Preparing the lecture room", "Reviewing study notes")
        }
        Guild | Exchange => ("Sorting commissions", "Updating the order book"),
        Temple | Cathedral => ("Preparing the sanctuary", "Closing the sanctuary"),
        Library | Archive => ("Preparing reading desks", "Checking the stacks"),
        Forge | GreatForge | Masons | Runes => ("Inspecting workstations", "Putting tools away"),
        Grove | SacredGrove | Druids | LifeTree => ("Inspecting garden paths", "Tidying the grove"),
        Watch => ("Checking patrol routes", "Writing the watch report"),
        Fire => ("Checking water supplies", "Reviewing the duty log"),
        Kitchen => ("Preparing the kitchen", "Washing serving bowls"),
        Shelter => ("Preparing sleeping places", "Checking the sleeping bays"),
        Ancestors => ("Preparing the gallery", "Tending the lamps"),
        Moonwell => ("Preparing observation notes", "Recording observations"),
        Arena | Stadium | RaceTrack | RuneField | Archery | Pavilion => {
            ("Checking the grounds", "Closing the grounds")
        }
    };
    if closing {
        finish
    } else {
        prepare
    }
}

impl City {
    pub fn daily_action(&self, id: u64) -> &'static str {
        let Some(r) = self.world.economy.residents.get(&id) else {
            return "Away";
        };
        if let Some((site, _)) = self.active_players().get(&id) {
            return if self.is_arena(*site) {
                "Playing Skyball"
            } else {
                "Competing"
            };
        }
        if let Some(site) = r.target.filter(|site| {
            self.sport_at(*site).is_some() && self.world.services.sites[site].crew().contains(&id)
        }) {
            return if r.blocked {
                "Access blocked"
            } else if self.service_road(site) == Some(r.at) && r.at == r.next {
                "Staffing the grounds"
            } else {
                "To the grounds"
            };
        }
        if !r.leisure && r.target.is_some_and(|site| self.sport_at(site).is_some()) {
            return if r.at == r.next {
                "Preparing for competition"
            } else {
                "Walking to the grounds"
            };
        }
        if let Some(estate) = r
            .target
            .and_then(|root| self.world.castle.estates.get(&root))
            .filter(|e| e.workers.contains(&id))
        {
            return if r.blocked {
                "Waiting for a clear route"
            } else if estate.kind == crate::meadow::CastleKind::Keep {
                "On night patrol"
            } else if r.at != r.next {
                "Walking to the gate"
            } else {
                "Staffing the gate"
            };
        }
        let action = self.activity(id);
        if r.leisure && !r.blocked && r.at == r.next {
            if let Some(task) = self.counter_guest(id) {
                return task;
            }
        }
        if matches!(action, "At home" | "Sleeping") {
            if self.door(r.home) != Some(r.at) || r.next != r.at {
                return "Returning home";
            }
            return self.daily_action_at(id, self.minute());
        }
        // A consignment, recovery or a civic assignment must not become
        // ordinary work just because the traveler is still at a doorway.
        if r.blocked
            || r.shopping
            || r.leisure
            || r.at != r.next
            || self.carrying_goods(id)
            || self.on_duty(id)
            || self.recovering(id)
        {
            return action;
        }
        let Some(site) = r.target else {
            return action;
        };
        let minute = self.minute();
        if let Some(service) = self.world.services.sites.get(&site) {
            if self.civic_guest(id, site)
                || service.kind.is_sport()
                || self.service_road(site) != Some(r.at)
            {
                return action;
            }
            if service.progress != 6 || service.staffing == 2 {
                return "Service closed";
            }
            let Some(slot) = service.crew().iter().position(|&who| who == id) else {
                return "Waiting at the entrance";
            };
            return service_task(service.kind, slot, minute, service.served);
        }
        if r.job != Some(site) || self.door(site) != Some(r.at) {
            return action;
        }
        if !self.world.society.open(site) || !self.world.enterprises.open(site) {
            return "Workplace closed";
        }
        let Some(hours) = self.working_hours(id) else {
            return action;
        };
        if !hours.contains(&minute) {
            return if minute < hours.start {
                "Waiting for shift"
            } else {
                "Leaving work"
            };
        }
        let elapsed = minute - hours.start;
        let role = self.world.lots[&site].kind;
        if hours.end - minute <= 24 {
            return match role {
                School => "Marking lessons",
                Clinic => "Preparing handover",
                Farms => "Putting tools away",
                Commerce => "Counting receipts",
                _ => "Cleaning tools",
            };
        }
        match role {
            Farms => self.farm_task(site, elapsed),
            Industry if self.world.zoning.stock.get(&site).is_some_and(|&n| n >= 96) => {
                "Checking full stores"
            }
            Industry => match self.site_label(site) {
                "Ore mine" if elapsed < 36 => "Inspecting mine supports",
                "Ore mine" => "Mining ore",
                "Quarry" if elapsed < 36 => "Marking the stone face",
                "Quarry" => "Cutting stone",
                "Resin grove" if elapsed < 36 => "Checking tapping vessels",
                "Resin grove" => "Collecting resin",
                "Woodcraft studio" if elapsed < 36 => "Laying out carving tools",
                "Woodcraft studio" => "Shaping wood",
                "Forge" if elapsed < 36 => "Preparing the hearth",
                "Forge" => "Working the forge",
                _ if elapsed < 36 => "Preparing a workbench",
                _ => "Crafting goods",
            },
            School if elapsed < 30 => "Preparing lessons",
            School => "Teaching",
            Clinic if elapsed < 36 => "Checking the patient list",
            Clinic => match self.clinic_wing(site) {
                Some(services::Wing::Ward) => "Making ward rounds",
                Some(services::Wing::Trauma) => "Checking trauma supplies",
                None => "Preparing remedies",
            },
            Commerce => self.venue_task(site, elapsed),
            _ => action,
        }
    }

    fn farm_task(&self, site: Id, elapsed: u16) -> &'static str {
        let e = &self.world.economy;
        if let Some(d) = e.deliveries.get(&site) {
            if d.blocked {
                return "Checking a blocked delivery";
            }
            if !d.picked {
                return "Preparing a cart load";
            }
        }
        if self.crop_percent() == 0 {
            return "Maintaining tools";
        }
        let label = self.site_label(site);
        if elapsed < 48 {
            return match label {
                "Mushroom farm" => "Checking bed moisture",
                "Orchard" => "Inspecting the orchard",
                _ => "Checking fields",
            };
        }
        if self.district(site).is_some_and(|district| {
            e.stock.get(&site).copied().unwrap_or_default()
                >= self.storage_limit(district) + self.world.enterprises.storage_bonus(site)
        }) {
            return "Inspecting full stores";
        }
        if label == "Mushroom farm" {
            return "Tending mushroom beds";
        }
        match self.weather() {
            "Drought" => "Checking irrigation",
            "Heavy rain" | "Storm" => "Clearing drainage",
            "Hard frost" | "Snow" if label == "Orchard" => "Pruning fruit trees",
            "Hard frost" | "Snow" => "Protecting crops",
            "Harvest" if label == "Orchard" => "Picking fruit",
            "Harvest" => "Tending the harvest",
            _ if label == "Orchard" => "Tending fruit trees",
            _ => "Working the fields",
        }
    }

    fn venue_task(&self, site: Id, elapsed: u16) -> &'static str {
        let e = &self.world.economy;
        let stocked = e.stock.get(&site).is_some_and(|&n| n > 0);
        if let Some(task) = self.counter_worker(site) {
            return task;
        }
        match self.venue_kind(site) {
            "Bakery" => match elapsed % 144 {
                0..=39 => "Kneading dough",
                40..=71 => "Preparing trays",
                72..=119 => "Baking bread",
                _ => "Cooling loaves",
            },
            "Brewery" if elapsed < 36 => "Inspecting brewing vessels",
            "Brewery" => "Tending the vats",
            "Banquet hall" if elapsed < 60 => "Setting tables",
            "Banquet hall" if self.venue_attendance(site) > 0 => "Hosting a banquet",
            "Banquet hall" => "Preparing the hall",
            "Tea house" if elapsed < 30 => "Preparing the tea service",
            "Tea house" => "Brewing tea",
            "Restaurant" if !stocked => "Checking the pantry",
            "Restaurant" if elapsed < 60 => "Preparing meals",
            "Restaurant" if self.venue_attendance(site) > 0 => "Serving meals",
            "Restaurant" => "Preparing the dining room",
            "Pub" if elapsed < 36 => "Cleaning the bar",
            "Tavern" if elapsed < 36 => "Preparing the common room",
            "Pub" | "Tavern" => "Tending bar",
            "Inn" if elapsed < 48 => "Preparing guest rooms",
            "Inn" if self.venue_attendance(site) > 0 => "Welcoming guests",
            "Inn" => "Tending reception",
            "Market" if !stocked => {
                let incoming = e
                    .deliveries
                    .values()
                    .any(|d| d.market == site && d.picked && !d.blocked);
                if incoming {
                    "Awaiting a delivery"
                } else {
                    "Checking empty stalls"
                }
            }
            "Market" if elapsed < 36 => "Stocking stalls",
            _ => "Tending a stall",
        }
    }

    // Pair dependent children with available adults in resident order. A
    // caregiver who is away or on duty cannot appear at the table by proxy.
    fn care_task(&self, id: u64, r: &Resident, minute: u16, food: bool) -> Option<&'static str> {
        let (helper, child) = match minute {
            390..=401 => ("Helping a child wash", "Washing with help"),
            426..=451 | 732..=755 | 1092..=1117 if food => ("Feeding a child", "Eating with help"),
            426..=451 | 732..=755 | 1092..=1117 => {
                ("Comforting a hungry child", "Hungry with caregiver")
            }
            588..=623 | 924..=959 => ("Playing with a child", "Playing together"),
            766..=779 | 1120..=1139 => ("Settling a child", "Getting ready for bed"),
            _ => return None,
        };
        if self.door(r.home) != Some(r.at) {
            return None;
        }
        let mut adults = Vec::new();
        let mut infants = Vec::new();
        for (&key, other) in &self.world.economy.residents {
            if other.home != r.home
                || other.target.is_some()
                || other.blocked
                || other.at != r.at
                || other.next != r.at
                || self.on_duty(key)
                || self.riding(key)
                || self.recovering(key)
                || other.shopping
                || other.leisure
            {
                continue;
            }
            if self.live_age(key).is_some_and(|age| age < 4 * lives::YEAR) {
                infants.push(key);
            } else if self.can_work(key, other.ancestry) && !self.resting_at(key, minute) {
                adults.push(key);
            }
        }
        adults.into_iter().zip(infants).find_map(|(a, i)| {
            if a == id {
                Some(helper)
            } else if i == id {
                Some(child)
            } else {
                None
            }
        })
    }

    pub(in crate::meadow) fn resting_at(&self, id: u64, minute: u16) -> bool {
        let night = self.night_watch(id)
            || self.world.services.sites.values().any(|s| {
                s.kind == services::Kind::Shelter
                    && s.progress == 6
                    && s.staffing != 2
                    && s.crew().contains(&id)
            });
        let early = self.working_hours(id).is_some_and(|h| h.start <= 420);
        let (wake, bed) = habits::sleep_hours(
            false,
            false,
            early,
            night,
            self.world
                .economy
                .habits
                .get(&id)
                .is_some_and(habits::Habit::tired),
        );
        habits::asleep(minute, wake, bed)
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
        let overnight = self.night_watch(id)
            || r.job.is_none()
                && self.world.services.sites.values().any(|s| {
                    s.kind == services::Kind::Shelter
                        && s.progress == 6
                        && s.staffing != 2
                        && s.crew().contains(&id)
                });
        let (wake, bedtime) = habits::sleep_hours(
            young,
            child,
            early,
            overnight,
            e.habits.get(&id).is_some_and(habits::Habit::tired),
        );
        if habits::asleep(minute, wake, bedtime) || young && (780..870).contains(&minute) {
            return "Sleeping";
        }
        let food = e.stock.get(&r.home).copied().unwrap_or_default() > 0;
        if let Some(task) = self.care_task(id, r, minute, food) {
            return task;
        }
        if (wake..wake + 12).contains(&minute) {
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
                        && !member.shopping
                        && !member.leisure
                        && !self.riding(other)
                        && !self.resting_at(other, minute)
                        && !self.recovering(other)
                        && (begin != 312
                            || self.working_hours(other).is_some_and(|h| h.start <= 420)))
                    .then_some(other)
                });
                if cook == Some(id) {
                    if minute < begin + 6 && self.home_cellar(r.home) {
                        return "Fetching supplies";
                    }
                    return "Cooking";
                }
            }
            if minute >= begin + 24 {
                return name;
            }
        }
        if (bedtime - 20..bedtime).contains(&minute) {
            return "Washing";
        }
        if young {
            return "Playing";
        }
        // Quiet household projects yield to care, shifts, meals and rest.
        if !child && (960..1008).contains(&minute) {
            if let Some((activity, _)) = Self::craft_session(id, r.ancestry, self.day()) {
                return activity;
            }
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
                r.shopping = false;
                r.leisure = false;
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
        let cook = *ids
            .iter()
            .find(|&&id| c.daily_action_at(id, 720) == "Cooking")
            .unwrap();
        c.world.economy.residents.get_mut(&cook).unwrap().target = Some(home);
        assert_ne!(c.daily_action_at(cook, 720), "Cooking");
        let others = ids
            .iter()
            .filter(|&&id| {
                id != cook
                    && c.can_work(id, c.world.economy.residents[&id].ancestry)
                    && !c.on_duty(id)
                    && !c.resting_at(id, 720)
            })
            .count();
        assert_eq!(
            ids.iter()
                .filter(|&&id| c.daily_action_at(id, 720) == "Cooking")
                .count(),
            others.min(1)
        );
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
    assert_eq!(c.daily_action_at(adult, 744), "Comforting a hungry child");
    assert_eq!(c.daily_action_at(child, 744), "Hungry with caregiver");
    c.world.economy.stock.insert(home, 4);
    for _ in 0..380 {
        c.step();
        let child = &c.world.economy.residents[&child];
        assert_eq!((child.at, child.next, child.target), (door, door, None));
        assert!(!child.shopping && !child.leisure);
    }
    Ok(())
}

#[test]
fn civic_routines_follow_shifts_including_midnight() {
    use services::Kind::*;
    for kind in services::ALL.into_iter().chain(services::SIGNATURES) {
        for slot in 0..usize::from(kind.required()) {
            let start = (0..1440u16)
                .find(|&m| kind.shift(slot, m) && !kind.shift(slot, (m + 1439) % 1440))
                .unwrap();
            let end = (0..1440u16)
                .find(|&m| !kind.shift(slot, m) && kind.shift(slot, (m + 1439) % 1440))
                .unwrap();
            assert_eq!(
                service_task(kind, slot, (start + 90) % 1440, 1),
                kind.task()
            );
            assert_ne!(service_task(kind, slot, start, 1), "Off shift");
            assert_ne!(
                service_task(kind, slot, (end + 1438) % 1440, 1),
                kind.task()
            );
            assert_eq!(service_task(kind, slot, end, 1), "Off shift");
        }
    }
    assert_eq!(service_task(Shelter, 0, 0, 1), Shelter.task());
    assert_eq!(service_task(Hospital, 1, 900, 1), Hospital.task());
    assert_eq!(service_task(Hospital, 0, 900, 1), "Off shift");
    assert_ne!(service_task(Kitchen, 0, 510, 0), Kitchen.task());
}

#[test]
fn venue_and_farm_routines_read_real_cart_and_counter_state() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let venue = |kind: &str| (0..SIDE).find(|&id| venues::kind(id) == kind).unwrap();
    let market = venue("Market");
    let farm = tile(20, 47).unwrap();
    assert_eq!(city.venue_task(market, 0), "Checking empty stalls");
    city.world.economy.deliveries.insert(
        farm,
        Delivery {
            farm,
            market,
            at: 0,
            next: 0,
            cargo: 6,
            picked: false,
            blocked: false,
        },
    );
    assert_eq!(city.farm_task(farm, 100), "Preparing a cart load");
    city.world.economy.deliveries.get_mut(&farm).unwrap().picked = true;
    assert_eq!(city.venue_task(market, 45), "Awaiting a delivery");
    city.world
        .economy
        .deliveries
        .get_mut(&farm)
        .unwrap()
        .blocked = true;
    assert_eq!(city.venue_task(market, 45), "Checking empty stalls");
    assert_eq!(city.farm_task(farm, 100), "Checking a blocked delivery");
    city.world.economy.stock.insert(market, 4);
    assert_eq!(city.venue_task(market, 0), "Stocking stalls");
    assert_eq!(city.venue_task(market, 45), "Tending a stall");
    let before = city.world.economy.clone();
    for kind in [
        "Pub",
        "Inn",
        "Tavern",
        "Bakery",
        "Brewery",
        "Tea house",
        "Banquet hall",
    ] {
        let site = venue(kind);
        assert_ne!(
            city.venue_task(site, 0),
            city.venue_task(site, 100),
            "{kind}"
        );
    }
    let bake = venue("Bakery");
    assert_eq!(city.venue_task(bake, 0), "Kneading dough");
    assert_eq!(city.venue_task(bake, 80), "Baking bread");
    assert_eq!(city.venue_task(bake, 126), "Cooling loaves");
    assert!(before == city.world.economy);
}
