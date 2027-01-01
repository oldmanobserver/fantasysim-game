//! Life clocks use live days. Projecting the historical ledger never ages a
//! street resident or causes a job exchange.
use super::*;

pub(super) const YEAR: u32 = 360;
const TRADES: [&str; 5] = ["farm", "market", "workshop", "clinic", "school"];
#[derive(Clone, Copy)]
pub(super) struct Span {
    pub grown: u32,
    pub elder: u32,
    pub end: u32,
}
pub(super) fn span(roots: u8) -> Span {
    // Ancestry is an eight-bit mask. Compute every combination once.
    static SPANS: std::sync::LazyLock<[Span; 256]> =
        std::sync::LazyLock::new(|| std::array::from_fn(|i| compute_span(i as u8)));
    SPANS[roots as usize]
}
fn compute_span(roots: u8) -> Span {
    // Mixed families inherit the mean of the represented lineages.
    let mut years = [0; 3];
    for (i, values) in [
        [18, 65, 80],
        [20, 100, 128],
        [24, 180, 240],
        [20, 90, 115],
        [18, 74, 96],
        [22, 110, 145],
        [18, 65, 82],
        [16, 58, 76],
    ]
    .into_iter()
    .enumerate()
    {
        if roots & (1 << i) != 0 {
            for (n, v) in years.iter_mut().zip(values) {
                *n += v;
            }
        }
    }
    let [grown, elder, end] = years.map(|n| n * YEAR / roots.count_ones().max(1));
    Span { grown, elder, end }
}

impl City {
    pub fn life_scale(&self, id: u64) -> f32 {
        let Some(r) = self.world.economy.residents.get(&id) else {
            return 1.;
        };
        let Some(age) = self.live_age(id) else {
            return 1.;
        };
        let s = span(r.ancestry);
        if age < s.grown {
            0.5 + 0.5 * (age as f32 / s.grown as f32)
        } else if age >= s.elder {
            0.94
        } else {
            1.
        }
    }

    fn aspiration(&self, id: u64, r: &Resident) -> (usize, &'static str) {
        let ticket = (id ^ u64::from(self.world.seed)).wrapping_mul(0x9e3779b97f4a7c15) >> 32;
        // School and practice can make a former fallback the preferred trade.
        if let Some(field) =
            (0..5).find(|&field| self.world.careers.premium(id, SERVICES[field]) >= 2)
        {
            return (field, "mastery");
        }
        if ticket.is_multiple_of(2) {
            let mut traditions = [(1, "guild"), (2, "forge"), (0, "grove")]
                .into_iter()
                .enumerate()
                .filter(|(i, _)| r.ancestry & (1 << i) != 0);
            let n = (ticket / 2) % u64::from(r.ancestry.count_ones().max(1));
            if let Some((_, choice)) = traditions.nth(n as usize) {
                return choice;
            }
        }
        ((ticket % 5) as usize, "interest")
    }
    // Only accept reciprocal offers. Keep every essential post staffed and
    // never move someone between disconnected districts or out of a duty.
    pub(super) fn exchange_posts(&self, e: &mut Economy) {
        let mut requests = BTreeMap::<(Id, usize, usize), Vec<u64>>::new();
        let mut swaps = Vec::new();
        for (&id, r) in &e.residents {
            let Some(job) = r.job else { continue };
            let Some(field) = self.world.lots[&job].kind.service() else {
                continue;
            };
            let Some(net) = self.district(job) else {
                continue;
            };
            let want = self.aspiration(id, r).0;
            if want == field || r.blocked || self.on_duty(id) {
                continue;
            }
            if let Some(partner) = requests.get_mut(&(net, want, field)).and_then(Vec::pop) {
                swaps.push((partner, id));
            } else {
                requests.entry((net, field, want)).or_default().push(id);
            }
        }
        for (a, b) in swaps {
            let old = e.residents[&a].job;
            let new = e.residents[&b].job;
            e.residents.get_mut(&a).unwrap().job = new;
            e.residents.get_mut(&b).unwrap().job = old;
        }
    }
    pub fn resident_profile(&self, id: u64) -> Option<[String; 3]> {
        let r = self.world.economy.residents.get(&id)?;
        let [identity, _, goal, progress] = self.life_lines(id, r);
        Some([identity, goal, progress])
    }
    pub(super) fn life_lines(&self, id: u64, r: &Resident) -> [String; 4] {
        let s = span(r.ancestry);
        let age = self.live_age(id).unwrap_or_default();
        let stage = if age < s.grown {
            "Child"
        } else if age >= s.elder {
            "Elder"
        } else {
            "Adult"
        };
        let stage = format!("{stage}   Age {}", age / YEAR);
        let (field, why) = self.aspiration(id, r);
        let action = if age < s.grown {
            "Learning before work"
        } else if self.on_duty(id) {
            "On duty before trade"
        } else if self.district(r.home).is_none() {
            "Needs road access"
        } else if r
            .job
            .is_some_and(|j| self.world.lots[&j].kind == SERVICES[field])
        {
            "Working chosen trade"
        } else if r.job.is_some() {
            "Seeking a weekly job swap"
        } else if self.institution_job(id).is_some() {
            "Serving an institution"
        } else {
            "Waiting for a local post"
        };
        [
            format!("{}   {stage}", r.heritage()),
            format!(
                "Ages   Adult {}  Elder {}  Life {}",
                s.grown / YEAR,
                s.elder / YEAR,
                s.end / YEAR
            ),
            format!("Preferred trade   {} ({why})", TRADES[field]),
            action.into(),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn workers_require_a_mutual_offer_and_a_shared_route() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..480 {
            c.step();
        }
        let mut e = c.world.economy.clone();
        let mut jobs = BTreeMap::new();
        for (&id, r) in &e.residents {
            if let Some(j) = r.job {
                jobs.insert(c.world.lots[&j].kind.service().unwrap(), (id, j));
            }
        }
        let (farmer, farm) = jobs[&0];
        let (merchant, shop) = jobs[&1];
        let ids = [farmer, merchant];
        e.residents.retain(|id, _| ids.contains(id));
        (0..10000)
            .find(|&seed| {
                c.world.seed = seed;
                c.aspiration(farmer, &e.residents[&farmer]).0 == 1
                    && c.aspiration(merchant, &e.residents[&merchant]).0 == 0
            })
            .expect("reciprocal interests");
        e.residents.get_mut(&merchant).unwrap().blocked = true;
        c.exchange_posts(&mut e);
        assert_eq!(e.residents[&farmer].job, Some(farm));
        e.residents.get_mut(&merchant).unwrap().blocked = false;
        c.exchange_posts(&mut e);
        assert_eq!(e.residents[&farmer].job, Some(shop));
        assert_eq!(e.residents[&merchant].job, Some(farm));
        c.exchange_posts(&mut e);
        assert_eq!(e.residents[&merchant].job, Some(farm));
        Ok(())
    }
}
