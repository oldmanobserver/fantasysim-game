use super::super::super::ui::PANEL;
use super::*;

fn name(p: FoodPolicy) -> &'static str {
    match p {
        FoodPolicy::Local => "Local only",
        FoodPolicy::SafetyNet => "Limited imports",
        FoodPolicy::Emergency => "Emergency imports",
    }
}
pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    let city = &g.city;
    let w = &city.world;
    let e = &w.economy;
    let r = &e.relief;
    let f = &w.finance;
    let short = city.short_homes();
    let pending = if let Some(ReliefOrder(p)) = g.lantern.pending {
        Some(p)
    } else {
        None
    };
    let cost = |p: FoodPolicy| if f.unlimited { 0 } else { 2 * p.cap() };
    if !g.lantern.look {
        for (i, (label, n)) in [
            ("Residents", e.residents.len()),
            ("Homes short now", short.len()),
            ("Missed last meal", r.missed as usize),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 245. + i as f32 * 214.;
            c.panel([x, 170., 205., 66.], PANEL);
            c.fitted(x + 10., 181., 185., 0, label, GOLD);
            c.text(x + 10., 204., 1, &n.to_string(), WHITE);
        }
        c.text(245., 250., 1, "Automatic food orders", GOLD);
        c.fitted(
            245.,
            278.,
            630.,
            0,
            "Every 3h 12m after meals. The limit covers all districts together.",
            WHITE,
        );
        for (i, p) in [
            FoodPolicy::Local,
            FoodPolicy::SafetyNet,
            FoodPolicy::Emergency,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 307. + i as f32 * 47.;
            c.button(
                [245., y, 234., 41.],
                name(p),
                Lantern(ReliefOrder(p)),
                pending.unwrap_or(r.policy) == p,
            );
            let terms = if p.cap() == 0 {
                "No purchases".into()
            } else {
                format!("Up to {} portions / {} crowns max", p.cap(), cost(p))
            };
            c.fitted(494., y + 12., 380., 0, &terms, WHITE);
        }
        c.fitted(
            245.,
            457.,
            630.,
            0,
            if f.unlimited {
                "Unlimited funds waive import charges."
            } else {
                "Only missing portions are bought, at 2 crowns each."
            },
            SOFT,
        );
        c.button(
            [245., 494., 306., 40.],
            "Next home needing food",
            Lantern(FindHome),
            false,
        );
        c.button(
            [562., 494., 312., 40.],
            "Find past missed meals",
            Lantern(FindMiss),
            false,
        );
        if city.region_independent() {
            c.button(
                [245., 540., 629., 36.],
                "Regional supplies and aid",
                Lantern(Regional),
                false,
            );
        }
    }
    let line = |c: &mut Canvas<Button>, y, t: &str, color| c.fitted(922., y, 326., 0, t, color);
    c.text(922., 80., 1, "Food and deliveries", GOLD);
    let next = clock((city.minute() + 2 * (MEAL_INTERVAL - w.ticks % MEAL_INTERVAL) as u16) % 1440);
    let carried: u64 = e.residents.values().map(|r| u64::from(r.basket)).sum();
    let stock = |kind| {
        e.stock
            .iter()
            .filter(|(id, _)| w.lots.get(id).is_some_and(|l| l.kind == kind))
            .map(|(_, n)| u64::from(*n))
            .sum::<u64>()
    };
    for (i, s) in [
        format!("Active   {}", name(r.policy)),
        format!("Next meal   {next}   /   {} homes short", short.len()),
        format!(
            "Farms {}   Markets {}   Homes {}",
            stock(Farms),
            stock(Commerce),
            stock(Homes)
        ),
        format!("Carried by residents   {carried}"),
        format!("Last order   {} portions", r.ordered),
        format!("Total   {} portions / {} crowns", r.imported, r.paid),
        format!("Treasury   {} crowns", f.cash),
        import_warning(city),
    ]
    .iter()
    .enumerate()
    {
        line(c, 115. + i as f32 * 25., s, WHITE);
    }
    c.panel([916., 322., 338., 250.], PANEL);
    if let Some(p) = pending {
        line(c, 337., "Review standing order", GOLD);
        line(
            c,
            369.,
            &format!("{} to {}", name(r.policy), name(p)),
            WHITE,
        );
        line(
            c,
            398.,
            &format!("Max {} crowns per meal cycle", cost(p)),
            WHITE,
        );
        line(
            c,
            427.,
            if p.cap() == 0 {
                "Stops all future market imports."
            } else {
                "Repeats until you change the policy."
            },
            WHITE,
        );
        line(
            c,
            456.,
            if p.cap() > 0 && !f.unlimited && f.cash < i64::from(cost(p)) {
                "Funds below one full order."
            } else {
                "No payment on Apply."
            },
            GOLD,
        );
        line(c, 485., "A missed meal cannot be replaced.", SOFT);
        c.button([925., 517., 150., 42.], "Cancel", Lantern(Cancel), false);
        c.button([1086., 517., 156., 42.], "Apply", Lantern(Apply), true);
    } else {
        line(c, 337., "Food adviser", GOLD);
        line(
            c,
            368.,
            &format!("Last shortage   {} homes", r.last_shortage.len()),
            WHITE,
        );
        if let Some(h) = g
            .selected
            .map(|id| city.root(id))
            .filter(|h| w.lots.get(h).is_some_and(|l| l.kind == Homes && l.built()))
        {
            line(
                c,
                399.,
                &format!(
                    "Home {h}   {} of {} portions",
                    e.stock[&h],
                    city.family(h).0
                ),
                WHITE,
            );
            line(
                c,
                430.,
                &format!(
                    "Last shortage   {} missed",
                    r.last_shortage.get(&h).copied().unwrap_or(0)
                ),
                WHITE,
            );
            line(c, 461., &city.food_status(h), GOLD);
        } else {
            line(
                c,
                399.,
                if short.is_empty() {
                    "All homes have food for the next meal."
                } else {
                    "Inspect a short home to check delivery."
                },
                WHITE,
            );
            line(
                c,
                430.,
                if city.world.works.is_some() && stock(Farms) > 0 && stock(Commerce) == 0 {
                    "Nearby homes can collect at the farm."
                } else if stock(Commerce) == 0 {
                    "Check farm output and market roads."
                } else {
                    "Allow time for food already on the road."
                },
                GOLD,
            );
        }
        line(c, 508., "Only staffed markets receive imports.", SOFT);
        line(c, 536., "Residents need a road to collect food.", SOFT);
    }
}
