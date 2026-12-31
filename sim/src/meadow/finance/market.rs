//! Outside buyers order a finite number of production batches each day.
//! These are separate from physical carts whose payment waits for delivery.
use super::*;
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cycle: Option<crisis::Cycle>,
    /// Last shared day: reachable shifts, grain used, components used, tools made.
    #[serde(default)]
    pub mill: [u32; 4],
    #[serde(default)]
    pub focus: connected::Specialty,
    pub bids: [u32; 3],
    pub supply: [u32; 3],
    pub sold: [u32; 3],
    pub price: [i64; 3],
}
impl Default for Market {
    fn default() -> Self {
        Self {
            cycle: None,
            mill: [0; 4],
            focus: Default::default(),
            bids: [0; 3],
            supply: [0; 3],
            sold: [0; 3],
            price: [13, 14, 15],
        }
    }
}
impl Market {
    pub(super) fn valid(&self) -> bool {
        let [shifts, grain, parts, made] = self.mill;
        self.cycle.as_ref().is_none_or(crisis::Cycle::valid)
            && shifts <= u32::from(SIZE)
            && grain <= shifts
            && parts <= grain
            && made <= 1000
            && (0..3).all(|i| {
                (8..=24).contains(&self.price[i])
                    && self.sold[i] == self.bids[i].min(self.supply[i])
            })
    }
    pub fn line(&self, i: usize) -> String {
        format!(
            "{} {}/{} sold @ {} crowns",
            ["Farm", "Shop", "Tools"][i],
            self.sold[i],
            self.supply[i],
            self.price[i]
        )
    }
    pub(super) fn clear(
        &mut self,
        jobs: &[(Id, Id, i64)],
        firms: &BTreeMap<Id, Account>,
        lots: &BTreeMap<Id, Lot>,
        households: usize,
        day: u64,
        open: bool,
    ) -> Vec<i64> {
        // A finite catchment follows population, with staggered 30-day cycles.
        let mut offers: [Vec<_>; 3] = Default::default();
        let mut rounds = BTreeMap::<Id, u32>::new();
        let mut awards = vec![0; jobs.len()];
        for (index, &(id, _, skill)) in jobs.iter().enumerate() {
            let Some(firm) = firms.get(&id) else { continue };
            let i = match lots[&id].kind {
                Farms => 0,
                Commerce => 1,
                Industry => 2,
                _ => continue,
            };
            let round = rounds.entry(id).or_default();
            // A first batch from each site precedes additional output. Quality
            // and actual household orders break ties before a rotating draw.
            offers[i].push((
                *round,
                std::cmp::Reverse(skill),
                std::cmp::Reverse(firm.orders),
                (u64::from(id) * 7919 + day.wrapping_mul(101) % 65521) % 65521,
                index,
            ));
            *round += 1;
        }
        self.bids = self.focus.orders(std::array::from_fn(|i| {
            let phase = (day / 30 + i as u64) % 4;
            let pct = [65, 85, 75, 55][phase as usize];
            let demand = (households as u32 * pct).div_ceil(100);
            if open {
                demand
            } else {
                0
            }
        }));
        let crop = self.cycle.as_ref().map_or(100, crisis::Cycle::crop);
        let demand = self.cycle.as_ref().map_or(100, crisis::Cycle::demand);
        for (i, list) in offers.iter_mut().enumerate() {
            if i == 0 && crop < 100 {
                list.sort_unstable();
                list.truncate((list.len() * crop as usize).div_ceil(100));
            } else if i != 0 {
                self.bids[i] = self.bids[i] * demand / 100;
            }
            self.supply[i] = list.len() as u32;
            self.sold[i] = self.supply[i].min(self.bids[i]);
            let pressure = i64::from(self.bids[i]) - i64::from(self.supply[i]);
            let target =
                (13 + i as i64 + 8 * pressure / i64::from(self.supply[i].max(1))).clamp(8, 24);
            self.price[i] += (target - self.price[i]).signum();
            list.sort_unstable();
            for &(_, _, _, _, index) in list.iter().take(self.sold[i] as usize) {
                awards[index] = self.price[i];
            }
        }
        awards
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn market_limits_orders_and_moves_prices() {
        let lots = BTreeMap::from([
            (
                3,
                Lot {
                    kind: Farms,
                    progress: 6,
                },
            ),
            (
                4,
                Lot {
                    kind: Farms,
                    progress: 6,
                },
            ),
        ]);
        let firms = BTreeMap::from([(3, Account::default()), (4, Account::default())]);
        let jobs = [(3, 1, 0), (3, 2, 0), (4, 1, 0), (4, 2, 0)];
        let mut m = Market::default();
        let pay = m.clear(&jobs, &firms, &lots, 3, 1, true);
        assert_eq!(pay, [12, 0, 12, 0]);
        assert_eq!(m.sold[0], 2);
        m.clear(&jobs, &firms, &lots, 20, 2, true);
        assert_eq!(m.price[0], 13);
        assert_eq!(m.clear(&jobs, &firms, &lots, 20, 3, false), [0; 4]);
        assert!(m.valid());
    }
    #[test]
    fn market_settlement_replays() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.finance_action(Action::Hiring)?;
        c.finance_action(Action::Markets)?;
        for _ in 0..1440 {
            c.step();
        }
        let m = c.world.finance.market.as_ref().unwrap();
        assert!(m.sold.iter().sum::<u32>() > 0);
        assert!(c.valid_finance());
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        for t in [&mut c, &mut copy] {
            t.finance_action(Action::Trade)?;
            for _ in 0..720 {
                t.step();
            }
            assert_eq!(t.world.finance.market.as_ref().unwrap().sold, [0; 3]);
            assert!(t.valid_finance());
        }
        assert!(c.world == copy.world);
        Ok(())
    }
}
