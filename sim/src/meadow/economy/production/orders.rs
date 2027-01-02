//! Recent requests are evidence of demand, distinct from completed deliveries.
use super::*;
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum ResultOfOrder {
    NoRoute,
    Stockout,
    Unaffordable,
    Unavailable,
    Booked { seller: Id, price: i64, haul: i64 },
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Enquiry {
    day: u64,
    site: Id,
    good: Good,
    result: ResultOfOrder,
}
impl Production {
    pub(super) fn enquire(&mut self, site: Id, good: Good, result: ResultOfOrder) {
        if self.enquiries.len() >= 512 {
            self.enquiries.pop_front();
        }
        self.enquiries.push_back(Enquiry {
            day: self.trading_day,
            site,
            good,
            result,
        });
    }
    pub(super) fn valid_enquiries(&self, day: u64) -> bool {
        self.enquiries.len() <= 512
            && self.enquiries.iter().all(|q| {
                q.day <= day
                    && q.site < SIZE
                    && match q.result {
                        ResultOfOrder::Booked {
                            seller,
                            price,
                            haul,
                        } => seller < SIZE && price > 0 && haul >= 0,
                        _ => true,
                    }
            })
    }
    pub(super) fn enquiry_lines(&self, id: Id) -> Vec<String> {
        use ResultOfOrder::*;
        self.enquiries
            .iter()
            .rev()
            .filter(|q| q.site == id)
            .take(3)
            .map(|q| {
                let why = match q.result {
                    NoRoute => "no route".into(),
                    Stockout => "no stock".into(),
                    Unaffordable => "short of funds".into(),
                    Unavailable => "check capacity or carrier".into(),
                    Booked {
                        seller,
                        price,
                        haul,
                    } => format!("ordered #{seller} for {price} incl. {haul} freight"),
                };
                format!("D{} {:?} / {why}", q.day, q.good)
            })
            .collect()
    }
}
#[test]
fn phase381_orders_retain_distinct_blockers() {
    use ResultOfOrder::*;
    let mut p = Production::default();
    for _ in 0..520 {
        p.enquire(1, Grain, Stockout);
    }
    p.enquire(1, Coat, NoRoute);
    p.enquire(1, Thread, Unaffordable);
    assert!(p.valid_enquiries(1));
    assert_eq!(p.enquiries.len(), 512);
    let lines = p.enquiry_lines(1);
    for (line, cause) in lines.iter().zip(["short of funds", "no route", "no stock"]) {
        assert!(line.contains(cause))
    }
}
