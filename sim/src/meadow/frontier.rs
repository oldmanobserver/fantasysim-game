//! East March campaign. Changes to the two frontier toll rights never
//! replace household or business records in either settlement.
use super::*;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Enable,
    Objective,
    March,
    Truce,
    Buy,
    Repair,
}
#[derive(Default, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frontier {
    enabled: bool,
    claim: bool,
    left: u8,
    score: i32,
    damage: u8,
    repairs: bool,
    // -1 Copperdeep controls both crossings, 0 original border, +1 Vale holds both.
    border: i8,
    spent: i64,
    tolls: i64,
    result: Outcome,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Outcome {
    #[default]
    Peace,
    Siege,
    Treaty,
    Held,
    Lost,
    Won,
    Bought,
}
impl Frontier {
    pub(super) fn blocked(&self) -> bool {
        self.left > 0 || self.damage >= 4
    }
}
impl City {
    pub fn frontier_action(&mut self, a: Action) -> Result<&'static str, String> {
        if self.world.independent {
            return Err("This action belongs to the authored realm".into());
        }
        use Action::*;
        let w = &self.world;
        let p = &w.frontier;
        let s = &w.neighbors.states[1];
        let cost = match a {
            Enable | Objective if p.left > 0 => return Err("Conclude the siege first.".into()),
            March if !p.enabled || p.left > 0 || p.damage > 0 => {
                return Err("Enable war and finish repairs first.".into())
            }
            March if w.alliances.supports(1) => return Err("Copperdeep is an ally.".into()),
            March if w.realms.founded.is_none() => return Err("Settle the Vale first.".into()),
            March if p.claim && p.border == 1 => return Err("Already hold both crossings.".into()),
            March => 140,
            Truce if p.left == 0 => return Err("No siege in progress.".into()),
            Buy if p.border == 1
                || p.left > 0
                || p.damage != 0
                || s.goodwill < 65
                || !self.corridor(1)
                || w.alliances.excluded(1) =>
            {
                return Err("Need peace, an open pass and 65 goodwill.".into())
            }
            Buy => 420,
            Repair if p.damage == 0 => return Err("No damage remaining.".into()),
            _ => 0,
        };
        if cost > 0 && (w.finance.cash < cost || w.finance.arrears > 0) {
            return Err("Settle bills and save for the operation.".into());
        }
        self.checkpoint();
        let w = &mut self.world;
        let s = &mut w.neighbors.states[1];
        let p = &mut w.frontier;
        p.spent += cost;
        w.finance.cash -= cost;
        w.finance.outside += cost;
        Ok(match a {
            Enable => {
                p.enabled = !p.enabled;
                if p.enabled {
                    "War enabled. March to begin."
                } else {
                    "Peace locked. No attacks."
                }
            }
            Objective => {
                p.claim = !p.claim;
                if p.claim {
                    "Seek one crossing."
                } else {
                    "Seek security only."
                }
            }
            March => {
                p.left = 7;
                p.score = 0;
                p.result = Outcome::Siege;
                s.goodwill = s.goodwill.saturating_sub(25);
                "Seven-day siege. Commanders draw on staffed castles."
            }
            Truce => {
                p.left = 0;
                p.enabled = false;
                p.result = Outcome::Treaty;
                s.goodwill = (s.goodwill + 10).min(100);
                "Ceasefire. Borders preserved. Repair the road."
            }
            Buy => {
                p.border += 1;
                p.result = Outcome::Bought;
                s.reserves = (s.reserves + 420).min(500);
                "Purchased a crossing peacefully. Tolls settle daily."
            }
            Repair => {
                p.repairs = !p.repairs;
                if p.repairs {
                    "Crews funded at 20 crowns per day."
                } else {
                    "Repairs paused."
                }
            }
        })
    }
    fn strength(&self) -> i32 {
        let ally = i32::from(self.world.alliances.supports(0));
        ally + self
            .world
            .castle
            .estates
            .values()
            .map(|e| i32::from(e.staff))
            .sum::<i32>()
    }
    fn resistance(&self) -> i32 {
        1 + (self.world.neighbors.states[1].towns as i32 / 3).min(4)
    }
    pub(super) fn frontier_day(&mut self) {
        let balance = self.strength() - self.resistance();
        let pass = self.corridor(1) && !self.world.alliances.excluded(1);
        let w = &mut self.world;
        let p = &mut w.frontier;
        let s = &mut w.neighbors.states[1];
        let f = &mut w.finance;
        if p.left > 0 {
            let mut supply = 0;
            if let Some(c) = w
                .castle
                .estates
                .values_mut()
                .find(|e| e.staff >= 3 && e.stock > 0)
            {
                c.stock -= 1;
                supply = 2;
            }
            p.score += balance + supply;
            p.left -= 1;
            p.damage += 1;
            s.reserves = s.reserves.saturating_sub(3);
            if p.left == 0 {
                p.enabled = false;
                p.result = if p.score < 0 {
                    p.border = (p.border - 1).max(-1);
                    Outcome::Lost
                } else if p.claim && p.score > 0 {
                    p.border += 1;
                    Outcome::Won
                } else {
                    Outcome::Held
                };
            }
        } else if p.damage > 0 {
            if p.repairs && f.cash >= 20 && f.arrears == 0 {
                f.cash -= 20;
                f.outside += 20;
                p.spent += 20;
                p.damage -= 1;
                p.repairs = p.damage > 0;
            }
        } else if pass && p.border != 0 {
            let payment = if p.border > 0 {
                4.min(i64::from(s.reserves))
            } else {
                -4.min(f.cash)
            };
            f.cash += payment;
            f.outside -= payment;
            p.tolls += payment;
            s.reserves = (i64::from(s.reserves) - payment).min(500) as u32;
        }
    }
    pub(super) fn valid_frontier(&self) -> bool {
        let p = &self.world.frontier;
        (-1..=1).contains(&p.border)
            && p.left <= 7
            && p.damage <= 7
            && p.spent >= 0
            && p.spent % 20 == 0
            && (p.left > 0) == (p.result == Outcome::Siege)
            && (p.left == 0
                || (p.enabled
                    && p.damage + p.left == 7
                    && !self.world.alliances.supports(1)
                    && !(p.claim && p.border == 1)))
            && (!p.repairs || p.damage > 0)
            && p.score.unsigned_abs() <= 7 * u32::from(SIZE) * 4
            && p.tolls.unsigned_abs() <= (self.world.ticks / 720 + 1) * 4
    }
    pub fn frontier_lines(&self) -> Vec<String> {
        let p = &self.world.frontier;
        let flag = |b| if b { "on" } else { "off" };
        vec![
            format!("War {}   {:?}", flag(p.enabled), p.result),
            "East March / Copperdeep".into(),
            format!(
                "Objective   {}",
                if p.claim { "Claim land" } else { "Security" }
            ),
            format!(
                "Ford   {}",
                if p.border < 0 {
                    "Copperdeep"
                } else {
                    "Alder Vale"
                }
            ),
            format!(
                "Pass   {}",
                if p.border > 0 {
                    "Alder Vale"
                } else {
                    "Copperdeep"
                }
            ),
            format!("Siege {} days left", p.left),
            format!("Strength {}   Enemy {}", self.strength(), self.resistance()),
            "Castle staff + Haven ally".into(),
            "Citadel supplies add 2 daily".into(),
            format!("Score {:+}   Above 0 wins", p.score),
            "Below 0 risks a crossing".into(),
            format!("Damage {}   Crews {}", p.damage, flag(p.repairs)),
            "20 crowns per repair day".into(),
            if p.blocked() {
                "Trade blocked by siege or damage"
            } else {
                "Pass clear of siege damage"
            }
            .into(),
            "Buy at 65 goodwill and open gate".into(),
            format!("Tolls {:+} crowns    Cost {}", p.tolls, p.spent),
            "Ceasefire keeps borders".into(),
        ]
    }
}

