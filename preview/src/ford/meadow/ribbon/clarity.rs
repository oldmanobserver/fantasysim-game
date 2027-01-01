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
            let [young, earnings, reserves, ready, exempt] = city.license_readiness();
            (
                format!("{young} maturing / {ready} ready now"),
                if !city.licensing_active() {
                    "Licensing inactive in this mode."
                } else if young > 0 {
                    "Seven trading days unlock fees."
                } else if earnings + reserves > 0 {
                    "Check staffing, profit and reserves."
                } else if exempt > 0 {
                    "Closed or zero-rate sites exempt."
                } else if ready == 0 {
                    "No settled shops or workshops."
                } else {
                    "Assessments update at midnight."
                },
                "Profit and cash reserves limit fees.",
                "View development",
                BudgetPage(7),
            )
        }
        5 => (
            format!("Active municipal leases   {}", city.municipal_leases()),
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
            if city.visitors_blocked() {
                "Visitor trade is currently blocked."
            } else {
                "Connect staffed attractions to shops."
            },
            "Inns add beds. Embargoes stop trips.",
            "Review trade",
            BudgetPage(3),
        ),
        _ => (
            format!("Duties {} / Exchange {}", d.duties, d.exchange),
            if city.commissions_blocked() {
                "Border closed to commissions."
            } else if f.market.is_none() {
                "Regional markets are off."
            } else if city.staffed_count(services::Kind::Exchange) == 0 {
                "No staffed Grand Exchange."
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
pub(super) fn expenses(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    let f = &city.world.finance;
    let sites = &city.world.services.sites;
    let page = (g.budget_page - 30) as usize;
    card(c, 245., 350., 624., 244., "Civic expenses");
    c.button(
        [490., 355., 178., 28.],
        "All expenses",
        BudgetPage(6),
        false,
    );
    if page > 0 {
        c.button(
            [675., 355., 86., 28.],
            "Back",
            BudgetPage(g.budget_page - 1),
            false,
        );
    }
    if sites.len() > 6 * (page + 1) && g.budget_page < u8::MAX {
        c.button(
            [768., 355., 89., 28.],
            "Next",
            BudgetPage(g.budget_page + 1),
            false,
        );
    }
    for (x, t) in [
        (258., "Building / tile"),
        (505., "Staff"),
        (580., "Served / need"),
        (710., "Base pay"),
        (796., "Upkeep"),
    ] {
        line(c, x, 389., t, GOLD);
    }
    for (i, (id, s)) in sites.iter().skip(page * 6).take(6).enumerate() {
        let y = 410. + i as f32 * 22.;
        c.fitted(
            258.,
            y,
            240.,
            0,
            &format!("{} #{}", s.kind.label(), id),
            WHITE,
        );
        if s.progress < 6 {
            line(c, 505., y, "Under construction", SOFT);
            continue;
        }
        line(
            c,
            505.,
            y,
            &format!("{}/{}", s.staff, s.kind.required()),
            WHITE,
        );
        c.fitted(
            580.,
            y,
            119.,
            0,
            &format!("{} / {}", s.served, s.demand),
            WHITE,
        );
        line(c, 710., y, &grouped(12 * i64::from(s.staff)), WHITE);
        line(c, 796., y, &s.daily_upkeep().to_string(), WHITE);
    }
    if sites.is_empty() {
        line(
            c,
            258.,
            422.,
            "No civic institutions. All expenses includes roads, clinics and schools.",
            SOFT,
        );
    }
    c.fitted(
        258.,
        546.,
        598.,
        0,
        &format!(
            "Base rates before budgets and village pay. Settled public payroll {}.",
            grouped(f.breakdown.payroll)
        ),
        SOFT,
    );
    c.fitted(
        258.,
        568.,
        598.,
        0,
        &format!(
            "Clinics {} staffed / Schools {} staffed. Inspect a site for capacity.",
            city.total.staffed[3], city.total.staffed[4]
        ),
        SOFT,
    );
}
pub(super) fn advice(city: &City) -> (Vec<String>, &'static str, Button) {
    let f = &city.world.finance;
    let pending = city.total.households as i64 - f.households.len() as i64;
    let mut tips = city.treasury_advice();
    let tax_pressure = city.tax_strike()
        || f.tax >= 25
        || tips
            .first()
            .is_some_and(|s| s.starts_with("Strike pressure"));
    if f.arrears > 0 {
        tips.insert(0, "Available cash pays bills automatically.".into());
    }
    if tax_pressure {
        return (tips, "Review taxes", BudgetPage(1));
    }
    if f.arrears > 0 || city.finance_budget() != f.funding {
        return (tips, "Review relief", Tray(10));
    }
    if f.unlimited {
        return (
            vec!["Unlimited funds cover expenses.".into()],
            "Game rules",
            BudgetPage(5),
        );
    }
    if f.net < 0 && (f.cash <= -f.net * 7 || f.weekly_net() < 0 && f.daily_balances().count() >= 6)
    {
        tips.insert(
            1,
            format!("Payroll {} / Expenses {}", f.breakdown.payroll, f.spending),
        );
        return (tips, "Review staffing costs", BudgetPage(30));
    }
    if pending > 0 || f.daily_balances().count() < 2 {
        return (
            vec![
                format!("Homes since settlement  {pending:+}"),
                "Costs and income update at midnight.".into(),
                "License fees need 7 trading days.".into(),
                "Review settlements before tax hikes.".into(),
            ],
            "View development",
            BudgetPage(7),
        );
    }
    if f.hardship > 0 {
        return (tips, "View economy", Tray(22));
    }
    if f.net < 0 && f.weekly_net() > 0 && f.daily_balances().count() >= 6 {
        return (
            vec![
                format!("Last settlement   {:+}", f.net),
                format!("Last seven days   {:+}", f.weekly_net()),
                "Compare a full week before cuts.".into(),
                city.skyball_status(),
            ],
            "View history",
            BudgetPage(4),
        );
    }
    if f.net > 0 {
        return (
            vec![
                format!("Last surplus  {} crowns", grouped(f.net)),
                format!("7-day trend  {:+}", f.weekly_net()),
                city.skyball_status(),
            ],
            "Explore income",
            BudgetPage(10),
        );
    }
    if f.breakdown.firms[2] == 0 && city.total.staffed[2] > 0 {
        return (tips, "Review industrial taxes", BudgetPage(12));
    }
    (tips, "Explore income", BudgetPage(10))
}
pub(super) fn chart(c: &mut Board, g: &Meadow) {
    let f = &g.city.world.finance;
    let n = g.history_days;
    let m = g.trends.metric;
    let label = trends::LABELS[m];
    c.button(
        [245., 351., 208., 33.],
        &format!("{label}   >"),
        HistoryMetric,
        false,
    );
    for (i, v) in [7, 30, 90, 365].into_iter().enumerate() {
        c.button(
            [461. + 102. * i as f32, 351., 98., 33.],
            &format!("{v} days"),
            HistoryDays(v),
            n == v,
        );
    }
    let mut data = vec![];
    if g.trends
        .rows
        .back()
        .is_some_and(|s| s.day == f.booked_day())
    {
        data.extend(g.trends.rows.iter().rev().take(n).map(|s| s.values[m]));
    }
    let mut past: Vec<_> = f
        .daily_balances()
        .chain([f.net])
        .rev()
        .take(if f.booked_day() > 0 { n } else { 0 })
        .collect();
    if m < 3 {
        for (&net, inc) in past
            .iter()
            .zip(f.receipts.iter().copied().chain([f.revenue]).rev())
            .skip(data.len())
        {
            data.push([inc, inc - net, net][m]);
        }
    }
    let max = data.iter().copied().max().unwrap_or(0).max(0);
    let min = data.iter().copied().min().unwrap_or(0).min(0);
    let scale = 85. / (max - min).max(1) as f32;
    let base = 415. + max as f32 * scale;
    let w = 600. / data.len().max(1) as f32;
    c.rect([253., base, 600., 1.], SOFT);
    for (i, &val) in data.iter().enumerate() {
        let h = val as f32 * scale;
        c.rect(
            [
                853. - (i + 1) as f32 * w,
                base - h.max(0.),
                w * 0.88,
                h.abs().max(1.),
            ],
            if val < 0 {
                CORAL
            } else if m == 1 {
                GOLD
            } else {
                JADE
            },
        );
    }
    let count = data.len();
    if count == 0 {
        line(
            c,
            258.,
            440.,
            "No samples yet. Detailed charts start at the next live midnight.",
            SOFT,
        );
    } else {
        c.fitted(
            252.,
            389.,
            606.,
            0,
            &format!(
                "{count} recorded / Latest {} at right    Low {}    High {}",
                grouped(data[0]),
                grouped(*data.iter().min().unwrap()),
                grouped(*data.iter().max().unwrap())
            ),
            WHITE,
        );
    }
    if m == 2 && data.len() > past.len() {
        past.clone_from(&data);
    }
    let total = past.iter().sum::<i64>();
    let days = past.len();
    let confidence = if days < 7 || health(f, g.city.total.households) == "Developing" {
        "Low"
    } else if days >= 28
        && past
            .iter()
            .all(|v| v.signum() == f.net.signum() && (v - f.net).abs() <= f.net.abs() / 4)
    {
        "High"
    } else {
        "Moderate"
    };
    c.fitted(
        252.,
        510.,
        606.,
        0,
        &format!(
            "Operating result / {days} recent days   {total:+}    Average {:+}/day",
            total / days.max(1) as i64
        ),
        WHITE,
    );
    c.fitted(
        252.,
        534.,
        606.,
        0,
        &format!(
            "Trend only   7 days {:+}    30 days {:+}    Confidence {confidence}",
            f.weekly_net(),
            f.monthly_net()
        ),
        GOLD,
    );
    c.fitted(
        252.,
        558.,
        606.,
        0,
        &if confidence == "High" {
            format!(
                "Next day at recent average {:+}   /   Click metric for session charts",
                f.weekly_net() / 7
            )
        } else {
            "Next day uncertain. Click the metric to cycle session charts.".into()
        },
        SOFT,
    );
}
pub(super) fn treasury_hint(g: &Meadow) -> &'static str {
    if g.budget_page != 6 {
        return "Accounts settle at midnight. Select a policy to preview its effects.";
    }
    let (x, y) = g.cursor;
    let y = if x >= 557. && y >= 505. {
        if y < 529. {
            return "Total expenses exclude construction and the trends shown below.";
        }
        y - 24.
    } else {
        y
    };
    if (245.0..868.0).contains(&x) && (379.0..559.0).contains(&y) {
        let i = ((y - 379.) / 18.) as usize;
        let hints = if x < 557. {
            [
                "Tax collected from households. Strikes can suspend payments.",
                "Shop taxes depend on sales, wages and the applicable rate.",
                "Industry needs profitable orders. Review sales under Income opportunities.",
                "Farms pay agricultural taxes and are exempt from licenses.",
                "Shops and industry need seven trading days, profit and reserves.",
                "Eligible leased homes pay from available cash if accessible.",
                "Match tickets and sponsorships can vary sharply between days.",
                "One crown per outside visitor. Shop spending goes to businesses.",
                "Customs duties and staffed exchange commissions on regional sales.",
                "Income outside the listed categories, including rounding.",
            ]
        } else {
            [
                "Public employees only. Citywide wages also include private workers.",
                "Maintaining roads and public sites costs money every day.",
                "Daily running costs of civic institutions, adjusted for funding.",
                "Administrative expenses include the effects of town hall improvements.",
                "Emergency imports paid on dispatch are included once.",
                "Interest is an expense. Loan proceeds are not operating income.",
                "Expenses outside the listed categories, including rounding.",
                "Last settled income minus expenses, excluding construction.",
                "Seven times the average of up to seven recorded daily results.",
                "Thirty times the average of up to thirty recorded daily results.",
            ]
        };
        return hints[i];
    }
    "Hover over an income or expense row for details."
}
#[test]
fn late_bills_explain_repayment_without_hiding_advice() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    city.world.finance.arrears = 100;
    let (tips, _, action) = advice(&city);
    assert!(tips[0].contains("automatically"));
    assert!(matches!(action, Tray(10)));
    city.world.finance.tax = 25;
    let (tips, _, action) = advice(&city);
    assert!(tips[0].contains("automatically"));
    assert!(matches!(action, BudgetPage(1)));
}

#[test]
fn health_distinguishes_growth_and_crisis() {
    let mut f = finance::Finance::default();
    assert_eq!(health(&f, 100), "Developing");
    f.arrears = 1;
    assert_eq!(health(&f, 100), "Financial crisis");
}
