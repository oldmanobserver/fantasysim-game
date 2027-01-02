//! Emergency forecasts and district relief on the city calendar.
use super::*;
use services::Kind::{Academy, Hospital, Shelter};
const NAMES: [&str; 6] = [
    "River fever",
    "Flash flood",
    "Mana storm",
    "Lightning fire",
    "Earthquake",
    "Long drought",
];
const FEE: i64 = 60;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Next,
    Frequency,
    Severity,
    Auto,
    Dispatch,
    Trigger,
    Reserve,
    Levees,
    Camps,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hazard {
    rate: u8, // standard, frequent, disabled
    severe: bool,
    automatic: bool,
    active: Option<Incident>,
    resolved: u64,
    last: u64,
    losses: i64,
    dispatches: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Incident {
    home: Id,
    day: u64,
    people: u32,
    burden: u32,
    fire: Option<Id>,
    manual: bool,
    impacted: bool,
    teams: bool,
    protected: bool,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crises {
    hazards: [Hazard; NAMES.len()],
    selected: usize,
    pub(super) recovery: disasters::Recovery,
    pub(super) region_offset: u8,
    shortage_days: u64,
    maintain: bool,
    levee_days: u16,
    pub(super) levee_cost: u64,
    pub(super) brigade_calls: u64,
    reviewed: u64,
}
impl Crises {
    pub(super) fn drought_rate(&self) -> Option<u64> {
        let h = &self.hazards[5];
        h.active.as_ref().map(|e| {
            if e.teams {
                65
            } else if h.severe {
                0
            } else {
                20
            }
        })
    }
    pub(super) fn famine(&self) -> bool {
        self.shortage_days >= 7
    }
    fn record_meals(&mut self, missed: u32, people: usize) {
        if missed > 0 && u64::from(missed) * 4 >= people as u64 {
            self.shortage_days += 1;
        } else {
            self.shortage_days = 0;
        }
    }
    #[cfg(test)]
    pub(in crate::meadow) fn emergency_totals(&self) -> (i64, u64, u64) {
        (
            self.hazards.iter().map(|h| h.losses).sum(),
            self.hazards.iter().map(|h| h.dispatches * FEE as u64).sum(),
            self.hazards[1].resolved,
        )
    }
    pub(super) fn ongoing(&self) -> bool {
        self.hazards.iter().any(|h| h.active.is_some())
    }
    pub(super) fn recovered(&self) -> bool {
        self.hazards.iter().any(|h| h.resolved > 0)
    }
}
impl Hazard {
    fn remaining(&self, i: usize, day: u64, seed: u32, offset: u8) -> u64 {
        let period = if self.rate == 1 {
            120
        } else {
            360 * [1, 1, 1, 4, 6, 3][i]
        };
        // Spread new hazards across the season, even on copies of the same map.
        let spread = (u64::from(seed) * 17 + u64::from(offset) * 13) % 75;
        let first = match i {
            3 => 451 + spread,
            4 => 631 + spread,
            5 => 811 + spread,
            _ => 121 + 80 * i as u64,
        };
        if day < first {
            first - day
        } else {
            period - (day - first) % period
        }
    }
    fn ready(&self, f: &finance::Finance) -> Result<(), String> {
        let event = self.active.as_ref().ok_or("No active emergency.")?;
        if event.teams {
            return Err("Response crews already on site.".into());
        }
        if f.cash < FEE || f.arrears > 0 {
            return Err("Clear arrears and reserve 60 crowns.".into());
        }
        Ok(())
    }
    fn dispatch(&mut self, f: &mut finance::Finance) -> Result<&'static str, String> {
        self.ready(f)?;
        let event = self.active.as_mut().unwrap();
        f.cash -= FEE;
        f.outside += FEE;
        self.dispatches += 1;
        event.teams = true;
        Ok("Response crews deployed until recovery.")
    }
}
impl City {
    fn crisis_start(&self, i: usize) -> Option<Incident> {
        // Floods strike surface districts. Other emergencies follow settlement.
        let (home, people) = self
            .world
            .finance
            .households
            .keys()
            .filter_map(|&h| {
                if matches!(i, 1 | 3) && floor(h) != 0 {
                    return None;
                }
                let count = self
                    .district(h)
                    .and_then(|n| self.districts.get(&n))?
                    .people;
                (count > 0).then_some((h, count))
            })
            .max_by_key(|(_, n)| *n)?;
        let scale = if self.world.crises.hazards[i].severe {
            2
        } else {
            1
        };
        let burden = if i == 0 { (people / 8).clamp(1, 8) } else { 10 };
        let net = self.district(home)?;
        let roots = self.roots_by_home().get(&home).copied().unwrap_or_default();
        let prevention = match i {
            0 => self.local_service(net, roots, Hospital, 3),
            1 => self
                .local_service(net, roots, Shelter, 2)
                .max(self.estate_bonus_for(net, CastleKind::Refuge, 2)),
            _ => self.estate_bonus_for(net, CastleKind::Citadel, 3),
        }
        .max(self.local_service(net, roots, services::Kind::Temple, 2));
        Some(Incident {
            home,
            people,
            day: self.day(),
            burden: ((scale * burden).min(people) * (100 - prevention) / 100).max(1),
            fire: None,
            manual: false,
            impacted: false,
            teams: false,
            protected: false,
        })
    }
    pub fn crisis_action(&mut self, a: Action) -> Result<&'static str, String> {
        use Action::*;
        let i = self.world.crises.selected;
        let h = &self.world.crises.hazards[i];
        let start = match a {
            Trigger if h.active.is_some() || h.rate == 2 => {
                return Err("Enable this hazard and wait for recovery.".into())
            }
            Trigger => Some(
                self.crisis_start(i)
                    .ok_or("Settle a connected district first.")?,
            ),
            Frequency | Severity if h.active.is_some() => {
                return Err("Finish this response before changing risk.".into())
            }
            Dispatch => {
                h.ready(&self.world.finance)?;
                None
            }
            _ => None,
        };
        self.checkpoint();
        let w = &mut self.world;
        let h = &mut w.crises.hazards[i];
        Ok(match a {
            Camps => w.society.toggle_camp(),
            Levees => {
                w.crises.maintain = !w.crises.maintain;
                if w.crises.maintain {
                    "Levees renew for 48 crowns at daily review."
                } else {
                    "Levee renewal paused. Paid protection remains."
                }
            }
            Reserve => {
                let r = &mut w.economy.relief;
                r.saving = !r.saving;
                if r.saving {
                    "Collecting surplus grain."
                } else {
                    "Collection paused. Existing reserves remain available."
                }
            }
            Next => {
                w.crises.selected = (i + 1) % NAMES.len();
                NAMES[w.crises.selected]
            }
            Frequency => {
                h.rate = (h.rate + 1) % 3;
                "Hazard schedule updated."
            }
            Severity => {
                h.severe = !h.severe;
                "Severity changed for future events."
            }
            Auto => {
                h.automatic = !h.automatic;
                "Automatic response policy updated."
            }
            Dispatch => h.dispatch(&mut w.finance)?,
            Trigger => {
                h.active = start;
                h.active.as_mut().unwrap().manual = true;
                "Emergency started. Undo to restore the town."
            }
        })
    }
    pub(super) fn crises_day(&mut self) {
        let day = self.day();
        if self.world.crises.reviewed >= day {
            return;
        }
        self.world.crises.reviewed = day;
        let economy = &self.world.economy;
        self.world
            .crises
            .record_meals(economy.relief.missed, economy.residents.len());
        self.repair_day();
        let w = &mut self.world;
        let c = &mut w.crises;
        c.levee_days = c.levee_days.saturating_sub(1);
        if c.maintain && c.levee_days == 0 && w.finance.arrears == 0 && w.finance.available() >= 48
        {
            if !w.finance.unlimited {
                w.finance.cash -= 48;
                w.finance.outside += 48;
                c.levee_cost += 48;
            }
            c.levee_days = 360;
        }
        for i in 0..NAMES.len() {
            let h = &self.world.crises.hazards[i];
            if h.rate == 2 {
                continue;
            }
            if h.active.is_none()
                && h.remaining(i, day - 1, self.world.seed, self.world.crises.region_offset) == 1
            {
                self.world.crises.hazards[i].active = self.crisis_start(i);
            }
            let Some(event) = self.world.crises.hazards[i].active.as_ref() else {
                continue;
            };
            let origin = event.home;
            let net = self.district(origin).filter(|&n| n != SIZE);
            let brigade = i == 3
                && net.is_some_and(|n| {
                    let roots = self
                        .roots_by_home()
                        .get(&origin)
                        .copied()
                        .unwrap_or_default();
                    self.world.services.sites.iter().any(|(&id, s)| {
                        s.kind == services::Kind::Fire
                            && s.served > 0
                            && (self.world.settlement_source.is_none()
                                || s.kind != services::Kind::Fire
                                || (self.brigade_water(id)
                                    && s.workers.iter().any(|&worker| {
                                        self.world.economy.residents.contains_key(&worker)
                                            && !self.on_duty(worker)
                                            && !self.riding(worker)
                                    })))
                            && self.world.civics.get(id).permits(roots)
                            && s.road.is_some_and(|r| self.network[r as usize] == n)
                    })
                });
            let care = brigade
                || (i == 1 && self.world.crises.levee_days > 0)
                || net.is_some_and(|n| {
                    let roots = self
                        .roots_by_home()
                        .get(&origin)
                        .copied()
                        .unwrap_or_default();
                    let clinic = i == 0
                        && self
                            .public_places(Clinic)
                            .get(&n)
                            .is_some_and(|s| s.accepts(roots));
                    clinic
                        || self.world.services.sites.iter().any(|(&id, s)| {
                            s.kind == [Hospital, Shelter, Academy, Shelter, Shelter, Shelter][i]
                                && self.world.civics.get(id).permits(roots)
                                && s.served > 0
                                && s.road.is_some_and(|r| self.network[r as usize] == n)
                        })
                });
            let recovery = net.map_or(0, |net| {
                let roots = self
                    .roots_by_home()
                    .get(&origin)
                    .copied()
                    .unwrap_or_default();
                let clinic = self.school_or_clinic(Clinic);
                let healing = clinic
                    .get(&net)
                    .into_iter()
                    .flatten()
                    .filter(|(p, _)| p.style == 3 && p.permits(roots))
                    .map(|(_, v)| *v)
                    .max()
                    .unwrap_or(0);
                self.local_service(net, roots, Hospital, 2)
                    .max(self.estate_bonus_for(net, CastleKind::Refuge, 3))
                    .max(if i == 0 { healing } else { 0 })
            });
            let mut homes = Vec::new();
            if let Some(n) = net {
                for &home in self.world.finance.households.keys() {
                    if self.district(home) == Some(n) {
                        homes.push(home);
                    }
                }
            }
            let w = &mut self.world;
            let h = &mut w.crises.hazards[i];
            let f = &mut w.finance;
            if brigade && !h.active.as_ref().unwrap().impacted {
                w.crises.brigade_calls += 1;
            }
            if !homes.is_empty() && h.automatic && !brigade {
                let _ = h.dispatch(f);
            }
            let e = h.active.as_mut().unwrap();
            let flood = i == 1
                && !e.impacted
                && !e.teams
                && !care
                && (h.severe || h.resolved % 4 == 3 || e.manual);
            let quake = i == 4 && !e.impacted;
            let protected = care || e.teams;
            let fire = i == 3
                && !protected
                && (!e.impacted
                    || (e.fire.is_some() && day - e.day < if h.severe { 5 } else { 3 }));
            let previous = e.fire;
            let severe = h.severe;
            e.impacted = true;
            e.protected = care;
            let base = u32::from(care) * 2 + u32::from(e.teams) * 4;
            let response = base + (((1 + base) * recovery + 50) / 100);
            // Care interrupts transmission. Recovery also sets in naturally.
            let exposed = e.burden.div_ceil(4) as usize;
            if i == 0 && day - e.day < 6 && response == 0 {
                e.burden = (e.burden + 1 + u32::from(h.severe)).min(e.people);
            } else {
                e.burden = e.burden.saturating_sub(1 + response);
            }
            // Keep a stable footprint during an incident, rotating it between events.
            let offset = (h.resolved as usize) % homes.len().max(1);
            let defer = w.enterprises.hiring && f.market.is_some() && !f.unlimited;
            for home in homes
                .iter()
                .rev()
                .cycle()
                .skip(offset)
                .take(exposed.min(homes.len()))
            {
                let account = f.households.get_mut(home).unwrap();
                let cost = if e.teams {
                    0
                } else if care {
                    1
                } else {
                    2
                };
                let loss = account.emergency_bill(cost, defer);
                f.outside += loss;
                h.losses += loss;
            }
            // Emergency spending can stop before rainfall returns.
            if i == 5 && day - e.day < if h.severe { 60 } else { 30 } {
                e.burden = e.burden.max(1);
            }
            if (homes.is_empty() && i != 5) || e.burden == 0 {
                h.resolved += 1;
                h.last = day;
                h.active = None;
            }
            if fire {
                let next = self.lightning(origin, previous);
                if let Some(e) = self.world.crises.hazards[i].active.as_mut() {
                    e.fire = next;
                }
            }
            if quake {
                self.quake(origin, severe, protected);
            }
            if flood {
                self.flood_damage(origin);
            }
        }
        self.reserve_day();
        self.refuge_day();
    }
}
impl City {
    pub(super) fn valid_crises(&self) -> bool {
        let c = &self.world.crises;
        self.valid_recovery()
            && c.selected < NAMES.len()
            && c.levee_days <= 360
            && c.levee_cost.is_multiple_of(48)
            && c.levee_cost / 48 <= c.reviewed.div_ceil(360)
            && c.brigade_calls <= c.reviewed
            && c.region_offset < 75
            && c.shortage_days <= c.reviewed
            && c.reviewed <= self.day()
            && c.hazards.iter().all(|h| {
                h.rate <= 2
                    && h.last <= c.reviewed
                    && (h.resolved == 0) == (h.last == 0)
                    && h.resolved <= c.reviewed
                    && h.dispatches <= h.resolved + 1
                    && (0..=i64::MAX / FEE).contains(&h.losses)
                    && h.active.as_ref().is_none_or(|e| {
                        h.rate != 2
                            && e.home < SIZE
                            && e.fire.is_none_or(|id| id < PLANE)
                            && (1..=self.day()).contains(&e.day)
                            && (1..=u32::from(SIZE) * 48).contains(&e.people)
                            && (1..=e.people.min(32)).contains(&e.burden)
                    })
            })
    }
    pub fn crisis_lines(&self) -> Vec<String> {
        let c = &self.world.crises;
        let i = c.selected;
        let h = &c.hazards[i];
        let mut out = vec![
            format!(
                "{}   {}",
                NAMES[i],
                if h.severe { "Severe" } else { "Normal" }
            ),
            format!(
                "Frequency   {}",
                [
                    ["Annual", "Annual", "Annual", "4 years", "6 years", "3 years"][i],
                    "120 days",
                    "Disabled"
                ][h.rate as usize]
            ),
            format!("Auto crews   {}", if h.automatic { "on" } else { "off" }),
        ];
        if let Some(e) = &h.active {
            let unit = if i == 0 { "Ill" } else { "Affected" };
            out.extend([
                format!("Since Day {}   Home {}", e.day, e.home),
                format!("{unit} {} of {}", e.burden, e.people),
                format!("Local help   {}", if e.protected { "yes" } else { "no" }),
                if e.teams {
                    "Crews on site"
                } else {
                    "Dispatch for 60 crowns"
                }
                .into(),
            ]);
        } else if h.rate != 2 {
            out.push(format!(
                "Forecast in {} days",
                h.remaining(i, self.day(), self.world.seed, c.region_offset)
            ));
        }
        out.extend([
            [
                "Clinic or hospital slows fever",
                "Shelter helps flood victims",
                "Academy wards mana storms",
                "Local fire stations stop spread",
                "Shelters protect surface homes",
                "Irrigation protects fields",
            ][i]
                .into(),
            self.repair_line(),
            format!(
                "Rebuilt {} / {} crowns",
                c.recovery.finished, c.recovery.spent
            ),
            if c.famine() {
                format!("Famine / {} days short", c.shortage_days)
            } else {
                format!("Family losses {} crowns", h.losses)
            },
            format!("Crews spent {} crowns", h.dispatches * FEE as u64),
            format!("Recovered {}   Last Day {}", h.resolved, h.last),
            format!(
                "Reserve {} / {} issued / {}",
                self.world.economy.relief.reserve,
                self.world.economy.relief.issued,
                if self.world.economy.relief.saving {
                    "on"
                } else {
                    "off"
                }
            ),
            format!(
                "Levees {}d / renewal {}",
                c.levee_days,
                if c.maintain { "on" } else { "off" }
            ),
            format!(
                "Brigade calls {} / camps {}",
                c.brigade_calls,
                if self.world.society.camps_open() {
                    "on"
                } else {
                    "off"
                }
            ),
        ]);
        for (j, v) in c.hazards.iter().enumerate() {
            if let Some(e) = &v.active {
                out.push(format!("{}   {}", NAMES[j], e.burden));
            }
        }
        out
    }
}
#[test]
fn flood_bills_rotate_and_dispatch_protects_cashless_homes() -> Result<(), String> {
    use Action::*;
    let mut town = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    town.author(creator::Action::Village, a, a)?;
    town.finance_action(finance::Action::Hiring)?;
    town.finance_action(finance::Action::Markets)?;
    for _ in 0..4 * 720 {
        town.step();
    }
    town.crisis_action(Next)?;
    town.crisis_action(Trigger)?;
    // Isolate the first day's charges from payroll and household spending.
    town.world.crises.reviewed = town.day() - 1;
    let f = &mut town.world.finance;
    for account in f.households.values_mut() {
        f.outside += std::mem::take(&mut account.cash);
    }
    let mut aided = town.clone();
    let mut repeat = town.clone();
    repeat.world.crises.hazards[1].resolved = 1;
    aided.crisis_action(Dispatch)?;
    let charges = |c: &mut City| {
        c.crises_day();
        // A destroyed address transfers its debt to the displaced family.
        let mut homes = c
            .world
            .finance
            .households
            .iter()
            .map(|(&home, a)| (home, a.emergency_due))
            .chain(c.refugee_bills())
            .filter_map(|(home, bill)| (bill > 0).then_some(home))
            .collect::<Vec<_>>();
        homes.sort_unstable();
        homes
    };
    let first = charges(&mut town);
    let later = charges(&mut repeat);
    assert!(!first.is_empty());
    assert_eq!(first.len(), later.len());
    assert_ne!(first, later);
    assert!(charges(&mut aided).is_empty());
    assert_eq!(aided.world.crises.emergency_totals(), (0, FEE as u64, 0));
    assert_eq!(town.world.crises.emergency_totals(), (0, 0, 0));
    assert!(town.valid_finance() && aided.valid_finance());
    let displaced = town.refugee_bills().collect::<Vec<_>>();
    assert!(displaced
        .iter()
        .any(|&(id, n)| first.contains(&id) && n == 2));
    town.restore(&town.encode()?)?;
    assert_eq!(displaced, town.refugee_bills().collect::<Vec<_>>());
    assert_eq!(charges(&mut town), first);
    Ok(())
}

