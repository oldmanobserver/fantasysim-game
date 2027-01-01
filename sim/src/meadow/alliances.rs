//! Rival river and pass charters. All terms measured in live days.
use super::*;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Action {
    Switch,
    Sign,
    Mediate,
    End,
}
#[derive(Default, Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Alliances {
    pub(super) selected: usize,
    partner: Option<usize>,
    left: u8,
    dispute: bool,
    paid: i64,
    earned: i64,
}
impl Alliances {
    pub(super) fn supports(&self, i: usize) -> bool {
        self.partner == Some(i)
    }
    pub(super) fn excluded(&self, i: usize) -> bool {
        self.dispute && !self.supports(i)
    }
}
pub(super) const NAMES: [&str; 2] = ["Haven", "Copperdeep"];
impl City {
    pub(super) fn corridor(&self, i: usize) -> bool {
        if self.world.independent {
            return false;
        }
        let w = &self.world;
        w.finance.exports
            && !w.society.embargo()
            && if i == 0 {
                w.realms.founded.is_some()
            } else {
                !w.frontier.blocked()
                    && !w.trade.closed
                    && w.trade
                        .gate
                        .is_some_and(|g| self.freight_net[g as usize] != SIZE && self.cart_open(g))
            }
    }
    pub fn alliance_action(&mut self, a: Action) -> Result<&'static str, String> {
        if self.world.independent {
            return Err("This action belongs to the authored realm".into());
        }
        use Action::*;
        let w = &self.world;
        let p = &w.alliances;
        let i = p.selected;
        let cost = match a {
            Sign if p.partner.is_some() => return Err("One exclusive charter at a time.".into()),
            Sign if !self.corridor(i) || w.neighbors.states[i].goodwill < 55 => {
                return Err("Need an open route and 55 goodwill.".into())
            }
            Sign => 90,
            Mediate if !p.dispute => return Err("No rival claim to mediate.".into()),
            Mediate => 45,
            End if p.partner.is_none() => return Err("No active charter.".into()),
            End | Switch => 0,
        };
        if cost > 0 && (w.finance.cash < cost || w.finance.arrears > 0) {
            return Err("Settle bills and fund the charter first.".into());
        }
        self.checkpoint();
        let w = &mut self.world;
        let p = &mut w.alliances;
        w.finance.cash -= cost;
        w.finance.outside += cost;
        p.paid += cost;
        let states = &mut w.neighbors.states;
        Ok(match a {
            Switch => {
                p.selected = 1 - i;
                NAMES[p.selected]
            }
            Sign => {
                p.partner = Some(i);
                p.left = 84;
                p.dispute = true;
                states[i].reserves = (states[i].reserves + 60).min(500);
                states[1 - i].goodwill = states[1 - i].goodwill.saturating_sub(15);
                "Exclusive charter signed. Rival withholds trade."
            }
            Mediate => {
                let rival = &mut states[1 - p.partner.unwrap()];
                rival.goodwill = (rival.goodwill + 15).min(100);
                rival.reserves = (rival.reserves + 30).min(500);
                p.dispute = false;
                "Access restored. Alliance continues."
            }
            End => {
                let s = &mut states[p.partner.take().unwrap()];
                s.goodwill = s.goodwill.saturating_sub(10);
                p.left = 0;
                p.dispute = false;
                "Charter ended early. Partner lost 10 goodwill."
            }
        })
    }
    pub(super) fn alliances_day(&mut self) {
        let Some(i) = self.world.alliances.partner else {
            return;
        };
        let trade = self.corridor(i);
        let w = &mut self.world;
        let p = &mut w.alliances;
        p.left -= 1;
        if p.left.is_multiple_of(7) && trade {
            let s = &mut w.neighbors.states[i];
            let reward = (s.towns * 5).min(18).min(s.reserves);
            s.reserves -= reward;
            w.finance.cash += i64::from(reward);
            w.finance.outside -= i64::from(reward);
            p.earned += i64::from(reward);
        }
        if p.left == 0 {
            p.partner = None;
            p.dispute = false;
        }
    }
    pub(super) fn valid_alliances(&self) -> bool {
        let p = &self.world.alliances;
        p.selected < 2
            && p.partner.is_none_or(|i| i < 2)
            && p.partner.is_some() == (p.left > 0)
            && p.left <= 84
            && (!p.dispute || p.left > 0)
            && p.paid >= 0
            && p.paid % 45 == 0
            && p.earned >= 0
            && p.earned <= (self.world.ticks / 720 + 1) as i64 * 18
    }
    pub fn alliance_lines(&self) -> Vec<String> {
        let p = &self.world.alliances;
        let i = p.selected;
        let s = &self.world.neighbors.states[i];
        vec![
            format!("Envoy to {}", NAMES[i]),
            format!("Goodwill {}   Need 55", s.goodwill),
            if self.corridor(i) {
                "Trade route open"
            } else if i == 0 {
                "Settle and enable exports"
            } else {
                "Check exports, border and gate"
            }
            .into(),
            format!("Ally   {}", p.partner.map_or("None", |j| NAMES[j])),
            format!("{} of 84 live days left", p.left),
            "90 crowns for exclusive access".into(),
            "Weekly 5 crowns per partner town".into(),
            "Up to 18 from their reserves".into(),
            "Closed routes pay nothing".into(),
            "Rival loses 15 goodwill".into(),
            if p.dispute {
                format!("{} objects", NAMES[1 - p.partner.unwrap()])
            } else {
                "No outstanding claims".into()
            },
            "Mediation reopens rival trade".into(),
            "Early exit costs 10 goodwill".into(),
            format!("Paid {}    Earned {}", p.paid, p.earned),
            "Allies never force a war".into(),
        ]
    }
}

#[test]
fn paid_alliance_and_rival_access() -> Result<(), String> {
    use Action::*;
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    while c.day() < 4 {
        c.step();
    }
    c.trade_action(a, TradeAction::Gate)?;
    c.alliance_action(Switch)?;
    let cash = c.world.finance.cash;
    c.alliance_action(Sign)?;
    assert_eq!(cash - c.world.finance.cash, 90);
    assert!(c.world.alliances.excluded(0));
    assert!(c.alliance_action(Sign).is_err());
    while c.day() < 12 {
        c.step();
    }
    assert!(c.world.neighbors.states[0].isolated && c.world.alliances.earned > 0);
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    for town in [&mut copy, &mut c] {
        town.alliance_action(Mediate)?;
        assert!(town.alliance_action(Mediate).is_err());
        while town.day() < 19 {
            town.step();
        }
        assert!(!town.world.neighbors.states[0].isolated && town.world.alliances.supports(1));
        while town.day() < 89 {
            town.step();
        }
        assert!(
            town.world.alliances.partner.is_none()
                && town.world.alliances.paid == 135
                && town.valid_finance()
                && !town.world.finance.unlimited
        );
    }
    assert!(c.world == copy.world);
    Ok(())
}
