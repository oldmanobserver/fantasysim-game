//! Independent, funded practice scenarios.
use super::*;

pub(super) fn cut_off(city: &mut City) {
    for (x, z, u, v, kind) in [
        (45, 40, 48, 40, Road),
        (45, 36, 48, 39, Farms),
        (45, 41, 46, 43, Homes),
        (43, 47, 50, 49, Homes),
        (53, 47, 54, 48, Commerce),
    ] {
        city.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), kind);
    }
}

// Seed 26 gives the first grower and fourth worker reciprocal aspirations.
// Welcome the first household before opening the rest of their street.
pub(super) fn healers(city: &mut City) {
    for (x, u, mask) in [(43, 44, 4), (45, 50, 1)] {
        city.edit_zone(
            tile(x, 47).unwrap(),
            tile(u, 49).unwrap(),
            Homes,
            ZoneRule {
                mode: 2,
                mask,
                ..Default::default()
            },
        );
        if mask == 4 {
            for _ in 0..144 {
                city.step();
            }
        }
    }
    city.edit(tile(55, 47).unwrap(), tile(58, 50).unwrap(), Farms);
    city.edit(tile(53, 47).unwrap(), tile(54, 48).unwrap(), Commerce);
    city.edit(tile(51, 47).unwrap(), tile(52, 48).unwrap(), Industry);
}

pub(in crate::ford::meadow::tutorial) fn after(g: &mut Meadow, b: Button) {
    if g.training.number == 2 {
        match b {
            Elevate(-1) => g.flight.goal = height(1),
            Elevate(1) => g.flight.goal = 0.,
            _ => {}
        }
    }
}

// Buffer the first leg so neither charges nor incomplete streets can leak into
// a retry. Only the validated, joined path is recorded in the checkpoint.
pub(in crate::ford::meadow::tutorial) fn segment(
    g: &mut Meadow,
    a: &mut Id,
    b: Id,
    k: &mut Vec<[i32; 2]>,
) -> bool {
    if g.path.mode != 2 {
        return false;
    }
    let start = tile(48, 40).unwrap();
    let middle = tile(51, 43).unwrap();
    let end = tile(54, 43).unwrap();
    if *a == start && b == middle {
        let plan = g.city.road_plan(k, g.tool);
        if plan.blocked.is_none() && plan.path.iter().all(|&p| g.lesson_allows(p)) {
            g.training.bend = Some(std::mem::take(k));
            g.path.clear();
            g.training.error = "First leg ready. Drag from 2 to 3.";
            g.hud = true;
            return true;
        }
    } else if *a == middle && b == end {
        if let Some(first) = &g.training.bend {
            *a = start;
            k.splice(..0, first.iter().copied());
        }
    }
    false
}

pub(in crate::ford::meadow::tutorial) fn bill(g: &Meadow, c: &mut Canvas<Button>) {
    let dirt = g
        .city
        .world
        .lots
        .values()
        .filter(|l| l.kind == Road)
        .count();
    let added = dirt.saturating_sub(20);
    ribbon::frame(c, [312., 483., 590., 75.]);
    c.text(
        326.,
        495.,
        1,
        &format!("{} new tiles    /    {} crowns", added, added * 2),
        GOLD,
    );
    c.text(
        326.,
        527.,
        0,
        &format!(
            "Daily road upkeep   3 to {} crowns at full funding",
            dirt.div_ceil(8)
        ),
        WHITE,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn practicing(n: u8, stop: usize) -> Meadow {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        assert!(g.begin_chapter(n, Default::default(), false));
        for _ in 0..stop {
            g.exercise_step();
        }
        assert_eq!(g.lesson, Some(stop));
        g
    }

    #[test]
    fn real_job_swap_caps_healing() {
        let mut g = practicing(5, 7);
        let clinic = tile(44, 45).unwrap();
        assert!(g.city.bonus_lines(clinic)[0].contains("30%"));
        g.exercise_step();
        assert!(g.city.bonus_lines(clinic)[0].contains("35%"));
        assert!(g
            .city
            .world
            .economy
            .residents
            .values()
            .any(|r| r.job == Some(clinic) && r.ancestry & 4 != 0));
    }

    #[test]
    fn two_drags_connect_separate_food_districts() {
        let mut g = practicing(4, 3);
        let farm = tile(45, 39).unwrap();
        let shop = tile(53, 47).unwrap();
        assert!(g.city.staffed(farm) && g.city.staffed(shop));
        assert_ne!(g.city.district(farm), g.city.district(shop));
        let funds = g.city.world.finance.cash;
        let middle = tile(51, 43).unwrap();
        g.lesson_road(
            tile(48, 40).unwrap(),
            middle,
            vec![[9700, 8100], [10300, 8700]],
        );
        assert_eq!(g.lesson, Some(3));
        assert_eq!(funds, g.city.world.finance.cash);
        g.lesson_road(
            middle,
            tile(54, 43).unwrap(),
            vec![[10300, 8700], [10900, 8700]],
        );
        assert_eq!(g.lesson, Some(4));
        assert!(g.city.world.finance.cash < funds);
        for _ in 4..8 {
            g.exercise_step();
        }
        assert_eq!(g.city.district(farm), g.city.district(shop));
        assert_eq!(g.training.shipment, Some((farm, shop, 12, 0)));
        assert_eq!(g.city.world.economy.received, 12);
    }

    #[test]
    fn camera_taps_reach_the_taught_elevation() {
        let mut g = practicing(2, 22);
        for target in [height(1), height(1), 0., height(2), 0.] {
            g.exercise_step();
            assert!((g.elevation() - target).abs() < 0.1);
        }
    }
}
