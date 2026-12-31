//! Live midnight rites augment everyday teaching and care. Grid bursts
//! settle against the ordinary utility main before the day's civic review.
use super::*;
use services::Kind::{Academy, Grove, Hospital};
const COST: u32 = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mana {
    mode: u8,
    tick: u64,
    casters: BTreeMap<u64, Caster>,
    // Cleared before the midnight review ends. Previewing never awards mana.
    grants: BTreeMap<Id, u32>,
    staff: [u32; 2],
    used: u32,
    grid: u32,
    personal: u32,
    rested: u32,
    bonus: [u32; 2],
    shortage: Option<Id>,
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Caster {
    reserve: u8,
    rites: u64,
}

fn role(s: &services::Site) -> Option<usize> {
    if s.served == 0 {
        return None;
    }
    match s.kind {
        Hospital | Grove => Some(0),
        Academy => Some(1),
        _ => None,
    }
}
impl Mana {
    fn label(&self) -> &'static str {
        match self.mode {
            1 => "Power healers",
            2 => "Power scholars",
            _ => "Personal casting",
        }
    }
    pub(super) fn request(&self, s: &services::Site) -> u32 {
        if role(s).is_some_and(|r| r + 1 == usize::from(self.mode)) {
            COST * u32::from(s.staff)
        } else {
            0
        }
    }
    pub(super) fn receive(&mut self, id: Id, units: u32) {
        self.grants.insert(id, units);
    }
}
impl City {
    pub fn mana_action(&mut self) -> Result<&'static str, String> {
        self.checkpoint();
        let m = &mut self.world.mana;
        m.mode = (m.mode + 1) % 3;
        Ok(m.label())
    }
    pub(super) fn mana_day(&mut self) {
        let w = &mut self.world;
        let m = &mut w.mana;
        if w.ticks % 720 != 480 || m.tick >= w.ticks {
            return;
        }
        m.tick = w.ticks;
        m.staff = [0; 2];
        m.used = m.grants.values().sum();
        m.grid = 0;
        m.personal = 0;
        m.rested = 0;
        m.bonus = [0; 2];
        m.shortage = None;
        m.casters
            .retain(|id, _| w.economy.residents.contains_key(id));
        for c in m.casters.values_mut() {
            c.reserve = (c.reserve + 1).min(3);
        }
        for (&id, s) in &w.services.sites {
            let Some(r) = role(s) else { continue };
            let mut power = m.grants.get(&id).copied().unwrap_or_default();
            if m.request(s) > power {
                m.shortage.get_or_insert(id);
            }
            for &worker in &s.workers {
                m.staff[r] += 1;
                let c = m.casters.entry(worker).or_insert(Caster {
                    reserve: 3,
                    rites: 0,
                });
                if power >= COST {
                    power -= COST;
                    m.grid += 1;
                } else if c.reserve >= 2 {
                    c.reserve -= 2;
                    m.personal += 1;
                } else {
                    m.rested += 1;
                    continue;
                }
                c.rites += 1;
                m.bonus[r] += 1 + u32::from(c.rites >= 7);
            }
        }
        m.grants.clear();
        let s = &mut w.services;
        let boost = (100 * m.bonus[0] / self.total.people.max(1)).min(100);
        m.bonus[0] = boost.min(100 - s.health);
        s.health += m.bonus[0];
        s.research = s.research.saturating_add(u64::from(m.bonus[1]));
    }
    pub(super) fn valid_mana(&self) -> bool {
        let m = &self.world.mana;
        let staff = m.staff.iter().map(|&n| u64::from(n)).sum::<u64>();
        let reviews = m.tick.saturating_add(240) / 720;
        m.mode <= 2
            && m.grants.is_empty()
            && m.tick <= self.world.ticks
            && (m.tick == 0 || m.tick % 720 == 480)
            && staff <= u64::from(SIZE) * 4
            && u64::from(m.grid) + u64::from(m.personal) + u64::from(m.rested) == staff
            && u64::from(m.grid) * u64::from(COST) <= u64::from(m.used)
            && u64::from(m.used) <= u64::from(SIZE) * 4 * u64::from(COST)
            && m.bonus[0] <= 100
            && m.bonus[1] <= m.staff[1] * 2
            && m.shortage.is_none_or(|id| id < SIZE)
            && m.casters.iter().all(|(&id, c)| {
                id <= self.world.economy.next_id && c.rites <= reviews && c.reserve <= 3
            })
    }
    // Use the last midnight review. A vision neither pays for nor reserves a site.
    pub fn scry_ruin(&self) -> Result<Id, String> {
        if self.world.mana.bonus[1] == 0 {
            return Err("Need a scholar rite at midnight".into());
        }
        self.survey_site(false)
    }
    pub fn mana_lines(&self) -> Vec<String> {
        let m = &self.world.mana;
        let [healers, scholars] = m.staff;
        let mut out = vec![
            m.label().into(),
            "Rites at live midnight".into(),
            format!("Healers {healers}   Scholars {scholars}"),
            format!("Main draw {}   Casts {}", m.used, m.grid),
            format!("Personal {}   Resting {}", m.personal, m.rested),
            format!("Health +{}   Research +{}", m.bonus[0], m.bonus[1]),
            "Hospital or grove for healers".into(),
            "Arcane academy for scholars".into(),
            "Personal cost 2   Restores 1".into(),
            "Main cost 6 per caster".into(),
            "Seven rites double skill".into(),
            if m.bonus[1] > 0 {
                "Scry to preview a ruin for free"
            } else {
                "Scry needs a scholar rite"
            }
            .into(),
            "Scouting costs 40 crowns".into(),
        ];
        if let Some((id, c)) = m
            .casters
            .iter()
            .filter(|(id, _)| self.world.economy.residents.contains_key(id))
            .max_by_key(|(_, c)| c.rites)
        {
            out.push(format!("Caster {id}   Rites {}", c.rites));
            out.push(format!("Personal reserves {}/3", c.reserve));
        }
        if let Some(id) = m.shortage {
            out.push(format!("Last shortfall at site {id}"));
            if let Some(road) = self.world.services.sites.get(&id).and_then(|s| s.road) {
                out.push(format!("Inspect road {road} in Utilities"));
            }
            out.push("Add well, store or conduit".into());
        } else {
            out.push("L > Utilities for local power".into());
        }
        out
    }
}

