//! The institution renderer uses two work wings. Route the assigned crew
//! through their own entrance to a place beside the physical furnishings.
use super::*;

pub(in crate::ford::meadow::view) struct Civic {
    center: V,
    front: V,
    right: V,
    span: f32,
    storeys: usize,
    kind: Kind,
    roster: Vec<(u64, usize)>,
}

impl Civic {
    pub(in crate::ford::meadow::view) fn new(g: &Meadow, layer: Id) -> Option<Self> {
        let (site, _) = interior_key(g)?;
        let service = g.city.world.services.sites.get(&site)?;
        if floor(site) != layer || service.kind.is_sport() || service.progress < 6 {
            return None;
        }
        let gate = g.city.service_road(site)?;
        let span = service.kind.size() as f32;
        let center = point(site) + (V::X + V::Z) * (span - 1.);
        let delta = point(gate) - center;
        let front = if delta.x.abs() > delta.z.abs() {
            V::X * delta.x.signum()
        } else {
            V::Z * delta.z.signum()
        };
        let level = if layer == 0 {
            homestead::level(g, &service.kind.cells(site)?)
        } else {
            0.
        };
        let mut roster: Vec<_> = service
            .crew()
            .iter()
            .enumerate()
            .map(|(slot, &id)| (id, slot))
            .chain(g.city.civic_guests(site))
            .filter_map(|(id, slot)| {
                let r = g.city.world.economy.residents.get(&id)?;
                let arrived =
                    r.target == Some(site) && r.at == gate && r.next == gate && !r.blocked;
                (arrived
                    || g.visit
                        .is_some_and(|v| v.person == id && v.site == site && v.leaving))
                .then_some((id, slot))
            })
            .collect();
        if let Some(v) = g.visit.filter(|v| v.site == site && v.leaving) {
            if let Some(slot) = v
                .guest_slot
                .filter(|_| !roster.iter().any(|&(id, _)| id == v.person))
            {
                roster.push((v.person, slot));
            }
        }
        Some(Self {
            center: center + V::Y * (level + 0.128),
            front,
            right: V::new(front.z, 0., -front.x),
            span,
            kind: service.kind,
            storeys: workplace::storeys(g, site),
            roster,
        })
    }

    pub(in crate::ford::meadow::view) fn contains(&self, id: u64) -> bool {
        self.roster.iter().any(|&(key, _)| key == id)
    }

