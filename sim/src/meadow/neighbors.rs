//! Haven shares the river ledger and migrant pool. Copperdeep trades by road.
//! Weekly reserves are regional crowns, separate from the city treasury.
use super::*;
mod approach;
mod circuit;
mod life;
mod road;
pub use life::*;
pub use road::*;
mod regions;
pub use circuit::*;
pub use regions::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
enum Plan {
    #[default]
    Survey,
    Found,
    Settle,
    Save,
    Shelter,
    Relief,
    Farm,
    Forge,
    Ration,
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Polity {
    pub(super) goodwill: u32,
    pub(super) reserves: u32,
    pub(super) towns: u32,
    pub(super) isolated: bool,
    plan: Plan,
    gifts: u64,
    works: bool,
    local: Settlement,
}

impl Default for Polity {
    fn default() -> Self {
        Self {
            goodwill: 55,
            reserves: 50,
            towns: 1,
            isolated: false,
            plan: Plan::Survey,
            gifts: 0,
            works: false,
            local: Settlement::default(),
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Neighbors {
    pub(super) states: [Polity; 2],
    pub(super) copper_population: u64,
    tick: u64,
    pub circuit: Circuit,
    pub freight: Freight,
}
impl Default for Neighbors {
    fn default() -> Self {
        Self {
            states: Default::default(),
            copper_population: 84,
            tick: 0,
            circuit: Default::default(),
            freight: Freight::default(),
        }
    }
}

// Stagger terms by realm. Builders invest sooner, stewards keep a reserve
// for relief. Succession follows live time and never forces a war.
fn builder(tick: u64, i: usize) -> bool {
    ((tick.saturating_add(240) / 720) / 84 + i as u64).is_multiple_of(2)
}
impl City {
    pub(super) fn neighbors_day(&mut self) {
        if self.world.independent {
            return;
        }
        let tick = self.world.ticks;
        if tick % 720 != 480
            || !(tick / 720 + 1).is_multiple_of(7)
            || self.world.neighbors.tick >= tick
            || self.world.realms.founded.is_none()
        {
            return;
        }
        self.sync_capitals();
        let road = self
            .world
            .trade
            .gate
            .is_some_and(|g| self.freight_net[g as usize] != SIZE && self.cart_open(g));
        let day = self.day();
        let w = &mut self.world;
        let n = &mut w.neighbors;
        n.tick = tick;
        let closed = !w.finance.exports || w.society.embargo();
        let aid = w.realms.treaties.last().is_some_and(|t| t.aid);
        for (i, s) in n.states.iter_mut().enumerate() {
            s.isolated = w.alliances.excluded(i)
                || closed
                || (i == 1 && (w.frontier.blocked() || w.trade.closed));
        }
        n.markets(day, w.realms.river.irrigation < 3);
        for (i, people) in [&mut w.realms.haven_population, &mut n.copper_population]
            .into_iter()
            .enumerate()
        {
            let s = &mut n.states[i];
            let connected = if i == 0 { aid } else { road };
            if s.isolated {
                s.goodwill = s.goodwill.saturating_sub(6);
                s.reserves = s.reserves.saturating_sub(s.towns + 2);
                s.plan = Plan::Shelter;
                continue;
            }
            let bonus = if connected {
                8 + 4 * u32::from(s.works)
            } else {
                0
            };
            s.goodwill = (s.goodwill + 1 + bonus / 4).min(100);
            s.reserves = (s.reserves + 6 + bonus + s.towns).min(500);
            // A prosperous partner may pay one poor family per review.
            if connected && s.goodwill >= 65 && s.reserves >= if builder(tick, i) { 40 } else { 28 }
            {
                if let Some(a) = w
                    .finance
                    .households
                    .values_mut()
                    .min_by_key(|a| a.cash)
                    .filter(|a| a.cash < 8)
                {
                    s.reserves -= 8;
                    s.gifts += 1;
                    a.cash += 8;
                    w.finance.outside -= 8;
                    s.plan = Plan::Relief;
                    continue;
                }
            }
            if *people >= u64::from(s.towns * 50) && s.towns < 12 {
                if s.reserves >= if builder(tick, i) { 60 } else { 65 } {
                    s.reserves -= 60;
                    s.towns += 1;
                    s.plan = Plan::Found;
                } else {
                    s.plan = Plan::Save;
                }
            } else if s.invest(i == 1) {
                continue;
            } else if s.local.hungry > 0 {
                s.plan = Plan::Ration;
            } else if *people < 600 && s.reserves >= 6 {
                s.reserves -= 6;
                let arrivals = (2 + u64::from(bonus / 4)).min(600 - *people);
                for j in 0..arrivals {
                    let birth = j == 0 && *people % 5 >= 2;
                    s.local.add(day, birth, i == 1);
                    *people += 1;
                }
                s.plan = Plan::Settle;
            } else {
                s.plan = Plan::Save;
            }
        }
    }

    pub(super) fn valid_neighbors(&self) -> bool {
        let w = &self.world;
        let n = &w.neighbors;
        n.circuit.valid(w.ticks)
            && n.circuit
                .approach
                .last()
                .is_none_or(|&exit| exit == self.east_exit())
            && n.freight.valid(w.ticks, n.tick)
            && n.states[0].local.tools <= 1200 - n.freight.lots
            && n.states[1].local.grain <= 3600 - 4 * n.freight.lots
            && (25..=600).contains(&n.copper_population)
            && n.tick <= w.ticks
            && (n.tick == 0
                || (n.tick % 720 == 480
                    && (n.tick / 720 + 1).is_multiple_of(7)
                    && w.realms.founded.is_some()))
            && n.states.iter().enumerate().all(|(i, s)| {
                let count = if w.independent || w.realms.founded.is_none() {
                    0
                } else if i == 0 {
                    w.realms.haven_population
                } else {
                    n.copper_population
                };
                s.local.valid(count as usize, self.day())
                    && s.goodwill <= 100
                    && (!s.works || w.realms.founded.is_some())
                    && s.reserves <= 500
                    && (1..=12).contains(&s.towns)
                    && s.gifts <= (n.tick / 720 + 1) / 7
                    && (s.plan == Plan::Survey) == (n.tick == 0)
            })
    }

    pub fn neighbor_lines(&self) -> Vec<String> {
        let w = &self.world;
        let n = &w.neighbors;
        let mut lines = vec!["Councils every 7 live days".into()];
        for (i, name) in ["Haven", "Copperdeep"].iter().enumerate() {
            let people = self.reaches()[i].population;
            let s = &n.states[i];
            lines.push(format!("{name}   {people} people"));
            lines.push(
                match (i, builder(n.tick, i)) {
                    (0, true) => "Mera   Builder",
                    (0, false) => "Oren   Steward",
                    (_, true) => "Tharn   Builder",
                    (_, false) => "Bera   Steward",
                }
                .into(),
            );
            lines.push(format!("Towns {}   Reserve {} crowns", s.towns, s.reserves));
            lines.push(format!("Goodwill {}%   Gifts {}", s.goodwill, s.gifts));
            lines.push(
                match s.plan {
                    Plan::Farm => "Built farm / 18 crowns + 2 tools",
                    Plan::Forge => "Built smithy / 18 crowns + 2 tools",
                    Plan::Ration => "Food short / arrivals paused",
                    Plan::Survey => "Awaiting first council",
                    Plan::Found => "Founded town for 60 crowns",
                    Plan::Settle => "Welcomed new settlers",
                    Plan::Save => "Saving for expansion",
                    Plan::Shelter => "Trade cut / guarding stores",
                    Plan::Relief => "Gave a Vale family 8 crowns",
                }
                .into(),
            );
            lines.push(
                if s.works {
                    if i == 0 {
                        "Mill +4 crowns per week with aid"
                    } else {
                        "Forge +4 crowns per week with gate"
                    }
                } else if i == 0 {
                    "Aid pact boosts river trade"
                } else {
                    "Set road gate to boost trade"
                }
                .into(),
            );
        }
        lines.push("65% and good routes allow aid".into());
        lines.push("Terms rotate every 84 days".into());
        lines.push("Stewards give aid sooner".into());
        lines.push("Builders found towns sooner".into());
        lines
    }
}
#[test]
fn neighboring_towns_pause_and_recover() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 4 {
        c.step();
    }
    c.trade_action(a, TradeAction::Gate)?;
    while c.day() < 16 {
        c.step();
    }
    let start = c.world.neighbors.clone();
    assert!(
        start.states[1].towns > 1 && start.copper_population > 84 && start.states[0].goodwill > 55
    );
    c.trade_action(a, TradeAction::Border)?;
    while c.day() < 30 {
        c.step();
    }
    let cut = c.world.neighbors.clone();
    assert_eq!(cut.copper_population, start.copper_population);
    assert!(cut.states[1].isolated && cut.states[1].goodwill < start.states[1].goodwill);
    assert!(cut.states[0].goodwill > start.states[0].goodwill);
    let mut reload = City::new(46, c.capacity);
    reload.restore(&c.encode()?)?;
    for town in [&mut c, &mut reload] {
        town.trade_action(a, TradeAction::Border)?;
        while town.day() < 45 {
            town.step();
        }
        assert!(town.world.neighbors.copper_population > cut.copper_population);
        assert!(
            !town.world.finance.unlimited && town.world.finance.cash > 0 && town.valid_finance()
        );
    }
    assert!(c.world == reload.world);
    c.world.neighbors.states[1].towns = 0;
    assert!(!c.valid_neighbors());
    Ok(())
}
