//! A storey is part of the house, not another separately zoned layer.
//! Use completed deeds so old saves, work in progress and repairs agree.
use super::*;

impl City {
    /// Improved stone houses and larger homes have a dry root cellar.
    /// It adds storage space, never another resident slot.
    pub fn home_cellar(&self, id: Id) -> bool {
        if self.home_storeys(id) < 2 {
            return false;
        }
        let root = self.root(id);
        self.world.lots.get(&root).is_some_and(|l| l.kind == Homes)
            && self.world.finance.housing.as_ref().is_some_and(|m| {
                m.grade(root) >= 4 || (m.grade(root) >= 2 && self.home_design(root) == 1)
            })
    }
    pub fn home_storeys(&self, id: Id) -> usize {
        if id >= PLANE {
            return 1;
        }
        let root = self.root(id);
        let Some(p) = self.world.plots.get(&root) else {
            return 1;
        };
        let Some(m) = self.world.finance.housing.as_ref() else {
            return 1;
        };
        if p.width < 2 || p.depth < 2 || m.lodgings.contains(&root) {
            return 1;
        }
        match m.grade(root) {
            0 => 1,
            1 | 2 => 2,
            grade if p.width == 2 => usize::from(grade.min(4)),
            3 | 4 => 2,
            5 => 3,
            _ => 4,
        }
    }

    /// Union of the people who actually live here. Building style is still
    /// an independent choice, and a mixed family can have several traditions.
    pub fn home_ancestry(&self, id: Id) -> u8 {
        if id >= SIZE {
            return 0;
        }
        let root = self.root(id);
        self.world
            .economy
            .residents
            .values()
            .filter(|r| r.home == root)
            .fold(0, |roots, r| roots | r.ancestry)
    }

    pub(super) fn grade_name(&self, id: Id, grade: u8) -> &'static str {
        if id < PLANE
            && self
                .world
                .plots
                .get(&id)
                .is_some_and(|p| p.width == 2 && p.depth >= 2)
        {
            match grade {
                3 => return "Three-storey townhouse",
                4 => return "Four-storey townhouse",
                _ => {}
            }
        }
        estate::NAMES[usize::from(grade)]
    }

    pub fn home_name(&self, id: Id) -> &'static str {
        if id >= SIZE {
            return "Home";
        }
        let root = self.root(id);
        if let Some(m) = self.world.finance.housing.as_ref() {
            if m.lodgings.contains(&root) {
                return "Lodging house";
            }
            return self.grade_name(root, m.grade(root));
        }
        "Cottage"
    }

    pub(super) fn townhouse_project(&self, home: Id, grade: u8) -> bool {
        home < PLANE
            && matches!(grade, 2 | 3)
            && self.zone_rule(home).density == 3
            && self
                .world
                .plots
                .get(&home)
                .is_some_and(|p| p.width == 2 && p.depth >= 2)
            && self
                .world
                .finance
                .housing
                .as_ref()
                .is_some_and(|m| !m.lodgings.contains(&home))
    }
}

#[test]
fn townhouse_pays_for_each_floor_and_opens_after_handover() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    let home = tile(48, 45).unwrap();
    let cells = c.property(home);
    let door = c.door(home);
    let roots = c.home_ancestry(home);
    let residents = |c: &City| {
        c.world
            .economy
            .residents
            .iter()
            .filter_map(|(&id, r)| (r.home == home).then_some(id))
            .collect::<Vec<_>>()
    };
    let original = residents(&c);
    for (grade, cost) in [(2, 280), (3, 650)] {
        let cash = c.world.finance.households[&home].cash;
        let day = c.day();
        c.expand_home(home, grade, cost);
        let f = &c.world.finance;
        assert_eq!(f.households[&home].cash, cash - cost);
        let m = f.housing.as_ref().unwrap();
        assert_eq!(m.projects[&home], day + 3 + u64::from(grade) * 5);
        assert!(!m.orders.contains_key(&home));
        c.restore(&c.encode()?)?;
        c.review_blocks();
        assert_eq!(c.home_storeys(home), usize::from(grade));
        *c.world
            .finance
            .housing
            .as_mut()
            .unwrap()
            .projects
            .get_mut(&home)
            .unwrap() = day;
        c.review_blocks();
        assert_eq!(c.home_storeys(home), usize::from(grade) + 1);
        assert_eq!(c.property(home), cells);
        assert_eq!(c.home_ancestry(home), roots);
        assert_eq!(c.door(home), door);
        assert_eq!(residents(&c), original);
        c.restore(&c.encode()?)?;
    }
    assert_eq!(c.home_name(home), "Four-storey townhouse");
    assert_eq!(c.home_storeys(SIZE), 1);
    assert_eq!(c.home_storeys(home + PLANE), 1);
    Ok(())
}
