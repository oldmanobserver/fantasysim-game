use observer_content::Terrain;
use observer_sim::households::District;
use serde_json::{json, Value};
use std::time::Instant;
fn trial(seed: u32, n: usize, fast: bool, days: u32) -> (District, f64) {
    let mut d = District::new(seed, n);
    let now = Instant::now();
    if fast {
        d.advance(days)
    } else {
        d.daily(days)
    }
    std::hint::black_box(&d);
    (d, now.elapsed().as_secs_f64() * 1000.)
}
pub fn probe(t: &Terrain) -> Result<Value, String> {
    let mut rows = vec![];
    let mut first = [None; 2];
    let mut normal = [None; 2];
    let target = f64::from(t.validation.fast_day_ms);
    for n in t
        .validation
        .households
        .into_iter()
        .chain([125000, 250000, 500000, 1000000, 1600000, 3200000])
    {
        let days = if n <= 100000 { 360 } else { 30 };
        let period = f64::from(days);
        if days == 30 && first.iter().all(Option::is_some) {
            break;
        }
        let mut ms = [Vec::new(), Vec::new()];
        for i in 0..6 {
            let (a, ta) = trial(t.seed, n, i % 2 == 1, days);
            let (b, tb) = trial(t.seed, n, i % 2 == 0, days);
            if a != b {
                return Err(format!("divergent household state for {n}"));
            }
            if i > 0 {
                ms[i % 2].push(ta);
                ms[1 - i % 2].push(tb)
            }
        }
        let median = ms.clone().map(|mut times| {
            times.sort_by(f64::total_cmp);
            times[2]
        });
        for j in 0..2 {
            if median[j] > target * period && first[j].is_none() {
                first[j] = Some(n)
            }
            if median[j] > 120000. * period && normal[j].is_none() {
                normal[j] = Some(n)
            }
        }
        rows.push(json!({"households":n,"residents":n*4,"days":days,"daily_ms":ms[0],"interval_ms":ms[1],"daily_days_per_second":(period*1000.)/median[0],"interval_days_per_second":(period*1000.)/median[1],"speedup":median[0]/median[1],"equivalent":true}));
    }
    Ok(
        json!({"rows":rows,"fast_day_ms":target,"normal_day_ms":120000,"first_fast_miss_households":{"daily":first[0],"interval":first[1]},"first_normal_miss_households":{"daily":normal[0],"interval":normal[1]}}),
    )
}
