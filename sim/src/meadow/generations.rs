//! The historical clock advances in days. Street time stays at the checkpoint
//! during a projection, so freight, movement and rescue timers remain coherent.
use super::*;
use serde_json::json;
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archive {
    pub projected: u64,
    pub through: u64,
    pub parent: Option<(u32, u64)>,
    pub conquest: Option<u64>,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Decision {
    Governor,
    Treaty,
    Recover,
    Memorial,
    Library,
    Era,
    Conquest,
}
impl City {
    pub fn day(&self) -> u64 {
        1 + (self.world.ticks + 240) / 720 + self.world.archive.projected
    }
    pub(super) fn record_day(&mut self) {
        self.record_with(&mut finance::Projection::default());
    }
    fn record_with(&mut self, ledger: &mut finance::Projection) {
        let day = self.day();
        let w = &mut self.world;
        if w.archive.through == day {
            return;
        }
        w.archive.through = day;
        w.lineage.day(day, &w.economy);
        w.realms.day(day, w.seed.into(), w.economy.residents.len());
        w.evidence.day(day, &w.lineage, &w.realms);
        self.post_finance(ledger);
        self.services_day();
        self.mana_day();
        self.diplomacy_day();
        self.ambitions_day();
        self.legacy_day();
        self.society_day();
        // The last weekly decision can move a guest between Haven and the Vale.
        self.sync_capitals();
        self.journals_day();
        self.creator_day();
    }
    pub fn project(&mut self, days: u64, wedding: Option<u64>) -> bool {
        self.record_day();
        // The first day may still process a live shift, arrivals or closures.
        let mut ledger = finance::Projection::default();
        for i in 0..days.min(365000) {
            if self.world.archive.projected >= 3_650_000 {
                break;
            }
            self.world.archive.projected += 1;
            if i == 0 || self.world.enterprises.hiring {
                self.record_day();
            } else {
                self.record_with(&mut ledger);
            }
            // Expanded payroll bids change affordable crew sizes. Reconcile at
            // day boundaries so a split projection produces the same roster.
            if self.world.enterprises.hiring {
                self.sync_economy();
                self.service_staff();
                self.census();
            }
            if wedding.is_some_and(|id| self.world.lineage.wed_on(id, self.day())) {
                return true;
            }
        }
        false
    }
    pub fn fork(&mut self, bytes: &[u8]) -> Result<(), String> {
        self.restore(bytes)?;
        self.world.archive.parent = Some((crc32fast::hash(bytes), self.day()));
        Ok(())
    }
    pub fn decide(&mut self, d: Decision) -> bool {
        use Decision::*;
        let day = self.day();
        let w = &mut self.world;
        let applied = match d {
            Governor | Treaty | Recover => {
                let Some(leader) = w.lineage.leader() else {
                    return false;
                };
                if w.lineage.mandate < 10 {
                    return false;
                }
                let ok = match d {
                    Governor => w.realms.appoint(day),
                    Treaty => w.realms.negotiate(day),
                    _ => w.realms.reclaim(day),
                };
                ok && w.lineage.authorize(leader, 10)
            }
            Era => w.archive.through == 0 && w.realms.generate(w.seed.into()),
            Memorial => w.evidence.commemorate(day),
            Library => w.evidence.lose_library(day),
            Conquest => {
                if w.archive.conquest.is_some() || !w.realms.appoint(day) {
                    return false;
                }
                w.archive.conquest = Some(day);
                true
            }
        };
        if applied {
            self.redo.clear()
        }
        applied
    }
    pub(super) fn valid_archive(&self) -> bool {
        let w = &self.world;
        let a = &w.archive;
        if a.projected > 3_650_000 {
            return false;
        }
        let d = self.day();
        (a.through == d || (a.through == 0 && d == 1))
            && a.parent.is_none_or(|(_, at)| (1..=d).contains(&at))
            && a.conquest.is_none_or(|at| (1..=d).contains(&at))
            && w.lineage.valid(d)
            && w.realms.valid(d)
            && w.evidence.valid(d)
            && w.evidence.linked(&w.lineage, &w.realms)
    }
}
pub fn generations_check(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    let mut c = City::new(seed, capacity);
    let at = |x, z| PLANE + tile(x, z).unwrap();
    c.build_layer(at(40, 44), at(55, 52), Build::Dig)?;
    c.edit(at(40, 48), at(55, 48), Road);
    c.edit(at(43, 49), at(46, 50), Homes);
    c.edit(at(42, 45), at(44, 47), Industry);
    for _ in 0..60 {
        c.step();
    }
    let home = c
        .world
        .economy
        .residents
        .values()
        .next()
        .ok_or("No mine household")?
        .home;
    c.project(1, None);
    let founder = c.world.lineage.founder(home).ok_or("No title")?;
    if !c.project(365, Some(founder)) || c.day() != 9 {
        return Err(format!("Missed wedding {}", c.day()));
    }
    let original_governors = c.world.realms.governors.clone();
    let past = c.encode()?;
    c.project(1, None);
    if !c.decide(Decision::Library) {
        return Err("Missing library".into());
    }
    c.project(1, None);
    if !c.world.evidence.library(9) || c.world.evidence.library(11) {
        return Err("Evidence leak".into());
    }
    if !c.decide(Decision::Conquest) {
        return Err("Expected conquest and replacement governor".into());
    }
    let future = c.encode()?;
    c.fork(&past)?;
    if c.world.realms.governors != original_governors
        || c.day() != 9
        || c.world.archive.conquest.is_some()
        || c.world.evidence.lost.is_some()
    {
        return Err("Future branch leaked".into());
    }
    let mut original = City::new(seed, capacity);
    original.restore(&future)?;
    if original.encode()? != future {
        return Err("Source branch changed".into());
    }
    let mut depth = vec![];
    for years in [10, 100, 1000] {
        let mut trial = c.clone();
        let start = std::time::Instant::now();
        trial.project(360 * years, None);
        let micros = start.elapsed().as_micros();
        let bytes = trial.encode()?;
        trial.restore(&bytes)?;
        let w = &trial.world;
        if w.lineage.founder(home) != Some(founder)
            || w.realms.treaties.is_empty()
            || w.evidence.displayed.is_none()
            || w.evidence.witness.is_none()
            || w.lots.keys().any(|&i| floor(i) != 1)
            || (years >= 100 && w.lineage.owner(home) == Some(founder))
        {
            return Err(format!("Mine archive incomplete after {years} years"));
        }
        depth.push(json!({"years":years,"microseconds":micros,"bytes":bytes.len(),"people":w.lineage.people.len(),"title":w.lineage.owner(home),"treaties":w.realms.treaties.len(),"witness":w.evidence.witness}));
    }
    Ok(
        json!({"branch":true,"wedding":9,"founder":founder,"depth":depth,"representation":"daily history with street snapshot"}),
    )
}
#[test]
fn archive_integrity() {
    generations_check(3, [100; 5]).unwrap();
}

#[test]
fn projected_accounts_match_individual_days() {
    use finance::Action::*;
    let mut city = neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..141 {
        city.step();
    }
    for action in [Borrow, FairPrice, Trade, TaxDown, FundingUp, FairPrice] {
        city.finance_action(action).unwrap();
        let mut daily = city.clone();
        city.project(370, None);
        for _ in 0..370 {
            daily.project(1, None);
        }
        assert!(!city.world.finance.unlimited);
        assert!(
            city.encode().unwrap() == daily.encode().unwrap(),
            "projection diverged after {action:?}"
        );
        city.step();
    }
}

#[test]
fn century_checkpoint_recovery() -> Result<(), String> {
    let mut city = neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..141 {
        city.step();
    }
    let start = city.day();
    assert!(city.total.people > 0);
    let mut reference = city.clone();
    let mut previous_titles = 0;
    for decade in 1..=10 {
        for town in [&mut city, &mut reference] {
            town.project(3600, None);
        }
        let bytes = city.encode()?;
        let w = &city.world;
        let titles = w.lineage.titles.values().map(Vec::len).sum::<usize>();
        assert!(titles >= previous_titles);
        previous_titles = titles;
        eprintln!("projected_year={} bytes={} people={} deeds={} lineage_bytes={} journals_bytes={} finance_bytes={}",decade*10,bytes.len(),w.lineage.people.len(),titles,serde_json::to_vec(&w.lineage).unwrap().len(),serde_json::to_vec(&w.journals).unwrap().len(),serde_json::to_vec(&w.finance).unwrap().len());
        assert!(city.restore(&bytes[..bytes.len() / 2]).is_err());
        assert!(city.encode()? == bytes);
        city.restore(&bytes)?;
        assert_eq!(city.day(), start + decade * 3600);
        assert!(city.encode()? == reference.encode()?);
        assert!(city.valid_archive() && city.valid_finance());
        assert!(city.world.finance.daily_balances().count() <= 30);
    }
    Ok(())
}

#[test]
fn household_histories_match_after_a_century_and_the_next_succession() -> Result<(), String> {
    let mut town = neighborhood(46, [36, 12, 16, 30, 24]);
    for _ in 0..141 {
        town.step();
    }
    town.project(100 * 360, None);
    let bytes = town.encode()?;
    let mut restored = neighborhood(46, [36, 12, 16, 30, 24]);
    restored.restore(&bytes)?;
    assert!(!town.world.lineage.titles.is_empty());
    for years in [0, 31] {
        town.project(360 * years, None);
        restored.project(360 * years, None);
        assert!(restored.encode()? == town.encode()?);
        let original = &town.world.lineage;
        let copy = &restored.world.lineage;
        for (&home, deeds) in &original.titles {
            assert_eq!(
                copy.summary(home, restored.day()),
                original.summary(home, town.day())
            );
            assert_eq!(copy.founder(home), deeds.first().copied());
            let Some(owner) = original.owner(home) else {
                continue;
            };
            assert_eq!(copy.owner(home), Some(owner));
            let history: Vec<_> = deeds.iter().rev().skip(1).copied().collect();
            assert_eq!(copy.ancestors(owner, 0, deeds.len()), history);
        }
    }
    Ok(())
}
