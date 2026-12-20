//! Street apprenticeships. Skills belong to residents, not job sites.
//! Closing a shop pauses practice. Changing trade does not erase earned skills.
use super::*;

const SUBJECTS: [&str; 5] = ["Farmer", "Trader", "Artisan", "Healer", "Teacher"];
const RANKS: [&str; 3] = ["Apprentice", "Skilled", "Master"];

#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    lessons: u8,
    practice: [u8; 5],
}

impl Record {
    fn grade(&self, field: usize) -> usize {
        let days = self.practice[field];
        if days >= 70 && self.lessons >= 35 {
            2
        } else if days >= 70 || (days >= 35 && self.lessons >= 14) {
            1
        } else {
            0
        }
    }
}

#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Careers {
    last_tick: u64,
    records: BTreeMap<u64, Record>,
}

impl Careers {
    pub(super) fn retain(&mut self, e: &Economy) {
        self.records.retain(|id, _| e.residents.contains_key(id));
    }

    pub(super) fn premium(&self, id: u64, kind: Use) -> i64 {
        match (self.records.get(&id), kind.service()) {
            (Some(r), Some(field)) => r.grade(field) as i64,
            _ => 0,
        }
    }
}

impl City {
    pub(super) fn careers_day(&mut self) {
        let tick = self.world.ticks;
        if tick % 720 != 480 || tick <= self.world.careers.last_tick {
            return;
        }
        let mut seats = BTreeMap::<Id, u32>::new();
        for (&net, district) in &self.districts {
            if district.staffed[4] > 0 {
                seats.insert(net, district.staffed[4] * self.effective_capacity(4));
            }
        }
        for site in self.world.services.sites.values() {
            use services::Kind::*;
            if matches!(site.kind, University | Guild | Library | Academy) && site.served > 0 {
                if let Some(net) = site
                    .road
                    .map(|road| self.network[road as usize])
                    .filter(|&d| d != SIZE)
                {
                    *seats.entry(net).or_default() += site.served;
                }
            }
        }

        let mut learners = Vec::new();
        for (&id, person) in &self.world.economy.residents {
            let district = self.district(person.home);
            let field = person.job.and_then(|j| self.world.lots[&j].kind.service());
            let employed = field.filter(|_| self.working_age(id) && !person.blocked);
            let record = self.world.careers.records.entry(id).or_default();
            if let Some(index) = employed {
                record.practice[index] = record.practice[index].saturating_add(1).min(70);
            }
            if let Some(d) = district.filter(|d| seats.contains_key(d)) {
                if record.lessons < 35 {
                    learners.push((record.lessons, id, d));
                }
            }
        }
        // Give scarce seats to the least educated, including new arrivals.
        learners.sort_unstable();
        let careers = &mut self.world.careers;
        for (_, id, net) in learners {
            let n = seats.get_mut(&net).unwrap();
            if *n > 0 {
                *n -= 1;
                careers.records.get_mut(&id).unwrap().lessons += 1;
            }
        }
        careers.last_tick = tick;
    }

    pub(super) fn valid_careers(&self) -> bool {
        let c = &self.world.careers;
        let reviews = (c.last_tick / 720) + 1;
        c.last_tick <= self.world.ticks
            && (c.last_tick == 0 || c.last_tick % 720 == 480)
            && (c.last_tick != 0 || c.records.is_empty())
            && c.records.iter().all(|(id, r)| {
                self.world.economy.residents.contains_key(id)
                    && r.lessons <= 35
                    && u64::from(r.lessons) <= reviews
                    && r.practice.iter().all(|&n| n <= 70)
                    && r.practice.iter().copied().map(u64::from).sum::<u64>() <= reviews
            })
    }

