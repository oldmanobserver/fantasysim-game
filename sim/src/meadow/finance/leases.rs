//! Optional municipal ground leases belong to a single unit, never a column.
use super::*;
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Lease {
    rate: i64,
    #[serde(default)]
    deposit: i64,
    #[serde(default)]
    arrears: i64,
    #[serde(default)]
    defaulted: bool,
    paid: i64,
    total: i64,
    waived: i64,
}
// Pedestrian districts are keyed by their smallest road ID, so districts
// reaching the surface have a surface key, even after a stair detour.
fn accessible(plot: &Plot, network: &[Id]) -> bool {
    network[plot.front as usize] < PLANE
}
impl Lease {
    pub(in crate::meadow) fn defaulted(&self) -> bool {
        self.defaulted
    }
}
impl Finance {
    pub(super) fn collect_rent(
        &mut self,
        plots: &BTreeMap<Id, Plot>,
        network: &[Id],
        days: i64,
    ) -> i64 {
        let mut collected = 0;
        for (&id, contract) in &mut self.leases {
            let commercial = self.firms.contains_key(&id);
            let Some(home) = self
                .households
                .get_mut(&id)
                .or_else(|| self.firms.get_mut(&id))
            else {
                continue;
            };
            let due = if contract.defaulted {
                0
            } else {
                contract.rate * days
            };
            if !accessible(&plots[&id], network) {
                contract.paid = 0;
                contract.waived += due;
                continue;
            }
            let paid = (due + contract.arrears).min(home.cash.max(0));
            home.cash -= paid;
            contract.paid = paid;
            contract.total += paid;
            collected += paid;
            if commercial {
                contract.arrears += due - paid;
                if !contract.defaulted && contract.arrears >= 3 * contract.rate {
                    // Deposit cash was posted on signing. Applying it is a
                    // change in liability, never a second treasury receipt.
                    contract.defaulted = true;
                    contract.arrears -= contract.deposit;
                    contract.total += contract.deposit;
                    contract.deposit = 0;
                }
            } else {
                contract.waived += due - paid;
            }
        }
        self.leases.retain(|_, l| !l.defaulted || l.arrears > 0);
        collected
    }
}
impl City {
    fn lease_home(&self, id: Id) -> bool {
        (self.world.finance.households.contains_key(&id)
            || self.world.finance.firms.contains_key(&id))
            && self.world.lots.get(&id).is_some_and(|lot| {
                matches!(lot.kind, Homes | Farms | Industry | Commerce) && lot.built()
            })
            && self.world.plots.contains_key(&id)
    }
    pub(super) fn valid_leases(&self) -> bool {
        let f = &self.world.finance;
        f.leases.iter().all(|(&id, l)| {
            self.lease_home(id)
                && (1..=3).contains(&l.rate)
                && l.deposit
                    == if f.firms.contains_key(&id) && !l.defaulted {
                        l.rate
                    } else {
                        0
                    }
                && (0..=LIMIT).contains(&l.arrears)
                && (!l.defaulted || l.arrears > 0)
                && (l.arrears == 0 || f.firms.contains_key(&id))
                && (0..=LIMIT).contains(&l.total)
                && (0..=LIMIT).contains(&l.waived)
                && (0..=l.total).contains(&l.paid)
                && l.total + l.waived + l.arrears
                    <= f.through.saturating_mul(3).min(LIMIT as u64) as i64
        })
    }
    pub fn lease_rate(&mut self, selected: Option<Id>, rate: i64) -> &'static str {
        let Some(id) = selected
            .filter(|&i| i < SIZE)
            .map(|i| self.root(i))
            .filter(|&id| self.lease_home(id))
        else {
            return "Inspect a finished home or business with accounts.";
        };
        if rate > 0
            && self
                .world
                .finance
                .housing
                .as_ref()
                .is_some_and(|m| m.owns(id) || m.invested(id))
        {
            return "A local family owns this home.";
        }
        if !(0..=3).contains(&rate) {
            return "Choose a daily rate of 0 to 3 crowns.";
        }
        // Shops post a refundable one-day bond with the municipality. Repricing
        // moves only the difference. A failed refund leaves the lease intact.
        let f = &self.world.finance;
        if f.leases.get(&id).is_some_and(|l| l.arrears > 0) {
            return "Settle overdue rent before changing the lease.";
        }
        let posted = f.leases.get(&id).map_or(0, |l| l.deposit);
        let deposit = if f.firms.contains_key(&id) { rate } else { 0 };
        let change = deposit - posted;
        if let Some(a) = f.firms.get(&id) {
            if a.cash < change || f.cash + change > LIMIT {
                return "Business cannot post the rent deposit.";
            }
            if f.cash < -change || a.cash - change > LIMIT {
                return "Deposit refund pending municipal funds.";
            }
        }
        self.checkpoint();
        let f = &mut self.world.finance;
        if let Some(a) = f.firms.get_mut(&id) {
            a.cash -= change;
            f.cash += change;
        }
        if rate > 0 {
            if let Some(m) = &mut self.world.finance.housing {
                m.remove(id);
            }
        }
        let contracts = &mut self.world.finance.leases;
        if rate == 0 {
            contracts.remove(&id);
            "Lease ended for this unit."
        } else {
            let lease = contracts.entry(id).or_default();
            lease.rate = rate;
            lease.deposit = deposit;
            "Rent starts at the next settlement. Lost access waives rent."
        }
    }
    pub fn lease_lines(&self, selected: Option<Id>) -> Vec<String> {
        let f = &self.world.finance;
        let Some(site) = selected.filter(|&i| i < SIZE) else {
            return vec![
                "Inspect a home or business.".into(),
                "Choose its daily rent here.".into(),
                "Each floor has its own lease.".into(),
                "Allow a day for new accounts.".into(),
            ];
        };
        let mut lines = vec![format!(
            "Address {}, {}    Town leases {}",
            site % SIDE,
            site % PLANE / SIDE,
            f.leases.len()
        )];
        for (i, label) in ["Surface", "Mine", "Canopy", "Loft"]
            .into_iter()
            .enumerate()
        {
            let id = self.root(site % PLANE + i as Id * PLANE);
            let mark = if i == floor(site) as usize { ">" } else { " " };
            if !self.lease_home(id) {
                lines.push(format!("{mark} {label}    No active account"));
                continue;
            }
            let access = if accessible(&self.world.plots[&id], &self.network) {
                "Open"
            } else {
                "No access"
            };
            lines.push(format!(
                "{mark} {label}   {access}   {} crowns",
                f.households
                    .get(&id)
                    .or_else(|| f.firms.get(&id))
                    .unwrap()
                    .cash
            ));
            if let Some(l) = f.leases.get(&id) {
                lines.push(format!("    Rent {} / day    Last paid {}", l.rate, l.paid));
                lines.push(format!("    Paid {}    Waived {}", l.total, l.waived));
                if l.arrears > 0 {
                    lines.push(format!(
                        "    {} / {} due",
                        if l.defaulted { "Default" } else { "Late" },
                        l.arrears
                    ));
                }
                if l.deposit > 0 {
                    let crew = self
                        .world
                        .economy
                        .residents
                        .values()
                        .filter(|r| r.job == Some(id))
                        .count();
                    let stock = self
                        .world
                        .economy
                        .production
                        .lots
                        .values()
                        .filter(|l| l.owner == id)
                        .map(|l| u64::from(l.units))
                        .sum::<u64>();
                    lines.push(format!(
                        "    Deposit {} / Crew {crew} / Stock {stock}",
                        l.deposit
                    ));
                }
            } else {
                lines.push("    No lease".into());
            }
        }
        lines.extend(
            [
                "Only the marked unit changes.",
                "Food and tax come first.",
                "Lost access waives rent.",
                "Firms default at 3 days due.",
            ]
            .map(String::from),
        );
        lines
    }
}
#[test]
fn paid_leases_isolate_cut_canopy() -> Result<(), String> {
    use Build::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let gate = tile(48, 48).unwrap();
    let home = gate + SIDE;
    for level in 0..3 {
        let stair = gate + level * PLANE;
        if level > 0 {
            c.build_layer(stair, stair, Stairs)?;
            c.build_layer(stair, stair, Lift)?;
            c.build_layer(
                stair + SIDE,
                stair + SIDE,
                if level == 1 { Dig } else { Deck },
            )?;
        } else {
            c.edit(stair, stair, Road);
        }
        assert_eq!(
            c.edit_zone(
                stair + SIDE,
                stair + SIDE,
                Homes,
                ZoneRule {
                    vertical: 2,
                    ..Default::default()
                }
            ),
            1
        );
    }
    let advance = |town: &mut City| {
        let day = town.day();
        while town.day() == day {
            town.step();
        }
    };
    advance(&mut c);
    for level in 0..3 {
        let id = home + level * PLANE;
        assert!(c.lease_home(id));
        c.lease_rate(Some(id), 1 + i64::from(level));
    }
    let mut control = c.clone();
    control.world.finance.leases.clear();
    advance(&mut c);
    advance(&mut control);
    assert_eq!(c.world.finance.cash, control.world.finance.cash + 6);
    for level in 0..3 {
        let id = home + level * PLANE;
        assert_eq!(
            c.world.finance.households[&id].cash + i64::from(level) + 1,
            control.world.finance.households[&id].cash
        );
    }
    let top = gate + 2 * PLANE;
    c.build_layer(top, top, Stairs)?;
    assert!(!c.links(top, true).is_empty());
    assert!(c
        .lease_lines(Some(top + SIDE))
        .iter()
        .any(|l| l.contains("Canopy   No access")));
    c.restore(&c.encode()?)?;
    advance(&mut c);
    let leases = &c.world.finance.leases;
    assert_eq!(
        (
            leases[&home].total,
            leases[&(home + PLANE)].total,
            leases[&(top + SIDE)].total
        ),
        (2, 4, 3)
    );
    assert_eq!(leases[&(top + SIDE)].waived, 3);
    c.build_layer(top, top, Stairs)?;
    advance(&mut c);
    assert_eq!(c.world.finance.leases[&(top + SIDE)].total, 6);
    assert!(c.valid_finance() && !c.world.finance.unlimited && c.world.finance.cash > 0);
    c.edit(top + SIDE, top + SIDE, Erase);
    assert_eq!(c.world.finance.leases.len(), 2);
    assert!(c.undo(false));
    assert_eq!(c.world.finance.leases.len(), 3);
    Ok(())
}

