use super::*;
impl City {
    /// Cheap enough for the map pass, without a district peer survey.
    pub fn business_stage(&self, id: Id) -> (u8, bool, bool) {
        self.world
            .enterprises
            .books
            .get(&id)
            .map_or((0, false, false), |b| {
                (
                    b.building.grade,
                    b.building.order.is_some(),
                    b.wear >= 2 || b.bankrupt.is_some() || b.interrupted == 3,
                )
            })
    }
}

fn name(kind: Use, g: u8) -> &'static str {
    let names = match kind {
        Commerce => [
            "Market stall",
            "Small shop",
            "Merchant shop",
            "Trading house",
            "Merchant hall",
            "Grand emporium",
            "Trading complex",
        ],
        Industry => [
            "Artisan workshop",
            "Established workshop",
            "Craft yard",
            "Guild workshop",
            "Manufacturing yard",
            "Great works",
            "Industrial complex",
        ],
        _ => [
            "Smallholding",
            "Established farm",
            "Productive farm",
            "Large farm",
            "Prosperous farm",
            "Farmstead",
            "Agricultural estate",
        ],
    };
    names[usize::from(g)]
}
impl City {
    pub fn business_notice(&self) -> Option<String> {
        let (&id, b) = self
            .world
            .enterprises
            .books
            .iter()
            .filter(|(_, b)| {
                b.building.grade >= 3
                    && b.building
                        .history
                        .last()
                        .is_some_and(|&(day, _)| day == self.day())
            })
            .max_by_key(|(_, b)| b.building.grade)?;
        Some(format!(
            "Business news - Day {} - {} opened at {id}",
            self.day(),
            name(b.kind, b.building.grade)
        ))
    }
    pub(in crate::meadow::enterprises) fn building_report(&self, id: Id, b: &Book) -> Vec<String> {
        let s = &b.building;
        let g = s.grade;
        let plot = self.world.plots[&id];
        let mut out = vec![format!(
            "{}   {}x{}",
            name(b.kind, g),
            plot.width,
            plot.depth
        )];
        if let Some(&(day, _)) = s.history.last() {
            let previous = s.history.iter().rev().find(|(_, i)| *i != id);
            out.push(format!(
                "Built day {day}{}",
                previous.map_or(String::new(), |(_, i)| format!("   From {i}"))
            ));
        }
        if b.bankrupt.is_some() || g == 6 {
            return out;
        }
        let Some(a) = self.world.finance.firms.get(&id) else {
            return out;
        };
        let staff = self
            .world
            .economy
            .residents
            .values()
            .filter(|r| r.job == Some(id))
            .count() as i64;
        let need = qualifying_days(b.kind, g);
        let reserve =
            (7 * a.wages.max(staff * PAYROLL)).max(120) + self.world.banking.firm_debt(id);
        let cost = price(b.kind, g);
        let (w, d) = dimensions(b.kind)[usize::from(g)];
        out.push(format!("Next  {}   {w}x{d}", name(b.kind, g + 1)));
        if let Some(q) = s.order {
            out.push(format!(
                "Building at {}   {} live days left",
                q.site,
                q.due.saturating_sub(self.world.ticks / 720)
            ));
            out.push(format!("Build {cost}   Land {}   Keep {reserve}", q.land));
            return out;
        }
        let status = if self.world.finance.unlimited {
            "Needs normal funds"
        } else if self.world.banking.city_owned(id) {
            "City property"
        } else if self.district(id).is_none() {
            "Restore road access"
        } else if !self.world.society.open(id) || b.interrupted > 0 {
            "Waiting for recovery"
        } else if b.wear > 0 {
            "Earn profits to repair wear"
        } else if !b.expanded {
            "Waiting for first fit-out"
        } else if staff
            < if !self.world.enterprises.hiring || g < 2 {
                1
            } else {
                3
            }
        {
            "Needs additional staff"
        } else if a.profit() <= 0 {
            "Needs profitable orders"
        } else if s.good_days < need {
            "Saving for improvements"
        } else if let Some(q) = self.business_order(id, b.kind, g) {
            out.push(format!("Build {cost}   Land {}   Keep {reserve}", q.land));
            if a.cash < cost + q.land + reserve {
                "Needs more cash"
            } else {
                "Eligible for weekly review"
            }
        } else {
            "No suitable connected land"
        };
        out.push(format!("{status}   {}/{need}", s.good_days));
        if !out.iter().any(|r| r.starts_with("Build ")) {
            out.push(format!("Build {cost} + land   Keep {reserve}"));
        }
        out
    }
}