#[test]
fn midnight_rites_share_a_real_main() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let r = tile(35, 45).unwrap();
    let road = r + 3 * SIDE;
    c.edit(road, road + 48, Road);
    c.edit(road + SIDE, road + SIDE + 48, Homes);
    c.place_service(r, Academy)?;
    c.place_service(r + 6, Academy)?;
    c.place_service(r + 12, Hospital)?;
    c.utility_action(road, UtilityAction::Source)?;
    let day = |c: &mut City| {
        for _ in 0..720 {
            c.step();
        }
    };
    day(&mut c);
    assert!(c.world.mana.personal > 0 && c.world.mana.grid == 0);
    let mut copy = c.clone();
    let before = copy.world.clone();
    let sight = copy.scry_ruin()?;
    assert_eq!(copy.world, before);
    let i = copy.scout_ruin()?;
    assert_eq!(copy.world.wilds.ruins[i].at, sight);
    assert_eq!(copy.world.finance.cash + 40, before.finance.cash);
    c.mana_action()?;
    day(&mut c);
    assert_eq!(c.world.mana.grid, 4);
    c.mana_action()?;
    day(&mut c);
    assert_eq!(c.world.mana.used, 30);
    assert!(c.world.mana.shortage.is_some());
    let mut replay = City::new(46, c.capacity);
    replay.restore(&c.encode()?)?;
    for town in [&mut c, &mut replay] {
        town.utility_action(road, UtilityAction::Widen)?;
        // Connected hospital care can change household moves and the academy roster.
        // Give replacement scholars seven staffed rites to reach veteran output.
        for _ in 0..8 {
            day(town);
        }
        for _ in 0..7 {
            if town.world.mana.bonus[1] == 16 {
                break;
            }
            day(town);
        }
        assert_eq!(town.world.mana.grid, 8);
        assert_eq!(town.world.mana.bonus[1], 16);
        assert!(town.world.mana.shortage.is_none());
        town.utility_action(road, UtilityAction::Source)?;
        day(town);
        assert!(town.world.mana.shortage.is_some() && town.world.mana.grid == 0);
        assert!(town.valid_mana() && town.world.finance.cash > 0 && !town.world.finance.unlimited);
    }
    assert_eq!(c.world, replay.world);
    c.world.mana.mode = 4;
    assert!(!c.valid_mana());
    Ok(())
}
