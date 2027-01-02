//! Compact planning controls. Keep the map clear between the header and tool belt.
use super::super::ui::{Canvas, BG, GOLD, PANEL, SOFT, WHITE};
use super::*;
use Button::*;
mod circuit;
mod decisions;
mod desks;
mod residents;
pub(super) fn standard(g: &Meadow) -> bool {
    g.studio.page == 0 && g.history.page == 0 && g.breach.tab.is_none() && g.lantern.tab.is_none()
}
pub(super) fn frame(c: &mut Canvas<Button>, [x, y, w, h]: [f32; 4]) {
    c.buttons.push(([x, y, w, h], Ignore));
    c.rect([x - 2., y - 2., w + 4., h + 4.], [0.055, 0.037, 0.022]);
    c.rect([x - 1., y - 1., w + 2., h + 2.], [0.49, 0.29, 0.085]);
    c.panel([x, y, w, h], BG);
    c.rect([x + 8., y + 1., w - 16., 1.], [0.22, 0.137, 0.049]);
    c.rect([x + 8., y + h - 2., w - 16., 1.], [0.14, 0.071, 0.023]);
    for a in [x + 3., x + w - 6.] {
        for b in [y + 3., y + h - 6.] {
            c.rect([a - 2., b + 1., 7., 1.], GOLD);
            c.rect([a + 1., b - 2., 1., 7.], GOLD);
            c.rect([a, b, 3., 3.], [0.37, 0.16, 0.026]);
            c.rect([a, b, 2., 2.], GOLD)
        }
    }
}
fn grouped(n: i64) -> String {
    let raw = n.unsigned_abs().to_string();
    let mut out = if n < 0 {
        "-".to_string()
    } else {
        String::new()
    };
    for (i, b) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b);
    }
    out
}
fn crown(c: &mut Canvas<Button>, x: f32, y: f32) {
    c.rect([x + 1., y + 6., 12., 3.], GOLD);
    for i in 0..3 {
        let u = x + i as f32 * 5.;
        c.triangle(
            [
                [u, y + if i == 1 { 0. } else { 2. }],
                [x + 1., y + 6.],
                [x + 13., y + 6.],
            ],
            GOLD,
        );
    }
    c.rect([x + 6., y + 5., 2., 2.], BG);
}
fn sample(c: &mut Canvas<Button>, x: f32, y: f32, stone: bool) {
    let (w, h) = (47., 29.);
    c.rect([x - 1., y - 1., w + 2., h + 2.], [0.36, 0.21, 0.075]);
    c.rect([x, y, w, h], [0.063, 0.038, 0.021]);
    for j in 0..6 {
        for i in 0..10 {
            let k = (j * 23 + i * 17) % 11;
            let mut base = if stone {
                [0.44, 0.384, 0.326]
            } else {
                [0.53, 0.303, 0.105]
            };
            if i == 0 || i == 9 {
                base = [0.17, 0.239, 0.046]
            }
            let dx = i as f32 * 4.6 + 0.4;
            let dy = j as f32 * 4.65 + 0.65;
            let color = base.map(|v| v * (0.59 + 0.059 * k as f32));
            c.rect(
                [
                    x + dx,
                    y + dy,
                    if stone { 4.1 } else { 4.65 },
                    if stone { 4.1 } else { 4.7 },
                ],
                color,
            );
            if stone {
                c.rect([x + dx, y + dy, 4.1, 0.72], color.map(|v| v * 1.58));
            }
        }
    }
    if !stone {
        for dx in [14., 31.] {
            c.rect([x + dx, y, 2.25, h], [0.276, 0.129, 0.044]);
        }
    }
}
pub(super) fn top(c: &mut Canvas<Button>, g: &Meadow) {
    frame(c, [3., 3., 1274., 41.]);
    let w = &g.city;
    let d = &w.total;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        let (s, r) = a.sin_cos();
        let p = [19. + r * 10., 23. + s * 10.];
        c.triangle(
            [
                p,
                [19. - s * 3., 23. + r * 3.],
                [19. + s * 3., 23. - r * 3.],
            ],
            GOLD,
        );
    }
    if w.region_size().is_some() && g.realm.is_none() && !g.guided() {
        c.button(
            [31., 6., 147., 34.],
            &format!("Map   {}", w.district_number() + 1),
            Button::RegionMap(region_map::Op::Open),
            false,
        );
    } else {
        c.text(34., 7., 3, "Alder Vale", WHITE);
    }
    c.text(
        188.,
        15.,
        0,
        &format!(
            "Day {}   {:02}:{:02}",
            w.day(),
            w.minute() / 60,
            w.minute() % 60
        ),
        GOLD,
    );
    c.fitted(
        323.,
        15.,
        198.,
        0,
        &format!(
            "{} {}   {} {}",
            d.people as usize + w.world.camp.as_ref().map_or(0, |c| c.people.len()),
            if d.people as usize + w.world.camp.as_ref().map_or(0, |c| c.people.len()) == 1 {
                "resident"
            } else {
                "residents"
            },
            d.households,
            if d.households == 1 { "home" } else { "homes" }
        ),
        WHITE,
    );
    let f = &w.world.finance;
    let coins = if f.unlimited {
        "Unlimited".to_string()
    } else {
        format!("{}  {:+}", grouped(f.cash), f.net)
    };
    c.button([526., 9., 152., 29.], &coins, Tray(6), f.arrears > 0);
    crown(c, 530., 18.);
    if g.tray == 0 && !g.guided() && standard(g) && g.floor_site().is_none() {
        if let Some(i) = g.pinned {
            let (name, _, state) = g.city.world.objectives.cards()[i].clone();
            c.button(
                [445., 57., 390., 31.],
                &format!("{name}   /   {state}"),
                Tray(36),
                false,
            );
        }
    }
    for (i, (text, b)) in [
        (if g.paused { "Resume" } else { "Pause" }, Play),
        (&g.rate_label(), Speed),
        ("Undo", Undo),
        ("Redo", Redo),
        ("Save", Save),
        ("Load", Load),
        ("F1 Field Guide", Access(access::Action::Guide)),
        ("Menu", Button::Menu),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [682. + 72. * i as f32, 9., 70., 29.],
            text,
            b,
            b == Play && g.paused,
        )
    }
}
fn civic_menu(c: &mut Canvas<Button>, g: &Meadow) {
    let mut choices = vec![
        ("7", "Clinic", "300", Tool(Clinic)),
        ("8", "School", "450", Tool(School)),
        ("", "More buildings", "", Tray(7)),
    ];
    if g.layer == 0 {
        choices.extend([
            ("9", "Keep", "900", Estate(CastleKind::Keep)),
            ("0", "Refuge", "1,300", Estate(CastleKind::Refuge)),
            ("K", "Citadel", "1,800", Estate(CastleKind::Citadel)),
        ]);
    }
    frame(c, [15., 63., 281., 350.]);
    c.center(155., 70., 1, "Civic buildings", GOLD);
    let row = |c: &mut Canvas<Button>, y, key: &str, name: &str, cost: &str, b| {
        let on = match b {
            Tool(t) => g.tool == t && g.build.is_none() && g.estate.is_none(),
            Estate(k) => g.estate == Some(k),
            Facility(k) => g.facility == Some(k),
            _ => false,
        };
        let ink = if on { BG } else { WHITE };
        c.button([24., y, 263., 23.], "", b, on);
        let x = if key.is_empty() {
            26.
        } else {
            c.center(38., y + 5., 0, key, ink);
            51.
        };
        civic::miniature(c, g, b, x, y);
        c.fitted(x + 28., y + 5., 224. - x - 28., 0, name, ink);
        c.rect([225., y + 2., 60., 21.], BG);
        crown(c, 228., y + 7.);
        c.text(245., y + 5., 0, cost, GOLD);
    };
    let mut y = 92.;
    for (key, name, cost, b) in choices {
        if b == Tray(7) {
            c.button([24., y, 263., 25.], name, b, false);
        } else {
            row(c, y, key, name, cost, b);
        }
        y += 24.;
    }
    c.center(155., y + 2., 1, "Sports & recreation", GOLD);
    y += 26.;
    for k in services::SPORTS
        .into_iter()
        .chain([services::Kind::Stadium])
    {
        row(
            c,
            y,
            "",
            k.label(),
            &g.city.service_price(k).to_string(),
            Facility(k),
        );
        y += 24.;
    }
}

