//! Daily household experience, measured only while street time advances.
use super::*;
#[path = "households/crowding.rs"]
mod crowding;

#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Needs {
    pub(super) day: u64,
    #[serde(default)]
    crowding: crowding::Crowding,
    #[serde(default)]
    furnished: u32,
    #[serde(default)]
    care_gaps: u8,
    #[serde(default)]
    yesterday_gaps: u8,
    #[serde(default)]
    bereaved: Option<u64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    sleep_log: Vec<SleepReview>,
    due: u32,
    eaten: u32,
    missed: u32,
    visits: u64,
    leisure: bool,
    linked: bool,
    clinic: bool,
    school: bool,
    secure: bool,
    pub(super) joy: u32,
    pub(super) strain: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct SleepReview {
    day: u64,
    family: u32,
    people: BTreeMap<u64, u32>,
}
impl Needs {
    pub(super) fn willing(&self) -> bool {
        self.day > 0 && self.linked && self.joy >= 45 && self.strain == 0
    }
}
impl Society {
    pub(in crate::meadow) fn care_interrupted(&self, home: Id) -> bool {
        self.needs.get(&home).is_some_and(|n| n.yesterday_gaps > 0)
    }
    pub(in crate::meadow) fn mourn(&mut self, home: Id, day: u64) {
        self.needs.entry(home).or_default().bereaved = Some(day);
    }
    // Frames stay with a property. The effects of lost sleep follow the people.
    pub(in crate::meadow) fn move_sleep_history(&mut self, a: Id, b: Id) {
        let mut old = self.needs.remove(&a).unwrap_or_default();
        let mut next = self.needs.remove(&b).unwrap_or_default();
        std::mem::swap(&mut old.furnished, &mut next.furnished);
        self.needs.insert(a, next);
        self.needs.insert(b, old);
    }
    #[cfg(test)]
    pub(in crate::meadow) fn missed_at_home(&self, home: Id) -> bool {
        self.needs.get(&home).is_some_and(|n| n.missed > 0)
    }
    pub(in crate::meadow) fn note_meal(&mut self, id: Id, count: u32, eaten: u32) {
        let n = self.needs.entry(id).or_default();
        n.due += count;
        n.eaten += eaten;
    }
}
impl City {
    pub(in crate::meadow) fn observe_care(&mut self) {
        let minute = self.minute();
        if !matches!(minute, 438 | 744 | 1104) {
            return;
        }
        // Only measure children present for this meal. A missed meal is
        // already charged separately from the absence of a caregiver.
        let mut gaps = Vec::new();
        for (&id, r) in &self.world.economy.residents {
            if self.live_age(id).is_some_and(|age| age < 4 * lives::YEAR)
                && self.door(r.home) == Some(r.at)
                && r.at == r.next
                && r.target.is_none()
                && !matches!(
                    self.daily_action_at(id, minute),
                    "Eating with help" | "Hungry with caregiver"
                )
            {
                gaps.push(r.home);
            }
        }
        for home in gaps {
            let n = self.world.society.needs.entry(home).or_default();
            n.care_gaps = n.care_gaps.saturating_add(1);
        }
    }
    pub fn extra_beds(&self, home: Id) -> u32 {
        self.world
            .society
            .needs
            .get(&home)
            .map_or(0, |n| n.furnished)
    }
    pub(super) fn review_needs(&mut self, day: u64) {
        let mut visits = BTreeMap::<Id, u64>::new();
        let mut coats = BTreeMap::<Id, u32>::new();
        let winter = matches!(self.weather(), "Snow" | "Hard frost");
        for (&who, r) in &self.world.economy.residents {
            if self.coat_days(who) > 0 {
                *coats.entry(r.home).or_default() += 1;
            }
            *visits.entry(r.home).or_default() += u64::from(r.leisure_visits);
        }
        let mut beds = BTreeMap::<Id, civic::Allocation>::new();
        let care = self.school_or_clinic(Clinic);
        let mut study = self.school_or_clinic(School);
        for (&id, s) in &self.world.services.sites {
            if let Some(road) = s.road.filter(|_| s.bonus > 0 && s.served > 0) {
                study
                    .entry(self.network[road as usize])
                    .or_default()
                    .push((self.world.civics.get(id), s.bonus));
            }
        }
        self.injury_review(day, &care);
        let clinics = self.public_places(Clinic);
        let schools = self.public_places(School);
        let roots = self.roots_by_home();
        for (&id, site) in self
            .world
            .services
            .sites
            .iter()
            .filter(|(_, s)| s.kind == services::Kind::Shelter && s.served > 0)
        {
            if let Some(r) = site.road {
                beds.entry(self.network[r as usize])
                    .or_default()
                    .add(self.world.civics.get(id), site.served);
            }
        }
        self.world.services.beds_used = 0;
        for (home, total) in visits {
            let district = self.district(home);
            let linked = district.is_some();
            let clinic = district
                .and_then(|d| clinics.get(&d))
                .is_some_and(|seats| seats.accepts(roots[&home]));
            let school = district
                .and_then(|d| schools.get(&d))
                .is_some_and(|seats| seats.accepts(roots[&home]));
            let secure = self
                .world
                .finance
                .households
                .get(&home)
                .is_some_and(|a| a.cash >= 30);
            let permanent = self.room(home);
            let people = self.family(home).0.max(1);
            let dressed = coats.get(&home).copied().unwrap_or(0).min(people);
            let missing = self.family(home).0.saturating_sub(permanent);
            let mut crowded = missing;
            if crowded > 0 {
                if let Some(left) = self.district(home).and_then(|net| beds.get_mut(&net)) {
                    let used = left.take(roots[&home], crowded);
                    crowded -= used;
                    self.world.services.beds_used += used;
                }
            }
            let mut affinity = 0;
            let mut nutrition = 0;
            let mut relief = 0;
            if let Some(net) = district {
                let mask = roots[&home];
                for (p, rate) in care.get(&net).into_iter().chain(study.get(&net)).flatten() {
                    if p.permits(mask)
                        && (p.style == 4 || p.style > 0 && mask & (1 << (p.style - 1)) != 0)
                    {
                        affinity = 5;
                        if p.style == 4 {
                            relief = relief.max(*rate / 10);
                        }
                    }
                }
                nutrition = self.local_service(net, mask, services::Kind::Kitchen, 3);
                relief = relief.max(self.local_service(net, mask, services::Kind::Shelter, 3) / 5);
            }
            let injury = if self.world.heritage.injuries.contains_key(&home) {
                8
            } else {
                0
            };
            let n = self.world.society.needs.entry(home).or_default();
            n.leisure = total > n.visits;
            n.visits = total;
            n.day = day;
            n.linked = linked;
            n.school = school;
            n.clinic = clinic;
            n.secure = secure;
            n.missed = n.due - n.eaten;
            let food = (40 * n.eaten).checked_div(n.due).unwrap_or(20);
            n.due = 0;
            n.eaten = 0;
            n.joy = food
                + 15 * u32::from(linked)
                + 15 * u32::from(secure)
                + 10 * u32::from(clinic)
                + 10 * u32::from(school)
                + 10 * u32::from(n.leisure);
            let first_review = n.crowding.fresh(day);
            if first_review {
                n.yesterday_gaps = std::mem::take(&mut n.care_gaps);
            }
            n.crowding
                .review(day, crowded, permanent, missing - crowded);
            n.joy = (n.joy.saturating_sub(injury)
                + affinity
                + self.world.heritage.morale
                + food * nutrition / 100
                + if n.strain > 0 || crowded > 0 {
                    relief
                } else {
                    0
                }
                + self.world.finance.households.get(&home).map_or(0, |a| {
                    u32::from(a.comforts[0].max(a.comforts[1])).div_ceil(16)
                })
                + self.world.cultures.joy(home)
                + self.world.associations.festival_joy(
                    &self.world.cultures,
                    &self.world.rites,
                    home,
                )
                + self.world.rites.joy(home)
                + 5 * dressed / people)
                .saturating_sub(if winter {
                    4 * (people - dressed) / people
                } else {
                    0
                })
                .min(100)
                .saturating_sub(
                    n.bereaved
                        .map_or(0, |d| 14u64.saturating_sub(day.saturating_sub(d)) as u32),
                )
                .saturating_sub(n.crowding.penalty())
                .saturating_sub(u32::from(n.yesterday_gaps).min(4) * 2);
            n.strain = if n.joy < 45 {
                n.strain.saturating_add(1)
            } else {
                0
            };
            if first_review {
                let joy = n.joy;
                n.sleep_log
                    .retain(|entry| day.saturating_sub(entry.day) < 7);
                if missing > 0
                    || n.crowding.penalty() > 0
                    || n.sleep_log.last().is_some_and(|r| r.family != joy)
                {
                    let people = self
                        .sleeping_order(home)
                        .into_iter()
                        .enumerate()
                        .map(|(i, id)| (id, self.sleep_report_at(id, i).1))
                        .collect();
                    self.world
                        .society
                        .needs
                        .get_mut(&home)
                        .unwrap()
                        .sleep_log
                        .push(SleepReview {
                            day,
                            family: joy,
                            people,
                        });
                }
            }
            if first_review && crowded > 0 {
                self.adapt_bedding(home);
            } else if first_review && day.is_multiple_of(7) {
                self.prepare_annex(home);
            }
        }
    }
    pub(in crate::meadow) fn morale_history(&self, id: u64) -> Option<String> {
        let home = self.world.economy.residents.get(&id)?.home;
        let n = self.world.society.needs.get(&home)?;
        let start = n.sleep_log.iter().find(|d| d.people.contains_key(&id))?;
        let end = n.sleep_log.last()?;
        if start.day == end.day {
            return None;
        }
        Some(format!(
            "D{}-{}  Family {}>{}  Self {}>{}",
            start.day,
            end.day,
            start.family,
            end.family,
            start.people[&id],
            end.people.get(&id)?
        ))
    }
    pub(super) fn valid_needs(&self) -> bool {
        self.world.society.needs.iter().all(|(&id, n)| {
            self.world.plots.contains_key(&id)
                && self
                    .world
                    .lots
                    .get(&id)
                    .is_some_and(|l| l.kind == Homes && l.built())
                && n.day <= self.day()
                && n.joy <= 100
                && n.bereaved.is_none_or(|d| d <= self.day())
                && n.sleep_log.len() <= 7
                && n.sleep_log.windows(2).all(|p| p[0].day < p[1].day)
                && n.sleep_log.iter().all(|r| {
                    r.day <= n.day
                        && r.family <= 100
                        && r.people.iter().all(|(&id, &joy)| id > 0 && joy <= 100)
                })
                && n.crowding.valid(n.day)
                && n.furnished <= u32::from(u16::MAX)
                && n.eaten <= n.due
                && n.due <= 8 * self.household_limit(id)
                && n.missed <= 8 * self.household_limit(id)
                && n.visits <= u64::from(self.household_limit(id)) * u64::from(u32::MAX)
                && u64::from(n.strain) <= n.day
        })
    }
    pub fn household_happiness(&self) -> Option<u32> {
        let mut sum = 0_u32;
        let mut count = 0;
        for n in self.world.society.needs.values().filter(|n| n.day > 0) {
            sum += n.joy;
            count += 1;
        }
        sum.checked_div(count)
    }
    pub fn household_lines(&self, selected: Option<Id>) -> Vec<String> {
        let s = &self.world.society;
        let yn = |b| if b { "yes" } else { "no" };
        let mut lines = vec![
            format!(
                "Border {}   Guests {}",
                if s.open_border { "open" } else { "closed" },
                s.arrivals.len()
            ),
            format!(
                "40 per new host   {}",
                if !s.grants {
                    "off"
                } else if self.world.finance.available() < 40 {
                    "unfunded"
                } else {
                    "on"
                }
            ),
            format!("Mutual aid   {}", yn(s.relief)),
            s.applicant
                .map_or("No pending application".into(), |(h, d)| {
                    format!("Day {d}   Applying to home {h}")
                }),
        ];
        let Some(avg) = self.household_happiness() else {
            lines.push("Homes report at midnight.".into());
            return lines;
        };
        let (id, n) = selected
            .filter(|&i| i < SIZE)
            .map(|i| self.root(i))
            .and_then(|h| s.needs.get_key_value(&h))
            .filter(|(_, n)| n.day > 0)
            .or_else(|| {
                s.needs
                    .iter()
                    .filter(|(_, n)| n.day > 0)
                    .min_by_key(|(_, n)| n.joy)
            })
            .unwrap();
        lines.extend([
            format!(
                "Mean joy {avg}%   Strained {}",
                s.needs.values().filter(|n| n.strain > 0).count()
            ),
            if n.bereaved
                .is_some_and(|d| self.day().saturating_sub(d) < 14)
            {
                "Mourning a family member".into()
            } else if self.room(*id) < self.family(*id).0 || self.crowding(*id).1 > 0 {
                self.sleeping_plan(*id)
            } else {
                "Click a home or see lowest joy".into()
            },
            format!("Day {}  Home {}   Joy {}%", n.day, id, n.joy),
            if n.yesterday_gaps > 0 {
                format!("Missed {} / care gaps {}", n.missed, n.yesterday_gaps)
            } else {
                format!("Missed portions   {}", n.missed)
            },
            self.world.finance.households.get(id).map_or_else(
                || "No account".into(),
                |a| match a.comforts {
                    [0, 0] => format!("Savings 30+   {}", yn(n.secure)),
                    [0, b] => format!("Furnishings {b} / {} local", a.domestic),
                    [fee, _] => format!("Shows {fee} / {} local", a.domestic),
                },
            ),
            format!("Road access   {}", yn(n.linked)),
            format!("Clinic {}    School {}", yn(n.clinic), yn(n.school)),
            format!("Leisure visit   {}", yn(n.leisure)),
            format!(
                "Strain {}d   Injury {}d",
                n.strain,
                self.world
                    .heritage
                    .injuries
                    .get(id)
                    .copied()
                    .unwrap_or(0)
                    .div_ceil(100)
            ),
            if s.arrivals.contains_key(id) {
                if n.strain >= 3 {
                    "Jobless guest may leave"
                } else {
                    "Hosting a guest"
                }
            } else if n.willing() && self.can_welcome_guest(*id) {
                "Willing to host"
            } else {
                "Unable to host"
            }
            .into(),
            "Haven reviews hosts weekly.".into(),
        ]);
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn town() -> City {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let x = tile(10, 48).unwrap();
        c.edit(x, x + 25, Road);
        c.edit(x + SIDE, x + SIDE * 3 + 14, Homes);
        while c.day() < 2 {
            c.step();
        }
        c
    }
    #[test]
    fn moving_families_take_their_morale_and_leave_bed_frames() {
        let mut c = City::house_walk([36, 12, 16, 30, 24]).unwrap();
        let a = tile(61, 47).unwrap();
        let b = tile(63, 47).unwrap();
        let before = [c.crowding(a), c.crowding(b)];
        assert_ne!(before[0], before[1]);
        c.world.society.move_sleep_history(a, b);
        assert_eq!([c.crowding(b), c.crowding(a)], before);
        assert_eq!([c.extra_beds(a), c.extra_beds(b)], [0, 1]);
    }
    #[test]
    fn missed_portions_change_willingness_and_survive_replay() {
        let mut c = town();
        let h = *c.world.society.needs.keys().next().unwrap();
        assert!(c.world.society.needs[&h].missed > 0);
        assert!(!c.world.society.needs[&h].willing());
        assert!(c.world.society.applicant.is_none());
        let bytes = c.encode().unwrap();
        c.restore(&bytes).unwrap();
        let old = c.household_happiness().unwrap();
        c.world.society.note_meal(h, 4, 4);
        c.review_needs(c.day());
        assert!(c.world.society.needs[&h].willing());
        assert!(c.household_happiness().unwrap() > old);
        c.world.society.needs.get_mut(&h).unwrap().joy = 101;
        assert!(!c.valid_society());
    }
    #[test]
    fn funded_arrivals_and_unemployed_departures() {
        let mut c = town();
        let h = *c
            .world
            .society
            .needs
            .keys()
            .find(|&&id| c.family(id).0 < c.room(id))
            .unwrap();
        c.world.society.note_meal(h, 4, 4);
        c.review_needs(c.day());
        c.society_action(Action::Welcome).unwrap();
        c.world.society.applicant = Some((h, 2));
        c.weekly_households(7);
        let before = c.world.finance.cash;
        let savings = c.world.finance.households[&h].cash;
        assert!(c.visiting_family(7));
        assert_eq!(before - 40, c.world.finance.cash);
        assert_eq!(savings + 40, c.world.finance.households[&h].cash);
        assert!(c.valid_finance());
        for day in 8..11 {
            c.world.society.note_meal(h, 4, 0);
            c.review_needs(day);
        }
        assert!(c.visiting_family(14));
        assert!(c.world.society.arrivals.is_empty());
    }
}
#[test]
fn caregiver_relieves_the_household() {
    let mut c = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        c.step();
    }
    let home = c
        .world
        .economy
        .residents
        .values()
        .find(|r| c.family(r.home).0 >= 2)
        .unwrap()
        .home;
    let door = c.door(home).unwrap();
    let child = c
        .world
        .economy
        .residents
        .iter()
        .find(|(_, r)| r.home == home)
        .unwrap()
        .0
        .to_owned();
    c.world.society.founder_age(child, lives::YEAR);
    c.world.ticks = 132;
    for (&id, r) in &mut c.world.economy.residents {
        if r.home == home {
            r.at = door;
            r.next = door;
            r.target = None;
            r.job = None;
            r.blocked = false;
            r.shopping = false;
            r.leisure = false;
            if id != child {
                c.world.society.founder_age(id, 30 * lives::YEAR);
            }
        }
    }
    c.world.economy.stock.insert(home, 4);
    c.observe_care();
    assert_eq!(
        c.world.society.needs.get(&home).map_or(0, |n| n.care_gaps),
        0
    );
    for (&id, r) in &mut c.world.economy.residents {
        if r.home == home && id != child {
            r.target = Some(home);
        }
    }
    c.observe_care();
    assert_eq!(c.world.society.needs[&home].care_gaps, 1);
    c.world.economy.stock.insert(home, 0);
    c.observe_care();
    assert_eq!(c.world.society.needs[&home].care_gaps, 2);
}
#[test]
fn family_grief_recovers_without_affecting_the_neighbours() {
    let mut city = trial::neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..75 {
        city.step();
    }
    let h = city
        .world
        .economy
        .residents
        .first_key_value()
        .unwrap()
        .1
        .home;
    let mut control = city.clone();
    city.world.society.mourn(h, 1);
    for day in 1..=15 {
        city.review_needs(day);
        control.review_needs(day);
        let before = control.world.society.needs[&h].joy;
        let now = city.world.society.needs[&h].joy;
        assert_eq!(now, before.saturating_sub(15 - day as u32));
    }
}