    pub(in crate::ford::meadow::view) fn pose(
        &self,
        g: &Meadow,
        id: u64,
        feet: &mut V,
        dir: &mut V,
    ) -> Option<Pose> {
        let &(_, slot) = self.roster.iter().find(|&&(key, _)| key == id)?;
        let visit = g.visit.filter(|v| v.person == id);
        let u = route::progress(
            g,
            id,
            feet,
            self.roster
                .iter()
                .filter(|&&(_, i)| i < slot && i % 2 == slot % 2)
                .map(|&(other, _)| other),
        );
        let sign = if slot % 2 == 0 { -1. } else { 1. };
        let row = if slot < 2 { -1. } else { 1. };
        let axis = self.right * sign;
        let room = self.center + axis * (0.48 * self.span) - self.front * 0.19;
        let depth = self.span * 0.974;
        let column = self.span * 0.574 * 0.445;
        // Keep the actor approximately an arm's length from the bench edge.
        let reach = (column - 0.366).max(0.12);
        let door = room + self.front * (0.61 * depth);
        let level = if self.storeys == 1 {
            0
        } else if slot >= usize::from(self.kind.required()) {
            self.storeys - 1
        } else {
            slot % self.storeys
        };
        // Consultation desks face the rear wall. The front aisle remains
        // available for the regular staff and the public stair landing.
        let z = if slot >= 4 {
            -0.176 * depth
        } else if self.storeys > 1 {
            if slot < 2 {
                0.083 * depth
            } else {
                0.404 * depth
            }
        } else {
            row * (0.272 * depth - if depth > 2.5 { 0.383 } else { 0. })
        };
        let target = room + self.front * z + axis * reach + V::Y * (level as f32 * workplace::RISE);
        let aisle = route::Aisle {
            door,
            front: self.front,
            access: target,
            target,
            face: axis,
        };
        let leaving = visit.is_some_and(|v| v.leaving);
        if level > 0 {
            super::stations::StairWalk {
                center: room,
                side: self.right,
                scale: V::new(self.span * 0.574, 1.28, depth),
                level,
                tap: false,
            }
            .walk(aisle, feet, dir, u, leaving);
        } else {
            aisle.walk(feet, dir, u, 0.51, leaving);
        }
        let action = visit.map_or_else(|| g.city.activity(id), |v| v.action);
        use Kind::*;
        let prop = match self.kind {
            Hospital | Grove | SacredGrove | Druids | LifeTree | Moonwell => Clinic,
            GreatForge | Forge | Engineering | Masons | Fire => Industry,
            Granary | Kitchen => Farms,
            _ => School,
        };
        Some(gesture(
            prop,
            action,
            g.time() + noise(id as u32),
            u < 1.,
            0.,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readers_and_librarians_use_separate_stations() -> Result<(), String> {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let site = tile(48, 46).unwrap();
        let road = site + 2 * SIDE;
        city.edit(road, road + 20, Road);
        city.edit(road + SIDE, road + SIDE + 20, Homes);
        city.place_service(site, Kind::Library)?;
        while city.minute() < 836 {
            city.step();
        }
        let (guest, _) = city.civic_guests(site).next().unwrap();
        let mut g = Meadow::from_city(city);
        g.paused = true;
        g.start_observing(guest);
        g.update_visit(guest, 0.);
        assert_eq!(room_for(&g), Some(site));
        let scene = Civic::new(&g, 0).unwrap();
        assert_eq!(scene.roster.len(), 4);
        let mut points: Vec<V> = Vec::new();
        for &(person, _) in &scene.roster {
            let mut feet = V::ZERO;
            let mut dir = V::ZERO;
            scene.pose(&g, person, &mut feet, &mut dir).unwrap();
            if person == guest {
                assert!((feet.y - scene.center.y - workplace::RISE).abs() < 0.001);
            }
            assert!(points.iter().all(|&p| (p - feet).length() > 0.5));
            points.push(feet);
        }
        world_people(&mut g);
        assert_eq!(
            g.observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == guest)
                .count(),
            1
        );
        Ok(())
    }

    #[test]
    fn a_librarian_walks_to_a_real_working_wing() -> Result<(), String> {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let library = tile(48, 46).unwrap();
        let road = library + 2 * SIDE;
        city.edit(road, road + 12, Road);
        city.edit(road + SIDE, road + SIDE + 12, Homes);
        city.place_service(library, Kind::Library)?;
        for _ in 0..65 {
            city.step();
        }
        let mut g = Meadow::from_city(city);
        let &id = g
            .city
            .world
            .economy
            .residents
            .keys()
            .find(|&&id| g.city.activity(id) == "Shelving books")
            .unwrap();
        let save = g.city.encode()?;
        g.paused = true;
        g.start_observing(id);
        g.update_visit(id, 0.);
        assert_eq!(room_for(&g), Some(library));
        let scene = Civic::new(&g, 0).unwrap();
        assert!(scene.contains(id));
        let mut feet = V::ZERO;
        let mut dir = V::ZERO;
        let p = scene.pose(&g, id, &mut feet, &mut dir).unwrap();
        assert!(!p.moving && p.reach.is_some());
        assert!((feet - scene.center).dot(scene.right).abs() > 0.9);
        world_people(&mut g);
        assert_eq!(
            g.observation
                .walkers
                .borrow()
                .iter()
                .filter(|w| w.id == id)
                .count(),
            1
        );
        assert_eq!(save, g.city.encode()?);
        Ok(())
    }
}
