//! One reservist stays home. Remaining companies can hold regional passes.
use super::*;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Militia {
    pub budget: u8,
    #[serde(default)]
    pub training: u8,
    #[serde(default)]
    pub rations: u64,
    #[serde(default)]
    pub equipment: u64,
    pub ready: u8,
    pub spent: u64,
    pub claims: bool,
    pub pact: bool,
    pub campaign: bool,
    #[serde(default)]
    pub contest: bool,
    #[serde(default)]
    pub wounded: std::collections::BTreeMap<u64, u64>,
    #[serde(default)]
    pub casualties: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Muster {
    Budget,
    Claims,
    Pact,
    Campaign,
    Contest,
}
impl Militia {
    pub fn cap(&self) -> u8 {
        self.budget.saturating_mul(3)
    }
    pub(super) fn valid(&self, threats: bool) -> bool {
        self.budget <= 2
            && self.training <= 2
            && self.ready <= self.cap()
            && (threats || self.ready == 0)
            && self.spent >= 2 * u64::from(self.ready)
            && self.spent.is_multiple_of(2)
    }
}
impl City {
    pub fn muster_policy(&mut self, order: Muster) {
        self.checkpoint();
        let m = &mut self.world.wilds.militia;
        match order {
            Muster::Budget => {
                m.budget = (m.budget + 1) % 3;
                m.ready = m.ready.min(m.cap());
                if m.budget == 0 {
                    m.training = 0;
                }
            }
            Muster::Claims => m.claims = !m.claims,
            Muster::Pact => m.pact = !m.pact,
            Muster::Contest => m.contest = !m.contest,
            Muster::Campaign => m.campaign = !m.campaign,
        }
    }
    pub fn recovering(&self, id: u64) -> bool {
        self.world
            .wilds
            .militia
            .wounded
            .get(&id)
            .is_some_and(|&end| end > self.world.ticks)
    }
    pub(in crate::meadow) fn battle_wound(&mut self) -> Option<u64> {
        let staff = self.estate_workers();
        let id = self
            .world
            .economy
            .residents
            .keys()
            .copied()
            .find(|&id| self.working_age(id) && !self.on_duty(id) && !staff.contains(&id))?;
        let m = &mut self.world.wilds.militia;
        m.wounded
            .insert(id, self.world.ticks.saturating_add(7 * 720));
        m.casualties = m.casualties.saturating_add(1);
        m.ready = m.ready.saturating_sub(1);
        self.sync_economy();
        Some(id)
    }
    pub fn militia_capacity(&self) -> u8 {
        // Part-time service, one volunteer per two eligible civilians.
        (self
            .world
            .economy
            .residents
            .keys()
            .filter(|&&id| self.working_age(id) && !self.on_duty(id))
            .take(12)
            .count()
            / 2) as u8
    }
    pub(in crate::meadow) fn muster_week(&mut self) {
        let cap = self.world.wilds.militia.cap();
        if cap == 0 || !self.threats_enabled() {
            return;
        }
        let volunteers = self
            .militia_capacity()
            .min(cap.saturating_sub(self.world.wilds.militia.wounded.len() as u8));
        let f = &mut self.world.finance;
        let m = &mut self.world.wilds.militia;
        m.ready = 0;
        m.training = if f.arrears > 0 || volunteers == 0 {
            0
        } else {
            (m.training + 1).min(2)
        };
        if f.arrears > 0 {
            return;
        }
        let available = if f.unlimited {
            cap
        } else {
            (f.cash.saturating_sub(500) / 2).clamp(0, 6) as u8
        };
        let ready = volunteers.min(available).min(m.training * 3);
        if ready == 0 {
            m.training = 0;
        }
        let fee = u64::from(ready) * 2;
        let Some(total) = m.spent.checked_add(fee) else {
            return;
        };
        if !f.unlimited {
            f.cash -= fee as i64;
            f.outside += fee as i64;
        }
        m.ready = ready;
        m.spent = total;
    }
}
