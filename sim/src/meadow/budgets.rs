//! Public allocations supplement the citywide funding rate. Road arrears
//! here are units of unperformed work, never debt to be charged twice.
use super::*;
use services::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Roads,
    Care,
    Schools,
    Safety,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    shares: [u32; 4],
    backlog: i64,
    normal: i64,
    spent: i64,
    demanding: bool,
    #[serde(default)]
    relaxed: bool,
}
impl Default for Budgets {
    fn default() -> Self {
        Self {
            shares: [100; 4],
            backlog: 0,
            normal: 0,
            spent: 0,
            demanding: false,
            relaxed: false,
        }
    }
}

impl Budgets {
    // Marginal charges, so admitting the next family never reprices older homes.
    pub(super) fn upkeep(&self, n: i64) -> i64 {
        if self.relaxed {
            (n + 1) / 2
        } else {
            n
        }
    }
    pub(super) fn administration(&self, homes: usize) -> i64 {
        if self.relaxed {
            return 0;
        }
        (homes.saturating_sub(64) + homes.saturating_sub(160)).div_ceil(4) as i64
            + if self.demanding { 2 * homes as i64 } else { 0 }
    }
    pub(super) fn civic(&self, k: Use) -> u32 {
        match k {
            Clinic => self.shares[1],
            School => self.shares[2],
            _ => 100,
        }
    }
    pub(super) fn service(&self, k: Kind) -> u32 {
        use services::Kind::*;
        match k {
            Hospital | Grove | Granary | Kitchen | Shelter => self.shares[1],
            University | Library | Academy | Guild => self.shares[2],
            Watch | Fire => self.shares[3],
            _ => 100,
        }
    }

    // Return the delta to the existing operating statement. Whole crowns
    // purchased above today's requirement can only pay down real work.
    pub(super) fn roads(&mut self, normal: i64, funding: i64) -> i64 {
        self.normal = normal;
        if normal == 0 {
            self.spent = 0;
            self.backlog = 0;
            return 0;
        }
        let base = normal * funding / 100;
        self.spent = match self.shares[0] {
            50 => base / 2,
            150 if funding >= 100 => base + self.backlog.min((normal + 1) / 2),
            _ => base,
        };
        self.backlog = self.backlog.saturating_add(normal - self.spent).max(0);
        self.spent - base
    }
    fn cart_rate(&self) -> u64 {
        if self.normal == 0 || self.backlog < self.normal {
            100
        } else if self.backlog < 3 * self.normal {
            75
        } else {
            50
        }
    }
    pub(super) fn cart_moves(&self, tick: u64) -> bool {
        match self.cart_rate() {
            50 => tick.is_multiple_of(2),
            75 => !tick.is_multiple_of(4),
            _ => true,
        }
    }
}

