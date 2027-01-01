//! One eastbound merchant train. Four street ticks per regional square.
//! Travel is measured on the unwrapped track. Only drawing uses local sectors.
use super::*;
const SEAM: u16 = 64;
const MARKET: u16 = 144;
const LAP: u16 = 384;
const WEEK: u64 = 5040;
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Circuit {
    pub enabled: bool,
    pub trips: u64,
    pub departed: u64,
    pub origin: Option<Id>,
    pub position: u16,
    pub approach: Vec<Id>,
}
impl Circuit {
    pub fn crossed(&self) -> u64 {
        self.trips - u64::from(self.origin.is_some() && self.position < SEAM)
    }
    pub fn sold(&self) -> u64 {
        self.trips - u64::from(self.origin.is_some() && self.position < MARKET)
    }
    pub fn longitude(&self) -> u16 {
        (320 + self.position) % LAP
    }
    pub(super) fn valid(&self, tick: u64) -> bool {
        if self.approach.len() > 2 * usize::from(PLANE)
            || self.origin.is_none() && !self.approach.is_empty()
            || self.approach.iter().any(|&id| id >= PLANE)
            || self
                .approach
                .windows(2)
                .any(|p| !adjacent(p[0]).any(|id| id == p[1]))
        {
            return false;
        }
        if self.trips == 0 {
            return self.origin.is_none() && self.position == 0 && self.departed == 0;
        }
        self.departed > 0
            && self.departed <= tick
            && self.trips <= (self.departed - 1) / WEEK + 1
            && match self.origin {
                None => self.position == 0 && tick - self.departed >= u64::from(LAP),
                Some(site) => {
                    site < SIZE
                        && self.position < LAP
                        && u64::from(self.position) <= tick - self.departed
                }
            }
    }
}
#[derive(Clone, Copy)]
pub struct Sector {
    pub longitude: u16,
    pub height: u32,
    pub town: bool,
    pub copper: bool,
    pub haven: bool,
}
impl City {
    pub fn river_gate(&mut self, setting: i8) -> &'static str {
        if self.world.realms.founded.is_none() {
            return "Wait for the first households.";
        }
        if !matches!(setting, -4 | 0 | 1 | 5) {
            return "Invalid gate setting.";
        }
        let build = self.world.realms.river.setting.is_none();
        if build && (setting != 0 || self.world.finance.available() < 160) {
            return "A reservoir requires 160 crowns.";
        }
        self.checkpoint();
        if build {
            self.finance_charge(160);
        }
        self.world.realms.river.setting = Some(setting);
        "Gate changes tomorrow. Large ships need 5 flow. Farms need 3."
    }
    pub fn circuit_order(&mut self) -> &'static str {
        if self.world.independent {
            return "Trade follows the roads between your towns";
        }
        self.checkpoint();
        let r = &mut self.world.neighbors.circuit;
        r.enabled = !r.enabled;
        if r.enabled {
            "Weekly order. Pay a local shop 12 crowns. Copperdeep pays 18 on sale."
        } else {
            "Orders stopped. Any train away finishes its circuit."
        }
    }
    fn caravan_market(&self) -> Result<Id, &'static str> {
        let w = &self.world;
        let Some(gate) = w.trade.gate else {
            return Err("Set L > Trade > Gate on road");
        };
        if !self.cart_open(gate) || self.network[gate as usize] == SIZE {
            return Err("Reconnect the gate road");
        }
        if w.finance.cash < 12 || w.finance.arrears > 0 {
            return Err("Need 12 crowns and no late bills");
        }
        let foreign = &w.neighbors.states[1];
        if foreign.reserves < 18 {
            return Err("Buyer saving for cargo");
        }
        let net = self.network[gate as usize];
        w.finance
            .firms
            .keys()
            .copied()
            .find(|&id| {
                self.world
                    .lots
                    .get(&id)
                    .is_some_and(|l| l.kind == Commerce && l.built())
                    && self.district(id) == Some(net)
                    && self.staffed(id)
            })
            .ok_or("Link staffed shop to gate")
    }
    pub fn circuit_held(&self) -> bool {
        let w = &self.world;
        self.approach_blocked()
            || (w.neighbors.circuit.position < MARKET
                && (w.trade.closed
                    || w.frontier.blocked()
                    || w.alliances.excluded(1)
                    || !w.finance.exports
                    || w.society.embargo()))
    }
    pub fn circuit_state(&self) -> &'static str {
        let w = &self.world;
        let c = &w.neighbors.circuit;
        if c.origin.is_none() {
            if !c.enabled {
                return "At home. Orders off";
            }
            if c.trips > 0 && w.ticks - c.departed < WEEK {
                return "Weekly dispatch pending";
            }
        }
        if self.approach_blocked() {
            return "Hold. Repair the market road";
        }
        if c.position >= MARKET {
            return "Sold. Returning to the Vale";
        }
        if w.trade.closed
            || w.frontier.blocked()
            || w.alliances.excluded(1)
            || !w.finance.exports
            || w.society.embargo()
        {
            return "Hold. Reopen trade route";
        }
        if c.origin.is_none() {
            if let Err(msg) = self.caravan_market() {
                return msg;
            }
        }
        if c.position >= SEAM {
            "Crossed into Copperdeep"
        } else {
            "Outbound to Copperdeep"
        }
    }
    pub(in crate::meadow) fn circuit_step(&mut self) {
        let w = &self.world;
        let c = &w.neighbors.circuit;
        if c.origin.is_none() && (!c.enabled || c.trips > 0 && w.ticks - c.departed < WEEK) {
            return;
        }
        if self.circuit_held() {
            return;
        }
        if c.origin.is_none() {
            let Ok(shop) = self.caravan_market() else {
                return;
            };
            let approach = self.approach(shop).unwrap_or_default();
            let w = &mut self.world;
            let c = &mut w.neighbors.circuit;
            c.approach = approach;
            w.finance.cash -= 12;
            w.finance.firms.get_mut(&shop).unwrap().cash += 12;
            // Reserve the foreign payment once, even if the border closes in transit.
            w.neighbors.states[1].reserves -= 18;
            c.origin = Some(shop);
            c.trips += 1;
            c.departed = w.ticks;
            return;
        }
        let w = &mut self.world;
        let c = &mut w.neighbors.circuit;
        c.position += 1;
        if c.position == MARKET {
            w.finance.cash += 18;
            w.finance.outside -= 18;
            let partner = &mut w.neighbors.states[1];
            partner.goodwill = (partner.goodwill + 1).min(100);
        }
        if c.position == LAP {
            c.position = 0;
            c.origin = None;
            c.approach.clear();
        }
    }
    // A rolling window unloads the departure town before the seam. The map
    // generator is stateless so revisiting a sector cannot trigger trade events.
    pub fn region_window(&self) -> [Sector; 25] {
        let n = &self.world.neighbors;
        let x = n.circuit.longitude() / 4;
        std::array::from_fn(|j| {
            let longitude = (x + 96 + j as u16 - 12) % 96;
            let roll = (self.world.seed ^ u32::from(longitude))
                .wrapping_mul(0x9e3779b9)
                .rotate_left(12);
            let near = |center: u16, towns: u32| {
                let dist = longitude.abs_diff(center);
                dist.is_multiple_of(2) && u32::from(dist) < towns * 2 && longitude >= center
            };
            Sector {
                longitude,
                height: roll % 53,
                town: longitude == 80,
                copper: near(20, n.states[1].towns),
                haven: near(4, n.states[0].towns),
            }
        })
    }
}

