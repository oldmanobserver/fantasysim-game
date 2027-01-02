//! Street apprenticeships. Skills belong to residents, not job sites.
//! Closing a shop pauses practice. Changing trade does not erase earned skills.
use super::*;
mod merchant;

const SUBJECTS: [&str; 5] = ["Farmer", "Trader", "Artisan", "Healer", "Teacher"];
const RANKS: [&str; 3] = ["Apprentice", "Skilled", "Master"];

#[derive(Default, Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Record {
    #[serde(default)]
    imported: bool,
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
    // One attended trade per review, even across a job change or a reload.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    attended: BTreeMap<u64, usize>,
    pub(super) records: BTreeMap<u64, Record>,
    officers: [Option<Appointment>; 5],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Appointment {
    id: u64,
    tick: u64,
    need: u32,
}
const DESKS: [&str; 5] = ["Agriculture", "Markets", "Workshops", "Health", "Education"];
impl City {
    pub fn nominees(&self, site: Option<Id>, desk: usize) -> Vec<u64> {
        if desk >= 5 {
            return vec![];
        }
        let root = site.map(|h| self.root(h));
        let w = &self.world;
        let mut ids: Vec<_> = w
            .careers
            .records
            .iter()
            .filter_map(|(&id, r)| {
                let p = w.economy.residents.get(&id)?;
                (r.grade(desk) > 0
                    && self.working_age(id)
                    && root.is_none_or(|h| p.home == h || p.job == Some(h)))
                .then_some(id)
            })
            .collect();
        ids.sort_by_key(|id| std::cmp::Reverse(w.careers.records[id].practice[desk]));
        ids
    }
    fn advisor_need(&self, desk: usize) -> u32 {
        self.districts.values().map(|d| d.needs[desk]).sum()
    }
    fn eligible_advisor(&self, id: u64) -> Result<(), String> {
        if self
            .world
            .careers
            .officers
            .iter()
            .flatten()
            .any(|a| a.id == id)
        {
            return Err("Already serving. Release first.".into());
        }
        let r = &self.world.economy.residents[&id];
        if self.on_duty(id) || r.blocked {
            return Err("Unavailable while on duty or cut off".into());
        }
        Ok(())
    }
    pub fn appoint(&mut self, desk: usize, nominee: Option<u64>) -> Result<String, String> {
        if desk >= 5 {
            return Err("Unknown office".into());
        }
        if let Some(id) = nominee {
            if !self.nominees(None, desk).contains(&id) {
                return Err("Needs a skilled adult".into());
            }
            self.eligible_advisor(id)?;
        }
        self.checkpoint();
        self.world.careers.officers[desk] = nominee.map(|id| Appointment {
            id,
            tick: self.world.ticks,
            need: self.advisor_need(desk),
        });
        Ok(if nominee.is_some() {
            "Appointed. Advice only."
        } else {
            "Seat vacant."
        }
        .into())
    }
    pub fn advisor_lines(
        &self,
        desk: usize,
        selected: Option<Id>,
        cursor: usize,
    ) -> (Vec<String>, Option<u64>) {
        let candidates = self.nominees(selected, desk);
        let index = cursor % candidates.len().max(1);
        let nominee = candidates.get(index).copied();
        let w = &self.world;
        let mut lines = vec![
            format!("{} / advice only", DESKS[desk]),
            "Skilled adults may serve".into(),
        ];
        if let Some(a) = w.careers.officers[desk] {
            lines.push(format!(
                "Officer {} / {} days",
                a.id,
                (w.ticks - a.tick) / 720
            ));
            lines.push(format!(
                "Need at start {} / now {}",
                a.need,
                self.advisor_need(desk)
            ));
            let focus = self
                .districts
                .iter()
                .max_by_key(|(_, d)| (d.needs[desk], d.open[desk].saturating_sub(d.staffed[desk])));
            if let Some((&net, d)) = focus {
                lines.push(format!("Network {net} / {} people", d.people));
                lines.push(format!("Staffed {} of {}", d.staffed[desk], d.open[desk]));
                lines.push(
                    if d.staffed[desk] < d.open[desk] {
                        "Check jobs and road links"
                    } else if d.needs[desk] > 0 {
                        [
                            "Zone farms for food",
                            "Zone shops for deliveries",
                            "Zone industry for jobs",
                            "Clinic 300 crowns for care",
                            "School 450 crowns for skills",
                        ][desk]
                    } else if d.pending[desk] > 0 {
                        "Wait for building crews"
                    } else {
                        "Hold spending. No site gap"
                    }
                    .into(),
                );
            }
        } else {
            lines.push("Vacant. No delegated powers".into());
        }
        lines.push(
            if selected.is_some() {
                "Local candidates"
            } else {
                "City candidates"
            }
            .into(),
        );
        if let Some(id) = nominee {
            let r = &w.careers.records[&id];
            let p = &w.economy.residents[&id];
            lines.extend([
                format!("{} of {} / ID {id}", index + 1, candidates.len()),
                format!("{} {}", RANKS[r.grade(desk)], SUBJECTS[desk]),
                format!("Practice {} / study {}", r.practice[desk], r.lessons),
                format!(
                    "Home {} / job {}",
                    p.home,
                    p.job.map_or("-".into(), |j| j.to_string())
                ),
                self.eligible_advisor(id)
                    .err()
                    .unwrap_or_else(|| "Available for appointment".into()),
            ]);
        } else {
            lines.push("No skilled nominee here".into());
        }
        lines.push("Appoint replaces incumbent".into());
        lines.push("No salary or spending power".into());
        (lines, nominee)
    }
}
impl Careers {
    pub(in crate::meadow) fn import(r: &mut Record) {
        r.imported = true;
    }
    pub(super) fn valid_study(&self, r: &Record) -> bool {
        let reviews = if r.imported {
            350
        } else {
            self.last_tick / 720 + 1
        };
        (self.last_tick != 0 || r.imported)
            && r.lessons <= 35
            && u64::from(r.lessons) <= 2 * reviews
            && r.practice.iter().all(|&d| d <= 70)
            && r.practice.iter().copied().map(u64::from).sum::<u64>() <= reviews
    }
    pub(super) fn retain(&mut self, e: &Economy) {
        for office in &mut self.officers {
            if office.is_some_and(|a| !e.residents.contains_key(&a.id)) {
                *office = None;
            }
        }
        self.attended.retain(|id, _| e.residents.contains_key(id));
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
    pub(super) fn requires_school(&self, id: u64, roots: u8) -> bool {
        let age = self.resident_age(id, roots);
        age >= 5 * lives::YEAR
            && age < lives::span(roots).grown
            && self
                .world
                .careers
                .records
                .get(&id)
                .is_none_or(|r| r.lessons < 35)
    }
    pub(super) fn learning_places(&self) -> BTreeMap<Id, civic::Allocation> {
        let mut seats = self.public_places(School);
        for (&site_id, site) in &self.world.services.sites {
            use services::Kind::*;
            if matches!(site.kind, University | Guild | Library | Academy) && site.served > 0 {
                if let Some(net) = site
                    .road
                    .map(|road| self.network[road as usize])
                    .filter(|&d| d != SIZE)
                {
                    seats
                        .entry(net)
                        .or_default()
                        .add(self.world.civics.get(site_id), site.served);
                }
            }
        }

        seats
    }
    pub(super) fn observe_practice(&mut self) {
        if !self.minute().is_multiple_of(30) {
            return;
        }
        for (&id, r) in &self.world.economy.residents {
            let Some(job) = r.job else { continue };
            if r.target != Some(job)
                || r.at != r.next
                || r.blocked
                || r.shopping
                || r.leisure
                || self.world.careers.attended.contains_key(&id)
                || self.door(job) != Some(r.at)
                || !self.working_age(id)
                || !self
                    .working_hours(id)
                    .is_some_and(|h| h.contains(&self.minute()))
                || self.riding(id)
                || self.recovering(id)
                || self.on_duty(id)
            {
                continue;
            }
            if let Some(field) = self.world.lots[&job].kind.service() {
                self.world.careers.attended.insert(id, field);
            }
        }
    }
    pub(super) fn careers_day(&mut self) {
        let tick = self.world.ticks;
        if tick % 720 != 480 || tick <= self.world.careers.last_tick {
            return;
        }
        let family_lessons = self.family_lessons();
        let mut seats = self.learning_places();
        let schools = self.school_or_clinic(School);
        let mut learners = Vec::new();
        for (&id, person) in &self.world.economy.residents {
            let district = self.district(person.home);
            let employed = self.world.careers.attended.remove(&id);
            let adult = self.working_age(id);
            let pupil = self.requires_school(id, person.ancestry);
            // Apprentices retain practice already earned. An absent learner cannot
            // also occupy a local seat, and a missed care day falls to adults first.
            let available = !self.riding(id)
                && !self.on_duty(id)
                && !person.blocked
                && !(adult && self.world.society.care_interrupted(person.home));
            let taught = pupil && family_lessons.contains(&id);
            let record = self.world.careers.records.entry(id).or_default();
            if taught {
                record.lessons = (record.lessons + 1).min(35);
                continue;
            }
            if let Some(index) = employed {
                record.practice[index] = record.practice[index].saturating_add(1).min(70);
            }
            if let Some(d) = district.filter(|d| seats.contains_key(d)) {
                if available && record.lessons < 35 && (adult || pupil) {
                    learners.push((!pupil, record.lessons, id, d, person.ancestry));
                }
            }
        }
        // Give scarce seats to the least educated, including new arrivals.
        learners.sort_unstable();
        for (_, _, id, net, roots) in learners {
            let n = seats.get_mut(&net).unwrap();
            if n.take(roots, 1) > 0 {
                let mut rates = [0; 3];
                for (plan, rate) in schools.get(&net).into_iter().flatten() {
                    if plan.permits(roots) && plan.style >= 2 {
                        let i = usize::from(plan.style - 2);
                        rates[i] = rates[i].max(*rate);
                    }
                }
                let education = self.local_service(net, roots, services::Kind::Library, 1);
                let earns =
                    |rate: u32| ((tick / 720) * u64::from(rate) + id % 100) % 100 < u64::from(rate);
                let record = self.world.careers.records.get_mut(&id).unwrap();
                record.lessons = (record.lessons + 1 + u8::from(earns(education))).min(35);
                let w = &mut self.world;
                if earns(rates[0]) {
                    w.heritage.technical = w.heritage.technical.saturating_add(1);
                    let l = &mut w.services.specialties;
                    l.engineering = l.engineering.saturating_add(1);
                    w.services.research = w.services.research.saturating_add(1);
                }
                if earns(rates[1]) {
                    w.heritage.arcane = w.heritage.arcane.saturating_add(1);
                    let l = &mut w.services.specialties;
                    l.magic = l.magic.saturating_add(1);
                    w.services.research = w.services.research.saturating_add(1);
                    w.services.culture = (w.services.culture + 1).min(100);
                }
                if earns(rates[2]) {
                    w.heritage.integration = w.heritage.integration.saturating_add(1);
                    w.services.culture = (w.services.culture + 1).min(100);
                }
            }
        }
        self.world.careers.last_tick = tick;
    }

    pub(super) fn valid_careers(&self) -> bool {
        let c = &self.world.careers;

        c.attended
            .iter()
            .all(|(id, &i)| i < SUBJECTS.len() && self.world.economy.residents.contains_key(id))
            && c.officers.iter().enumerate().all(|(i, o)| {
                o.is_none_or(|a| {
                    a.tick <= self.world.ticks
                        && self.working_age(a.id)
                        && c.records.get(&a.id).is_some_and(|r| r.grade(i) > 0)
                        && c.officers[..i].iter().flatten().all(|b| b.id != a.id)
                })
            })
            && c.last_tick <= self.world.ticks
            && (c.last_tick == 0 || c.last_tick % 720 == 480)
            && (c.last_tick != 0 || c.records.values().all(|r| r.imported))
            && c.records
                .iter()
                .all(|(id, r)| self.world.economy.residents.contains_key(id) && c.valid_study(r))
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
            lines.push("Skilled +1 crown, master +2 crowns".into());
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skilled_resident_can_advise_without_spending() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let x = tile(44, 46).unwrap();
        c.author(creator::Action::Village, x, x)?;
        assert!(c.appoint(0, Some(7)).is_err());
        let school = tile(44, 45).unwrap();
        c.edit(school, school, School);
        while c.day() < 39 {
            c.step();
        }
        let id = c.nominees(None, 0)[0];
        let h = c.world.economy.residents[&id].home;
        let before = c.world.finance.clone();
        c.appoint(0, Some(id))?;
        assert!(c.appoint(0, Some(id)).is_err());
        c.restore(&c.encode()?)?;
        let (lines, p) = c.advisor_lines(0, Some(h), 0);
        assert!(p.is_some() && lines.iter().any(|l| l.contains("Officer")));
        assert!(before == c.world.finance && !before.unlimited);
        c.appoint(0, None)?;
        c.appoint(0, Some(id))?;
        let studied = c.world.careers.records[&id].clone();
        let count = c.world.economy.next_id;
        let cells = c.property(h);
        assert!(c.edit(h, h, Erase) > 0);
        assert!(c.world.careers.officers[0].is_none());
        c.restore(&c.encode()?)?;
        for cell in cells {
            c.edit(cell, cell, Homes);
        }
        for _ in 0..95 {
            c.step();
        }
        assert!(c
            .world
            .careers
            .records
            .iter()
            .any(|(&i, r)| i > count && r == &studied));
        assert!(c.world.careers.officers[0].is_none());
        Ok(())
    }
    #[test]
    fn absent_learners_do_not_consume_school_places() -> Result<(), String> {
        let mut town = City::new(46, [36, 12, 16, 30, 24]);
        let x = tile(44, 46).unwrap();
        town.author(creator::Action::Village, x, x)?;
        let school = tile(44, 45).unwrap();
        town.edit(school, school, School);
        while town.day() < 4 {
            town.step();
        }
        while town.world.ticks % 720 != 479 {
            town.step();
        }
        town.world.ticks += 1;
        let mut absent = town.clone();
        absent
            .world
            .passengers
            .extend(absent.world.economy.residents.keys().copied());
        let total = |c: &City| {
            c.world
                .careers
                .records
                .values()
                .map(|r| usize::from(r.lessons))
                .sum::<usize>()
        };
        let before = total(&absent);
        absent.careers_day();
        town.careers_day();
        assert_eq!(total(&absent), before);
        assert!(total(&town) > before);
        Ok(())
    }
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
