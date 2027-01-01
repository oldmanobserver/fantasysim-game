//! Copperdeep standing textile orders. Pay on delivery from private balances.
use super::*;
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub(super) struct Exchange {
    imports: bool,
    exports: bool,
    pub(super) bought: u64,
    pub(super) sold: u64,
    paid: u64,
    earned: u64,
    demand: u8,
    supply: u8,
    last_buy: Option<Id>,
    last_sale: Option<Id>,
}
impl Exchange {
    fn quotes(&self) -> (i64, i64) {
        (
            2 + i64::from(self.demand) / 2,
            12 - i64::from(self.supply) / 2,
        )
    }
    pub(super) fn valid(&self, ticks: u64) -> bool {
        self.demand <= 10
            && self.supply <= 10
            && self.bought <= ticks.saturating_mul(100)
            && self.sold <= ticks.saturating_mul(100)
            && self
                .last_buy
                .into_iter()
                .chain(self.last_sale)
                .all(|id| id < SIZE)
            && (self.bought.saturating_mul(2)..=self.bought.saturating_mul(7)).contains(&self.paid)
            && (self.sold.saturating_mul(7)..=self.sold.saturating_mul(12)).contains(&self.earned)
    }
}
impl City {
    pub fn textile_policy(&mut self, imports: bool) -> &'static str {
        self.checkpoint();
        let x = &mut self.world.textiles.exchange;
        let flag = if imports {
            &mut x.imports
        } else {
            &mut x.exports
        };
        *flag = !*flag;
        if *flag {
            "Standing order enabled. Check gate access."
        } else {
            "Standing order paused."
        }
    }
    fn exchange_net(&self) -> Option<Id> {
        if self.region_independent() || self.world.camp.is_some() {
            return None;
        }
        let gate = self.world.trade.gate?;
        let net = self.freight_net[gate as usize];
        (net != SIZE
            && !self.world.alliances.excluded(1)
            && !self.world.frontier.blocked()
            && !self.world.trade.closed
            && !self.world.society.embargo()
            && self.cart_open(gate))
        .then_some(net)
    }
    pub(super) fn buy_flax(&mut self, x: &mut Exchange, id: Id, net: Id) -> bool {
        if !x.imports || self.exchange_net() != Some(net) {
            return false;
        }
        let cost = x.quotes().0;
        let f = &mut self.world.finance;
        let Some(a) = f.firms.get_mut(&id).filter(|a| a.cash >= cost) else {
            return false;
        };
        a.cash -= cost;
        f.outside += cost;
        x.bought += 1;
        x.paid += cost as u64;
        x.last_buy = Some(id);
        x.demand = (x.demand + 3).min(10);
        true
    }
    pub(super) fn sell_coats(&mut self, t: &mut Textiles) {
        let x = &mut t.exchange;
        if let Some(net) = self
            .exchange_net()
            .filter(|_| x.exports && self.world.finance.exports)
        {
            for (&id, n) in &mut t.stock {
                if *n <= 1
                    || self.world.lots[&id].kind != Commerce
                    || self.freight_district(id) != Some(net)
                    || !self.staffed(id)
                {
                    continue;
                }
                let price = x.quotes().1;
                let f = &mut self.world.finance;
                let Some(a) = f.firms.get_mut(&id) else {
                    continue;
                };
                *n -= 1;
                a.cash += price;
                a.sales += price;
                f.outside -= price;
                x.sold += 1;
                x.earned += price as u64;
                x.last_sale = Some(id);
                x.supply = (x.supply + 3).min(10);
            }
        }
        x.supply = x.supply.saturating_sub(1);
        x.demand = x.demand.saturating_sub(1);
    }
    /// Net external receipts only. Imports may also support local consumption.
    pub fn textile_trade_deficit(&self) -> u64 {
        let x = &self.world.textiles.exchange;
        x.paid.saturating_sub(x.earned)
    }
    pub fn exchange_lines(&self) -> Vec<String> {
        let x = &self.world.textiles.exchange;
        let (buy, sell) = x.quotes();
        let flag = |v| if v { "on" } else { "off" };
        let gate = if self.world.trade.gate.is_none() {
            "Pick road then Set gate"
        } else if self.exchange_net().is_none() {
            "Border or freight blocked"
        } else {
            "Gate connected"
        };
        vec![
            gate.into(),
            format!("Import flax {}   {buy} crowns", flag(x.imports)),
            format!("Export coats {}   {sell} crowns", flag(x.exports)),
            format!("City exports {}", flag(self.world.finance.exports)),
            "Quotes move with trade".into(),
            "Mills buy missing flax".into(),
            "Markets retain one spare".into(),
            format!("Bought {}   Paid {} crowns", x.bought, x.paid),
            format!("Sold {}   Earned {} crowns", x.sold, x.earned),
            format!(
                "Last mill {}",
                x.last_buy.map_or("-".into(), |i| i.to_string())
            ),
            format!(
                "Last market {}",
                x.last_sale.map_or("-".into(), |i| i.to_string())
            ),
            "Private balances settle daily".into(),
            "L > Trade controls the border".into(),
        ]
    }
}
#[test]
fn border_quotes_and_replay() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a).unwrap();
    while c.day() < 4 {
        c.step();
    }
    c.trade_action(a, TradeAction::Gate).unwrap();
    c.textile_policy(true);
    c.textile_policy(false);
    let farm = *c
        .world
        .lots
        .iter()
        .find(|(_, l)| l.kind == Farms && l.built())
        .unwrap()
        .0;
    c.edit(farm, farm, Erase);
    while c.day() < 17 {
        c.step();
    }
    let x = c.world.textiles.exchange.clone();
    assert!(x.bought > 1 && x.sold > 1 && x.quotes() != (2, 12));
    c.trade_action(a, TradeAction::Border).unwrap();
    let mut replay = c.clone();
    replay.restore(&c.encode().unwrap()).unwrap();
    for town in [&mut c, &mut replay] {
        for _ in 0..1440 {
            town.step();
        }
        let y = &town.world.textiles.exchange;
        assert_eq!((y.bought, y.sold), (x.bought, x.sold));
        assert!(y.quotes().0 < x.quotes().0);
        town.trade_action(a, TradeAction::Border).unwrap();
        for _ in 0..720 {
            town.step();
        }
        assert!(
            town.world.textiles.exchange.bought > x.bought
                && town.valid_finance()
                && town.valid_textiles()
                && !town.world.finance.unlimited
        );
    }
    assert!(c.world == replay.world);
}