    pub fn career_lines(&self, selected: Option<Id>) -> Vec<String> {
        let site = selected.filter(|&h| h < SIZE).map(|h| self.root(h));
        let careers = &self.world.careers;
        let mut ranks = [0; 3];
        let mut educated = 0;
        let mut focus: Option<(u64, Option<usize>)> = None;
        for (&id, r) in &self.world.economy.residents {
            let record = careers.records.get(&id);
            if record.is_some_and(|r| r.lessons >= 14) {
                educated += 1;
            }
            let field = r.job.and_then(|j| self.world.lots[&j].kind.service());
            if let Some(i) = field {
                ranks[record.map_or(0, |r| r.grade(i))] += 1;
            }
            if site.is_some_and(|h| r.home == h || r.job == Some(h))
                && (focus.is_none() || (field.is_some() && focus.is_some_and(|(_, f)| f.is_none())))
            {
                focus = Some((id, field));
                // Keep the first employed member at a selected address.
                // Continue counting all residents for the city totals.
            }
        }
        let mut lines = vec![
            format!(
                "Educated {} / {}",
                educated,
                self.world.economy.residents.len()
            ),
            format!("Apprentices {}", ranks[0]),
            format!("Skilled {}    Masters {}", ranks[1], ranks[2]),
            "Skilled in 70 job days, or".into(),
            "35 job days plus 14 lessons".into(),
            "Master at 70 days + 35 lessons".into(),
        ];
        if let Some((id, field)) = focus {
            let r = careers.records.get(&id).cloned().unwrap_or_default();
            lines.push(format!("Resident {id}"));
            if let Some(i) = field {
                lines.push(format!(
                    "{} {} / {} days",
                    RANKS[r.grade(i)],
                    SUBJECTS[i],
                    r.practice[i]
                ));
            } else {
                lines.push("No current apprenticeship".into());
            }
            lines.push(format!("Lessons {} / 35", r.lessons));
        } else {
            lines.push("Select a home or workplace".into());
            lines.push("Staff a school for lessons".into());
            lines.push("Skilled +1 cr, master +2 cr".into());
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_local_school_advances_employed_residents_and_exports() -> Result<(), String> {
        let mut town = City::new(46, [36, 12, 16, 30, 24]);
        let x = tile(44, 46).unwrap();
        town.author(creator::Action::Village, x, x)?;
        let mut plain = town.clone();
        let school = tile(44, 45).unwrap();
        assert!(town.edit(school, school, School) > 0);
        for city in [&mut town, &mut plain] {
            while city.day() < 39 {
                city.step();
            }
            assert!(!city.world.finance.unlimited && city.world.finance.cash > 0);
            assert!(city.valid_careers());
        }
        assert!(town.total.staffed[4] > 0);
        let farm = *town
            .world
            .lots
            .iter()
            .find(|(id, l)| l.kind == Farms && town.world.finance.firms.contains_key(*id))
            .unwrap()
            .0;
        let farmer = town
            .world
            .economy
            .residents
            .iter()
            .find(|(_, r)| r.job == Some(farm))
            .map(|(&id, _)| id)
            .unwrap();
        assert_eq!(town.world.careers.premium(farmer, Farms), 1);
        assert_eq!(town.world.careers.premium(farmer, Industry), 0);
        assert!(town
            .career_lines(Some(farm))
            .iter()
            .any(|s| s.contains("Skilled Farmer")));
        assert_eq!(plain.world.finance.firms[&farm].wages, 11);
        assert_eq!(town.world.finance.firms[&farm].wages, 12);
        let snapshot = town.encode()?;
        let mut other = City::new(46, [36, 12, 16, 30, 24]);
        other.restore(&snapshot)?;
        while town.day() < 74 {
            town.step();
            other.step();
        }
        assert_eq!(town.world.careers.premium(farmer, Farms), 2);
        assert_eq!(town.world.finance.firms[&farm].wages, 13);
        assert!(town.world == other.world);
        let before = town.world.careers.clone();
        town.project(365, None);
        assert_eq!(before, town.world.careers);
        town.world.careers.records.get_mut(&farmer).unwrap().lessons = 36;
        assert!(!town.valid_careers());
        Ok(())
    }
}