#[test]
fn peaceful_purchase_siege_and_rebuilding() -> Result<(), String> {
    use Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    let run = |town: &mut City, n: u64| {
        for _ in 0..n * 720 {
            town.step();
        }
    };
    run(&mut c, 4);
    c.trade_action(a, TradeAction::Gate)?;
    run(&mut c, 26);
    assert!(c.frontier_action(March).is_err());
    let mut peaceful = c.clone();
    peaceful.frontier_action(Buy)?;
    run(&mut peaceful, 3);
    assert_eq!(peaceful.world.frontier.border, 1);
    assert!(peaceful.world.frontier.tolls > 0 && !peaceful.world.frontier.enabled);
    c.frontier_action(Enable)?;
    c.frontier_action(March)?;
    run(&mut c, 3);
    assert!(c.world.frontier.blocked());
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    let mut truce = c.clone();
    truce.frontier_action(Truce)?;
    assert_eq!(truce.world.frontier.border, 0);
    for town in [&mut c, &mut copy] {
        run(town, 4);
        assert_eq!(town.world.frontier.border, -1);
        town.frontier_action(Repair)?;
        run(town, 8);
        assert_eq!(town.world.frontier.spent, 280);
        assert!(town.world.frontier.tolls < 0 && !town.world.frontier.blocked());
        assert!(town.valid_finance() && town.valid_frontier() && !town.world.finance.unlimited);
    }
    assert!(copy.world == c.world);
    let mut defended = truce;
    defended.frontier_action(Repair)?;
    defended.place_estate(a + 6 - 4 * SIDE, CastleKind::Citadel)?;
    run(&mut defended, 5);
    defended.frontier_action(Enable)?;
    defended.frontier_action(Objective)?;
    defended.frontier_action(March)?;
    run(&mut defended, 7);
    assert_eq!(defended.world.frontier.border, 1);
    assert!(defended.world.finance.cash > 0 && defended.valid_frontier());
    Ok(())
}
