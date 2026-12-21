//! Fixed lines through the shared address. Passengers and ore use distinct
//! transfers even when they cross the same footprint.
use super::{Land, Layer, STACK};
use serde::{Deserialize, Serialize};
use Layer::{Canopy as C, Mine as M, Surface as S, Upstairs as U};

type Stop = (Layer, u16);
const COMMUTE: &[Stop] = &[
    (U, 48),
    (S, 48),
    (S, 47),
    (S, 46),
    (S, 45),
    (S, 44),
    (M, 44),
    (M, 45),
    (M, 46),
    (M, 47),
    (M, 48),
    (M, 47),
    (M, 46),
    (M, 45),
    (M, 44),
    (S, 44),
    (S, 45),
    (S, 46),
    (S, 47),
    (S, 48),
    (S, 49),
    (S, 50),
    (S, 51),
    (S, 52),
    (C, 52),
    (C, 51),
    (C, 50),
    (C, 49),
    (C, 48),
    (C, 49),
    (C, 50),
    (C, 51),
    (C, 52),
    (S, 52),
    (S, 51),
    (S, 50),
    (S, 49),
    (S, 48),
];
const ORE: &[Stop] = &[
    (M, 48),
    (M, 47),
    (M, 46),
    (S, 46),
    (S, 47),
    (S, 48),
    (S, 47),
    (S, 46),
    (M, 46),
    (M, 47),
];
const ROW: u16 = 48 * 124;
const LOAD: u32 = 4;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Traveler {
    pub name: String,
    pub at: u16,
    pub layer: Layer,
    pub blocked: bool,
    pub journeys: u64,
    index: usize,
}
impl Traveler {
    fn new(name: &str, layer: Layer, at: u16) -> Self {
        Self {
            name: name.to_owned(),
            at,
            layer,
            blocked: false,
            journeys: 0,
            index: 0,
        }
    }
    fn on_route(&self, line: &[Stop]) -> bool {
        line.get(self.index)
            .is_some_and(|&(layer, x)| self.layer == layer && self.at == ROW + x)
            && self.journeys < u64::MAX / 16
    }
    fn advance(&mut self, line: &[Stop], land: &Land, vertical: bool, canopy: bool) {
        let next = (self.index + 1) % line.len();
        let (layer, x) = line[next];
        let at = ROW + x;
        let transfer = layer != self.layer;
        let open = if layer == U || self.layer == U {
            true
        } else if layer == C || self.layer == C {
            canopy
        } else {
            vertical
        };
        self.blocked = (transfer && !open)
            || match layer {
                M => !land.tunnels.contains(&at),
                C => !land.platforms.contains(&at),
                _ => false,
            };
        if self.blocked {
            return;
        }
        self.index = next;
        self.at = at;
        self.layer = layer;
        if next == 0 {
            self.journeys += 1;
        }
    }
}