#[test]
fn funded_emergency_recovery() -> Result<(), String> {
    use Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    let wait = |town: &mut City, days: usize| {
        for _ in 0..days * 720 {
            town.step();
        }
    };
    wait(&mut c, 4);
    c.crisis_action(Trigger)?;
    wait(&mut c, 2);
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    let mut idle = c.clone();
    wait(&mut idle, 3);
    for town in [&mut c, &mut copy] {
        let cash = town.world.finance.cash;
        town.crisis_action(Dispatch)?;
        assert_eq!(town.world.finance.cash, cash - FEE);
        assert!(town.crisis_action(Dispatch).is_err());
        wait(town, 3);
        let h = &town.world.crises.hazards[0];
        assert!(h.active.is_none() && h.losses < idle.world.crises.hazards[0].losses);
        town.crisis_action(Next)?;
        town.crisis_action(Severity)?;
        town.crisis_action(Auto)?;
        town.crisis_action(Trigger)?;
        wait(town, 5);
        assert_eq!(town.world.crises.hazards[1].resolved, 1);
        assert_eq!(town.world.crises.hazards[1].dispatches, 1);
        town.crisis_action(Next)?;
        town.crisis_action(Frequency)?;
        town.crisis_action(Frequency)?;
        assert!(town.crisis_action(Trigger).is_err());
        assert!(town.valid_crises() && town.valid_finance() && !town.world.finance.unlimited);
    }
    assert!(idle.world.crises.hazards[0].active.is_some());
    assert!(copy.world == c.world);
    Ok(())
}

