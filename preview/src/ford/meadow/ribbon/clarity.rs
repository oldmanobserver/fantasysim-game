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
pub(super) fn income(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    let f = &city.world.finance;
    let d = &f.breakdown;
    let data = [
        ("Residential taxes", d.homes),
        ("Commercial taxes", d.firms[1]),
        ("Industrial taxes", d.firms[2]),
        ("Agricultural taxes", d.firms[0]),
        ("Business licenses", d.licenses),
        ("Rental income", d.rent),
        ("Sports & events", d.events),
        ("Tourism", d.tourism),
        ("Trade", d.exchange + d.duties),
    ];
    let selected = (g.budget_page - 10) as usize;
    for (i, (label, n)) in data.iter().enumerate() {
        let y = 351. + i as f32 * 27.;
        c.button(
            [245., y, 193., 25.],
            label,
            BudgetPage(i as u8 + 10),
            selected == i,
        );
        c.fitted(
            444.,
            y + 4.,
            64.,
            0,
            &grouped(*n),
            if *n > 0 { JADE } else { SOFT },
        );
    }
    let (label, amount) = data[selected];
    card(c, 515., 350., 355., 244., label);
    let (status, how, tip, action, b) = match selected {
        0 => (
            if city.tax_strike() {
                "Tax strike in effect".into()
            } else {
                format!("{} homes settled", f.households.len())
            },
            "Occupied homes pay on earnings.",
            "Review growth before raising taxes.",
            "Review taxes",
            BudgetPage(1),
        ),
        1..=3 => {
            let kind = [Commerce, Industry, Farms][selected - 1];
            let mut total = 0;
            let mut margin = 0;
            let mut sales = 0;
            for (&id, a) in &f.firms {
                if city.world.lots.get(&id).is_some_and(|l| l.kind == kind) {
                    total += 1;
                    margin += usize::from(a.trading_margin() > 0);
                    sales += usize::from(a.sales > 0);
                }
            }
            (
                format!("{total} sites / {sales} sold / {margin} in profit"),
                if total == 0 {
                    "No matching settled businesses."
                } else if sales == 0 {
                    "No sales recorded. Check demand."
                } else if margin == 0 {
                    "No positive margin after costs."
                } else {
                    "Review rates and taxable earnings."
                },
                "Check trade access and wages.",
                "View economy",
                Tray(22),
            )
        }
        4 => {
            let [young, _, _, ready, _] = city.license_readiness();
            (
                format!("{young} maturing / {ready} ready now"),
                "Seven trading days unlock fees.",
                "Profit and cash reserves limit fees.",
                "View development",
                BudgetPage(7),
            )
        }
        5 => (
            "Municipal housing leases".into(),
            "Inspect a settled, eligible home.",
            "Access and tenant cash limit rent.",
            "Manage leases",
            Tray(39),
        ),
        6 => (
            city.skyball_status(),
            "Tickets depend on attendance.",
            "Sponsors pay for completed games.",
            "View sports",
            Tray(44),
        ),
        7 => (
            format!("{} paid visits at last settlement", d.tourism),
            "Connect staffed attractions to shops.",
            "Inns add beds. Embargoes stop trips.",
            "Review trade",
            BudgetPage(3),
        ),
        _ => (
            format!("Duties {} / Exchange {}", d.duties, d.exchange),
            if f.market.is_none() {
                "Regional markets are off."
            } else {
                "A staffed exchange earns on sales."
            },
            "Keep trade open for commissions.",
            "Review trade",
            BudgetPage(3),
        ),
    };
    for (i, t) in [
        format!("Last income   {} crowns", grouped(amount)),
        status,
        how.into(),
        tip.into(),
    ]
    .iter()
    .enumerate()
    {
        c.fitted(
            527.,
            391. + 33. * i as f32,
            329.,
            0,
            t,
            if i == 0 { JADE } else { WHITE },
        );
    }
    c.button([528., 542., 327., 37.], action, b, false);
}
#[test]
fn health_distinguishes_growth_and_crisis() {
    let mut f = finance::Finance::default();
    assert_eq!(health(&f, 100), "Developing");
    f.arrears = 1;
    assert_eq!(health(&f, 100), "Financial crisis");
}