// Two 31-tile road cells in the current local frame. The departed cell
// is evicted on a boundary; neither admission nor identity lives in a cell.
fn stream(origin: i32) -> Vec<u16> {
    (0..62)
        .map(|offset| 49 * 124 + ((origin + offset) % 124) as u16)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Travel {
    pub stairs: bool,
    pub canopy: bool,
    pub lift: bool,
    pub riding: bool,
    pub worker: Traveler,
    pub cart: Traveler,
    pub wagon: Traveler,
    pub origin: i32,
    pub fees: u32,
    pub cargo: u32,
    pub received: u64,
    pub cells: Vec<u16>,
}
impl Default for Travel {
    fn default() -> Self {
        Self {
            stairs: true,
            lift: true,
            canopy: true,
            riding: false,
            worker: Traveler::new("Mira", U, STACK),
            cart: Traveler::new("Ore cart", M, STACK),
            wagon: Traveler::new("Tarin", S, 49 * 124 + 122),
            origin: 93,
            fees: 1,
            cargo: LOAD,
            received: 0,
            cells: stream(93),
        }
    }
}
impl Travel {
    pub fn wagon_x(&self) -> i32 {
        self.origin + i32::from(self.wagon.at % 31)
    }
    pub fn step(&mut self, land: &mut Land) {
        // A resident owns this round trip. A missing tenant cannot generate traffic.
        self.worker.blocked = !land
            .residents
            .first()
            .is_some_and(|r| r.id == 1 && r.home == STACK && r.layer == U);
        if !self.worker.blocked {
            for _ in 0..if self.riding { 2 } else { 1 } {
                let prior = self.worker.layer;
                self.worker.advance(COMMUTE, land, self.stairs, self.canopy);
                if self.worker.blocked {
                    break;
                }
                if self.worker.layer == S && self.worker.at != STACK {
                    land.traffic(self.worker.at);
                }
                if prior != self.worker.layer {
                    break;
                }
            }
        }
        let old = self.cart.index;
        self.cart.advance(ORE, land, self.lift, false);
        if old != self.cart.index {
            match self.cart.index {
                5 => self.received += u64::from(std::mem::take(&mut self.cargo)),
                0 => self.cargo = LOAD,
                _ => {}
            }
        }
        let offset = (self.wagon.at % 31 + 1) as usize;
        let next = self.cells[offset];
        if offset == 31 {
            self.origin += 31;
            self.cells = stream(self.origin);
        }
        if next.is_multiple_of(124) {
            self.wagon.journeys += 1;
        }
        self.wagon.at = next;
    }
    pub fn valid(&self) -> bool {
        self.worker.on_route(COMMUTE)
            && self.cart.on_route(ORE)
            && self.worker.name == "Mira"
            && self.cart.name == "Ore cart"
            && self.wagon.name == "Tarin"
            && self.cargo == if self.cart.index < 5 { LOAD } else { 0 }
            && self.received
                == (self.cart.journeys + u64::from(self.cart.index >= 5)) * u64::from(LOAD)
            && (93..i32::MAX - 64).contains(&self.origin)
            && self.origin % 31 == 0
            && self.cells == stream(self.origin)
            && self.fees == 1
            && self.wagon.layer == S
            && self.wagon.index == 0
            && !self.wagon.blocked
            && self.wagon.at == self.cells[(self.wagon.at % 31) as usize]
            && self.wagon.journeys == (self.wagon_x() / 124) as u64
    }
}

/// V02 / V03 plus independent passenger and freight outage probes.
pub fn travel_check() -> Result<serde_json::Value, String> {
    let mut land = Land::demo(false);
    let residents = land.residents.clone();
    let mut t = Travel::default();
    let departure = t.wagon.at;
    let identity = t.wagon.name.clone();
    for x in 123..=124 {
        t.step(&mut land);
        if !t.valid() || t.wagon_x() != x || t.wagon.name != identity || t.fees != 1 {
            return Err("V02 admission or position discontinuity".into());
        }
    }
    if t.origin != 124 || t.cells.contains(&departure) || t.wagon.journeys != 1 {
        return Err("V02 old cell retained".into());
    }
    t.canopy = false;
    for _ in 0..38 {
        t.step(&mut land);
    }
    if !t.worker.blocked
        || t.worker.at != ROW + 52
        || t.worker.layer != S
        || t.received == 0
        || land.residents != residents
    {
        return Err("V03 independent access failed".into());
    }
    t.canopy = true;
    t.stairs = false;
    let delivered = t.received;
    for _ in 0..38 {
        t.step(&mut land);
    }
    if !t.worker.blocked || t.received <= delivered {
        return Err("Passenger closure affected lift".into());
    }
    t.stairs = true;
    t.riding = true;
    // Tick 93 starts the next loaded trip. Keep freight at the transfer.
    t.step(&mut land);
    t.step(&mut land);
    t.lift = false;
    let delivered = t.received;
    let journeys = t.worker.journeys;
    for _ in 0..40 {
        t.step(&mut land);
    }
    if !t.cart.blocked
        || t.received != delivered
        || t.cargo != LOAD
        || t.worker.journeys <= journeys
    {
        return Err("Lift custody or independent passenger service failed".into());
    }
    t.lift = true;
    for _ in 0..3 {
        t.step(&mut land);
    }
    if !t.valid() || t.received != delivered + u64::from(LOAD) || t.cargo != 0 {
        return Err("Freight receipt mismatch".into());
    }
    Ok(
        serde_json::json!({"V02":"wrapped and evicted","V03":"canopy isolated","admissions":t.fees,"recovered_crates":LOAD,"worker_round_trips":t.worker.journeys}),
    )
}
#[test]
fn seam_and_independent_transfers() {
    travel_check().unwrap();
}