pub(super) fn dock(c: &mut Canvas<Button>, g: &Meadow) {
    let city = &g.city;
    alerts::draw(c, g);
    if matches!(g.tray, 6 | 8 | 9 | 11 | 15 | 30 | 36 | 44..=47) {
        c.panel([10., 58., 1260., 541.], BG);
        c.buttons.push(([10., 58., 1260., 541.], Ignore));
        desks::draw(c, g);
    }
    if g.tray == 11 {
        use diplomacy::Action as D;
        ledger(c, "Foreign relations", &city.diplomacy_lines());
        actions(
            c,
            g,
            "Diplomacy",
            &[
                ("Neighbors", Tray(30)),
                ("Alliances", Tray(31)),
                ("Frontier", Tray(32)),
                ("Next realm", Foreign(D::Next)),
                ("Next clause", Foreign(D::Clause)),
                ("Offer terms", Foreign(D::Propose)),
                ("Ratify", Foreign(D::Accept)),
                ("Withdraw", Foreign(D::Withdraw)),
                ("Restitution", Foreign(D::Resolve)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 40 {
        let (lines, id) = city.advisor_lines(g.desk, g.selected, g.nominee);
        ledger(c, "Council advisors", &lines);
        let mut list = vec![
            ("Agriculture", Desk(0)),
            ("Markets", Desk(1)),
            ("Workshops", Desk(2)),
            ("Health", Desk(3)),
            ("Education", Desk(4)),
            ("City list", AllNominees),
            ("Next nominee", NextNominee),
        ];
        if let Some(id) = id {
            list.push(("Appoint", Appoint(Some(id))));
        }
        list.extend([
            ("Vacate office", Appoint(None)),
            ("Careers", Tray(19)),
            ("Families", Tray(17)),
            ("Council", Tray(9)),
        ]);
        actions(c, g, "Advisors", &list);
    }
    if g.tray == 13 || (16..=21).contains(&g.tray) {
        let (title, lines) = match g.tray {
            16 => ("Population", city.population_lines(g.selected)),
            17 => ("Families", city.family_lines(g.selected)),
            18 => ("Housing", city.housing_lines(g.selected)),
            19 => ("Careers", city.career_lines(g.selected)),
            20 => ("Wealth", city.wealth_lines(g.selected)),
            21 => ("Justice", city.justice_lines(g.selected)),
            _ => ("Household needs", city.household_lines(g.selected)),
        };
        ledger(c, title, &lines);
        actions(
            c,
            g,
            "Town life",
            &[
                ("Households", Tray(13)),
                ("Population", Tray(16)),
                ("Families", Tray(17)),
                ("Housing", Tray(18)),
                ("Careers", Tray(19)),
                ("Advisors", Tray(40)),
                ("Wealth", Tray(20)),
                ("Justice", Tray(21)),
                ("Host grants", Council(society::Action::Welcome)),
                ("Migration", Council(society::Action::Border)),
                ("Mutual aid", Council(society::Action::Relief)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 26 {
        ledger(c, "Economic cycles", &city.cycle_lines());
        actions(
            c,
            g,
            "Recovery",
            &[
                ("Bridge fund 200", BridgeAid),
                ("Economy", Tray(22)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 25 {
        use budgets::Action as D;
        ledger(c, "Public budgets", &city.budget_lines());
        actions(
            c,
            g,
            "Departments",
            &[
                ("Roads", Department(D::Roads)),
                ("Care", Department(D::Care)),
                ("Schools", Department(D::Schools)),
                ("Safety", Department(D::Safety)),
                ("Difficulty", Difficulty),
                ("Economy", Tray(22)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 24 {
        ledger(c, "Enterprises", &city.enterprise_lines(g.selected));
        actions(
            c,
            g,
            "Businesses",
            &[
                (
                    if city.world.finance.market.is_some() {
                        "Markets / On"
                    } else {
                        "Markets / Off"
                    },
                    Money(finance::Action::Markets),
                ),
                (
                    if city.world.enterprises.hiring {
                        "Hiring / Crews"
                    } else {
                        "Hiring / Single"
                    },
                    Money(finance::Action::Hiring),
                ),
                ("Production", Tray(22)),
                ("Competition", Tray(14)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 23 {
        ledger(c, "Copperdeep quotes", &city.exchange_lines());
        actions(
            c,
            g,
            "Trade orders",
            &[
                ("Set gate", SetGate),
                ("Import flax", Textile(true)),
                ("Export coats", Textile(false)),
                ("Production", Tray(22)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 22 {
        ledger(c, "Production", &city.textile_lines(g.selected));
        actions(
            c,
            g,
            "Economy",
            &[
                ("Seasons", Tray(33)),
                ("Regional trade", Tray(23)),
                ("Enterprises", Tray(24)),
                ("Departments", Tray(25)),
                ("Economic cycles", Tray(26)),
                ("Competition", Tray(14)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 14 {
        ledger(c, "Local competition", &city.competition_lines(g.selected));
        actions(
            c,
            g,
            "Market rules",
            &[
                ("Production", Tray(22)),
                ("Toggle fixed rate", Money(finance::Action::FairPrice)),
                ("Toggle exports", Money(finance::Action::Trade)),
                ("Bank & property", Tray(10)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 15 {
        actions(c, g, "Hearings", &[("Council", Tray(9))]);
        decisions::draw(c, g);
    }
    if g.tray == 12 {
        residents::draw(c, g);
    }
    if g.tray == 28 {
        ledger(c, "Mana economy", &city.mana_lines());
        actions(
            c,
            g,
            "Magic",
            &[
                ("Cycle casting", Casting),
                ("Research", GoalsPage(1)),
                ("Scry land", Scry),
                ("Scout   40", Breach(breach::Command::Scout)),
                (
                    "Expeditions",
                    Breach(breach::Command::Page(breach::Tab::Expedition)),
                ),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 29 {
        ledger(c, "Temple & tradition", &city.rites_lines());
        actions(
            c,
            g,
            "Festivals",
            &[
                ("Festival on/off", Festival),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 32 {
        use frontier::Action as A;
        ledger(c, "Copperdeep border", &city.frontier_lines());
        actions(
            c,
            g,
            "Frontier",
            &[
                ("Buy land   420", March(A::Buy)),
                ("War on/off", March(A::Enable)),
                ("Set objective", March(A::Objective)),
                ("March   140", March(A::March)),
                ("Ceasefire", March(A::Truce)),
                ("Repair   20/day", March(A::Repair)),
                ("Alliances", Tray(31)),
                ("Neighbors", Tray(30)),
            ],
        );
    }
    if g.tray == 31 {
        use alliances::Action as A;
        ledger(c, "Local alliances", &city.alliance_lines());
        actions(
            c,
            g,
            "Charters",
            &[
                ("Frontier", Tray(32)),
                ("Next partner", Alliance(A::Switch)),
                ("Ally   90 crowns", Alliance(A::Sign)),
                ("Mediate   45 crowns", Alliance(A::Mediate)),
                ("End alliance", Alliance(A::End)),
                ("Neighbors", Tray(30)),
                ("Diplomacy", Tray(11)),
            ],
        );
    }
    if g.tray == 30 {
        if g.route_detail {
            circuit::chart(c, g);
        }
        let load = city.world.neighbors.freight;
        let status = if load.moving() {
            format!(
                "{} grain east / {} tools west    {}%    {}",
                load.lots * 4,
                load.lots,
                u32::from(load.elapsed) * 100
                    / u32::from(observer_sim::meadow::neighbors::TRAVEL_TICKS),
                if city.freight_closed() {
                    "Held"
                } else {
                    "In transit"
                }
            )
        } else if city.freight_closed() {
            "Road closed. Reopen trade to resume.".into()
        } else {
            "Waiting for weekly orders. Follow either cart to watch.".into()
        };
        if !g.route_detail {
            frame(c, [233., 549., 655., 41.]);
            c.text(248., 562., 0, "North Road", GOLD);
            c.text(360., 562., 0, &status, WHITE);
        }
        ledger(c, "Nearby realms", &city.neighbor_lines());
        actions(
            c,
            g,
            "Neighbors",
            &[
                (
                    if city.world.neighbors.circuit.enabled {
                        "Stop next trip"
                    } else {
                        "Order weekly"
                    },
                    Circuit,
                ),
                ("Visit Haven", Region(0)),
                ("Visit Copperdeep", Region(1)),
                ("Track caravan", Region(2)),
                ("Follow grain", Region(8)),
                ("Follow tools", Region(9)),
                ("North Bridge", Region(10)),
                ("Find Vale exit", Region(11)),
                (
                    if city.reaches()[0].works {
                        "Haven mill built"
                    } else {
                        "Haven mill 100"
                    },
                    Region(4),
                ),
                (
                    if city.reaches()[1].works {
                        "Forge built"
                    } else {
                        "Forge 100"
                    },
                    Region(5),
                ),
                ("Alliances", Tray(31)),
                ("Diplomacy", Tray(11)),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 33 {
        ledger(c, "Seasons & crops", &city.season_lines());
        actions(
            c,
            g,
            "Seasons",
            &[
                ("Farm aid on/off", FarmAid),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 34 {
        ledger(c, "Emergencies", &city.crisis_lines());
        actions(
            c,
            g,
            "Crises",
            &[
                ("Next hazard", Respond(crises::Action::Next)),
                ("Frequency", Respond(crises::Action::Frequency)),
                ("Severity", Respond(crises::Action::Severity)),
                ("Auto dispatch", Respond(crises::Action::Auto)),
                ("Send team 60", Respond(crises::Action::Dispatch)),
                ("Start event", Respond(crises::Action::Trigger)),
                ("Store surplus", Respond(crises::Action::Reserve)),
                ("Levees 48/yr", Respond(crises::Action::Levees)),
                ("Fund camps", Respond(crises::Action::Camps)),
                ("Housing", Tray(18)),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 35 {
        ledger(c, "Factions & votes", &city.politics_lines());
        actions(
            c,
            g,
            "Politics",
            &[
                ("Concessions 60", Concessions),
                ("Change policy", ProtestPolicy),
                ("Vote", Council(society::Action::Vote)),
                ("Change charter", Council(society::Action::Charter)),
                ("Treasury", Tray(6)),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 36 {
        actions(
            c,
            g,
            "Living goals",
            &[
                ("City goals", Tray(8)),
                ("Emergencies", Tray(34)),
                ("Politics", Tray(35)),
                ("Seasons", Tray(33)),
                ("Peoples", Tray(27)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 43 {
        let a = &city.world.associations;
        ledger(c, "Associations", &a.lines());
        actions(
            c,
            g,
            "Civic life",
            &[
                (
                    if a.dues { "Dues / On" } else { "Dues / Off" },
                    Association(false),
                ),
                (
                    if a.grants {
                        "Grants 12 / On"
                    } else {
                        "Grants 12 / Off"
                    },
                    Association(true),
                ),
                ("Public services", Tray(7)),
                ("Festivals", Tray(29)),
                ("Politics", Tray(35)),
                ("Peoples", Tray(27)),
            ],
        );
    }
    if g.tray == 27 {
        ledger(c, "Peoples", &city.culture_lines(g.selected));
        actions(
            c,
            g,
            "Community",
            &[
                ("Associations", Tray(43)),
                ("Fund Guild 300", Patron(0)),
                ("Fund Forge 300", Patron(1)),
                ("Fund Grove 300", Patron(2)),
                ("Magic", Tray(28)),
                ("Festivals", Tray(29)),
                ("Neighbors", Tray(30)),
                ("Seasons", Tray(33)),
                ("Crises", Tray(34)),
                ("Politics", Tray(35)),
                ("Living goals", Tray(36)),
                ("Public services", Tray(7)),
                ("Council", Tray(9)),
            ],
        );
    }
    if g.tray == 9 {
        use society::Action::*;
        ledger(c, "Council & households", &city.society_lines(g.selected));
        actions(
            c,
            g,
            "Civic policies",
            &[
                ("Peoples", Tray(27)),
                ("Hearings", Tray(15)),
                ("Households", Tray(13)),
                ("Change charter", Council(Charter)),
                ("Migration", Council(Border)),
                ("Pact 10 mandate", Council(Compact)),
                ("Disputes", Council(Tension)),
                ("Mutual aid", Council(Relief)),
                ("Training   20", Council(Training)),
                ("Call election", Council(Vote)),
                ("Diplomacy", Tray(11)),
                ("Journals", Tray(12)),
                (
                    if city.world.economy.short_shifts {
                        "Restore workday"
                    } else {
                        "Short workday"
                    },
                    Hours,
                ),
            ],
        );
    }
    if g.tray == 8 {
        use ambitions::Action::*;
        let mut commands = vec![
            ("Petitions", GoalsPage(0)),
            ("Research", GoalsPage(1)),
            ("Honors", GoalsPage(2)),
            ("Districts", GoalsPage(3)),
            ("Further study", GoalsPage(4)),
            ("Wonders", GoalsPage(5)),
            ("Pledges", GoalsPage(6)),
            ("City records", GoalsPage(7)),
            ("Civilization", GoalsPage(8)),
            ("Living goals", Tray(36)),
        ];
        if g.goals == 0 {
            decisions::draw(c, g);
        } else {
            let lines = match g.goals {
                8 => city.age_lines(),
                4..=6 => city.legacy_lines(g.goals - 4),
                7 => {
                    let mut rows = g.previous.clone();
                    rows.sort_by_key(|r| std::cmp::Reverse((r.1, r.5, r.4, r.0)));
                    let mut lines = vec![
                        format!("Day {}   /   City archive", city.day()),
                        "Last 12 records by fame".into(),
                        "No.  Fame  Day  People  Pr  Joy".into(),
                    ];
                    for (n, f, d, p, wealth, h) in rows {
                        lines.push(format!("{n:>3} {f:>4} {d:>6} {p:>5} {wealth:>3} {h:>3}"))
                    }
                    lines.push("Pr = prosperity, Joy = happiness".into());
                    lines
                }
                _ => city.ambition_lines(g.goals),
            };
            ledger(
                c,
                [
                    "Petitions",
                    "Research and wonders",
                    "Honors and trends",
                    "District rankings",
                    "Advanced studies",
                    "Wonders",
                    "Pledges",
                    "City records",
                    "Civilization",
                ][g.goals as usize],
                &lines,
            );
        }
        use legacy::Action as A;
        match g.goals {
            1 => commands.extend([
                ("Change priority", Goal(Study)),
                ("Grant 100 crowns", Goal(Fund)),
                ("Great Forge 600", Goal(Wonder)),
            ]),
            4 => commands.extend([
                ("Next study", Legacy(A::NextStudy)),
                ("Fund 120", Legacy(A::Fund)),
            ]),
            5 => commands.extend([
                ("Next wonder", Legacy(A::NextWonder)),
                ("Commission 800", Legacy(A::Commission)),
                ("Change shifts", Legacy(A::Pace)),
            ]),
            6 => commands.extend([
                ("Next pledge", Legacy(A::NextGoal)),
                ("Pledge", Legacy(A::Pledge)),
            ]),
            7 => commands.push(("Record score", Record)),
            8 => commands.push(("Next tradition", Legacy(A::Tradition))),
            _ => {}
        }
        actions(c, g, "City goals", &commands)
    }
    if g.tray == 7 {
        frame(c, [14., 63., 269., 557.]);
        for (i, title) in ["Services", "Signatures"].into_iter().enumerate() {
            c.button(
                [23. + 127. * i as f32, 74., 124., 31.],
                title,
                Civic(civic::Action::Catalogue(i == 1)),
                g.signatures == (i == 1),
            );
        }
        let kinds = civic::catalogue(g.signatures);
        for (i, k) in kinds.into_iter().enumerate() {
            let top = 109. + (i / 5) as f32 * 168.;
            if i % 5 == 0 {
                let headings = if g.signatures {
                    ["Human", "Dwarven", "Elven"]
                } else {
                    ["City and trade", "Study and culture", "Care and safety"]
                };
                c.text(27., top, 0, headings[i / 5], GOLD);
            }
            let y = top + 21. + (i % 5) as f32 * 29.;
            let cost = if g.signatures && city.signature_lock(k).is_some() {
                "Locked".into()
            } else {
                city.service_price(k).to_string()
            };
            let on = g.facility == Some(k);
            c.button([23., y, 251., 27.], "", Facility(k), on);
            civic::miniature(c, g, Facility(k), 26., y + 1.);
            c.text(54., y + 5., 0, k.label(), if on { BG } else { WHITE });
            let x = 267. - super::super::ui::width(0, &cost);
            if cost != "Locked" {
                crown(c, x - 17., y + 8.);
            }
            c.text(x, y + 5., 0, &cost, if on { BG } else { GOLD });
        }
        if let Some(k) = civic::hovered(c, g).or(g.facility) {
            civic::service_card(c, g, k);
        } else {
            panel::draw_needs(c, g);
        }
    }
    if g.tray == 10 {
        use banking::Action::*;
        ledger(c, "Credit & property", &city.banking_lines(g.selected));
        actions(
            c,
            g,
            "Banking",
            &[
                ("Switch lender", Bank(Lender)),
                ("Request loan", Bank(Credit)),
                ("Settle loan", Bank(Repay)),
                ("Buy or sell", Bank(Transfer)),
                ("Restructure", Bank(Restructure)),
                ("Request aid", Bank(Aid)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if (201..=205).contains(&g.tray) {
        let title = [
            "House history",
            "Home values",
            "Household cash",
            "Home condition",
            "Home ownership",
        ][usize::from(g.tray - 201)];
        ledger(c, title, &city.estate_history(g.selected));
        actions(
            c,
            g,
            "Estate maps",
            &[
                ("House history", Tray(201)),
                ("Home values", Tray(202)),
                ("Household cash", Tray(203)),
                ("Condition", Tray(204)),
                ("Ownership", Tray(205)),
                ("Real estate", Tray(42)),
            ],
        );
    }
    if g.tray == 206 {
        ledger(
            c,
            "Prominent families",
            &city.prominent_families(g.selected),
        );
        actions(
            c,
            g,
            "Families",
            &[
                ("House history", Tray(201)),
                ("Real estate", Tray(42)),
                ("Home market", Tray(41)),
            ],
        );
    }
    if g.tray == 42 {
        ledger(c, "Real estate", &city.property_lines(g.selected));
        let enabled = city
            .world
            .finance
            .housing
            .as_ref()
            .is_some_and(|m| m.development);
        actions(
            c,
            g,
            "Property",
            &[
                (
                    if enabled {
                        "Stop projects"
                    } else {
                        "Develop homes"
                    },
                    Develop,
                ),
                ("Prominent families", Tray(206)),
                ("History & maps", Tray(201)),
                ("Sell at offer", SellDeed),
                ("Home market", Tray(41)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 41 {
        let market = city.world.finance.housing.as_ref();
        ledger(c, "Home market", &city.residential_lines(g.selected));
        actions(
            c,
            g,
            "Housing",
            &[
                (
                    if market.is_some_and(|m| m.active) {
                        "Pause market"
                    } else {
                        "Start market"
                    },
                    Residential(false),
                ),
                (
                    if market.is_some_and(|m| m.affordable) {
                        "Stop rent aid"
                    } else {
                        "Fund rent aid"
                    },
                    Residential(true),
                ),
                ("Real estate", Tray(42)),
                ("Housing needs", Tray(18)),
                ("Ground leases", Tray(39)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.tray == 39 {
        ledger(c, "Municipal leases", &city.lease_lines(g.selected));
        actions(
            c,
            g,
            "Ground rent",
            &[
                ("Surface", Unit(0)),
                ("Mine", Unit(1)),
                ("Canopy", Unit(2)),
                ("Loft", Unit(3)),
                ("Rent 1 / day", Lease(1)),
                ("Rent 2 / day", Lease(2)),
                ("Rent 3 / day", Lease(3)),
                ("End lease", Lease(0)),
                ("Home market", Tray(41)),
                ("Treasury", Tray(6)),
            ],
        );
    }
    if g.zone_active() {
        zoning::controls(c, g);
    }
    let mut choices = vec![];
    let title = match g.tray {
        2 => "",
        1 => {
            choices.extend([
                ("1   Dirt    2 / tile", Tool(Road)),
                ("2   Stone  5 / tile", Tool(Stone)),
            ]);
            "Roads"
        }
        3 => {
            civic_menu(c, g);
            ""
        }
        4 => {
            let works: &[(&str, Build)] = match g.layer {
                1 => &[
                    ("Stairs", Build::Stairs),
                    ("Lift", Build::Lift),
                    ("Dig", Build::Dig),
                    ("Support", Build::Support),
                ],
                2 => &[
                    ("Stairs", Build::Stairs),
                    ("Lift", Build::Lift),
                    ("Deck", Build::Deck),
                ],
                3 => &[
                    ("Stairs", Build::Stairs),
                    ("Lift", Build::Lift),
                    ("Loft", Build::Loft),
                ],
                _ => &[("Plant tree", Build::Tree), ("Protect", Build::Protect)],
            };
            for &(name, b) in works {
                choices.push((name, BuildTool(b)))
            }
            choices.push(("Remove", BuildTool(Build::Remove)));
            choices.push((city.policy(g.layer), Policy));
            choices.push((
                if city.world.organic.enabled {
                    "Pause growth"
                } else {
                    "Allow growth"
                },
                Organic,
            ));
            let y = 119. + choices.len() as f32 * 38.;
            frame(c, [15., y, 271., 105.]);
            c.text(27., y + 10., 1, "Family projects", GOLD);
            c.text(27., y + 37., 0, &city.organic_status(g.layer), WHITE);
            c.text(27., y + 60., 0, "F7   Visit a dwarf hall", SOFT);
            c.text(27., y + 80., 0, "F8   Visit a treehouse", SOFT);
            "Land & policy"
        }
        5 => {
            choices.extend([
                ("L   Streets & food", Lantern(lantern::Command::Toggle)),
                ("C   Exploration", Breach(breach::Command::Toggle)),
                ("H   Generations", History(history::Action::Toggle)),
                ("J   Creator", Studio(studio::Command::Toggle)),
                ("Ctrl+F   Buildings", Buildings(buildings::Action::Open)),
            ]);
            "City life"
        }
        _ => "",
    };
    if !choices.is_empty() {
        frame(c, [15., 63., 188., 54. + choices.len() as f32 * 38.]);
        c.center(109., 76., 2, title, GOLD);
        c.rect([30., 99., 158., 1.], [0.36, 0.21, 0.075]);
        for (i, (s, b)) in choices.into_iter().enumerate() {
            let y = 105. + 38. * i as f32;
            let on = match b {
                Tool(t) => g.tool == t && g.build.is_none() && g.estate.is_none(),
                Estate(k) => g.estate == Some(k),
                BuildTool(k) => g.build == Some(k),
                _ => false,
            };
            if g.tray == 1 {
                c.buttons.push(([24., y, 170., 34.], b));
                c.rect(
                    [24., y, 170., 34.],
                    if on { GOLD } else { [0.19, 0.13, 0.05] },
                );
                c.panel(
                    [25., y + 1., 168., 32.],
                    if on { [0.113, 0.071, 0.03] } else { BG },
                );
                sample(c, 27., y + 2.5, b == Tool(Stone));
                c.rect([80., y + 5., 18., 23.], BG);
                c.center(89., y + 9., 0, if i == 0 { "1" } else { "2" }, GOLD);
                c.text(
                    101.,
                    y + 9.,
                    0,
                    if i == 0 { "Dirt" } else { "Stone" },
                    WHITE,
                );
                crown(c, 158., y + 11.);
                c.text(176., y + 9., 0, if i == 0 { "2" } else { "5" }, GOLD);
                continue;
            }
            c.button([24., y, 170., 33.], s, b, on);
            if let Tool(t) = b {
                c.rect([25., y + 3., 4., 27.], view::color(t))
            }
        }
    }
    if g.tray == 1 && g.layer == 0 {
        frame(c, [15., 204., 188., 209.]);
        c.center(109., 216., 1, "Alignment", GOLD);
        for (i, label) in ["Snap to grid", "Straight line", "Freehand", "Curved"]
            .into_iter()
            .enumerate()
        {
            c.button(
                [24., 245. + i as f32 * 39., 170., 33.],
                label,
                RoadShape(i as u8),
                g.path.mode == i as u8,
            );
        }
    }
    if g.tray == 1 && g.path.mode == 3 {
        c.panel([15., 416., 188., 56.], BG);
        c.text(24., 423., 0, "Bend as you drag.", GOLD);
        c.text(24., 446., 0, "Release to build.", WHITE);
    }
    if g.tray == 3 {
        civic::options(c, g);
    }
    if g.tray == 4 {
        frame(c, [15., 499., 218., 88.]);
        c.text(24., 507., 1, "Build on", GOLD);
        for (i, name) in ["Surface", "Mine", "Canopy", "Loft"]
            .into_iter()
            .enumerate()
        {
            c.button(
                [
                    22. + (i % 2) as f32 * 103.,
                    530. + (i / 2) as f32 * 26.,
                    100.,
                    24.,
                ],
                name,
                Level(i as u16),
                g.layer == i as u16,
            );
        }
    }
    // Focus shortcuts are available while inspecting. Camera motion never changes the build site.
    if g.tool == Inspect && g.tray == 0 {
        if g.region.return_to.is_some() {
            if g.region.tracking {
                let train = &city.world.neighbors.circuit;
                frame(c, [15., 447., 252., 110.]);
                c.text(25., 457., 1, "Copper Road", GOLD);
                c.text(25., 489., 0, city.circuit_state(), WHITE);
                c.text(
                    25.,
                    516.,
                    0,
                    if city.approach_blocked() {
                        "Reopen the saved route"
                    } else if train.approach.is_empty() {
                        "Border transfer"
                    } else {
                        "Market road connected"
                    },
                    SOFT,
                );
            } else if let Some(tools) = g.region.freight {
                let load = city.world.neighbors.freight;
                let stopped = city.freight_closed();
                frame(c, [15., 340., 213., 221.]);
                c.text(25., 352., 1, "North Road", GOLD);
                c.text(
                    25.,
                    381.,
                    0,
                    if tools {
                        "Tools to Haven"
                    } else {
                        "Grain to Copperdeep"
                    },
                    WHITE,
                );
                let status = if stopped {
                    "Border closed"
                } else if load.moving() {
                    "On the road"
                } else {
                    "Waiting for orders"
                };
                c.text(25., 404., 0, status, GOLD);
                if load.moving() {
                    let percent = u32::from(load.elapsed) * 100
                        / u32::from(observer_sim::meadow::neighbors::TRAVEL_TICKS);
                    let units = if tools { load.lots } else { 4 * load.lots };
                    c.text(25., 429., 0, &format!("{units} units / {percent}%"), WHITE);
                    c.rect([25., 453., 190., 6.], PANEL);
                    if percent > 0 {
                        c.rect([25., 453., 1.9 * percent as f32, 6.], GOLD);
                    }
                } else {
                    c.text(25., 429., 0, "Weekly surplus trade", WHITE);
                    c.text(25., 451., 0, "Advance live time", SOFT);
                }
                c.button(
                    [24., 477., 195., 32.],
                    if tools {
                        "Follow grain"
                    } else {
                        "Follow tools"
                    },
                    Region(if tools { 8 } else { 9 }),
                    false,
                );
                c.button([24., 518., 195., 32.], "North Bridge", Region(10), false);
            } else if g.camera.target.x.abs() > 179. && g.camera.target.z > -110. {
                let side = usize::from(g.camera.target.x > 0.);
                let state = city.reaches()[side];
                let town = city.settlement(state.east);
                frame(c, [15., 212., 213., 352.]);
                c.text(
                    25.,
                    222.,
                    1,
                    if state.east { "Copperdeep" } else { "Haven" },
                    GOLD,
                );
                let market = if state.isolated {
                    "Border closed".to_string()
                } else if town.exchange > 0 {
                    format!("{} grain for {} tools", 4 * town.exchange, town.exchange)
                } else {
                    "No barter this week".to_string()
                };
                let meals = if town.hungry > 0 {
                    format!("Short {} meals", town.hungry)
                } else if town.families.is_empty() {
                    "Census pending".to_string()
                } else {
                    format!("{} grain in store", town.grain)
                };
                for (i, line) in [
                    format!("{} people / {} towns", state.population, state.towns),
                    format!("Farms {} / Smithies {}", town.farms, town.smithies),
                    format!("Made {} grain, {} tools", town.harvest, town.forged),
                    market,
                    meals,
                    format!("{} births / {} tools", town.births, town.tools),
                ]
                .iter()
                .enumerate()
                {
                    c.text(
                        25.,
                        251. + i as f32 * 21.,
                        0,
                        line,
                        if i == 4 && town.hungry > 0 {
                            GOLD
                        } else {
                            WHITE
                        },
                    );
                }
                if let Some((_, n)) = g.region.household.filter(|(i, _)| *i == side) {
                    let slot = g.region.member;
                    let task = regions::member_route(g, state, n / 10, n % 10, slot).2;
                    if let Some(f) = town.families.get(n as usize) {
                        if let Some(r) = f.members.get(slot) {
                            let age = r.age(city.day());
                            c.text(
                                25.,
                                381.,
                                0,
                                &format!("{} / age {}", r.name(state.east), age),
                                GOLD,
                            );
                            c.text(
                                25.,
                                403.,
                                0,
                                &format!("Home {} / {} people", n + 1, f.members.len()),
                                WHITE,
                            );
                            let job = if age < if state.east { 20 } else { 18 } {
                                "Child"
                            } else {
                                f.job.label()
                            };
                            c.text(25., 425., 0, &format!("{job} / {task}"), WHITE);
                            c.text(
                                25.,
                                447.,
                                0,
                                if f.hungry {
                                    "Missed meals"
                                } else {
                                    "Family fed"
                                },
                                SOFT,
                            );
                            c.button([24., 479., 195., 31.], "Next member", Region(7), false);
                        }
                    } else {
                        c.text(25., 403., 0, task, GOLD);
                    }
                } else {
                    c.text(
                        25.,
                        391.,
                        0,
                        &format!("{} lean weeks", town.shortage_weeks),
                        SOFT,
                    );
                    c.text(
                        25.,
                        413.,
                        0,
                        if state.works {
                            if state.east {
                                "Joint forge"
                            } else {
                                "Joint mill"
                            }
                        } else {
                            "Local markets"
                        },
                        SOFT,
                    );
                }
                c.button(
                    [24., 518., 195., 33.],
                    if g.region.household.is_some() {
                        "Next household"
                    } else {
                        "Follow household"
                    },
                    Region(6),
                    false,
                );
            }
            c.button([19., 570., 203., 32.], "Return to Vale", Region(3), false);
        }
        if !g.guided() {
            c.button(
                [19., 611., 115., 28.],
                "Buildings",
                Buildings(buildings::Action::Open),
                false,
            );
            c.button([138., 611., 86., 28.], "People", Directory(0), false);
        }
        if g.guided() {
            for (level, name) in [(1, "Descend to hall"), (2, "Rise to canopy")] {
                if g.guided_visit(level) && city.organic_focus(level).is_some() {
                    c.button([19., 611., 203., 28.], name, Visit(level), false);
                }
            }
        }
    }
    if !g.guided() && !g.in_district && g.tray <= 4 {
        c.button(
            [228., 611., 133., 28.],
            ["Activity Auto", "Activity On", "Activity Off"][g.menu.activity as usize],
            CycleWork,
            g.menu.activity == 1,
        );
    }
    belt(c, g);
}
pub(super) fn belt(c: &mut Canvas<Button>, g: &Meadow) {
    frame(c, [12., 646., 218., 61.]);
    c.button([19., 651., 100., 24.], "F  Lower", Elevate(-1), false);
    c.button([122., 651., 100., 24.], "R  Raise", Elevate(1), false);
    c.button(
        [19., 677., 100., 24.],
        "Surface",
        Elevate(0),
        g.elevation().abs() < 0.05,
    );
    c.center(
        172.,
        681.,
        0,
        &format!("{:+.1} metres", g.elevation()),
        GOLD,
    );
    let tools = [
        ("Road", Tray(1), 0),
        ("Zone", Tray(2), 1),
        ("Civic", Tray(3), 2),
        ("Land", Tray(4), 3),
        ("Inspect", Tool(Inspect), 4),
        ("Erase", Tool(Erase), 5),
        ("City", Tray(5), 6),
        ("Treasury", Tray(6), 7),
        ("Goals", Tray(8), 8),
        ("Council", Tray(9), 9),
    ];
    let width = tools.len() as f32 * 78.;
    let start = 640. - width / 2.;
    frame(c, [start - 7., 644., width + 14., 65.]);
    for (i, (s, b, pic)) in tools.into_iter().enumerate() {
        let x = start + i as f32 * 78.;
        let section = match g.tray {
            36 => 8,
            15 => 9,
            13 | 16..=21 => 5,
            other => other,
        };
        let on = if g.lantern.tab.is_some() {
            b == Tray(5)
        } else {
            matches!(b,Tray(i) if section==i) || matches!(b,Tool(t) if g.tray==0 && g.tool==t)
        };
        let bounds = [x, 648., 76., 56.];
        c.buttons.push((bounds, b));
        c.panel(bounds, if on { [0.115, 0.071, 0.027] } else { BG });
        c.rect([x + 75., 656., 1., 40.], [0.128, 0.089, 0.041]);
        if on {
            c.rect([x, 648., 76., 2.], GOLD)
        }
        medallions::icon(c, x + 24., 654., pic);
        c.center(x + 38., 683., 0, s, if on { GOLD } else { WHITE });
    }
    frame(c, [1050., 646., 216., 61.]);
    c.button([1056., 652., 63., 48.], "Q  <", Turn(-1), false);
    c.button([1122., 652., 70., 48.], "Reset", Reset, false);
    c.button([1195., 652., 65., 48.], ">  E", Turn(1), false);
}
fn ledger(c: &mut Canvas<Button>, title: &str, lines: &[String]) {
    frame(c, [906., 64., 360., 526.]);
    c.rect([906., 75., 3., 30.], GOLD);
    c.fitted(922., 81., 329., 2, title, GOLD);
    for (i, line) in lines.iter().take(18).enumerate() {
        let y = 117. + i as f32 * 25.;
        if i.is_multiple_of(2) {
            c.rect([915., y - 3., 341., 23.], PANEL)
        }
        c.fitted(922., y, 329., 0, line, if i == 0 { GOLD } else { WHITE });
    }
}
fn selected_page(tray: u8, goals: u8, button: Button) -> bool {
    match button {
        Tray(i) => tray == i,
        GoalsPage(i) => tray == 8 && goals == i,
        _ => false,
    }
}

#[test]
fn selection_follows_page_without_highlighting_commands() {
    assert!(selected_page(8, 0, GoalsPage(0)));
    assert!(!selected_page(8, 1, GoalsPage(0)));
    assert!(!selected_page(18, 0, GoalsPage(0)));
    assert!(selected_page(18, 0, Tray(18)));
    assert!(!selected_page(8, 0, Goal(ambitions::Action::Accept)));
}
fn actions(c: &mut Canvas<Button>, g: &Meadow, title: &str, list: &[(&str, Button)]) {
    let spacing = if list.len() > 13 { 36. } else { 39. };
    frame(c, [14., 64., 201., 55. + list.len() as f32 * spacing]);
    c.text(27., 79., 2, title, GOLD);
    for (i, (s, b)) in list.iter().enumerate() {
        c.button(
            [23., 107. + spacing * i as f32, 183., 34.],
            s,
            *b,
            selected_page(g.tray, g.goals, *b),
        )
    }
}
impl Meadow {
    pub(super) fn capture_vale(&mut self, name: &str) {
        self.layer = 0;
        self.city = City::new(self.city.world.seed, self.city.capacity);
        let pos = |x, z| tile(x, z).unwrap();
        for (x, z, u, v, k) in [
            (14, 48, 61, 48, Stone),
            (46, 37, 46, 52, Stone),
            (55, 38, 55, 52, Road),
            (46, 42, 55, 42, Stone),
            (23, 41, 23, 53, Road),
            (15, 45, 22, 47, Farms),
            (15, 49, 22, 51, Homes),
            (31, 44, 35, 47, Homes),
            (29, 49, 35, 51, Homes),
            (43, 45, 45, 47, Homes),
            (47, 46, 54, 47, Commerce),
            (47, 43, 54, 45, Homes),
            (43, 49, 54, 50, Homes),
            (56, 45, 61, 47, Industry),
            (56, 49, 62, 51, Farms),
            (47, 40, 49, 41, School),
            (51, 40, 52, 41, Clinic),
        ] {
            self.city.edit(pos(x, z), pos(u, v), k);
        }
        self.city
            .place_estate(pos(44, 40), CastleKind::Keep)
            .unwrap();
        self.city
            .place_estate(pos(20, 42), CastleKind::Refuge)
            .unwrap();
        if matches!(name, "vale_capital" | "vale_spires" | "vale_moonbridge") {
            for (x, z, u, v, k) in [
                (46, 37, 55, 37, Stone),
                (55, 37, 55, 48, Stone),
                (51, 37, 51, 39, Stone),
                (47, 38, 50, 39, Homes),
                (52, 38, 54, 39, Homes),
                (42, 48, 42, 38, Stone),
                (42, 38, 46, 38, Stone),
                (43, 42, 45, 44, Homes),
                (56, 38, 58, 44, Homes),
            ] {
                self.city.edit(pos(x, z), pos(u, v), k);
            }
            self.city
                .place_estate(pos(51, 33), CastleKind::Citadel)
                .unwrap();
        }
        self.paused = true;
        self.clock = 0.;
        self.follow = None;
        self.selected = None;
        self.message.clear();
        self.build = None;
        self.tool = Inspect;
        self.camera = home();
        self.camera.pitch = 0.44;
        self.camera.yaw = -0.41;
        self.camera.radius = 37.;
        self.camera.target = point(tile(41, 48).unwrap());
        let ticks = match name {
            "vale_evening" | "vale_lanterns" | "vale_festival" | "vale_moonbridge" => 348,
            "vale_dusk" => 336,
            "vale_lane" | "vale_overlook" | "vale_market" | "vale_banks" | "vale_plan"
            | "vale_gables" | "vale_faces" | "vale_pasture" | "vale_ride" | "vale_court"
            | "vale_capital" | "vale_spires" | "vale_mill" => 60,
            _ => 120,
        };
        for _ in 0..ticks {
            self.city.step();
        }
        if name == "vale_guild_preview" {
            self.tray = 7;
            self.signatures = false;
            self.act(Button::Facility(services::Kind::Guild));
        }
        if name == "vale_services" {
            self.tray = 7;
            self.city.edit(pos(43, 55), pos(62, 55), Stone);
            self.city.edit(pos(55, 49), pos(55, 55), Stone);
            self.city.edit(pos(44, 56), pos(62, 57), Homes);
            for (i, k) in [
                services::Kind::TownHall,
                services::Kind::Bank,
                services::Kind::Hospital,
                services::Kind::Academy,
            ]
            .into_iter()
            .enumerate()
            {
                self.city
                    .place_service(pos(43 + i as i32 * 3, 55 - i32::from(k.size())), k)
                    .unwrap()
            }
            for _ in 0..60 {
                self.city.step();
            }
            self.city.project(3, None);
            self.camera.target = point(pos(49, 54));
            self.camera.radius = 23.;
            self.camera.pitch = 0.73;
        }
        if name == "vale_ambitions" {
            self.tray = 8;
            self.goals = 1;
            self.city.project(1, None);
            self.city.ambition(ambitions::Action::Study).unwrap();
            self.city.project(27, None);
        }
        if name == "vale_society" {
            self.tray = 9;
            self.city.society_action(society::Action::Training).unwrap();
            while self.city.day() < 15 {
                self.city.step();
            }
            self.selected = self.city.world.finance.households.keys().next().copied();
        }
        if name == "vale_banking" {
            self.tray = 10;
            self.city.project(3, None);
            self.selected = self.city.world.finance.firms.keys().next().copied();
            self.city
                .banking_action(banking::Action::Credit, self.selected)
                .unwrap();
        }
        if name == "vale_landmarks" {
            self.city.edit(pos(44, 60), pos(72, 60), Stone);
            let gate = pos(45, 60) + 2 * PLANE;
            self.city.build_layer(gate, gate, Build::Stairs).unwrap();
            self.city
                .build_layer(gate, gate + 14 + 2 * SIDE, Build::Deck)
                .unwrap();
            self.city.edit(gate, gate + 14, Road);
            self.city.edit(gate + SIDE, gate + 14 + SIDE * 2, Homes);
            self.city.cycle_policy(2);
            self.city.cycle_policy(2);
            self.city.edit(pos(46, 52), pos(46, 60), Stone);
            self.city.edit(pos(41, 61), pos(72, 62), Homes);
            self.city.edit(pos(44, 66), pos(72, 66), Stone);
            self.city.edit(pos(72, 60), pos(72, 66), Stone);
            for (i, k) in services::ALL.into_iter().enumerate() {
                let x = 47 + (i % 8) as i32 * 3;
                let z = if i < 8 { 60 } else { 66 } - i32::from(k.size());
                self.city.place_service(pos(x, z), k).unwrap();
            }
            for _ in 0..120 {
                self.city.step();
            }
            assert!(services::ALL
                .iter()
                .all(|&kind| self.city.staffed_count(kind) == 1));
            self.camera.target = point(pos(57, 62));
            self.camera.radius = 38.;
            self.camera.yaw = -0.08;
            self.camera.pitch = 0.73;
        }
        if name == "vale_legacy" {
            self.tray = 8;
            self.goals = 5;
            self.city = legacy::legacy_trial().unwrap();
            self.camera.target = point(pos(66, 11));
            self.camera.radius = 25.;
            self.camera.pitch = 0.55;
            self.camera.yaw = -0.23;
        }
        if matches!(
            name,
            "vale_advisors" | "vale_leases" | "vale_housing_market" | "vale_property"
        ) {
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            self.city.edit(a - SIDE, a - SIDE, School);
            while self.city.day() < 39 {
                self.city.step();
            }
            let id = self.city.nominees(None, 0)[0];
            self.selected = Some(self.city.world.economy.residents[&id].home);
            if name == "vale_property" {
                self.tray = 42;
                self.city.development_policy();
                for _ in 0..720 * 35 {
                    self.city.step();
                }
            } else if name == "vale_housing_market" {
                self.tray = 41;
                self.city.housing_policy(true);
                for _ in 0..720 * 3 {
                    self.city.step();
                }
            } else if name == "vale_advisors" {
                self.tray = 40;
                self.desk = 0;
                self.nominee = 0;
                self.city.appoint(0, Some(id)).unwrap();
            } else {
                self.tray = 39;
                self.city.lease_rate(self.selected, 2);
                for _ in 0..720 {
                    self.city.step();
                }
            }
            assert!(!self.city.world.finance.unlimited);
        }
        if matches!(name, "vale_digs" | "vale_grove") {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            let p = pos(44, 46);
            self.city.edit(p, p + 21, Road);
            self.city.edit(p + SIDE, p + 3 * SIDE + 21, Homes);
            self.city.edit(p - SIDE, p - 4 * SIDE + 11, Farms);
            self.city.edit(p - SIDE + 12, p - 3 * SIDE + 21, Commerce);
            for _ in 0..270 {
                self.city.step();
            }
            let level = if name == "vale_digs" { 1 } else { 2 };
            assert!(!self.city.world.finance.unlimited && self.city.organic_focus(level).is_some());
            self.selected = None;
            self.act(Button::Visit(level));
            self.tick(1.);
        }
        if name == "vale_waterfront" {
            self.city = City::new_game(self.city.world.seed, self.city.capacity);
            for (z, b, k) in [
                (59, 59, Road),
                (65, 65, Road),
                (60, 64, Homes),
                (56, 58, Farms),
                (66, 67, Commerce),
            ] {
                self.city.edit(pos(22, z), pos(41, b), k);
            }
            for _ in 0..180 {
                self.city.step();
            }
            assert!(!self.city.world.finance.unlimited);
            self.camera.target = point(pos(31, 62));
            self.camera.radius = 20.;
            self.camera.pitch = 0.78;
            self.camera.yaw = 0.;
            self.tray = 0;
            self.selected = None;
        }
        if name == "vale_diplomacy" {
            self.tray = 11;
            self.city.project(2, None);
            use diplomacy::Action::*;
            for a in [Propose, Accept, Next, Clause, Propose] {
                self.city.diplomacy_action(a).unwrap();
            }
        }
        if let Some(page) = [
            "vale_population",
            "vale_families",
            "vale_housing",
            "vale_careers",
            "vale_wealth",
            "vale_justice",
        ]
        .iter()
        .position(|&s| s == name)
        {
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let home = pos(46, 8);
            for (k, x, z, u, v) in [
                (Road, 39, 7, 52, 7),
                (Homes, 46, 8, 46, 10),
                (Farms, 39, 3, 42, 6),
                (Commerce, 43, 5, 44, 6),
            ] {
                self.city.edit(pos(x, z), pos(u, v), k);
            }
            if page == 3 {
                let school = pos(47, 6);
                self.city.edit(school, school, School);
            }
            while self.city.day() < if page == 5 { 21 } else { 39 } {
                self.city.step();
            }
            assert!(!self.city.world.finance.unlimited);
            self.camera.target = point(home);
            self.camera.radius = 15.;
            self.selected = Some(home);
            self.tray = 16 + page as u8;
        }
        if let Some(page) = [
            "vale_seasons",
            "vale_crises",
            "vale_politics",
            "vale_objectives",
        ]
        .iter()
        .position(|n| *n == name)
        {
            self.tray = 33 + page as u8;
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            while self.city.day() < 10 {
                self.city.step();
            }
            self.city.trade_action(a, TradeAction::Gate).unwrap();
            match page {
                0 => {
                    self.city.season_action().unwrap();
                }
                1 | 3 => {
                    self.city.crisis_action(crises::Action::Trigger).unwrap();
                }
                _ => {
                    for _ in 0..4 {
                        self.city.finance_action(finance::Action::TaxUp).unwrap();
                    }
                }
            }
            while self.city.day() < [282, 13, 18, 50][page] {
                self.city.step();
            }
            assert!(!self.city.world.finance.unlimited);
            self.camera.target = point(pos(51, 46));
            self.camera.radius = 20.;
        }
        if name == "vale_guild" || name == "vale_cave" || name == "vale_bounty" {
            self.city = City::new(46, [36, 12, 16, 30, 24]);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            self.city
                .place_service(a + 2 - 2 * SIDE, services::Kind::Guild)
                .unwrap();
            self.city.association_policy(true);
            self.city.toggle_contracts();
            if name == "vale_guild" {
                self.city.defense_action(0, DefenseAction::Threats).unwrap();
            }
            for _ in 0..7 * 720 {
                self.city.step();
                if self.city.world.wilds.ruins.first().is_some_and(|r| {
                    r.mission.mapped == 2 || (r.beasts >= 2 && r.company.is_some())
                }) {
                    break;
                }
            }
            self.breach_command(breach::Command::Page(breach::Tab::Frontiers));
            if name == "vale_bounty" {
                self.city.toggle_contracts();
                self.city.toggle_bounties();
                self.city.defense_action(0, DefenseAction::Threats).unwrap();
                for _ in 0..9 * 720 {
                    self.city.step();
                    if self
                        .city
                        .world
                        .wilds
                        .board
                        .active
                        .as_ref()
                        .is_some_and(|b| b.position + 1 == b.route.len())
                    {
                        break;
                    }
                }
                assert!(self.city.world.wilds.board.active.is_some());
                self.breach_command(breach::Command::Ledger);
            }
            self.camera.target = point(self.city.world.wilds.ruins[0].at) + V::Y * 0.8;
            self.camera.radius = 9.;
            self.camera.yaw = 0.18;
            self.camera.pitch = 0.48;
            self.zoom = self.camera.radius;
            self.refresh();
        }
        if name == "vale_associations" {
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            use services::Kind::*;
            for (x, k) in [(0, Temple), (2, Guild), (5, Forge), (8, Library)] {
                self.city.place_service(a + x - k.size() * SIDE, k).unwrap();
            }
            self.city.association_policy(false);
            self.city.association_policy(true);
            for _ in 0..30 * 720 {
                self.city.step();
            }
            self.tray = 43;
            self.camera.target = point(a + 3 - SIDE) + V::Y;
            self.camera.radius = 12.;
            self.camera.yaw = 0.18;
            self.camera.pitch = 0.46;
            self.zoom = self.camera.radius;
            self.refresh();
        }
        if let Some(page) = [
            "vale_peoples",
            "vale_magic",
            "vale_festival_rites",
            "vale_neighbors",
            "vale_allies",
            "vale_frontier",
        ]
        .iter()
        .position(|n| *n == name)
        {
            self.tray = 27 + page as u8;
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            if page < 3 {
                use services::Kind::*;
                for (x, k) in [
                    (0, Temple),
                    (2, Guild),
                    (5, Forge),
                    (8, Library),
                    (10, Academy),
                ] {
                    self.city.place_service(a + x - k.size() * SIDE, k).unwrap();
                }
            } else if page == 5 {
                self.city
                    .place_estate(a + 6 - 4 * SIDE, CastleKind::Citadel)
                    .unwrap();
            }
            while self.city.day() < 4 {
                self.city.step();
            }
            self.city.trade_action(a, TradeAction::Gate).unwrap();
            if page == 1 {
                self.city.utility_action(a, UtilityAction::Source).unwrap();
                self.city.mana_action().unwrap();
                self.city.mana_action().unwrap();
            }
            if page == 2 {
                self.city.rites_action().unwrap();
            }
            if page == 4 {
                self.city.alliance_action(alliances::Action::Sign).unwrap();
            }
            while self.city.day() < if page == 2 { 6 } else { 32 } {
                self.city.step();
            }
            if page == 3 {
                self.city.circuit_order();
                for _ in 0..72 {
                    self.city.step();
                }
            }
            if page == 5 {
                for act in [
                    frontier::Action::Enable,
                    frontier::Action::Objective,
                    frontier::Action::March,
                ] {
                    self.city.frontier_action(act).unwrap();
                }
                for _ in 0..3 * 720 {
                    self.city.step();
                }
            }
            assert!(!self.city.world.finance.unlimited);
            self.selected = self.city.world.finance.households.keys().next().copied();
            self.camera.target = point(pos(50, 45));
            self.camera.radius = 22.;
        }
        if let Some(index) = [
            "vale_production",
            "vale_regional",
            "vale_enterprises",
            "vale_budgets",
            "vale_cycles",
        ]
        .iter()
        .position(|n| *n == name)
        {
            self.tray = 22 + index as u8;
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.author(creator::Action::Village, a, a).unwrap();
            while self.city.day() < 4 {
                self.city.step();
            }
            self.city.trade_action(a, TradeAction::Gate).unwrap();
            self.city.textile_policy(false);
            while self.city.day() < 40 {
                self.city.step();
            }
            if index == 3 {
                self.city.budget_action(budgets::Action::Roads).unwrap();
            }
            if index == 4 {
                for action in [
                    finance::Action::Trade,
                    finance::Action::Bond,
                    finance::Action::Bond,
                ] {
                    self.city.finance_action(action).unwrap();
                }
            }
            while self.city.day() < 46 {
                self.city.step();
            }
            assert!(!self.city.world.finance.unlimited);
            self.selected = Some(pos(57, 47));
            self.camera.target = point(pos(53, 46));
            self.camera.radius = 19.;
        }
        if name == "vale_households" {
            self.tray = 13;
            while self.city.day() < 3 {
                self.city.step();
            }
            self.selected = self.city.world.finance.households.keys().next().copied();
        }
        if name == "vale_competition" {
            self.tray = 14;
            while self.city.day() < 3 {
                self.city.step();
            }
            self.selected = self.city.world.finance.households.keys().next().copied();
        }
        if matches!(name, "vale_hearings" | "vale_alerts") {
            self.tray = if name == "vale_hearings" { 15 } else { 0 };
            self.selected = None;
            while self.city.day() < 2 {
                self.city.step();
            }
        }
        if name == "vale_campaign" {
            self.city = campaign::ordinary_campaign().unwrap().0;
            for _ in 0..330 {
                self.city.step();
            }
            self.tray = 8;
            self.goals = 5;
            self.camera.target = point(pos(91, 46));
            self.camera.radius = 27.;
        }
        if name == "vale_ages" {
            self.tray = 8;
            self.goals = 8;
            self.city.project(10, None);
            self.city.legacy_action(legacy::Action::Tradition).unwrap();
        }
        if name == "vale_journals" {
            self.tray = 12;
            while self.city.day() < 15 {
                self.city.step();
            }
            self.selected = self.city.world.finance.households.keys().next().copied();
        }
        if name == "vale_wonders" {
            self.city = legacy::legacy_trial().unwrap();
            self.camera.target = point(pos(66, 11));
            self.camera.radius = 22.;
            self.camera.pitch = 0.49;
            self.camera.yaw = -0.16;
        }
        if name == "vale_finance" {
            self.city.project(3, None);
            self.tray = 6;
            self.selected = self.city.world.finance.households.keys().next().copied();
        }
        if matches!(name, "vale_lane" | "vale_evening") {
            self.camera.radius = 7.;
            self.camera.pitch = 0.33;
            self.camera.yaw = 1.49;
            self.camera.target = point(tile(53, 48).unwrap())
        }
        if matches!(name, "vale_market" | "vale_lanterns") {
            self.camera.target = point(pos(53, 48)) + V::Y * 0.58;
            self.camera.radius = 4.6;
            self.camera.yaw = 1.49;
            self.camera.pitch = 0.11;
        }
        if matches!(name, "vale_court" | "vale_festival") {
            self.camera = view::market_view(self).expect("Developed market court");
        }
        if name == "vale_mill" {
            self.camera = view::mill_view(self).expect("Developed windmill");
        }
        if name == "vale_spires" {
            self.camera.target = point(pos(51, 33)) + V::Y * 3.63;
            self.camera.radius = 20.5;
            self.camera.yaw = -0.36;
            self.camera.pitch = 0.226;
        }
        if matches!(name, "vale_capital" | "vale_moonbridge") {
            self.camera.target = point(pos(40, 46)) + V::new(0., 1.05, -0.5);
            self.camera.radius = 27.;
            self.camera.yaw = -0.8;
            self.camera.pitch = 0.278;
        }
        if name == "vale_banks" {
            self.camera.target = point(pos(28, 48)) + V::Y * 0.7;
            self.camera.radius = 17.;
            self.camera.yaw = -0.47;
            self.camera.pitch = 0.23;
        }
        if name == "vale_plan" {
            self.tray = 1;
            self.tool = Road;
            self.camera.pitch = 0.405;
            self.camera.radius = 25.;
            self.camera.yaw = 0.39;
            self.camera.target = point(tile(46, 52).unwrap());
        }
        self.access.immersive = matches!(
            name,
            "vale_capital"
                | "vale_spires"
                | "vale_mill"
                | "vale_moonbridge"
                | "vale_festival"
                | "vale_court"
        );
        self.zoom = self.camera.radius;
        self.refresh();
        self.hover = None;
        if name == "vale_plan" {
            self.stroke = tile(42, 53);
            self.hover = tile(52, 53)
        }
        if name == "vale_gables" {
            self.access.immersive = true;
            self.camera.target = point(pos(50, 49)) + V::Y * 1.21;
            self.camera.radius = 4.65;
            self.camera.yaw = -2.11;
            self.camera.pitch = 0.135;
            self.zoom = self.camera.radius;
        }
        if let Some(stage) = name.strip_prefix("vale_trades_") {
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            self.city.edit(a, a + 25, Road);
            self.city.edit(a + SIDE, a + 2 * SIDE + 3, Commerce);
            self.city.edit(a + SIDE + 4, a + 2 * SIDE + 9, Industry);
            self.city.edit(a + SIDE + 10, a + 3 * SIDE + 24, Homes);
            self.city.edit(a + 10 - 2 * SIDE, a + 24 - SIDE, Homes);
            let days = if stage == "early" { 2 } else { 38 };
            for _ in 0..720 * days {
                self.city.step();
            }
            if stage == "closed" || stage == "reuse" {
                self.city.finance_action(finance::Action::Trade).unwrap();
                for _ in 0..720 * 80 {
                    self.city.step();
                }
                if stage == "reuse" {
                    self.city.finance_action(finance::Action::Hiring).unwrap();
                    for _ in 0..720 {
                        self.city.step();
                    }
                }
            }
            self.tray = 0;
            self.access.immersive = true;
            self.camera.target = point(a + 4 + SIDE) + V::Y * 1.1;
            self.camera.radius = 13.4;
            self.camera.yaw = 2.97;
            self.camera.pitch = 0.36;
            self.zoom = self.camera.radius;
            self.refresh();
        }
        if let Some(stage) = name.strip_prefix("vale_block_") {
            self.city = City::new(self.city.world.seed, self.city.capacity);
            let a = pos(44, 46);
            if stage == "before" || stage == "renewed" {
                self.city.author(creator::Action::Village, a, a).unwrap();
                self.city.edit(a, a + 6, Road);
                self.city.finance_action(finance::Action::Markets).unwrap();
                self.city.finance_action(finance::Action::Hiring).unwrap();
                self.city.development_policy();
                let days = if stage == "before" { 2 } else { 330 };
                for _ in 0..720 * days {
                    self.city.step();
                }
            } else {
                self.city.edit(a, a + 14, Road);
                self.city.edit(a + SIDE, a + 2 * SIDE + 6, Homes);
                for _ in 0..720 {
                    self.city.step();
                }
                // Give alternate homes the same savings shock, keeping
                // pooled household cash constant in this review fixture.
                let accounts = &mut self.city.world.finance.households;
                let mut pool = 0;
                for (&id, account) in accounts.iter_mut() {
                    if id % 2 == 0 {
                        pool += std::mem::take(&mut account.cash);
                    }
                }
                accounts.values_mut().last().unwrap().cash += pool;
                self.city.development_policy();
                let days = match stage {
                    "worn" => 5,
                    "vacant" => 8,
                    _ => 12,
                };
                for _ in 0..720 * days {
                    self.city.step();
                }
            }
            self.tray = 0;
            self.access.immersive = true;
            self.camera.target = point(a + 3 + SIDE) + V::Y * 1.1;
            self.camera.radius = 10.4;
            self.camera.yaw = 2.92;
            self.camera.pitch = 0.36;
            self.zoom = self.camera.radius;
            self.refresh();
        }
        if name == "vale_faces" {
            self.access.immersive = true;
            self.hover = tile(50, 48);
            self.camera = view::resident_view(self).expect("populated street");
            self.hover = None;
            self.zoom = self.camera.radius;
        }
        if name == "vale_pasture" {
            self.access.immersive = true;
            self.camera = view::pasture_view(self).expect("working pasture");
            self.zoom = self.camera.radius;
        }
        if name == "vale_hill"
            || name.starts_with("vale_walk")
            || matches!(name, "vale_return" | "vale_heir")
        {
            self.access.immersive = true;
            let id = view::garden_home(self);
            if name == "vale_heir" {
                self.city.project(365 * 31, None);
                assert!(
                    view::roof_date(&self.city, id).is_some(),
                    "Expected inherited roof at {id}"
                );
            }
            let site = &self.city.world.plots[&id];
            let cells = site.cells(id);
            let x = (point(cells[0]).x + point(*cells.last().unwrap()).x) * 0.5;
            let road = point(site.front);
            if name == "vale_hill" {
                self.camera = Camera {
                    target: point(pos(29, 48)) + V::Y * 0.59,
                    yaw: -0.66,
                    pitch: 0.478,
                    radius: 28.5,
                };
            } else {
                let t = if matches!(name, "vale_return" | "vale_heir") {
                    1.
                } else {
                    name[9..].parse::<u32>().unwrap() as f32 / 19.
                };
                let progress = t * (2. - t);
                let eye = V::new(
                    x - 12. + 8.17 * progress,
                    1.62,
                    road.z - 0.12 - 0.55 * progress,
                );
                let turn = t * t * (3. - 2. * t);
                let target = V::new(x, 1.42 + 0.48 * turn, road.z + 2. * turn);
                let delta = eye - target;
                self.camera = Camera {
                    target,
                    yaw: delta.x.atan2(delta.z),
                    pitch: (delta.y / delta.length()).asin(),
                    radius: delta.length(),
                };
            }
            self.zoom = self.camera.radius;
        }
        if name == "vale_ride" {
            self.camera.yaw = -std::f32::consts::FRAC_PI_2;
            self.hover = tile(36, 48);
            self.mount();
        }
    }
}

#[test]
fn dated_tiles_follow_the_deed() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_walk19");
    let id = view::garden_home(&g);
    let entrance = g.city.door(id);
    let aim = g.camera.target;
    assert_eq!(view::roof_date(&g.city, id), None);
    g.capture("vale_heir");
    let date = view::roof_date(&g.city, id).unwrap();
    assert!(date <= g.city.day());
    assert_eq!(entrance, g.city.door(id));
    assert_eq!(aim, g.camera.target);
    let state = g.city.encode().unwrap();
    g.city.restore(&state).unwrap();
    assert_eq!(Some(date), view::roof_date(&g.city, id));
}
#[test]
fn village_approach_retains_the_front_door() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_walk19");
    let id = view::garden_home(&g);
    let door = g.city.door(id).unwrap();
    assert!(g
        .city
        .route_step(tile(36, 48).unwrap(), door, false)
        .is_some());
    assert!(!view::occluders(&g).contains(&id));
    let aim = g.camera.target;
    let state = g.city.encode().unwrap();
    g.capture("vale_spires");
    g.city.restore(&state).unwrap();
    assert_eq!(view::garden_home(&g), id);
    assert_eq!(g.city.door(id), Some(door));
    g.capture("vale_return");
    assert_eq!(g.camera.target, aim);
}
#[test]
fn court_view_uses_built_properties() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    assert!(view::market_view(&g).is_none());
    assert!(view::mill_view(&g).is_none());
    g.capture("vale_capital");
    assert!(view::mill_view(&g).is_some());
    assert!(g
        .city
        .world
        .lots
        .iter()
        .all(|(&id, l)| !river_tile(id) || matches!(l.kind, Road | Stone)));
    assert!((14..=61).any(|x| river_tile(tile(x, 48).unwrap())));
    g.capture("vale_court");
    g.hidden = view::occluders(&g);
    assert!(view::buildings(&g).0.iter().any(|v| v[3] == 21.));
}
#[test]
fn staffed_landmarks() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_landmarks");
    assert_eq!(g.city.world.services.sites.len(), services::ALL.len());
}
#[test]
fn site_controls_preserve_unclaimed_neighbors() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_services");
    assert_eq!(g.city.world.services.sites.len(), 4);
    panel::draw(&mut g);
    assert_eq!(
        g.buttons
            .iter()
            .filter(|(rect, b)| rect[0] < 640. && matches!(b, Facility(_)))
            .count(),
        services::ALL.len()
    );
    let a = tile(63, 60).unwrap();
    g.city.edit(a, a + 4, Homes);
    g.act(Facility(services::Kind::Library));
    g.commit(a, a);
    assert_eq!(g.city.service_at(a), Some(a));
    assert!(g.city.world.lots.contains_key(&(a + 4)));
    g.act(Tool(Erase));
    g.commit(a + 1, a + 1);
    assert!(g.city.service_at(a).is_none());
    g.act(Undo);
    assert_eq!(g.city.service_at(a), Some(a));
}

#[test]
fn household_reports_keep_the_selected_home_visible() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_population");
    let home = g.selected.unwrap();
    assert!(!g.city.world.finance.unlimited);
    g.act(Tray(13));
    for i in 16..=21 {
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| matches!(b,Tray(t) if *t==i)));
        g.act(Tray(i));
        assert_eq!(g.selected, Some(home));
        assert!(!view::occluders(&g).contains(&home));
    }
}
#[test]
fn community_and_frontier_controls() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    for (i, name) in [
        "vale_peoples",
        "vale_magic",
        "vale_festival_rites",
        "vale_neighbors",
        "vale_allies",
        "vale_frontier",
    ]
    .iter()
    .enumerate()
    {
        g.capture(name);
        assert_eq!(g.tray, 27 + i as u8);
        panel::draw(&mut g);
        assert!(g.city.world.finance.cash > 0);
    }
    g.act(March(frontier::Action::Truce));
    assert!(g.city.frontier_lines()[0].contains("Treaty"));
    g.act(Tray(9));
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| matches!(b, Tray(27))));
    g.act(Tray(27));
    panel::draw(&mut g);
    assert!(g.buttons.iter().any(|(_, b)| matches!(b, Tray(43))));
    g.act(Tray(43));
    panel::draw(&mut g);
    for public in [true, false] {
        assert!(g
            .buttons
            .iter()
            .any(|(_, b)| matches!(b,Association(p) if *p==public)));
        g.act(Association(public));
    }
    assert!(g.city.world.associations.grants && g.city.world.associations.dues);
}
#[test]
fn paid_economy_navigation() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_cycles");
    assert_eq!(g.tray, 26);
    assert!(g.city.cycle_lines()[0].contains("Credit crisis"));
    let firm = g.selected.unwrap();
    let before = g.city.world.finance.cash;
    g.act(BridgeAid);
    assert_eq!(g.city.world.finance.cash, before - 200);
    for i in 23..=26 {
        g.act(Tray(22));
        panel::draw(&mut g);
        assert!(g.buttons.iter().any(|(_, b)| matches!(b,Tray(n) if *n==i)));
        g.act(Tray(i));
        assert_eq!(g.selected, Some(firm));
        assert!(!view::occluders(&g).contains(&g.city.root(firm)));
    }
}
#[test]
fn civic_choices_share_one_free_build_save() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("vale_hearings");
    assert_eq!(g.tray, 15);
    assert!(g.city.event_prompt().is_some());
    g.act(Goal(ambitions::Action::EventB));
    assert_eq!(g.city.rulings(), 1);
    g.act(Tray(13));
    g.act(Council(society::Action::Welcome));
    assert!(g.city.household_happiness().is_some());
    g.act(Tray(12));
    g.act(Hours);
    assert!(g.city.world.economy.short_shifts);
    g.act(Tray(14));
    g.act(Money(finance::Action::FairPrice));
    assert!(g.city.competition_lines(None)[0].contains("Fixed"));
    g.act(GoalsPage(8));
    g.act(Legacy(legacy::Action::Tradition));
    assert!(g
        .city
        .age_lines()
        .iter()
        .any(|line| line.contains("Guilds")));
    let bytes = g.city.encode().unwrap();
    g.city.project(10, None);
    let expected = g.city.encode().unwrap();
    g.city.restore(&bytes).unwrap();
    g.city.project(10, None);
    assert_eq!(expected, g.city.encode().unwrap());
}
