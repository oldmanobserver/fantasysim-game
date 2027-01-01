//! Dispatch draws on finite authored stock or an actual vehicle lot and a trained horse.
use super::*;
use economy::production::{Animal, Good, Species};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Conveyance {
    pub(super) rescue: Option<(u64, usize, bool)>,
    pub(super) body: Good,
    pub(super) builder: Id,
    pub(super) owner: Id,
    pub(super) team: Animal,
    pub(super) remaining: u32,
    pub(super) barge: bool,
    pub(super) fodder: u16,
    pub(super) rest_until: u64,
}
impl Conveyance {
    pub(super) fn sound(&self) -> bool {
        self.team.ready()
            && self.team.origin < SIZE
            && self.owner < SIZE
            && self.builder < SIZE
            && matches!(self.body, Good::Coach | Good::Wagon)
            && (!self.barge || self.body == Good::Wagon)
            && self.remaining <= 4096
    }
}
impl City {
    // Only the scenario editor and existing league towns include a starting depot.
    pub(in crate::meadow) fn author_depot(&mut self, at: Id) {
        if self.world.creator.depot_authored {
            return;
        }
        self.world.creator.depot_authored = true;
        for (body, barge) in [
            (Good::Coach, false),
            (Good::Coach, false),
            (Good::Wagon, false),
            (Good::Wagon, true),
        ] {
            self.world.creator.depot.push(Conveyance {
                rescue: None,
                body,
                builder: at,
                owner: at,
                team: Animal {
                    serial: (u64::from(self.district_number()) << 48)
                        | (1 << 47)
                        | self.world.creator.depot.len() as u64,
                    species: Species::Horse,
                    origin: at,
                    age: 1000,
                    health: 100,
                    female: false,
                    training: 60,
                    nursing: 0,
                },
                remaining: 4096,
                fodder: 8,
                rest_until: 0,
                barge,
            });
        }
    }
    pub(super) fn checkout(&mut self, from: u16, coach: bool, barge: bool) -> Option<Conveyance> {
        let now = self.region_tick();
        let c = if self.district_number() == from {
            self
        } else {
            self.province.as_mut()?.others.get_mut(&from)?
        };
        let body = if coach { Good::Coach } else { Good::Wagon };
        let yard = &mut c.world.creator.depot;
        let p = &mut c.world.economy.production;
        let hay = p
            .lots
            .values()
            .find(|l| l.good == Good::Hay && p.available(l.place, Good::Hay) > 0)
            .map(|l| l.place);
        if let Some(i) = yard.iter().position(|v| {
            v.body == body
                && v.barge == barge
                && v.sound()
                && now >= v.rest_until
                && (v.fodder > 0 || hay.is_some())
        }) {
            if yard[i].fodder > 0 {
                yard[i].fodder -= 1;
            } else if !p.take_goods(hay?, Good::Hay, 1) {
                return None;
            }
            return Some(yard.remove(i));
        }
        let hay = hay?;
        let site = |g| {
            p.lots
                .values()
                .find(|l| l.good == g && p.available(l.place, g) > 0)
                .map(|l| l.place)
        };
        let place = site(body)?;
        let tack = site(Good::Tack)?;
        let hull = if barge {
            Some(site(Good::Boards).filter(|&i| p.available(i, Good::Boards) >= 12)?)
        } else {
            None
        };
        let farm = p.farms.keys().find(|&&f| p.spare_horses(f) > 0).copied()?;
        let mut trial = p.clone();
        let team = trial.take_horse(farm)?;
        if !trial.take_goods(hay, Good::Hay, 1)
            || !trial.take_goods(place, body, 1)
            || !trial.take_goods(tack, Good::Tack, 1)
            || hull.is_some_and(|h| !trial.take_goods(h, Good::Boards, 12))
        {
            return None;
        }
        *p = trial;
        Some(Conveyance {
            rescue: None,
            body,
            owner: place,
            builder: place,
            team,
            remaining: 4096,
            fodder: 0,
            rest_until: 0,
            barge,
        })
    }
}
#[test]
fn a_vehicle_cannot_be_checked_out_twice() -> Result<(), String> {
    let (mut city, from, _) = market::pair()?;
    let first = city.checkout(from, false, false).unwrap();
    assert!(city.checkout(from, false, false).is_none());
    city.restore(&city.encode()?)?;
    assert!(city.checkout(from, false, false).is_none());
    city.enter_district(from)?;
    city.world.creator.depot.push(first.clone());
    let mut expected = first;
    expected.fodder -= 1;
    assert_eq!(city.checkout(from, false, false), Some(expected));
    Ok(())
}

#[test]
fn rest_and_fodder_gate_a_second_departure() -> Result<(), String> {
    let (mut city, from, _) = market::pair()?;
    let mut team = city.checkout(from, false, false).unwrap();
    team.rest_until = city.region_tick() + 5;
    city.enter_district(from)?;
    city.world.creator.depot.push(team);
    assert!(city.checkout(from, false, false).is_none());
    for _ in 0..5 {
        city.step();
    }
    let mut v = city.checkout(from, false, false).unwrap();
    v.fodder = 0;
    city.world.creator.depot.push(v);
    assert!(city.checkout(from, false, false).is_none());
    Ok(())
}

impl City {
    pub fn fleet_summary(&self, site: u16) -> Option<String> {
        let c = self.regional_city(site)?;
        let stock = &c.world.creator.depot;
        let resting = stock
            .iter()
            .filter(|v| v.rest_until > self.region_tick())
            .count();
        let traveling = self.rigs().iter().filter(|r| r.road[0].0 == site).count();
        let horses = c
            .world
            .economy
            .production
            .farms
            .keys()
            .map(|&farm| c.world.economy.production.spare_horses(farm))
            .sum::<usize>();
        Some(format!(
            "Yard {} / resting {resting} / away {traveling} / farm teams {horses}",
            stock.len()
        ))
    }
}
#[test]
fn team_custody_survives_switch_and_rejects_duplicate() -> Result<(), String> {
    let (mut c, from, _) = market::pair()?;
    c.clear_markets();
    let line = c.fleet_summary(from).unwrap();
    assert!(line.contains("away 1"));
    c.enter_district(from)?;
    c.restore(&c.encode()?)?;
    assert_eq!(line, c.fleet_summary(from).unwrap());
    c.world
        .creator
        .depot
        .push(c.rigs()[0].vehicle.clone().unwrap());
    let bytes = c.encode()?;
    assert!(c.restore(&bytes).is_err());
    Ok(())
}