#[test]
fn disaster_drought_and_famine() -> Result<(), String> {
    use Action::*;
    let mut town = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    town.author(creator::Action::Village, a, a)?;
    for _ in 0..4 * 720 {
        town.step();
    }
    for _ in 0..5 {
        town.crisis_action(Next)?;
    }
    town.crisis_action(Trigger)?;
    assert_eq!(town.crop_rate(), 20);
    for _ in 0..15 * 720 {
        town.step();
    }
    town.restore(&town.encode()?)?;
    town.crisis_action(Dispatch)?;
    assert_eq!(town.crop_rate(), 65);
    for _ in 0..17 * 720 {
        town.step();
    }
    assert!(town.world.crises.drought_rate().is_none());
    let mut c = Crises::default();
    for _ in 0..6 {
        c.record_meals(5, 20);
    }
    assert!(!c.famine());
    c.record_meals(5, 20);
    assert!(c.famine());
    c.record_meals(4, 20);
    assert!(!c.famine());
    Ok(())
}

#[test]
fn refuge_levee_and_brigade() -> Result<(), String> {
    use Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let r = tile(36, 46).unwrap();
    let road = r + 2 * SIDE;
    c.place_service(r, services::Kind::Fire)?;
    c.edit(road, road + 26, Road);
    c.edit(road + SIDE, road + SIDE + 22, Homes);
    for _ in 0..4 * 720 {
        c.step();
    }
    assert!(c.world.services.sites[&r].served > 0);
    for action in [Next, Levees, Trigger, Next, Next, Trigger] {
        c.crisis_action(action)?;
    }
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.crises.brigade_calls, 1);
    assert!(c.world.crises.recovery.sites.is_empty());
    assert_eq!(c.world.crises.levee_cost, 48);
    c.crisis_action(Levees)?;
    c.restore(&c.encode()?)?;
    for _ in 0..720 {
        c.step();
    }
    assert_eq!(c.world.crises.levee_days, 359);
    assert_eq!(c.world.crises.levee_cost, 48);
    Ok(())
}
