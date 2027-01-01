//! Management pages share a center column below the coach, with room for the tool belt.
use super::*;

type Board = Canvas<Button>;
const JADE: [f32; 3] = [0.39, 0.83, 0.64];
const CORAL: [f32; 3] = [1., 0.5, 0.32];
fn line(c: &mut Board, x: f32, y: f32, text: &str, ink: [f32; 3]) {
    c.text(x, y, 0, text, ink);
}
fn card(c: &mut Board, x: f32, y: f32, w: f32, h: f32, title: &str) {
    c.panel([x, y, w, h], PANEL);
    c.rect([x, y, 3., h], GOLD);
    c.fitted(x + 14., y + 10., w - 24., 1, title, GOLD);
}
fn header(c: &mut Board, g: &Meadow, title: &str, subtitle: &str) {
    if g.lesson.is_none() {
        c.text(249., 85., 3, title, WHITE);
        line(c, 250., 132., subtitle, SOFT);
        c.rect([248., 164., 620., 1.], GOLD);
    }
}
pub(super) fn draw(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    match g.tray {
        47 => places(c, g),
        6 => treasury(c, g),
        8 | 36 => goals(c, g),
        9 => {
            header(
                c,
                g,
                "Council chambers",
                "Choose policy on the left. Review citywide conditions on the right.",
            );
            for (i, (heading, body)) in [
                (
                    "Government",
                    "Hearings cover requests. Call election opens a vote for the chair.",
                ),
                (
                    "Households and work",
                    "Migration controls arrivals. Training helps workers change trades.",
                ),
                (
                    "Resident journals",
                    "Use Next resident to see family names, shifts and preferred trades.",
                ),
                (
                    "Neighborhood life",
                    "Find a gathering place, watch a match or follow the evening crowd.",
                ),
            ]
            .iter()
            .enumerate()
            {
                let y = 191. + i as f32 * 88.;
                card(c, 245., y, 627., 77., heading);
                line(c, 259., y + 42., body, WHITE);
            }
            c.button(
                [245., 545., 300., 36.],
                "Neighborhood life",
                VenuePage(0),
                false,
            );
            c.button([560., 545., 312., 36.], "Residents", Tray(12), false);
        }
        11 => {
            let (realm, trust, firms, fee, exports) = city.trade_preview();
            header(
                c,
                g,
                "Foreign affairs",
                "Trust affects offers and fees. Open means no treaty, offer or dispute.",
            );
            card(
                c,
                245.,
                190.,
                627.,
                106.,
                &format!("{realm}     /     Trust {trust} of 100"),
            );
            c.rect([260., 229., 594., 9.], BG);
            c.rect([260., 229., 5.94 * f32::from(trust), 9.], JADE);
            for t in [30., 50., 55.] {
                c.rect([260. + 5.94 * t, 225., 2., 17.], WHITE)
            }
            line(
                c,
                260.,
                255.,
                match trust {
                    0..30 => "Offers refused. Restore trust to 30.",
                    30..50 => "Offers cost 3 extra crowns per week below 50 trust.",
                    50..55 => "Standard fees. Mutual aid needs 55 trust.",
                    _ => "Trust meets the mutual aid requirement of 55.",
                },
                WHITE,
            );
            card(c, 245., 310., 627., 115., "Treaty terms");
            line(
                c,
                260.,
                351.,
                &format!("Selected terms     {fee} crowns per week     /     84 days"),
                WHITE,
            );
            line(
                c,
                260.,
                382.,
                "A rival deal can raise the offer. Check final terms before ratifying.",
                SOFT,
            );
            card(c, 245., 439., 627., 138., "Trade potential   /   weekly");
            line(
                c,
                260.,
                478.,
                &format!("{firms} eligible sellers    x    3 crowns     /     limit 36 crowns"),
                WHITE,
            );
            line(
                c,
                260.,
                508.,
                &format!(
                    "Potential income {} crowns. Only a trade treaty pays this.",
                    if exports { firms * 3 } else { 0 }
                ),
                GOLD,
            );
            line(
                c,
                260.,
                539.,
                if exports {
                    "Selling firms change daily. Fees still apply without sales."
                } else {
                    "Exports are closed. Check Treasury and trade restrictions."
                },
                SOFT,
            );
        }
        30 if !g.route_detail => neighbors(c, g),
        44 => venues(c, g),
        45 | 46 => residents(c, g),
        _ => {}
    }
}
fn places(c: &mut Board, g: &Meadow) {
    header(
        c,
        g,
        "Places & map",
        "Select a marker or address to fly there. Bookmarks last for this session.",
    );
    frame(c, [14., 64., 201., 385.]);
    c.text(26., 80., 1, "Find a place", GOLD);
    for (i, label) in [
        "All buildings",
        "Bookmarks",
        "Homes",
        "Workplaces",
        "Civic buildings",
        "Underground",
        "Canopy",
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [24., 110. + i as f32 * 41., 181., 35.],
            label,
            PlaceFilter(i as u8),
            g.place_filter == i as u8,
        );
    }
    if let Some(id) = g.selected {
        c.button(
            [24., 405., 181., 34.],
            if g.marks.contains(&id) {
                "Unbookmark"
            } else {
                "Bookmark here"
            },
            Bookmark,
            false,
        );
    }
    let city = &g.city;
    let mut ids: Vec<_> = city
        .world
        .lots
        .iter()
        .filter_map(|(&id, l)| {
            let show = match g.place_filter {
                1 => g.marks.contains(&id),
                2 => l.kind == Homes,
                3 => matches!(l.kind, Farms | Industry | Commerce),
                4 => matches!(l.kind, Clinic | School),
                5 => floor(id) == 1,
                6 => floor(id) == 2,
                _ => true,
            };
            (show && !matches!(l.kind, Road | Stone)).then_some(id)
        })
        .collect();
    ids.extend(
        g.marks
            .iter()
            .copied()
            .filter(|id| g.place_filter <= 1 && !city.world.lots.contains_key(id)),
    );
    ids.sort_by_cached_key(|&id| (!g.marks.contains(&id), city.street_address(id)));
    card(c, 245., 188., 623., 394., "Town map");
    let pos = |id: Id| {
        (
            266. + 2.7 * f32::from(id % SIDE),
            231. + 2.7 * f32::from(id % PLANE / SIDE),
        )
    };
    for (&id, l) in &city.world.lots {
        if matches!(l.kind, Road | Stone) {
            let (x, y) = pos(id);
            c.rect([x, y, 3., 3.], SOFT);
        }
    }
    for &id in &ids {
        let (x, y) = pos(id);
        let rect = [x - 2., y - 2., 6., 6.];
        c.rect(rect, if g.marks.contains(&id) { GOLD } else { JADE });
        c.buttons.push((rect, Locate(id)));
    }
    line(c, 630., 244., "Buildings", JADE);
    line(c, 630., 277., "Bookmarks", GOLD);
    line(c, 630., 310., "Roads", SOFT);
    line(c, 630., 383., "Inspect a place,", WHITE);
    line(c, 630., 409., "then reopen this map", WHITE);
    line(c, 630., 435., "to bookmark it.", WHITE);
    frame(c, [906., 64., 360., 526.]);
    let last = ids.len().saturating_sub(1) / 10;
    let page = g.places_page.min(last);
    c.text(
        921.,
        81.,
        1,
        &format!("{} places   /   {} of {}", ids.len(), page + 1, last + 1),
        GOLD,
    );
    for (i, &id) in ids.iter().skip(page * 10).take(10).enumerate() {
        let kind = city
            .world
            .lots
            .get(&id)
            .map_or("Pin".into(), |l| format!("{:?}", l.kind));
        c.button(
            [919., 121. + i as f32 * 40., 334., 35.],
            &format!("{kind}  {}", city.street_address(id)),
            Locate(id),
            g.marks.contains(&id),
        );
    }
    if page > 0 {
        c.button([920., 534., 151., 37.], "Previous", Places(page - 1), false);
    }
    if page < last {
        c.button([1080., 534., 170., 37.], "Next", Places(page + 1), false);
    }
}
fn next_share(n: u32) -> u32 {
    match n {
        100 => 50,
        50 => 150,
        _ => 100,
    }
}
#[path = "clarity.rs"]
mod clarity;
fn treasury(c: &mut Board, g: &Meadow) {
    use budgets::Action as D;
    use finance::Action::*;
    let city = &g.city;
    let f = &city.world.finance;
    let page = g.budget_page;
    header(
        c,
        g,
        "Royal Treasury",
        "Daily accounts settle at midnight. Select a change to review it first.",
    );
    if g.lesson.is_some() && g.training.number != 0 {
        actions(
            c,
            "Practice",
            &[
                ("Economy", Tray(22)),
                ("Bank & property", Tray(10)),
                ("Housing", Tray(41)),
                ("Leases", Tray(39)),
                ("Tax +5%", Money(TaxUp)),
                ("Funding -25%", Money(FundingDown)),
                ("Funding +25%", Money(FundingUp)),
                ("Borrow 500", Money(Borrow)),
                ("Issue bonds", Money(Bond)),
                ("Repay 500", Money(Repay)),
            ],
        );
    } else {
        frame(c, [13., 64., 202., 503.]);
        c.text(29., 80., 1, "Treasury", GOLD);
        for (i, (name, b)) in [
            ("Overview", BudgetPage(0)),
            ("Income opportunities", BudgetPage(10)),
            ("Taxes", BudgetPage(1)),
            ("Services", BudgetPage(2)),
            ("Loans & trade", BudgetPage(3)),
            ("History", BudgetPage(4)),
            ("Game rules", BudgetPage(5)),
            ("Development", BudgetPage(7)),
            ("Expenses", BudgetPage(30)),
            ("Economy", Tray(22)),
            ("Bank & property", Tray(10)),
            ("Housing", Tray(41)),
            ("Leases", Tray(39)),
        ]
        .into_iter()
        .enumerate()
        {
            c.button(
                [24., 104. + 35. * i as f32, 180., 34.],
                name,
                b,
                b == BudgetPage(page),
            );
        }
    }
    for (i, (label, value)) in [
        ("Treasury Balance", f.cash),
        ("Daily Profit / Loss", f.net),
        ("Outstanding Debt", f.debt),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 245. + 211. * i as f32;
        card(c, x, 188., 202., 72., label);
        crown(c, x + 14., 230.);
        c.text(
            x + 36.,
            222.,
            1,
            &grouped(value),
            if value < 0 {
                CORAL
            } else if i == 1 && value > 0 {
                JADE
            } else {
                WHITE
            },
        );
    }
    card(c, 245., 270., 624., 72., "Daily Financial Summary");
    clarity::summary(c, city);
    let sectors = f.sector_rates.unwrap_or([f.tax; 2]);
    let mut row = |n: usize, label: &str, rate: u32, down, up, step: u32| {
        let y = 357. + 44. * n as f32;
        line(c, 260., y + 7., label, WHITE);
        line(c, 532., y + 7., &format!("{rate}%"), GOLD);
        c.button(
            [637., y, 104., 35.],
            &format!("-{step}%"),
            PreviewBudget(down),
            false,
        );
        c.button(
            [750., y, 104., 35.],
            &format!("+{step}%"),
            PreviewBudget(up),
            false,
        );
    };
    match page {
        1 => {
            row(0, "Base tax", f.tax, TaxDown, TaxUp, 5);
            for (i, name) in ["Commerce", "Industry"].into_iter().enumerate() {
                let industry = i == 1;
                row(
                    i + 1,
                    name,
                    sectors[i],
                    Sector {
                        industry,
                        raise: false,
                    },
                    Sector {
                        industry,
                        raise: true,
                    },
                    5,
                );
            }
            line(
                c,
                259.,
                506.,
                "Sector rates follow base tax until you set them separately.",
                SOFT,
            );
            line(
                c,
                259.,
                539.,
                "Above 15% cottages earn less. At 25% new firms slow down.",
                SOFT,
            );
        }
        2 => {
            row(0, "Service funding", f.funding, FundingDown, FundingUp, 25);
            for (i, (name, a)) in [
                ("Roads", D::Roads),
                ("Care", D::Care),
                ("Schools", D::Schools),
                ("Safety", D::Safety),
            ]
            .into_iter()
            .enumerate()
            {
                let y = 401. + 44. * i as f32;
                let n = city.allocations()[i];
                line(c, 260., y + 7., name, WHITE);
                line(c, 532., y + 7., &format!("{n}%"), GOLD);
                c.button(
                    [637., y, 217., 35.],
                    &format!("Review {}%", next_share(n)),
                    PreviewBudget(Allocation(a)),
                    false,
                );
            }
        }
        3 => {
            for (i, (name, a)) in [
                ("Borrow 500", Borrow),
                ("Issue bonds", Bond),
                ("Repay 500", Repay),
                ("Relief 250", Relief),
                (
                    if f.exports {
                        "Stop exports"
                    } else {
                        "Allow exports"
                    },
                    Trade,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    [
                        252. + (i % 2) as f32 * 307.,
                        361. + (i / 2) as f32 * 53.,
                        294.,
                        44.,
                    ],
                    name,
                    PreviewBudget(a),
                    false,
                );
            }
            line(
                c,
                260.,
                537.,
                &format!(
                    "Loans {}     Bonds {}     Duties {}",
                    grouped(f.debt - f.bonds),
                    grouped(f.bonds),
                    grouped(f.customs)
                ),
                WHITE,
            );
        }
        5 => {
            card(c, 245., 356., 624., 214., "Game rules");
            c.button(
                [590., 455., 260., 40.],
                &format!("Difficulty   {}", city.difficulty_name()),
                Difficulty,
                false,
            );
            line(
                c,
                260.,
                513.,
                "Relaxed halves building upkeep and waives administration.",
                SOFT,
            );
            line(
                c,
                260.,
                539.,
                "Demanding adds two crowns per household each day.",
                SOFT,
            );
            line(
                c,
                260.,
                403.,
                "Using unlimited funds locks the Sound accounts goal.",
                WHITE,
            );
            c.button(
                [260., 455., 318., 40.],
                if f.unlimited {
                    "Return to funded play"
                } else {
                    "Enable unlimited funds"
                },
                PreviewBudget(Unlimited),
                false,
            );
        }
        6 => {
            let d = &f.breakdown;
            let [farms, commerce, industry] = d.firms;
            for (column, (title, rows)) in [
                (
                    "Daily Income",
                    [
                        ("Residential Taxes", d.homes),
                        ("Commercial Taxes", commerce),
                        ("Industrial Taxes", industry),
                        ("Agricultural Taxes", farms),
                        ("Business Licenses", d.licenses),
                        ("Rental Income", d.rent),
                        ("Sports & Events", d.events),
                        ("Tourism Revenue", d.tourism),
                        ("Trade Revenue", d.duties + d.exchange),
                        ("Miscellaneous", f.revenue - d.income()),
                    ],
                ),
                (
                    "Daily Expenses",
                    [
                        ("Government Payroll", d.payroll),
                        ("Infrastructure Maintenance", d.maintenance),
                        ("Civic Operating Costs", d.institutions),
                        ("Administrative Costs", d.administration),
                        ("Import Costs", d.imports),
                        ("Debt Interest", f.interest),
                        ("Miscellaneous", f.spending - d.costs() - f.interest),
                        ("Daily Profit / Loss", f.net),
                        ("7-day estimate", f.weekly_net()),
                        ("30-day estimate", f.monthly_net()),
                    ],
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 245. + 315. * column as f32;
                card(c, x, 350., 308., 244., title);
                for (index, (label, n)) in rows.into_iter().enumerate() {
                    let y = 381. + 18. * index as f32;
                    c.fitted(x + 12., y, 177., 0, label, SOFT);
                    c.fitted(
                        x + 296. - super::super::super::ui::width(0, &grouped(n)).min(104.),
                        y,
                        104.,
                        0,
                        &grouped(n),
                        if n < 0 {
                            CORAL
                        } else if column == 0 && n > 0 {
                            JADE
                        } else {
                            WHITE
                        },
                    );
                }
                let (caption, total, ink) = if column == 0 {
                    ("Total income", f.revenue, JADE)
                } else {
                    ("Total expenses", f.spending, GOLD)
                };
                line(c, x + 12., 566., caption, ink);
                let amount = grouped(total);
                c.fitted(
                    x + 296. - super::super::super::ui::width(0, &amount).min(104.),
                    566.,
                    104.,
                    0,
                    &amount,
                    ink,
                );
            }
        }
        30..=255 => clarity::expenses(c, g),
        10..=18 => clarity::income(c, g),
        7 => clarity::development(c, city),
        4 => history(c, g),
        _ => {
            row(0, "Base tax", f.tax, TaxDown, TaxUp, 5);
            row(1, "Service funding", f.funding, FundingDown, FundingUp, 25);
            line(
                c,
                260.,
                466.,
                &format!(
                    "Construction to date    {} crowns    /    separate from daily expenses",
                    grouped(f.construction)
                ),
                SOFT,
            );
            line(
                c,
                260.,
                502.,
                &if f.booked_day() <= 1 {
                    "First report. Check the trend after midnight.".into()
                } else {
                    format!("30-day estimate    {} crowns", grouped(f.monthly_net()))
                },
                WHITE,
            );
            c.button(
                [260., 535., 262., 38.],
                "Daily breakdown",
                BudgetPage(6),
                false,
            );
            c.button(
                [535., 535., 296., 38.],
                "Compare income & expenses",
                BudgetPage(4),
                false,
            );
        }
    }
    let rate = city.finance_budget();
    frame(c, [906., 64., 360., 526.]);
    c.text(923., 82., 2, "Policy and accounts", GOLD);
    for (i, row) in [
        format!("Tax {}%   /   Service budget {rate}%", f.tax),
        "Tax collects from homes and firms.".into(),
        "Above 15%, cottage income falls.".into(),
        "At 25%, new firms grow slower.".into(),
        format!("Selected {}%   /   Active {rate}%", f.funding),
        format!(
            "Homes now {}   Change {:+}",
            city.total.households,
            city.total.households as i64 - f.households.len() as i64
        ),
        format!(
            "Settled D{}   Homes {}   Businesses {}",
            f.booked_day(),
            f.households.len(),
            f.firms.len()
        ),
        format!("Loans {}    Bonds {}", f.debt - f.bonds, f.bonds),
        format!(
            "Citywide wages {}   /   Duties {}",
            f.wages, f.breakdown.duties
        ),
    ]
    .iter()
    .enumerate()
    {
        c.fitted(
            922.,
            119. + i as f32 * 25.,
            328.,
            0,
            row,
            if i == 0 { GOLD } else { WHITE },
        );
    }
    if let Some(a) = g.pending_budget {
        let (label, impact) = match a {
            TaxDown | TaxUp => {
                let next = if a == TaxUp {
                    (f.tax + 5).min(30)
                } else {
                    f.tax.saturating_sub(5)
                };
                (
                    format!("Tax  {}%  to  {next}%", f.tax),
                    format!(
                        "Cottage base   {} crowns per home",
                        7 - next.saturating_sub(15) / 5
                    ),
                )
            }
            FundingUp | FundingDown => {
                let next = if a == FundingUp {
                    (f.funding + 25).min(125)
                } else {
                    f.funding.saturating_sub(25).max(50)
                };
                (
                    format!("Funding  {}%  to  {next}%", f.funding),
                    if rate != f.funding || f.arrears > 0 {
                        "Crisis cap stays at 50%"
                    } else if next > f.funding {
                        "More service capacity and cost"
                    } else if next < f.funding {
                        "Less service capacity and cost"
                    } else {
                        "Funding limit reached"
                    }
                    .into(),
                )
            }
            Sector { industry, raise } => {
                let v = sectors[usize::from(industry)];
                let next = if raise {
                    (v + 5).min(30)
                } else {
                    v.saturating_sub(5)
                };
                (
                    format!(
                        "{}   {v}% to {next}%",
                        if industry { "Industry" } else { "Commerce" }
                    ),
                    "Overrides base tax for firms".into(),
                )
            }
            Allocation(dept) => {
                let v = city.allocations()[dept as usize];
                (
                    format!("{dept:?}   {v}% to {}%", next_share(v)),
                    "Changes department funding".into(),
                )
            }
            Borrow | Bond | Repay => {
                let n = match a {
                    Borrow => 500,
                    Bond => 2000.min(6000 - f.debt),
                    _ => -500.min(f.debt),
                };
                (
                    format!("Debt  {} to {}", grouped(f.debt), grouped(f.debt + n)),
                    "Subject to cash and debt limits".into(),
                )
            }
            Relief => (
                "Spend 250 crowns".into(),
                "Send relief to households".into(),
            ),
            Trade => (
                "Change trade policy".into(),
                if f.exports {
                    "Stop exports"
                } else {
                    "Allow exports"
                }
                .into(),
            ),
            _ => (
                "Change budget mode".into(),
                "Unlimited locks Sound accounts".into(),
            ),
        };
        card(c, 918., 356., 336., 150., "Pending change");
        line(c, 931., 402., &label, WHITE);
        line(c, 931., 441., &impact, SOFT);
        let estimate = match a {
            TaxDown | TaxUp if f.tax > 0 && f.councils.is_empty() && !city.tax_strike() => {
                let current = f.breakdown.homes
                    + f.breakdown.firms[0]
                    + if f.sector_rates.is_none() {
                        f.breakdown.firms[1] + f.breakdown.firms[2]
                    } else {
                        0
                    };
                let delta = if a == TaxUp {
                    30u32.saturating_sub(f.tax).min(5) as i64
                } else {
                    -5
                };
                format!(
                    "At current base ~{:+} tax/day",
                    current * delta / i64::from(f.tax)
                )
            }
            FundingDown | FundingUp if f.arrears == 0 && rate == f.funding => {
                let delta = if a == FundingUp {
                    (125 - rate).min(25) as i64
                } else {
                    -i64::from((rate - 50).min(25))
                };
                format!(
                    "Same staff ~{:+} expenses/day",
                    (f.breakdown.payroll + f.breakdown.maintenance + f.breakdown.institutions)
                        * delta
                        / i64::from(rate)
                )
            }
            _ => "Arrears can limit funding to 50%.".into(),
        };
        c.fitted(931., 472., 306., 0, &estimate, SOFT);
        c.button([920., 521., 153., 39.], "Cancel", CancelBudget, false);
        if g.lesson.is_none() {
            c.button([1084., 521., 168., 39.], "Apply", Money(a), true);
        } else {
            line(c, 1085., 530., "Preview only", GOLD);
        }
    } else {
        card(c, 918., 356., 336., 208., "Treasurer's advice");
        let (tips, label, action) = clarity::advice(city);
        if g.lesson.is_none() {
            c.button([930., 516., 312., 37.], label, action, false);
        }
        for (i, t) in tips.iter().take(4).enumerate() {
            c.fitted(
                932.,
                396. + i as f32 * 25.,
                306.,
                0,
                t,
                if i == 0 { GOLD } else { WHITE },
            );
        }
    }
}

fn history(c: &mut Board, g: &Meadow) {
    let f = &g.city.world.finance;
    let n = g.history_days;
    card(c, 245., 355., 624., 220., "Daily income and expenses");
    for (i, v) in [7, 30].into_iter().enumerate() {
        c.button(
            [638. + 108. * i as f32, 363., 99., 30.],
            &format!("{v} days"),
            HistoryDays(v),
            v == n,
        );
    }
    let rows: Vec<_> = f
        .receipts
        .iter()
        .copied()
        .chain([f.revenue])
        .rev()
        .zip(f.daily_balances().chain([f.net]).rev())
        .take(n)
        .map(|(inc, net)| (inc, inc - net))
        .collect();
    let scale = 99.
        / rows
            .iter()
            .map(|&(a, b)| a.max(b))
            .max()
            .unwrap_or(1)
            .max(1) as f32;
    let w = 590. / n as f32;
    c.rect([260., 517., 590., 1.], SOFT);
    for (i, &(a, b)) in rows.iter().enumerate() {
        for (off, val, ink) in [(0., a, JADE), (0.42, b, CORAL)] {
            let h = val as f32 * scale;
            c.rect(
                [
                    850. - w * (i as f32 + 1. - off),
                    517. - h,
                    w * 0.39,
                    h.max(1.),
                ],
                ink,
            );
        }
    }
    line(c, 260., 536., "Income", JADE);
    line(c, 351., 536., "Expenses", CORAL);
    line(
        c,
        456.,
        536.,
        &format!("{} days recorded    /    latest at right", rows.len()),
        WHITE,
    );
}
fn goals(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    let a = &city.world.ambitions;
    let o = &city.world.objectives;
    header(
        c,
        g,
        "City goals",
        &if a.review_day() <= 1 {
            format!(
                "Day {}   /   First wellbeing review at midnight",
                city.day()
            )
        } else {
            city.scorecard()
        },
    );
    if g.tray == 36 {
        let mut cards = o.cards();
        if !o.progress(5).0
            && city.total.households >= 5
            && !city.world.finance.unlimited
            && cards[5].2.starts_with("Unlock")
        {
            cards[5].2 = "Review at next midnight".into();
        }
        for (i, (title, task, state)) in cards.iter().enumerate() {
            let x = 245. + (i % 2) as f32 * 317.;
            let y = 190. + (i / 2) as f32 * 108.;
            let rect = [x, y, 308., 98.];
            card(c, x, y, 308., 98., title);
            c.buttons.push((rect, InspectGoal(i)));
            let (open, n, total, earned) = o.progress(i);
            if i == g.goal_index {
                c.rect([x, y, 308., 3.], GOLD);
            }
            line(c, x + 13., y + 37., task, WHITE);
            line(
                c,
                x + 13.,
                y + 61.,
                state,
                if earned || open { JADE } else { SOFT },
            );
            c.rect([x + 13., y + 87., 282., 4.], BG);
            c.rect(
                [
                    x + 13.,
                    y + 87.,
                    282. * if earned { 1. } else { n as f32 / total as f32 },
                    4.,
                ],
                JADE,
            );
        }
        line(
            c,
            245.,
            521.,
            "Select a goal to see its requirements. Progress updates at midnight.",
            WHITE,
        );
        line(
            c,
            245.,
            554.,
            &format!(
                "{} of 6 earned     /     {} fame     /     10 fame per goal",
                o.fame() / 10,
                o.fame()
            ),
            GOLD,
        );
        let i = g.goal_index;
        let (title, task, state) = &cards[i];
        let (_, n, total, _) = o.progress(i);
        frame(c, [906., 64., 360., 526.]);
        c.text(924., 85., 2, title, GOLD);
        line(c, 924., 132., task, WHITE);
        line(c, 924., 165., state, JADE);
        card(c, 919., 205., 333., 232., "At midnight");
        line(
            c,
            932.,
            247.,
            &format!("{n} / {total} consecutive days"),
            GOLD,
        );
        let guidance = [
            [
                "Grow enough food for winter.",
                "Avoid imports and missed meals.",
            ],
            ["Welcome different peoples.", "Share seats at a library."],
            ["Recover from an emergency.", "Keep every crisis resolved."],
            ["Avoid rebellion.", "Keep base tax at 15% or less."],
            [
                "Keep both partners connected.",
                "Keep the trade route open.",
            ],
            [
                "Earn more than daily expenses.",
                "Clear debt and unpaid expenses.",
            ],
        ][i];
        for (j, v) in guidance.iter().enumerate() {
            line(c, 932., 281. + j as f32 * 27., v, WHITE);
        }
        if i == 5 {
            let f = &city.world.finance;
            line(
                c,
                932.,
                344.,
                &format!("Net {:+}   Debt {}   Unpaid {}", f.net, f.debt, f.arrears),
                GOLD,
            );
        }
        line(c, 932., 389., "A missed day resets progress.", SOFT);
        c.button(
            [920., 454., 332., 39.],
            if g.pinned == Some(i) {
                "Unpin goal"
            } else {
                "Pin goal to map"
            },
            PinGoal,
            false,
        );
        let (label, tray) = [
            ("Seasons", 33),
            ("Peoples", 27),
            ("Emergencies", 34),
            ("Politics", 35),
            ("Neighbors", 30),
            ("View Treasury", 6),
        ][i];
        c.button([920., 507., 332., 39.], label, Tray(tray), false);
    } else {
        card(c, 245., 190., 628., 98., "Wellbeing and reputation");
        line(
            c,
            260.,
            231.,
            &if a.review_day() <= 1 {
                "Prosperity and happiness update after the first day.".into()
            } else {
                city.scorecard()
            },
            WHITE,
        );
        line(
            c,
            260.,
            258.,
            "Prosperity tracks living conditions. Happiness reflects household joy.",
            SOFT,
        );
        card(
            c,
            245.,
            302.,
            628.,
            116.,
            "Petitions    /    Council requests",
        );
        line(
            c,
            260.,
            344.,
            &a.prompt()
                .unwrap_or_else(|| "No requests need a decision.".into()),
            WHITE,
        );
        line(
            c,
            260.,
            376.,
            "Review the request before accepting. Maintain its condition for 3 days.",
            SOFT,
        );
        card(
            c,
            245.,
            431.,
            628.,
            146.,
            "Living goals    /    Automatic achievements",
        );
        line(
            c,
            260.,
            472.,
            &format!(
                "{} of 6 earned    /    {} fame from goals",
                o.fame() / 10,
                o.fame()
            ),
            WHITE,
        );
        line(
            c,
            260.,
            503.,
            "Five households unlock Sound accounts at the next daily review.",
            SOFT,
        );
        line(
            c,
            260.,
            535.,
            "Keep a surplus for 30 days with no debt or arrears. Unlimited locks it.",
            GOLD,
        );
    }
}
fn residents(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    let family = g.tray == 46;
    let rows = people::rows(g);
    let heading = if family {
        city.journal_id(g.selected, g.resident_index).map_or_else(
            || "Family tree".into(),
            |id| format!("Family of {}", city.resident_name(id)),
        )
    } else {
        format!("Find a resident    /    {}_", g.search_name)
    };
    let page = g.directory_page.min(rows.len().saturating_sub(1) / 8);
    c.fitted(48., 79., 745., 2, &heading, GOLD);
    people::filters(c, g, family);
    c.button([1020., 74., 202., 36.], "Back to journals", Tray(12), false);
    for (i, &(role, id)) in rows.iter().skip(page * 8).take(8).enumerate() {
        let y = 176. + 43. * i as f32;
        let starred = city.world.journals.favorites.contains(&id);
        c.button(
            [48., y, 90., 36.],
            if starred { "Saved" } else { "Favorite" },
            People(people::Action::Star(id)),
            starred,
        );
        c.button(
            [148., y, 244., 36.],
            &city.resident_name(id),
            Journal(id),
            false,
        );
        let r = &city.world.economy.residents[&id];
        c.fitted(
            407.,
            y + 9.,
            200.,
            0,
            &format!(
                "{}  {}",
                if family {
                    role
                } else {
                    city.resident_stage(id)
                },
                r.heritage()
            ),
            SOFT,
        );
        c.fitted(613., y, 200., 0, &city.workplace_label(id), GOLD);
        c.fitted(613., y + 18., 200., 0, &city.street_address(r.home), SOFT);
        c.fitted(820., y + 9., 165., 0, city.activity(id), WHITE);
        c.button(
            [990., y, 104., 36.],
            "Family",
            People(people::Action::Kin(id)),
            false,
        );
        c.button(
            [1104., y, 118., 36.],
            "Observe",
            People(people::Action::Watch(id)),
            false,
        );
    }
    if rows.is_empty() {
        line(
            c,
            50.,
            186.,
            if family {
                "No living relatives recorded yet."
            } else {
                "No matching residents."
            },
            WHITE,
        );
    }
    if !rows.is_empty() {
        c.button(
            [854., 539., 156., 34.],
            &format!("Shot   {} sec", g.tour.seconds()),
            Tour(cinema::Action::Duration),
            false,
        );
        c.button(
            [1020., 539., 180., 34.],
            "Start tour",
            Tour(cinema::Action::Start),
            true,
        );
    }
    let go = |n| if family { Family(n) } else { Directory(n) };
    if page > 0 {
        c.button([160., 539., 150., 34.], "Previous", go(page - 1), false);
    }
    if rows.len() > (page + 1) * 8 {
        c.button([325., 539., 150., 34.], "Next page", go(page + 1), false);
    }
    line(
        c,
        520.,
        549.,
        &format!(
            "{} results    /    Page {} of {}",
            rows.len(),
            page + 1,
            rows.len().div_ceil(8).max(1)
        ),
        SOFT,
    );
}
fn venues(c: &mut Board, g: &Meadow) {
    let city = &g.city;
    let ids = city.venue_ids();
    let n = g.venue_page.min(ids.len().saturating_sub(1) / 9);
    frame(c, [19., 65., 293., 523.]);
    c.text(35., 84., 2, "Neighborhood life", GOLD);
    use observer_sim::meadow::sports::Sport;
    line(c, 34., 124., "Weekly sports   /   Build in Civic", SOFT);
    for (i, sport) in Sport::ALL.into_iter().enumerate() {
        let y = 153. + i as f32 * 70.;
        let (day, start, end) = sport.schedule();
        if let Some(id) = city.next_sport(sport, g.selected) {
            let live = city.fixture_live(id);
            let caption = if sport == Sport::Skyball {
                "Find arena".to_owned()
            } else {
                format!("Find {}", sport.name())
            };
            c.button([35., y, 260., 34.], &caption, GoVenue(id), live);
            line(
                c,
                36.,
                y + 40.,
                &city.sport_status(id),
                if live { JADE } else { WHITE },
            );
        } else {
            line(c, 36., y + 8., sport.kind().label(), GOLD);
            line(
                c,
                36.,
                y + 40.,
                &format!("Day {day}    {:02}:00 to {:02}:00", start / 60, end / 60),
                SOFT,
            );
        }
    }
    c.button([35., 521., 260., 36.], "Back to Council", Tray(9), false);
    c.text(
        348.,
        85.,
        2,
        &format!(
            "{} {}    /    Page {} of {}",
            ids.len(),
            if ids.len() == 1 { "venue" } else { "venues" },
            n + 1,
            ids.len().div_ceil(9).max(1)
        ),
        GOLD,
    );
    if ids.is_empty() {
        line(
            c,
            349.,
            167.,
            "Zone commerce near homes and farms. Allow time for businesses to open.",
            WHITE,
        );
    }
    for (i, &id) in ids.iter().skip(n * 9).take(9).enumerate() {
        let y = 127. + i as f32 * 44.;
        c.button(
            [342., y, 325., 37.],
            &city.venue_name(id),
            GoVenue(id),
            false,
        );
        c.fitted(685., y + 10., 224., 0, city.venue_kind(id), GOLD);
        line(
            c,
            930.,
            y + 10.,
            &format!("{} visitors", city.venue_attendance(id)),
            WHITE,
        );
        line(
            c,
            1089.,
            y + 10.,
            &format!("Tile {}, {}", id % SIDE + 1, id % PLANE / SIDE + 1),
            SOFT,
        );
    }
    if n > 0 {
        c.button([343., 534., 164., 36.], "Previous", VenuePage(n - 1), false);
    }
    if (n + 1) * 9 < ids.len() {
        c.button(
            [525., 534., 164., 36.],
            "Next page",
            VenuePage(n + 1),
            false,
        );
    }
}
fn neighbors(c: &mut Board, g: &Meadow) {
    header(
        c,
        g,
        "Nearby towns",
        "Choose Visit on the left. Goodwill belongs to a town, trust to a foreign realm.",
    );
    let city = &g.city;
    for (i, r) in city.reaches().iter().enumerate() {
        let x = 245. + i as f32 * 318.;
        card(
            c,
            x,
            190.,
            309.,
            278.,
            if i == 0 {
                "Haven    /    River Lark"
            } else {
                "Copperdeep    /    North Road"
            },
        );
        landscape(c, x + 10., 230., i == 0, g.pulse);
        line(
            c,
            x + 15.,
            369.,
            &format!("{} residents    /    {} wards", r.population, r.towns),
            WHITE,
        );
        line(
            c,
            x + 15.,
            398.,
            if r.isolated {
                "Isolated   /   restore access"
            } else {
                "Open for visits"
            },
            JADE,
        );
        line(
            c,
            x + 15.,
            427.,
            if i == 0 {
                "Visit the riverside settlement."
            } else {
                "Follow the overland trade route."
            },
            SOFT,
        );
    }
    line(
        c,
        245.,
        479.,
        "Aid requires 65 goodwill, a working connection and enough reserves.",
        WHITE,
    );
    c.button(
        [245., 503., 295., 35.],
        "Routes and reservoir",
        RouteDetail,
        false,
    );
    line(
        c,
        557.,
        513.,
        "Track deliveries and manage river flow.",
        GOLD,
    );
}
fn landscape(c: &mut Board, x: f32, y: f32, water: bool, pulse: f32) {
    let rect = |c: &mut Board, a, b, w, h, color| c.rect([x + a, y + b, w, h], color);
    let peak = |c: &mut Board, a, b, w, h, color| {
        c.triangle(
            [
                [x + a, y + b],
                [x + a + w * 0.5, y + b - h],
                [x + a + w, y + b],
            ],
            color,
        )
    };
    rect(c, 0., 0., 289., 128., [0.17, 0.35, 0.44]);
    for i in 0..12 {
        let dy = i as f32 - 6.;
        let w = (36. - dy * dy).sqrt() * 2.;
        rect(c, 234. - w, 16. + 2. * i as f32, w * 2., 2., GOLD);
    }
    for i in 0..5 {
        let a = i as f32 * 51.;
        let h = 54. + ((i * 13) % 23) as f32;
        peak(c, a, 83., 85., h, [0.11, 0.21, 0.25]);
        peak(c, a + 32., 83. - h * 0.76, 21., h * 0.24, SOFT);
    }
    rect(c, 0., 76., 289., 52., [0.09, 0.22, 0.15]);
    for i in 0..20 {
        let a = i as f32 * 14.;
        let b = 87. + (i % 3) as f32 * 3.;
        peak(c, a, b, 19., 25. + (i % 5) as f32 * 4., [0.03, 0.14, 0.1]);
    }
    for (i, a) in [26., 53., 84., 121., 167., 191., 239.].iter().enumerate() {
        let h = 19. + (i % 4) as f32 * 7.;
        rect(c, *a, 96. - h, 22., h, [0.72, 0.55, 0.34]);
        peak(
            c,
            *a - 4.,
            97. - h,
            30.,
            20.,
            if water {
                [0.025, 0.31, 0.32]
            } else {
                [0.58, 0.15, 0.05]
            },
        );
        rect(c, *a + 7., 85., 7., 11., BG);
        rect(c, *a + 3., 80. - (h - 19.), 4., 5., GOLD);
    }
    rect(
        c,
        0.,
        99.,
        289.,
        29.,
        if water {
            [0.035, 0.22, 0.31]
        } else {
            [0.36, 0.23, 0.11]
        },
    );
    let a = 141. + 111. * (pulse * std::f32::consts::TAU).cos();
    if water {
        for i in 0..12 {
            rect(
                c,
                5. + 23. * i as f32,
                102. + ((i * 7) % 24) as f32,
                15.,
                1.,
                [0.18, 0.49, 0.56],
            );
        }
        rect(c, a, 111., 25., 6., BG);
        rect(c, a + 10., 90., 2., 22., GOLD);
        peak(c, a + 3., 109., 19., 17., WHITE);
    } else {
        rect(c, a, 99., 22., 13., GOLD);
        peak(c, a - 2., 100., 26., 9., CORAL);
        for dx in [1., 15.] {
            rect(c, a + dx, 111., 6., 6., BG);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn start() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        Meadow::new(&t)
    }
    fn click(g: &mut Meadow, b: Button) {
        panel::draw(g);
        let ([x, y, w, h], _) = g
            .buttons
            .iter()
            .find(|(_, v)| *v == b)
            .copied()
            .expect("button missing");
        g.cursor = (x + w / 2., y + h / 2.);
        assert!(g.button() == Some(b), "obstructed control at {x},{y}");
        g.act(b);
    }
    #[test]
    fn treasury_navigation_preserves_simulation() {
        let mut g = start();
        g.act(Tray(6));
        let before = g.city.world.clone();
        click(&mut g, BudgetPage(10));
        for page in 10..=18 {
            click(&mut g, BudgetPage(page));
            panel::draw(&mut g);
        }
        click(&mut g, BudgetPage(30));
        panel::draw(&mut g);
        click(&mut g, BudgetPage(7));
        panel::draw(&mut g);
        assert!(g.city.world == before);
    }
    #[test]
    fn policy_preview_is_reversible_and_petitions_need_a_request() {
        let mut g = start();
        g.act(Tray(6));
        let original = g.city.world.finance.tax;
        click(&mut g, PreviewBudget(finance::Action::TaxUp));
        assert_eq!(g.city.world.finance.tax, original);
        click(&mut g, CancelBudget);
        assert_eq!(g.city.world.finance.tax, original);
        click(&mut g, PreviewBudget(finance::Action::TaxUp));
        click(&mut g, Money(finance::Action::TaxUp));
        assert_eq!(g.city.world.finance.tax, original + 5);
        click(&mut g, Tray(8));
        panel::draw(&mut g);
        assert!(!g.buttons.iter().any(|(_, b)| matches!(b, Goal(_))));
        click(&mut g, Tray(36));
        click(&mut g, Tray(9));
        click(&mut g, Tray(11));
        click(&mut g, Tray(30));
        click(&mut g, RouteDetail);
        click(&mut g, RouteDetail);
        assert!(!g.route_detail);
    }
    #[test]
    fn family_directory_opens_the_named_resident() {
        let mut g = start();
        g.capture("vale_venues");
        g.act(Tray(12));
        click(&mut g, Directory(0));
        g.search_name = "ashford".into();
        let pid = g
            .city
            .world
            .economy
            .residents
            .keys()
            .copied()
            .find(|id| g.city.resident_name(*id) == "Rowan Ashford")
            .unwrap();
        click(&mut g, Journal(pid));
        assert_eq!(g.city.journal_id(g.selected, g.resident_index), Some(pid));
        click(&mut g, Family(0));
        click(&mut g, Tray(12));
        assert_eq!(g.tray, 12);
    }
    #[test]
    fn every_live_sports_capture_has_a_crowd_and_reachable_calendar() {
        for name in [
            "vale_skyball",
            "vale_drake",
            "vale_moonbow",
            "vale_craft",
            "vale_rune",
        ] {
            let mut g = start();
            g.capture(name);
            let id = g.selected.expect(name);
            assert!(g.city.sport_open(id), "{name}");
            assert!(g.city.venue_attendance(id) > 0, "{name}");
            assert_eq!(g.city.last_sport_day(id), Some(g.city.day()), "{name}");
            g.act(VenuePage(0));
            click(&mut g, GoVenue(id));
            assert_eq!(g.venue_focus, Some(id));
        }
    }
    #[test]
    fn neighborhood_directory_can_reach_first_cup() {
        let mut g = start();
        g.capture("vale_venues");
        assert!(g.city.next_arena(None).is_none());
        let id = g.city.venue_ids()[0];
        click(&mut g, GoVenue(id));
        assert_eq!(g.selected, Some(id));
        assert_eq!(g.tray, 0);
        assert!(!g.city.venue_lines(id).is_empty());
    }
}