#[test]
fn workshop_pays_its_own_municipal_lease() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 3 {
        c.step();
    }
    let shop = *c
        .world
        .finance
        .firms
        .keys()
        .find(|&&id| c.world.lots[&id].kind == Commerce && c.world.finance.firms[&id].cash > 3)
        .unwrap();
    let balances = |c: &City| (c.world.finance.cash, c.world.finance.firms[&shop].cash);
    let (treasury, firm) = balances(&c);
    for rate in [2, 2, 3, 1, 0, 2] {
        c.lease_rate(Some(shop), rate);
        assert_eq!(balances(&c), (treasury + rate, firm - rate));
        c.restore(&c.encode()?)?;
    }
    assert!(c
        .lease_lines(Some(shop))
        .iter()
        .any(|s| s.contains("Deposit 2")));
    while c.day() < 4 {
        c.step();
    }
    assert_eq!(c.world.finance.leases[&shop].paid, 2);
    c.restore(&c.encode()?)?;
    assert!(c.valid_finance());
    assert!(c
        .lease_lines(Some(shop))
        .iter()
        .any(|s| s.contains("Rent 2")));
    Ok(())
}
#[test]
fn shop_bond_offsets_arrears_once_then_receivers_settle() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 3 {
        c.step();
    }
    let id = *c
        .world
        .finance
        .firms
        .keys()
        .find(|&&id| c.world.lots[&id].kind == Commerce && c.world.finance.firms[&id].cash > 3)
        .unwrap();
    c.lease_rate(Some(id), 2);
    let f = &mut c.world.finance;
    f.firms.get_mut(&id).unwrap().cash = 0;
    let plots = &c.world.plots;
    assert_eq!(f.collect_rent(plots, &c.network, 3), 0);
    assert!(f.leases[&id].defaulted());
    assert_eq!(f.leases[&id].arrears, 4);
    assert_eq!(f.collect_rent(plots, &c.network, 2), 0);
    assert_eq!(f.leases[&id].arrears, 4);
    f.firms.get_mut(&id).unwrap().cash = 7;
    assert_eq!(f.collect_rent(plots, &c.network, 1), 4);
    assert!(!f.leases.contains_key(&id));
    assert_eq!(f.collect_rent(plots, &c.network, 1), 0);
    assert_eq!(f.firms[&id].cash, 3);
    Ok(())
}