#[test]
fn paid_wrapped_route_survives_closure_and_reload() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 4 {
        c.step();
    }
    c.trade_action(a, TradeAction::Gate)?;
    c.circuit_order();
    let opening = c.world.finance.cash;
    let reserve = c.world.neighbors.states[1].reserves;
    c.step();
    assert_eq!(c.world.finance.cash, opening - 12);
    let origin = c.world.neighbors.circuit.origin.unwrap();
    assert_eq!(c.world.neighbors.states[1].reserves, reserve - 18);
    for _ in 0..SEAM - 1 {
        c.step();
    }
    assert_eq!(c.world.neighbors.circuit.longitude(), 383);
    assert_eq!(c.world.neighbors.circuit.crossed(), 0);
    assert!(!c.region_window().iter().any(|p| p.town));
    c.trade_action(a, TradeAction::Border)?;
    for _ in 0..10 {
        c.step();
    }
    assert_eq!(c.world.neighbors.circuit.longitude(), 383);
    let mut copy = City::new(46, c.capacity);
    copy.restore(&c.encode()?)?;
    for town in [&mut c, &mut copy] {
        town.trade_action(a, TradeAction::Border)?;
        town.step();
        let route = &town.world.neighbors.circuit;
        assert_eq!(route.origin, Some(origin));
        assert_eq!(route.longitude(), 0);
        assert_eq!(route.crossed(), 1);
        assert!(!town.region_window().iter().any(|p| p.town));
        for _ in SEAM..MARKET {
            town.step();
        }
        assert_eq!(town.world.finance.cash, opening + 6);
        assert_eq!(town.world.neighbors.circuit.sold(), 1);
        town.circuit_order();
        for _ in MARKET..LAP {
            town.step();
        }
        assert_eq!(town.world.neighbors.circuit.origin, None);
        assert_eq!(town.world.neighbors.circuit.crossed(), 1);
        assert!(town.valid_finance() && !town.world.finance.unlimited);
        while town.day() < 45 {
            town.step();
        }
        assert_eq!(town.world.neighbors.circuit.trips, 1);
        assert!(town.world.realms.landfalls().count() >= 2);
        assert!(town.valid_neighbors());
    }
    assert!(c.world == copy.world);
    copy.restore(&c.encode()?)?;
    assert!(c.world == copy.world);
    Ok(())
}

#[test]
fn funded_reservoir_holds_and_releases_one_ship() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    c.edit(a - SIDE * 2, a - SIDE + 14, Homes);
    while c.world.realms.founded.is_none() {
        c.step();
    }
    let opening = c.world.finance.cash;
    assert!(!c.world.finance.unlimited);
    c.river_gate(0);
    assert_eq!(c.world.finance.cash, opening - 160);
    let mut slow = c.clone();
    slow.river_gate(1);
    c.river_gate(5);
    let before = c.world.realms.sailing(c.day()).unwrap();
    c.project(1, None);
    slow.project(1, None);
    assert!(c.world.realms.waiting() && !slow.world.realms.waiting());
    assert_eq!(c.world.realms.sailing(c.day()).unwrap(), before);
    assert_eq!(slow.world.realms.sailing(slow.day()).unwrap().0, 11);
    c.restore(&c.encode()?)?;
    c.river_gate(-4);
    c.project(1, None);
    assert_eq!(c.world.realms.river.store, 1);
    assert!(!c.world.realms.waiting());
    c.project(11, None);
    assert_eq!(c.world.realms.delivered, before.1);
    assert!(c.world.realms.valid(c.day()) && c.valid_finance());
    c.world.realms.river.store += 1;
    assert!(!c.world.realms.valid(c.day()));
    Ok(())
}
