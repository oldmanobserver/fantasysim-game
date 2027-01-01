use super::*;

fn health(f: &finance::Finance, homes: u32) -> &'static str {
    if f.unlimited {
        return "Unlimited";
    }
    if f.arrears > 0 || (f.net < 0 && f.cash < -f.net * 2) {
        return "Financial crisis";
    }
    if f.weekly_net() < 0 && (f.daily_balances().count() >= 6 || f.cash < -f.weekly_net()) {
        return "Financial pressure";
    }
    if f.daily_balances().count() < 2
        || (homes as usize).abs_diff(f.households.len()) > f.households.len() / 5
    {
        return "Developing";
    }
    if f.net < 0 {
        return "Temporary deficit";
    }
    if f.net > 0 && f.weekly_net() > 0 {
        return "Profitable";
    }
    "Stable"
}

pub(super) fn summary(c: &mut Board, city: &City) {
    let f = &city.world.finance;
    let margin = if f.revenue > 0 {
        format!("Margin {:.1}%", 100. * f.net as f64 / f.revenue as f64)
    } else {
        "Margin unavailable".into()
    };
    c.fitted(
        503.,
        281.,
        350.,
        0,
        &format!("{}    /    {margin}", health(f, city.total.households)),
        WHITE,
    );
    for (i, (label, n, ink)) in [
        ("Income", f.revenue, JADE),
        ("Expenses", f.spending, GOLD),
        (
            "Unpaid",
            f.arrears,
            if f.arrears > 0 { CORAL } else { WHITE },
        ),
        ("Debt interest", f.interest, WHITE),
    ]
    .into_iter()
    .enumerate()
    {
        c.fitted(
            258. + i as f32 * 152.,
            308.,
            147.,
            0,
            &format!("{label} {}", grouped(n)),
            ink,
        );
    }
}
pub(super) fn development(c: &mut Board, city: &City) {
    let w = &city.world;
    let f = &w.finance;
    let firms = w
        .plots
        .keys()
        .filter(|id| {
            w.lots
                .get(id)
                .is_some_and(|l| l.built() && matches!(l.kind, Farms | Industry | Commerce))
        })
        .count();
    let [young, earn, reserve, ready, off] = city.license_readiness();
    card(c, 245., 350., 624., 244., "Economic development");
    for (i, t) in [
        format!(
            "Last settlement   Day {}    /    Next settlement   Midnight",
            f.booked_day()
        ),
        format!(
            "Homes   {} settled   /   {} now     Businesses   {} settled   /   {} built",
            f.households.len(),
            city.total.households,
            f.firms.len(),
            firms
        ),
        "Growth can change income and expenses at midnight.".into(),
        format!(
            "Shop and industry licenses    /    Last income {} crowns",
            f.breakdown.licenses
        ),
        format!("Still maturing {young}   /   Ready now {ready}   /   Closed or exempt {off}"),
        format!("Held back by earnings or staffing {earn}   /   Low reserves {reserve}"),
        "Seven days with sales and wages unlock the next assessment.".into(),
        "Readiness uses current reserves. Farms pay no license fee.".into(),
    ]
    .iter()
    .enumerate()
    {
        c.fitted(
            258.,
            385. + 25. * i as f32,
            596.,
            0,
            t,
            if i == 3 { GOLD } else { WHITE },
        );
    }
}
#[test]
fn health_distinguishes_growth_and_crisis() {
    let mut f = finance::Finance::default();
    assert_eq!(health(&f, 100), "Developing");
    f.arrears = 1;
    assert_eq!(health(&f, 100), "Financial crisis");
}