impl City {
    /// The selected unit's ledger only. A vacant unit must never inherit a
    /// neighbouring account or fall back to the first business in town.
    pub fn unit_statement(&self, id: Id) -> Vec<String> {
        let f = &self.world.finance;
        let b = &self.world.banking;
        let (a, debt, detail) = if let Some(a) = f.firms.get(&id) {
            (
                a,
                b.firm_debt(id),
                vec![
                    format!("Sales {}   Payroll {}", a.sales, a.wages),
                    format!("Costs {}   Levy {}", a.overhead, a.levy),
                    format!("Net profit {:+}", a.profit()),
                ],
            )
        } else if let Some(a) = f.households.get(&id) {
            (
                a,
                b.household_debt(id),
                vec![
                    format!("Wages {}   Spent {}", a.wages, a.sales),
                    format!("Levy {}", a.levy),
                ],
            )
        } else {
            return vec![];
        };
        let mut lines = vec![
            format!("Cash {}   Property value {}", a.cash, a.value),
            format!("Latest settlement   Day {}   Crowns", f.through),
        ];
        lines.extend(detail);
        if debt > 0 {
            lines.push(format!("Loan balance {debt} crowns"));
        }
        if let Some(l) = f.leases.get(&id) {
            lines.push(format!("Rent {}/day   Last paid {}", l.rate, l.paid));
            if l.deposit > 0 {
                lines.push(format!("Lease deposit {} crowns", l.deposit));
            }
            if l.arrears > 0 {
                let state = if l.defaulted { "Default" } else { "Late" };
                lines.push(format!("{state}   {} crowns in arrears", l.arrears));
            }
        }
        lines
    }
}

#[test]
fn inspector_statement_isolates_lease_and_net_of_one_unit() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let at = tile(44, 46).unwrap();
    c.author(creator::Action::Village, at, at)?;
    while c.day() < 3 {
        c.step();
    }
    let id = *c
        .world
        .finance
        .firms
        .iter()
        .find(|(_, a)| a.cash > 3)
        .unwrap()
        .0;
    c.lease_rate(Some(id), 2);
    let before = c.encode()?;
    let lines = c.unit_statement(id);
    let firm = &c.world.finance.firms[&id];
    assert!(lines.contains(&format!("Net profit {:+}", firm.profit())));
    assert!(lines.contains(&"Lease deposit 2 crowns".to_string()));
    let home = *c.world.finance.households.keys().next().unwrap();
    assert!(!c
        .unit_statement(home)
        .iter()
        .any(|s| s.contains("profit") || s.contains("deposit")));
    assert!(c.unit_statement(SIZE).is_empty());
    assert_eq!(before, c.encode()?);
    Ok(())
}
