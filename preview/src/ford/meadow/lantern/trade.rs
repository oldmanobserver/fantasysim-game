//! Keep Copperdeep customs separate from the regional freight simulation.
use super::*;

type Board = Canvas<Button>;

pub(super) fn draw(c: &mut Board, g: &Meadow) {
    let menu = &g.lantern;
    let map = menu.look || menu.editing;
    if g.city.region_independent() {
        regional(c, &g.city, map);
        return;
    }
    let ledger = g.city.trade_info(g.selected.unwrap_or_default());
    c.text(922., 81., 2, "Customs ledger", GOLD);
    for (i, line) in ledger.iter().enumerate() {
        c.fitted(922., 114. + 21. * i as f32, 328., 0, line, WHITE);
    }
    if !map {
        if let Some(q) = &menu.query {
            receipts(c, g, q);
        } else {
            controls(c, g);
        }
    }
    if let Some(Trade(action)) = menu.pending {
        review(c, g, action);
    } else {
        let lines = if menu.editing {
            match menu.trade {
                TradeAction::Gate => [
                    "Choose a road for customs.",
                    "Keep the depot on a separate tile.",
                ],
                TradeAction::Depot => [
                    "Choose a road for deliveries.",
                    "Keep the gate on a separate tile.",
                ],
                TradeAction::Shop => [
                    "Choose a completed shop.",
                    "Staff it to receive tools from porters.",
                ],
                _ => [
                    "Select a completed industrial site.",
                    "Review the forge contract before buying.",
                ],
            }
        } else {
            [
                "Duty is 5% of the cargo value.",
                "The Oak rebate cuts duty by 40%.",
            ]
        };
        c.text(
            922.,
            404.,
            1,
            if menu.editing {
                "Choose a site"
            } else {
                "Customs charges"
            },
            GOLD,
        );
        for (i, line) in lines.iter().enumerate() {
            c.fitted(922., 440. + i as f32 * 25., 328., 0, line, WHITE);
        }
        if !menu.editing {
            c.fitted(
                922.,
                490.,
                328.,
                0,
                "The guild charges another 2 crowns.",
                SOFT,
            );
        }
    }
}

fn regional(c: &mut Board, city: &City, map: bool) {
    let site = city.district_number();
    let districts = city.region_totals().0;
    c.text(922., 81., 2, "District supplies", GOLD);
    if let Some(line) = city.regional_stores(site) {
        c.fitted(922., 118., 328., 0, &line, WHITE);
    }
    c.text(922., 161., 1, "Last grain delivery", GOLD);
    let last = city.last_delivery(site);
    c.fitted(
        922.,
        198.,
        328.,
        0,
        last.as_deref().unwrap_or("No delivery recorded here."),
        WHITE,
    );
    c.text(922., 244., 1, "Local transport", GOLD);
    let crew = city.crew_report(site);
    let yard = city.yard_report(site);
    let lines = crew.iter().flatten().chain(&yard).take(4);
    if crew.is_none() && yard.is_empty() {
        c.fitted(
            922.,
            281.,
            328.,
            0,
            "No local crew or parked vehicle to show.",
            SOFT,
        );
    }
    for (i, line) in lines.enumerate() {
        c.fitted(922., 281. + i as f32 * 24., 328., 0, line, WHITE);
    }
    c.text(922., 397., 1, "Trade advice", GOLD);
    let advice = if districts < 2 {
        [
            "Only one district is settled.",
            "Explore the regional map for a new site.",
            "Connect roads across the shared edge.",
        ]
    } else {
        [
            "Choose another district on the map",
            "to see available aid and road repairs.",
            "Check freight records for delays.",
        ]
    };
    for (i, line) in advice.iter().enumerate() {
        c.fitted(922., 434. + i as f32 * 25., 328., 0, line, WHITE);
    }
    if map {
        return;
    }
    let grain = city.wagons();
    let incoming = grain.iter().filter(|w| w.to == site).count();
    let outgoing = grain.iter().filter(|w| w.from == site).count();
    c.fitted(
        245.,
        181.,
        626.,
        1,
        &format!("Map {}    /    {districts} settled districts", site + 1),
        GOLD,
    );
    c.fitted(
        245.,
        216.,
        626.,
        0,
        &format!("Grain shipments here     {incoming} inbound      {outgoing} outbound"),
        WHITE,
    );
    c.button(
        [245., 254., 301., 40.],
        "Regional map",
        Lantern(Regional),
        false,
    );
    c.button(
        [558., 254., 313., 40.],
        "Freight records",
        Lantern(FreightBook),
        false,
    );
    c.text(245., 324., 1, "Regional traffic", GOLD);
    c.fitted(
        245.,
        357.,
        626.,
        0,
        "Cargo or passengers     /     origin > destination     /     progress and delays",
        SOFT,
    );
    let traffic = city.traffic_lines();
    if traffic.is_empty() {
        c.text(245., 398., 0, "No active journeys.", WHITE);
    }
    for (i, line) in traffic.iter().enumerate() {
        c.fitted(245., 394. + i as f32 * 29., 626., 0, line, WHITE);
    }
}

