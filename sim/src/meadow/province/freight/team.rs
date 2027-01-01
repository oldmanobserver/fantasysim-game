//! A single shared team coach keeps each member's identity across the border.
use super::*;
impl Rig {
    pub(super) fn riders(&self) -> impl Iterator<Item = u64> + '_ {
        self.passenger
            .into_iter()
            .chain(self.teammates.iter().copied())
    }
}
impl City {
    /// The squad remains booked on its coach while playing, but its
    /// members are physically at the grounds during the away fixture.
    pub fn visiting_lineup(&self, host: u16, stadium: Id) -> Vec<(u16, u64)> {
        if !self
            .regional_city(host)
            .is_some_and(|town| town.fixture_live(stadium))
        {
            return Vec::new();
        }
        self.rigs()
            .iter()
            .filter(|r| {
                r.venue == Some(stadium)
                    && r.current().0 == host
                    && r.returning
                    && r.wait > 0
                    && !r.teammates.is_empty()
                    && self.team_present(r.road[0].0, host, stadium)
            })
            .flat_map(|r| r.riders().map(move |id| (r.road[0].0, id)))
            .collect()
    }
    /// A parked passenger coach retains the same driver, home and delivery bay.
    pub fn coach_ground(&self, home: u16, rider: u64) -> Option<Id> {
        let host = self.district_number();
        self.rigs().iter().find_map(|r| {
            let ground = r.venue?;
            (r.passenger == Some(rider)
                && r.road[0].0 == home
                && r.current().0 == host
                && r.returning
                && r.wait > 0
                && r.index + 1 == r.road.len()
                && r.vehicle.is_some()
                && r.driver.is_some()
                && self.sport_at(ground).is_some()
                && self.service_road(ground) == Some(r.current().1))
            .then_some(ground)
        })
    }
    pub fn team_present(&self, home: u16, host: u16, stadium: Id) -> bool {
        self.rigs().iter().any(|r| {
            r.road[0].0 == home
                && r.current().0 == host
                && r.index + 1 == r.road.len()
                && r.venue == Some(stadium)
                && r.returning
                && r.wait > 0
                && r.riders().count() == 7
                && self.regional_city(home).is_some_and(|c| {
                    r.riders()
                        .all(|id| c.riding(id) && c.world.economy.residents.contains_key(&id))
                })
        })
    }
    pub(in crate::meadow::province) fn team_coach(
        &mut self,
        from: u16,
        to: u16,
        stadium: Id,
    ) -> bool {
        if from == to
            || self
                .rigs()
                .iter()
                .any(|r| !r.teammates.is_empty() && r.road[0].0 == from)
        {
            return false;
        }
        let Some(host) = self.regional_city(to) else {
            return false;
        };
        let Some(gate) = host.service_road(stadium) else {
            return false;
        };
        let Some(home) = self.regional_city(from) else {
            return false;
        };
        let Some(depot) = terminal(home, true)
            .and_then(|s| home.door(s))
            .or_else(|| self.journey_path(from, to).map(|route| route[0].1))
        else {
            return false;
        };
        let Some(road) = self.route((from, depot), (to, gate)) else {
            return false;
        };
        // Dispatch follows the midday review. Reserve an hour to change.
        if road.len() > 179 {
            return false;
        }
        let mut team = home
            .world
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| {
                (home.can_work(id, r.ancestry)
                    && !home.riding(id)
                    && !r.shopping
                    && r.basket == 0
                    && !r.leisure
                    && !r.blocked
                    && !home.on_duty(id)
                    && !home.recovering(id)
                    && !home.carrying_goods(id)
                    && home.institution_job(id).is_none()
                    && home.district(r.home) == Some(home.network[depot as usize]))
                .then_some(id)
            })
            .take(7)
            .collect::<Vec<_>>();
        if team.len() != 7 {
            return false;
        }
        let Some(driver) = home.coachman(depot, &team) else {
            return false;
        };
        let Some(vehicle) = self.checkout(from, true, false) else {
            return false;
        };
        let mut p = self.province.take().unwrap();
        let c = if from == p.state.active {
            &mut *self
        } else {
            p.others.get_mut(&from).unwrap()
        };
        c.world.passengers.extend(team.iter().copied());
        c.world.passengers.insert(driver);
        c.undo.clear();
        c.redo.clear();
        p.state.traffic.fleet.push(Rig {
            vehicle: Some(vehicle),
            wait: 151usize.saturating_sub(road.len()) as u16,
            road,
            index: 0,
            passenger: team.pop(),
            driver: Some(driver),
            sale: None,
            teammates: team,
            tools: false,
            venue: Some(stadium),
            outing: passengers::Outing::Skyball,
            returning: false,
        });
        self.province = Some(p);
        true
    }
}

#[test]
fn seven_players_share_one_return_coach() -> Result<(), String> {
    let mut host = City::festival([36, 12, 16, 30, 24])?;
    host.found_region(Extent::Village);
    let to = host.district_number();
    let from = to - 1;
    let mut players = City::festival([36, 12, 16, 30, 24])?;
    let stadium = tile(56, 36).unwrap();
    host.edit(tile(0, 46).unwrap(), tile(31, 46).unwrap(), Road);
    players.edit(tile(86, 46).unwrap(), tile(123, 46).unwrap(), Road);
    for _ in 0..480 {
        players.step();
        host.step();
    }
    let p = host.province.as_mut().unwrap();
    p.state.epochs.insert(from, 0);
    p.others.insert(from, players);
    assert!(host.team_coach(from, to, stadium));
    assert_eq!(host.regional_riders().len(), 7);
    assert_eq!(host.rigs().len(), 1);
    let rider = host.rigs()[0].passenger.unwrap();
    assert_eq!(host.coach_ground(from, rider), None);
    let balance = host.world.finance.cash;
    for _ in 0..179 {
        host.advance_fleet();
    }
    assert!(host.team_present(from, to, stadium));
    assert_eq!(host.coach_ground(from, rider), Some(stadium));
    assert_eq!(host.world.finance.cash, balance);
    for _ in 0..600 {
        host.advance_fleet();
    }
    assert!(!host.team_present(from, to, stadium));
    assert_eq!(host.coach_ground(from, rider), None);
    assert!(host
        .regional_city(from)
        .unwrap()
        .world
        .passengers
        .is_empty());
    Ok(())
}
