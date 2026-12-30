//! Connected town policy is saved with its map and runs on the shared clock.
use super::*;
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct TownPlan {
    pub growth: bool,
    pub note: String,
}
impl City {
    pub fn labour(&self) -> (u32, u32) {
        let estate = self.estate_workers();
        let mut adults = 0;
        let mut idle = 0;
        for (&id, r) in &self.world.economy.residents {
            if self.can_work(id, r.ancestry) {
                adults += 1;
                if r.job.is_none()
                    && !self.on_duty(id)
                    && !estate.contains(&id)
                    && self.institution_job(id).is_none()
                    && !self
                        .world
                        .finance
                        .councils
                        .iter()
                        .any(|v| v.governor == Some(id))
                {
                    idle += 1;
                }
            }
        }
        (adults, idle)
    }
}
pub(super) fn needs(c: &City, d: &District, k: Use) -> bool {
    if let Some(i) = k.service() {
        return d.needs[i] > 0;
    }
    (0..2).all(|i| d.staffed[i] * c.effective_capacity(i) > d.people)
}
impl Frontier {
    pub(super) fn develop_town(&mut self, c: &mut City) {
        let (adults, idle) = c.labour();
        let hungry = c.world.finance.households.keys().any(|&h| c.hungry(h));
        let mut count = 0;
        let mut reason = "Extend roads or restore staffing";
        let limit = c.total.people.div_ceil(250).clamp(1, 6);
        let mut plan = c.clone();
        plan.undo.clear();
        plan.redo.clear();
        for k in [Farms, Commerce, Industry, Homes] {
            if k == Homes && (hungry || idle * 10 > adults * 9 || c.world.society.awaiting()) {
                reason = "Housing paused / check food, jobs and waiting families";
                break;
            }
            while count < limit {
                let price = if k == Homes { 12 } else { 24 };
                let f = &plan.world.finance;
                if f.unlimited || f.cash - f.arrears < price + 500 {
                    reason = "Needs funded treasury and 500 in reserve";
                    break;
                }
                let Some((a, b)) = self.frontage(&plan, k, true) else {
                    break;
                };
                if plan.edit(a, b, k) != area(a, b, k).len()
                    || plan.placement(a, k).is_none()
                    || !plan.finance_charge(price)
                {
                    self.plan.note = "Check zoning and funds".into();
                    return;
                }
                plan.undo.clear();
                count += 1;
                // Demand changes only when construction starts.
                if k != Homes {
                    break;
                }
            }
        }
        self.plan.note = if count == 0 {
            reason.into()
        } else {
            *c = plan;
            format!("Approved {count} roadside projects this week")
        };
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planning_growth() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        c.edit(a, tile(82, 46).unwrap(), Road);
        for _ in 0..720 {
            c.step();
        }
        let mut f = Frontier::default();
        let cash = c.world.finance.cash;
        let lots = c.world.lots.len();
        f.develop_town(&mut c);
        assert!(c.world.lots.len() > lots, "{}", f.plan.note);
        assert!(c.world.finance.cash < cash && c.valid_finance());
        let mut poor = c.clone();
        assert!(poor.finance_charge(poor.world.finance.cash - 500));
        f.develop_town(&mut poor);
        assert_eq!(poor.world.finance.cash, 500);
        Ok(())
    }
}
