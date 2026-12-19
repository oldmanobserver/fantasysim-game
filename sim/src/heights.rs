//! Three Neighborhoods. The clock and durable world are independent of the active cutaway.
mod land;
mod travel;
pub use land::*;
use serde::{Deserialize, Serialize};
pub use travel::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Layer {
    Mine,
    Surface,
    Upstairs,
    Canopy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Heights {
    pub land: Land,
    pub travel: Travel,
    pub ticks: u64,
}
impl Heights {
    pub fn new(large: bool) -> Self {
        Self {
            land: Land::demo(large),
            travel: Travel::default(),
            ticks: 0,
        }
    }
    pub fn step(&mut self) {
        self.ticks += 1;
        self.land.step();
        self.travel.step(&mut self.land);
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        let body = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        let mut data = b"FO-TIER1".to_vec();
        data.extend(crc32fast::hash(&body).to_le_bytes());
        data.extend(body);
        Ok(data)
    }
    pub fn decode(data: &[u8]) -> Result<Self, String> {
        if !(12..=8_000_000).contains(&data.len())
            || &data[..8] != b"FO-TIER1"
            || data[8..12] != crc32fast::hash(&data[12..]).to_le_bytes()
        {
            return Err("Invalid district save".into());
        }
        let t: Self = serde_json::from_slice(&data[12..]).map_err(|e| e.to_string())?;
        if t.ticks > u64::MAX / 2 || !t.land.valid() || !t.travel.valid() {
            return Err("Invalid district state".into());
        }
        Ok(t)
    }
}
pub fn verify() -> Result<serde_json::Value, String> {
    let mut runs = vec![];
    let mut reference = None;
    for large in [false, true] {
        let mut t = Heights::new(large);
        let people = t.land.residents.len();
        if large && people < 1000 {
            return Err("Incomplete population".into());
        }
        for _ in 0..17 {
            t.step();
        }
        t.travel.stairs = false;
        let received = t.travel.received;
        for _ in 0..100 {
            t.step();
        }
        if t.travel.received <= received {
            return Err("Independent lift stalled".into());
        }
        let bytes = t.encode()?;
        let start = std::time::Instant::now();
        let mut copy = Heights::decode(&bytes)?;
        let load = start.elapsed().as_micros();
        let start = std::time::Instant::now();
        t.travel.stairs = true;
        for _ in 0..256 {
            t.step();
        }
        let elapsed = start.elapsed().as_micros();
        copy.travel.stairs = true;
        for _ in 0..256 {
            copy.step();
        }
        if copy != t || t.travel.worker.journeys == 0 || t.travel.wagon.journeys == 0 {
            return Err("District journey mismatch".into());
        }
        if reference.as_ref().is_some_and(|tr| tr != &t.travel) {
            return Err("Population changed the scheduled journeys".into());
        }
        reference = Some(t.travel.clone());
        runs.push(serde_json::json!({"people":people,"local_walks":t.land.residents.iter().map(|r|r.walks).sum::<u64>(),"bytes":bytes.len(),"load_us":load,"ticks_256_us":elapsed,"worker":t.travel.worker.journeys,"caravan":t.travel.wagon.journeys,"delivered":t.travel.received,"replay":true}));
    }
    Ok(serde_json::json!({"runs":runs,"routes":travel_check()?}))
}
#[test]
fn district_replay() {
    verify().unwrap();
    let mut bytes = Heights::new(false).encode().unwrap();
    bytes[12] ^= 1;
    assert!(Heights::decode(&bytes).is_err());
}