fn controls(c: &mut Board, g: &Meadow) {
    use TradeAction::*;
    let t = &g.city.world.trade;
    c.text(245., 178., 1, "Copperdeep route", GOLD);
    for (i, (label, action, site)) in [
        ("Set gate", Gate, t.gate),
        ("Set depot", Depot, t.depot),
        ("Choose shop", Shop, t.shop),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 245. + i as f32 * 212.;
        c.button([x, 212., 202., 37.], label, Lantern(Trade(action)), false);
        let name = site.map_or_else(|| "Choose a site".into(), |id| g.city.street_address(id));
        c.fitted(x, 257., 200., 0, &name, SOFT);
    }
    for (i, (label, command)) in [
        ("Dispatch tools", Trade(Dispatch)),
        ("Find cargo", Locate),
        ("Search receipts", Search),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [245. + i as f32 * 212., 288., 202., 38.],
            label,
            Lantern(command),
            g.lantern.pending == Some(command),
        );
    }
    c.text(245., 352., 1, "Border and duties", GOLD);
    c.text(245., 455., 1, "Forge ownership", GOLD);
    for (i, (label, action)) in [
        (
            if t.border_closed() {
                "Open border"
            } else {
                "Close border"
            },
            Border,
        ),
        (
            if t.rebate_suspended() {
                "Restore Oak rebate"
            } else {
                "Suspend Oak rebate"
            },
            Treaty,
        ),
        ("Buy forge", Buy),
        ("Sell forge", Sell),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [
                245. + (i % 2) as f32 * 318.,
                387. + (i / 2) as f32 * 103.,
                308.,
                39.,
            ],
            label,
            Lantern(Trade(action)),
            g.lantern.pending == Some(Trade(action)),
        );
    }
    c.fitted(
        245.,
        542.,
        625.,
        0,
        "A staffed forge can fill its first order before the apprentice buys it.",
        SOFT,
    );
}

fn receipts(c: &mut Board, g: &Meadow, query: &str) {
    let hits = g.city.world.trade.lookup_trade(query);
    let start = g.lantern.offset;
    c.fitted(245., 179., 424., 1, &format!("Search   {query}_"), GOLD);
    c.button(
        [684., 173., 187., 36.],
        "Close search",
        Lantern(Page(Tab::Trade)),
        false,
    );
    c.text(
        245.,
        222.,
        0,
        "Type a name, gate, entry or treaty. Use Up and Down to scroll.",
        SOFT,
    );
    let count = hits.len();
    let summary = if count == 0 {
        "No matching customs assessments.".to_string()
    } else {
        format!(
            "Showing {} to {} of {count}    /    Newest first",
            start + 1,
            (start + 5).min(count)
        )
    };
    c.text(245., 260., 0, &summary, GOLD);
    for (i, line) in hits.iter().rev().skip(start).take(5).enumerate() {
        c.fitted(245., 300. + i as f32 * 45., 626., 0, line, WHITE);
    }
    c.text(
        245.,
        541.,
        0,
        "Enter or Esc returns to the customs controls.",
        SOFT,
    );
}

fn review(c: &mut Board, g: &Meadow, action: TradeAction) {
    use TradeAction::*;
    let t = &g.city.world.trade;
    let (title, a, b) = match action {
        Dispatch => (
            "Dispatch 12 tools?",
            "Mira will leave Copperdeep.",
            "Check the gate, depot and shop first.",
        ),
        Border if t.border_closed() => (
            "Open the border?",
            "Allow customs traffic again.",
            "Siege or dispute may still block entry.",
        ),
        Border => (
            "Close the border?",
            "Stop incoming customs traffic.",
            "This can also prevent visits.",
        ),
        Treaty if t.rebate_suspended() => (
            "Restore the Oak rebate?",
            "The next assessment uses 40% off.",
            "Duty falls from 15 to 9 crowns.",
        ),
        Treaty => (
            "Suspend the Oak rebate?",
            "The next assessment uses full duty.",
            "Duty rises from 9 to 15 crowns.",
        ),
        Buy => (
            "Buy this forge?",
            "The city pays the smith 600 crowns.",
            "The contract carries 90 in debt.",
        ),
        Sell => (
            "Sell this forge?",
            "The apprentice pays 600 crowns.",
            "Daily supply duties transfer with it.",
        ),
        _ => return,
    };
    c.fitted(922., 384., 328., 1, title, GOLD);
    c.fitted(922., 417., 328., 0, a, WHITE);
    c.fitted(922., 443., 328., 0, b, WHITE);
    if let (Buy, Some(id)) = (action, g.selected) {
        c.fitted(
            922.,
            469.,
            328.,
            0,
            &g.city.street_address(g.city.root(id)),
            SOFT,
        );
    }
    c.button([922., 521., 153., 39.], "Cancel", Lantern(Cancel), false);
    c.button([1084., 521., 166., 39.], "Apply", Lantern(Apply), true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls_for(g: &Meadow) -> Vec<Command> {
        let mut c = Canvas::new(1., 1.);
        draw(&mut c, g);
        c.buttons
            .into_iter()
            .filter_map(|(_, button)| match button {
                Lantern(cmd) => Some(cmd),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn independent_regions_only_offer_working_regional_tools() {
        let terrain = serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        let mut g = Meadow::new(&terrain);
        g.act(Lantern(Page(Tab::Trade)));
        let buttons = controls_for(&g);
        for &(action, _) in TRADE_ACTIONS.iter() {
            assert!(buttons.contains(&Trade(action)));
        }
        assert!(buttons.contains(&Search));
        g.act(Lantern(Search));
        assert!(controls_for(&g) == [Page(Tab::Trade)]);
        g.act(Lantern(Page(Tab::Trade)));
        g.city.found_region(province::Extent::Village);
        assert!(controls_for(&g) == [Regional, FreightBook]);
        g.act(Lantern(FreightBook));
        assert!(g.atlas.open);
        assert!(g.lantern.tab.is_none());
    }
}
