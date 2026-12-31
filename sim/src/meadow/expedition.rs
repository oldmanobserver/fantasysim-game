//! A prospect follows an exposed seam. Only volunteers' observations enter the atlas.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpeditionAction {
    Survey,
    Beneficiary,
    Sponsor,
    Study,
    Hold,
    Recall,
    Care,
    Revive,
    Rescue,
}
use ExpeditionAction::*;
pub const EXPEDITION_ACTIONS: &[(ExpeditionAction, &str)] = &[
    (Survey, "Survey stair"),
    (Beneficiary, "Name heir home"),
    (Sponsor, "Sponsor party"),
    (Study, "Study healing"),
    (Hold, "Risk policy"),
    (Recall, "Offer recall"),
    (Care, "Field care"),
    (Rescue, "Rescue party"),
    (Revive, "Revive"),
];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Journey {
    #[default]
    Home,
    Outbound,
    Encounter(u8),
    Returning,
    Healing(u8),
}
use Journey::*;
const WINDOW: u64 = 3 * 720;
const PURSE: i64 = 40;
const SUPPLIES: i64 = 20;
// Exactly one owner of the purse. The deadline is exclusive and the
// probate stage is persisted before transferring the purse to the heir.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum Life {
    #[default]
    Alive,
    Fallen(u64),
    Probate,
    Inherited,
}
use Life::*;
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expedition {
    seam: Option<[Id; 7]>,
    opened: Option<u64>,
    seen: u8,
    // Distinct excavations teach surveying, even if a tunnel is removed.
    fieldwork: std::collections::BTreeSet<Id>,
    journey: Journey,
    life: Life,
    studying: bool,
    cleric: u8,
    essence: u8,
    hold: bool,
    at: u8,
    morale: u8,
    rations: u8,
    injured: bool,
    relic: bool,
    contracts: u32,
    reports: u32,
    deaths: u32,
    revivals: u32,
    xp: u32,
    stranded: bool,
    rescued: bool,
    // Bind to an individual, never a plot that can be sold and rebuilt.
    heir: Option<u64>,
    paid_home: Option<Id>,
    expiry: Option<u64>,
    published: bool,
}
fn seam(origin: Id, dir: (i32, i32)) -> Option<[Id; 7]> {
    if floor(origin) != 1 {
        return None;
    }
    let mut path = [origin; 7];
    for (i, id) in path.iter_mut().enumerate() {
        *id = PLANE
            + tile(
                i32::from(origin % SIDE) + dir.0 * i as i32,
                i32::from(origin % PLANE / SIDE) + dir.1 * i as i32,
            )?;
    }
    Some(path)
}
const DIR: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
impl Expedition {
    fn connected(&self, c: &City) -> bool {
        self.seam.is_some_and(|p| {
            let s = &c.world.strata;
            s.stairs.contains(&p[0])
                && !s.closed_stairs.contains(&p[0])
                && p[..4].iter().all(|id| s.terrain.contains(id))
        })
    }
    fn purse(&self) -> (u32, u32, u32) {
        // Balances of scout, frozen estate and named heir respectively.
        if self.contracts == 0 {
            return (0, 0, 0);
        }
        match self.life {
            Alive => (40, 0, 0),
            Fallen(_) | Probate => (0, 40, 0),
            Inherited => (0, 0, 40),
        }
    }
    fn active(&self) -> bool {
        matches!(self.journey, Outbound | Encounter(_) | Returning)
    }
    fn advance(&mut self, c: &City) {
        let now = c.world.ticks;
        if self.fieldwork.len() < 12 {
            for &cell in c.world.strata.terrain.range(PLANE..2 * PLANE) {
                self.fieldwork.insert(cell);
                if self.fieldwork.len() == 12 {
                    break;
                }
            }
        }
        if self.studying {
            self.cleric = (self.cleric + 1).min(8);
            if self.cleric == 8 {
                self.essence = (self.essence + 1).min(8);
            }
        }
        let Some(path) = self.seam else { return };
        let linked = self.connected(c);
        if self.opened.is_none() && linked {
            self.opened = Some(now);
        }
        self.life = match self.life {
            Fallen(deadline) if now >= deadline => Probate,
            Probate => Inherited,
            l => l,
        };
        self.stranded = self.active() && !linked;
        if self.stranded {
            return;
        }
        if self.active() {
            self.rations = self.rations.saturating_sub(1);
        }
        match self.journey {
            Outbound => {
                self.at += 1;
                self.seen = self.seen.max(self.at);
                if self.at == 6 {
                    self.journey = Encounter(0);
                }
            }
            Encounter(n) => {
                if c.threats_enabled() && !self.relic {
                    self.morale = self.morale.saturating_sub(25);
                    if n == 1 {
                        self.injured = true;
                        if !self.hold {
                            self.journey = Returning;
                            return;
                        }
                    }
                    if n == 3 {
                        self.expiry = Some(now + WINDOW);
                        self.life = Fallen(now + WINDOW);
                        self.deaths += 1;
                        self.injured = false;
                    }
                }
                if n == 3 {
                    self.relic = true;
                    self.xp = self.xp.saturating_add(4);
                    self.journey = Returning;
                } else {
                    self.journey = Encounter(n + 1)
                }
            }
            Returning => {
                self.at = self.at.saturating_sub(1);
                if self.at == 0 {
                    self.reports += 1;
                    self.xp = self.xp.saturating_add(1);
                    self.journey = if self.injured {
                        let clinic = c.world.plots.keys().any(|&id| {
                            c.world.lots[&id].kind == Clinic
                                && c.district(id) == Some(c.network[(path[0] % PLANE) as usize])
                                && c.staffed(id)
                                && c.utility_clinic(id)
                        });
                        Healing(if clinic { 4 } else { 12 })
                    } else {
                        Home
                    };
                }
            }
            Healing(1) => {
                self.injured = false;
                self.journey = Home;
            }
            Healing(n) => self.journey = Healing(n - 1),
            Home => {}
        }
    }
}
impl City {
    pub fn sponsorship_cost(&self) -> i64 {
        SUPPLIES
            + if self.world.expedition.contracts == 0 {
                PURSE
            } else {
                0
            }
    }
    pub fn party_state(&self) -> &'static str {
        let e = &self.world.expedition;
        if e.stranded {
            return "Stranded";
        }
        match e.life {
            Fallen(_) => "Fallen",
            Probate | Inherited => "Estate",
            Alive => match e.journey {
                Home => "Home",
                Outbound => "Outbound",
                Encounter(_) => "Encounter",
                Returning => "Returning",
                Healing(_) => "Healing",
            },
        }
    }
    pub fn party_at(&self) -> Option<Id> {
        let e = &self.world.expedition;
        e.seam.filter(|_| e.contracts > 0).map(|p| p[e.at as usize])
    }
    pub fn breach_at(&self) -> Option<Id> {
        let e = &self.world.expedition;
        e.seam.filter(|_| e.opened.is_some()).map(|p| p[3])
    }
    pub fn explored(&self) -> Vec<(Id, &'static str)> {
        let e = &self.world.expedition;
        let Some(p) = e.seam else { return vec![] };
        let mut out = vec![(
            p[3],
            if e.opened.is_some() {
                "Breach"
            } else {
                "Survey"
            },
        )];
        for i in 4..=e.seen {
            out.push((
                p[i as usize],
                match i {
                    5 => "Habitat",
                    6 if e.relic => "Relic",
                    _ => "Trail",
                },
            ));
        }
        if matches!(e.life, Fallen(_)) {
            out.push((p[e.at as usize], "Fallen"));
        }
        out
    }
    pub fn expedition_action(&mut self, id: Id, a: ExpeditionAction) -> Result<(), String> {
        let mut e = self.world.expedition.clone();
        match a {
            Survey => {
                if e.opened.is_some() {
                    return Err("This guild already has an open site".into());
                }
                if floor(id) != 1 || !self.world.strata.stairs.contains(&id) {
                    return Err("Select stairs in the mine".into());
                }
                e.seam = Some(
                    DIR.into_iter()
                        .filter_map(|d| seam(id, d))
                        .find(|p| {
                            p[3..]
                                .iter()
                                .all(|i| !self.world.strata.terrain.contains(i))
                                && p[1..4]
                                    .iter()
                                    .all(|i| !self.world.strata.protected.contains(&(i % PLANE)))
                        })
                        .ok_or("No exposed vein nearby. Try another stair")?,
                );
            }
            Beneficiary => {
                if e.journey != Home || e.life != Alive || e.relic {
                    return Err("Choose an heir before sponsoring a party".into());
                }
                if id >= SIZE {
                    return Err("Choose an occupied home".into());
                }
                let home = self.root(id);
                let heir = self
                    .world
                    .economy
                    .residents
                    .iter()
                    .find(|(_, r)| r.home == home)
                    .map(|(&id, _)| id)
                    .ok_or("Select a resident home")?;
                if !self.world.finance.households.contains_key(&home) {
                    return Err("Wait until the home joins the tax roll".into());
                }
                e.heir = (e.heir != Some(heir)).then_some(heir);
            }
            Sponsor => {
                if e.opened.is_none() || !e.connected(self) {
                    return Err("Dig from stairs to the survey mark and run time".into());
                }
                if e.life != Alive || e.journey != Home || e.contracts == u32::MAX {
                    return Err("Volunteers unavailable".into());
                }
                if e.relic {
                    return Err("Survey complete. The guild has its relic".into());
                }
                if self.world.finance.available() < self.sponsorship_cost()
                    || self.world.finance.arrears > 0
                {
                    return Err(format!(
                        "Clear late bills and reserve {} crowns",
                        self.sponsorship_cost()
                    ));
                }
                e.journey = Outbound;
                e.rations = 20 + e.fieldwork.len() as u8 / 4;
                e.morale = 100;
                e.contracts += 1;
                e.rescued = false;
            }
            Study => e.studying = !e.studying,
            Hold => {
                if e.active() {
                    return Err("Choose terms before posting a contract".into());
                }
                e.hold = !e.hold;
            }
            Recall => {
                if !matches!(e.journey, Outbound | Encounter(_)) {
                    return Err("No outward party".into());
                }
                e.journey = Returning;
            }
            Care => {
                if !matches!(e.journey, Healing(_)) {
                    return Err("Return an injured scout to camp first".into());
                }
                if e.rations < 2 {
                    return Err("Two supplies needed for treatment".into());
                }
                e.rations -= 2;
                e.injured = false;
                e.journey = Home;
            }
            Rescue => {
                if !e.stranded || !e.connected(self) {
                    return Err("Restore the tunnel and stairs first".into());
                }
                e.rescued = true;
                e.stranded = false;
                e.journey = Returning;
                e.rations = 20;
            }
            Revive => {
                if !matches!(e.life,Fallen(deadline) if self.world.ticks<deadline) {
                    return Err("No open revival window".into());
                }
                if e.at != 0 || e.journey != Home {
                    return Err("Recover the body at camp first".into());
                }
                if e.cleric < 8 || e.essence < 8 {
                    return Err("Study healing to train a cleric and gather 8 essence".into());
                }
                e.essence -= 8;
                e.revivals += 1;
                e.life = Alive;
            }
        }
        self.checkpoint();
        if a == Sponsor && !self.world.finance.unlimited {
            // Guild money leaves the municipal books. A local inheritance
            // later returns exactly the purse as private household income.
            let charge = self.sponsorship_cost();
            self.world.finance.cash -= charge;
            self.world.finance.outside += charge;
        }
        self.world.expedition = e;
        Ok(())
    }
    pub fn expedition_step(&mut self) {
        let mut e = std::mem::take(&mut self.world.expedition);
        let settling = e.life == Probate;
        e.advance(self);
        if settling {
            if let Some(r) = e.heir.and_then(|id| self.world.economy.residents.get(&id)) {
                if let Some(account) = self.world.finance.households.get_mut(&r.home) {
                    account.cash += PURSE;
                    self.world.finance.outside -= PURSE;
                    e.paid_home = Some(r.home);
                }
            }
        }
        if e.relic && !e.published && e.at == 0 && !e.active() {
            self.world.services.research = self.world.services.research.saturating_add(8);
            e.published = true;
        }
        self.world.expedition = e;
    }
    pub fn valid_expedition(&self) -> bool {
        let e = &self.world.expedition;
        let now = self.world.ticks;
        let site = e
            .seam
            .is_none_or(|p| DIR.iter().any(|&d| seam(p[0], d) == Some(p)));
        let life = match e.life {
            Alive => e.deaths == e.revivals,
            Fallen(t) => {
                e.deaths == 1
                    && e.revivals == 0
                    && t > now
                    && t <= now.saturating_add(WINDOW)
                    && e.expiry == Some(t)
            }
            Probate => e.deaths == 1 && e.revivals == 0 && e.expiry == Some(now),
            Inherited => e.deaths == 1 && e.revivals == 0 && e.expiry.is_some_and(|t| t < now),
        };
        site && life
            && e.heir
                .is_none_or(|id| id > 0 && id <= self.world.economy.next_id)
            && e.paid_home
                .is_none_or(|h| h < SIZE && e.life == Inherited && e.heir.is_some())
            && e.published == (e.relic && e.at == 0 && !e.active())
            && e.expiry.is_some() == (e.deaths == 1)
            && e.expiry
                .is_none_or(|t| t >= WINDOW && t <= now.saturating_add(WINDOW))
            && (!e.relic || e.contracts > 0)
            && e.fieldwork.len() <= 12
            && e.fieldwork.iter().all(|&i| floor(i) == 1)
            && e.deaths <= 1
            && (e.deaths == 0 || e.relic)
            && e.opened.is_none_or(|t| e.seam.is_some() && t <= now)
            && (e.contracts == 0 || e.opened.is_some())
            && e.cleric <= 8
            && e.essence <= 8
            && e.morale <= 100
            && e.rations <= 23
            && e.at <= e.seen
            && e.seen <= 6
            && (!e.relic || e.seen == 6)
            && e.contracts.checked_sub(e.reports) == Some(u32::from(e.active()))
            && (!e.stranded || e.active())
            && match e.journey {
                Home => e.at == 0 && !e.injured,
                Outbound => e.at < 6,
                Encounter(n) => e.at == 6 && n < 4,
                Returning => true,
                Healing(n) => e.at == 0 && e.injured && (1..=12).contains(&n),
            }
    }
    pub fn show_expedition_action(&self, action: ExpeditionAction) -> bool {
        let e = &self.world.expedition;
        match action {
            Survey => true,
            Beneficiary | Hold => e.seam.is_some() && !e.active(),
            Sponsor => e.opened.is_some() && !e.active() && !e.relic,
            Study => e.seam.is_some() || e.studying,
            Recall => matches!(e.journey, Outbound | Encounter(_)),
            Care => matches!(e.journey, Healing(_)),
            Rescue => e.stranded,
            Revive => matches!(e.life,Fallen(deadline) if self.world.ticks<deadline),
        }
    }
    pub fn expedition_info(&self, _id: Id) -> Vec<String> {
        let e = &self.world.expedition;
        let mut lines = vec![
            match e.seam {
                None => "Survey a stair on the Mine level".to_owned(),
                Some(p) => format!(
                    "{}   {}, {}",
                    if e.opened.is_some() {
                        "Breach"
                    } else {
                        "Dig to fissure"
                    },
                    p[3] % SIDE,
                    p[3] % PLANE / SIDE
                ),
            },
            if !e.connected(self) && e.seam.is_some() {
                "Link open stairs to the fissure".into()
            } else if e.opened.is_none() {
                "Run time after excavating".into()
            } else if e.relic {
                "Relic recovered   /   gallery mapped".into()
            } else if e.seen >= 5 {
                "Tracks   /   cave fox habitat".into()
            } else if e.seen >= 4 {
                "Fresh prints on a limestone ledge".into()
            } else {
                "Hollow limestone   /   cold draft".into()
            },
            format!(
                "Fieldwork {}/12   /   +{} rations",
                e.fieldwork.len(),
                e.fieldwork.len() / 4
            ),
            format!("Guild reports {} / {}", e.reports, e.contracts),
            match e.journey {
                Encounter(n) if !e.stranded => format!(
                    "{}   Step {} / 4",
                    if self.threats_enabled() {
                        "Danger"
                    } else {
                        "Peaceful survey"
                    },
                    n + 1
                ),
                _ => format!("Linn and Oren   /   {}", self.party_state()),
            },
            format!("Scout Experience {}   /   Rations {}", e.xp, e.rations),
            format!(
                "Morale {}   /   {}",
                e.morale,
                if e.hold {
                    "Hold ground"
                } else {
                    "Retreat at 50"
                }
            ),
            format!("Cleric {}/8   /   Essence {}/8", e.cleric, e.essence),
            format!(
                "Healing study {}   /   Wounds {}",
                if e.studying { "on" } else { "off" },
                u8::from(e.injured)
            ),
        ];
        lines.push(match e.life {
            Fallen(deadline) => format!("Revive before tick {deadline}"),
            Probate => "Estate pending   /   revival closed".into(),
            Inherited => format!(
                "Paid 40 crowns to {}",
                e.paid_home.map_or("Nia".into(), |h| format!("home {h}"))
            ),
            Alive if e.revivals > 0 => format!("Linn revived   /   purse {}", e.purse().0),
            Alive if e.rescued => "Relief party supplied the return".into(),
            Alive => match e.journey {
                Healing(n) => format!("Care at camp   /   {n} ticks"),
                Home if !e.relic => format!("Sponsor for {} crowns", self.sponsorship_cost()),
                _ => "Linn holds 40 crowns".into(),
            },
        });
        lines.push(if e.stranded {
            "Restore stairs and tunnel".into()
        } else if matches!(e.life, Fallen(_)) && e.at != 0 {
            format!("Camp in {} ticks   Need 8 essence", e.at)
        } else if let Fallen(expiry) = e.life {
            format!("{} ticks left   Need 8 essence", expiry - self.world.ticks)
        } else if e.published {
            "Report filed   Research +8".into()
        } else if e.relic {
            "Return for 8 research".into()
        } else if self.threats_enabled() && e.hold {
            "Holding risks scout death".into()
        } else if self.threats_enabled() {
            "Retreat on injury".into()
        } else {
            "Peaceful relic study   +8".into()
        });
        if e.life != Inherited {
            lines.push(
                e.heir
                    .and_then(|id| self.world.economy.residents.get(&id))
                    .map_or("Heir   Nia of the guild".into(), |r| {
                        format!("Heir   home {}", r.home)
                    }),
            );
        }
        if e.deaths > 0 {
            lines.push(format!("Deaths {}   /   Revived {}", e.deaths, e.revivals));
        }
        lines
    }
}
pub fn setup_expedition(c: &mut City) -> Result<(), String> {
    let a = PLANE + tile(48, 48).unwrap();
    c.build_layer(a, a, Build::Stairs)?;
    c.expedition_action(a, Survey)?;
    let target = c.world.expedition.seam.unwrap()[3];
    c.build_layer(a, target, Build::Dig)?;
    c.step();
    c.expedition_action(a, Sponsor)
}
pub fn expedition_fixture() -> City {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    setup_expedition(&mut c).expect("mine expedition");
    c
}
fn replay(c: &City) -> Result<City, String> {
    let mut loaded = City::new(c.world.seed, c.capacity);
    loaded.restore(&c.encode()?)?;
    if loaded.world != c.world {
        return Err("Expedition save drift".into());
    }
    Ok(loaded)
}
pub fn expedition_check() -> Result<serde_json::Value, String> {
    let mut c = expedition_fixture();
    if c.explored().len() != 1 {
        return Err("Unseen chamber disclosed".into());
    }
    for _ in 0..6 {
        c.step();
    }
    let mut loaded = replay(&c)?;
    for _ in 0..12 {
        c.step();
        loaded.step();
    }
    if loaded.world != c.world
        || c.world.services.research != 8
        || !c.world.expedition.relic
        || c.party_state() != "Home"
    {
        return Err("Peaceful return failed".into());
    }
    let mut risk = expedition_fixture();
    risk.defense_action(0, DefenseAction::Threats)?;
    for _ in 0..14 {
        risk.step();
    }
    if risk.party_state() != "Healing" {
        return Err("No volunteer retreat".into());
    }
    risk.expedition_action(0, Care)?;
    risk.expedition_action(0, Study)?;
    risk.expedition_action(0, Hold)?;
    risk.expedition_action(0, Sponsor)?;
    for _ in 0..10 {
        risk.step();
    }
    let Fallen(deadline) = risk.world.expedition.life else {
        return Err("Expected pending revival".into());
    };
    while risk.world.ticks + 1 < deadline {
        risk.step();
    }
    let mut revived = replay(&risk)?;
    revived.expedition_action(0, Revive)?;
    risk.step();
    if risk.expedition_action(0, Revive).is_ok()
        || risk.world.expedition.life != Probate
        || risk.world.expedition.purse() != (0, 40, 0)
    {
        return Err("Estate not frozen".into());
    }
    let mut resumed = replay(&risk)?;
    for _ in 0..3 {
        risk.step();
        resumed.step();
        revived.step();
    }
    if risk.world.expedition.purse() != (0, 0, 40)
        || revived.world.expedition.purse() != (40, 0, 0)
        || risk.world != resumed.world
        || risk.world.expedition.life != Inherited
        || risk.expedition_action(0, Revive).is_ok()
        || revived.world.expedition.life != Alive
        || revived.world.expedition.revivals != 1
        || revived.expedition_action(0, Revive).is_ok()
    {
        return Err("Estate resolution conflict".into());
    }
    Ok(
        serde_json::json!({"peaceful":true,"retreat":true,"deadline":deadline,"restored_during_transfer":true,"revived":1,"alternative_inheritance":risk.world.expedition.purse().2,"replay":true}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn estate_and_encounter() {
        expedition_check().unwrap();
    }
    #[test]
    fn funded_heir_or_revived_scout_across_probate() -> Result<(), String> {
        let mut c = City::new(73, [36, 12, 16, 30, 24]);
        let start = tile(50, 16).unwrap();
        c.author(creator::Action::Village, start, start)?;
        for _ in 0..720 {
            c.step();
        }
        let home = *c.world.finance.households.keys().next().unwrap();
        c.expedition_action(home, Beneficiary)?;
        c.expedition_action(0, Study)?;
        c.expedition_action(0, Hold)?;
        c.defense_action(0, DefenseAction::Threats)?;
        let stair = PLANE + tile(48, 48).unwrap();
        c.build_layer(stair, stair, Build::Stairs)?;
        c.expedition_action(stair, Survey)?;
        c.build_layer(stair, c.world.expedition.seam.unwrap()[3], Build::Dig)?;
        c.step();
        let before = c.world.finance.cash;
        c.expedition_action(stair, Sponsor)?;
        assert_eq!(c.world.finance.cash, before - 60);
        for _ in 0..7 {
            c.step();
        }
        assert_eq!(c.party_state(), "Encounter");
        let mut away = replay(&c)?;
        for _ in 0..3 {
            assert!(c.expedition_info(0).iter().any(|s| s.contains("Danger")));
            c.step();
            away.step();
        }
        assert_eq!(away.world, c.world);
        let expiry = c.world.ticks + 2160;
        assert_eq!(c.world.expedition.life, Fallen(expiry));
        assert!(c.expedition_action(home, Beneficiary).is_err());
        for _ in 0..2159 {
            c.step();
        }
        let mut saved = replay(&c)?;
        saved.expedition_action(0, Revive)?;
        c.step();
        assert_eq!(c.world.expedition.life, Probate);
        let mut copy = replay(&c)?;
        let funds = c.world.finance.households[&home].cash;
        for town in [&mut c, &mut copy] {
            let snapshot = town.encode()?;
            assert!(town.expedition_action(0, Revive).is_err());
            assert_eq!(town.encode()?, snapshot);
            for _ in 0..20 {
                town.step();
            }
            assert_eq!(town.world.finance.households[&home].cash, funds + 40);
            assert_eq!(town.world.expedition.paid_home, Some(home));
            assert!(town.valid_finance() && !town.world.finance.unlimited);
        }
        assert_eq!(c.world, copy.world);
        for _ in 0..21 {
            saved.step();
        }
        assert_eq!(saved.world.finance.households[&home].cash, funds);
        assert_eq!(saved.world.expedition.life, Alive);
        assert_eq!(saved.world.economy.residents, c.world.economy.residents);
        assert!(saved.valid_finance());
        assert_eq!(replay(&c)?.world, c.world);
        Ok(())
    }
    #[test]
    fn discovery_requires_excavation() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = PLANE + tile(48, 48).unwrap();
        c.build_layer(a, a, Build::Stairs).unwrap();
        c.expedition_action(a, Survey).unwrap();
        c.expedition_action(a, Study).unwrap();
        c.step();
        assert_eq!(c.breach_at(), None);
        assert!(c.expedition_action(a, Sponsor).is_err());
        c.build_layer(a, a + 2, Build::Dig).unwrap();
        c.step();
        assert_eq!(c.breach_at(), None);
        c.build_layer(a, a + 3, Build::Dig).unwrap();
        c.step();
        assert_eq!(c.breach_at(), Some(a + 3));
        assert_eq!(c.world.expedition.cleric, 3);
        assert_eq!(c.world.expedition.fieldwork.len(), 4);
        c.expedition_action(a, Sponsor).unwrap();
        assert_eq!(c.world.expedition.rations, 21);
    }
    #[test]
    fn stranded_contract() {
        let mut c = expedition_fixture();
        for _ in 0..4 {
            c.step();
        }
        let a = PLANE + tile(48, 48).unwrap();
        c.build_layer(a, a, Build::Stairs).unwrap();
        c.step();
        assert_eq!(c.party_state(), "Stranded");
        let atlas = c.explored();
        c.build_layer(a, a, Build::Stairs).unwrap();
        c.expedition_action(a, Rescue).unwrap();
        for _ in 0..5 {
            c.step();
        }
        assert_eq!(c.party_state(), "Home");
        assert_eq!(atlas, c.explored());
    }
}