impl City {
    pub fn difficulty_name(&self) -> &'static str {
        let b = &self.world.budgets;
        if b.demanding {
            "Demanding"
        } else if b.relaxed {
            "Relaxed"
        } else {
            "Standard"
        }
    }
    pub fn change_difficulty(&mut self) -> &'static str {
        self.checkpoint();
        let b = &mut self.world.budgets;
        (b.demanding, b.relaxed) = match (b.demanding, b.relaxed) {
            (true, _) => (false, true),
            (_, true) => (false, false),
            _ => (true, false),
        };
        if b.demanding {
            "Demanding. Two extra crowns per home each day."
        } else if b.relaxed {
            "Relaxed. No administration and half building upkeep."
        } else {
            "Standard. Only larger towns pay administration."
        }
    }
    pub fn budget_action(&mut self, a: Action) -> Result<&'static str, String> {
        self.checkpoint();
        let v = &mut self.world.budgets.shares[a as usize];
        *v = match *v {
            100 => 50,
            50 => 150,
            _ => 100,
        };
        let message = match (a, *v) {
            (Action::Roads, 50) => "Half road upkeep. Backlogs slow farm carts.",
            (Action::Roads, 150) => "Repair crews need full city funding and a backlog.",
            (_, 50) => "Half departmental coverage and upkeep.",
            (_, 150) => "Extra departmental coverage and upkeep.",
            _ => "Department restored to the city rate.",
        };
        self.census();
        self.service_staff();
        Ok(message)
    }
    pub fn allocations(&self) -> [u32; 4] {
        self.world.budgets.shares
    }
    pub fn budget_lines(&self) -> Vec<String> {
        let b = &self.world.budgets;
        let [roads, care, schools, safety] = b.shares;
        let rate = self.finance_budget();
        let mut lines = vec![
            format!("City funding {rate}%"),
            "Department share of city rate".into(),
            format!("Roads {roads}%   Care {care}%"),
            format!("Schools {schools}%   Safety {safety}%"),
            "Cycle 100 / 50 / 150 / 100".into(),
            "Last road settlement".into(),
            format!("Normal {} crowns   Billed {} crowns", b.normal, b.spent),
            format!("Backlog {} crowns of work", b.backlog),
            format!("Farm cart speed {}%", b.cart_rate()),
        ];
        if b.backlog > 0 && rate < 100 {
            lines.push("Restore city funding to 100%".into());
        } else if b.backlog > 0 && roads != 150 {
            lines.push("Set roads to 150% for repairs".into());
        } else if b.backlog > 0 && b.spent > b.normal {
            let n = b.spent - b.normal;
            lines.push(format!(
                "At this pace {} days left",
                1 + (b.backlog - 1) / n
            ));
        } else {
            lines.push("Crews settle work at midnight".into());
        }
        lines.extend([
            "Care covers health and relief".into(),
            "Schools include research".into(),
            "Safety funds watch and fire".into(),
            format!(
                "{}   Admin {} crowns per day",
                self.difficulty_name(),
                b.administration(self.world.finance.households.len())
            ),
            "1 per 4 over 64, again over 160".into(),
            "Demanding adds 2 per home".into(),
        ]);
        lines
    }
    pub(super) fn valid_budgets(&self) -> bool {
        let b = &self.world.budgets;
        let limit = i64::from(SIZE).div_euclid(4);
        !(b.relaxed && b.demanding)
            && b.shares.iter().all(|s| matches!(s, 50 | 100 | 150))
            && (0..=limit).contains(&b.normal)
            && (0..=2 * b.normal).contains(&b.spent)
            && b.backlog >= 0
            && b.backlog <= limit.saturating_mul(self.day() as i64)
            && (b.normal > 0 || b.backlog == 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn first_receipt(mut c: City) -> u64 {
        for (kind, x, z, end, last) in [
            (Homes, 10, 49, 17, 51),
            (Farms, 10, 44, 13, 47),
            (Commerce, 37, 46, 38, 47),
        ] {
            assert!(c.edit(tile(x, z).unwrap(), tile(end, last).unwrap(), kind) > 0);
        }
        for t in 1..=150 {
            c.step();
            if c.world.economy.received > 0 {
                assert!(c.world.economy.conserved());
                return t;
            }
        }
        panic!("No cart reached the market");
    }

    #[test]
    fn road_savings_delay_real_carts_until_repairs() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(tile(10, 48).unwrap(), tile(41, 48).unwrap(), Road);
        c.project(0, None);
        let mut regular = c.clone();
        c.budget_action(Action::Roads)?;
        c.project(6, None);
        regular.project(6, None);
        assert_eq!(c.world.finance.cash - regular.world.finance.cash, 12);
        assert_eq!(c.world.budgets.backlog, 12);
        let slow = first_receipt(c.clone());
        let fast = first_receipt(regular.clone());
        assert!(slow > fast);
        let mut copy = City::new(46, c.capacity);
        copy.restore(&c.encode()?)?;
        c.budget_action(Action::Roads)?;
        c.project(7, None);
        copy.budget_action(Action::Roads)?;
        for _ in 0..7 {
            copy.project(1, None);
        }
        regular.project(7, None);
        assert!(c.world == copy.world);
        assert_eq!(c.world.budgets.backlog, 0);
        assert_eq!(c.world.finance.cash, regular.world.finance.cash);
        assert_eq!(c.world.budgets.cart_rate(), 100);
        assert!(!c.world.finance.unlimited && c.world.finance.cash > 0 && c.valid_finance());
        assert_eq!(first_receipt(c), fast);
        Ok(())
    }

    #[test]
    fn departments_charge_for_coverage() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(tile(10, 48).unwrap(), tile(41, 48).unwrap(), Road);
        let clinic = tile(14, 47).unwrap();
        assert!(c.edit(clinic, clinic, Clinic) > 0);
        for _ in 0..30 {
            c.step();
        }
        assert!(c.world.lots[&clinic].built());
        let mut regular = c.clone();
        c.budget_action(Action::Care)?;
        assert_eq!(c.effective_capacity(3), 22);
        assert_eq!(c.effective_capacity(4), 24);
        c.project(2, None);
        regular.project(2, None);
        assert!(c.world.finance.cash > regular.world.finance.cash);
        c.budget_action(Action::Care)?;
        assert_eq!(c.effective_capacity(3), 36);
        c.budget_action(Action::Schools)?;
        assert_eq!(c.effective_capacity(4), 18);
        c.budget_action(Action::Safety)?;
        assert_eq!(c.world.budgets.service(Kind::Watch), 50);
        assert_eq!(c.world.budgets.service(Kind::Bank), 100);
        assert!(c.valid_budgets() && !c.world.finance.unlimited);
        c.world.budgets.shares[0] = 0;
        assert!(!c.valid_budgets());
        Ok(())
    }
}

#[test]
fn graduated_bills_and_funded_recovery() -> Result<(), String> {
    let b = Budgets::default();
    assert_eq!(
        [64, 65, 160, 161].map(|h| b.administration(h)),
        [0, 1, 24, 25]
    );
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..7200 {
        c.step();
    }
    let mut hard = c.clone();
    hard.change_difficulty();
    let mut copy = City::new(46, hard.capacity);
    copy.restore(&hard.encode()?)?;
    for town in [&mut c, &mut hard, &mut copy] {
        town.project(720, None);
        assert!(town.valid_finance() && !town.world.finance.unlimited);
    }
    assert!(hard.world == copy.world);
    assert_eq!(
        c.world.finance.cash - hard.world.finance.cash,
        2 * 720 * c.world.finance.households.len() as i64
    );
    hard.change_difficulty();
    assert_eq!(hard.difficulty_name(), "Relaxed");
    hard.change_difficulty();
    for town in [&mut c, &mut hard] {
        for _ in 0..720 {
            town.step();
        }
    }
    assert_eq!(hard.world.finance.spending, c.world.finance.spending);
    Ok(())
}
