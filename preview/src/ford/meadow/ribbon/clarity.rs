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
#[test]
fn health_distinguishes_growth_and_crisis() {
    let mut f = finance::Finance::default();
    assert_eq!(health(&f, 100), "Developing");
    f.arrears = 1;
    assert_eq!(health(&f, 100), "Financial crisis");
}
