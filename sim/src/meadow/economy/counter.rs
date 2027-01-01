//! The existing visit ledger settles the optional crown. Tickets only
//! schedule service. Food remains accounted for at the shared meal tick.
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::meadow) struct Ticket {
    site: Id,
    opened: u64,
    paid: bool,
}
impl Ticket {
    fn phase(self, now: u64) -> (&'static str, &'static str) {
        match now.saturating_sub(self.opened) {
            0..=1 if self.paid => ("Paying at the counter", "Taking payment"),
            0..=1 => ("Placing an order", "Taking an order"),
            2..=5 => ("Waiting for service", "Preparing orders"),
            6..=8 => ("Collecting an order", "Serving guests"),
            9..=14 => ("Visiting over refreshments", "Checking tables"),
            _ => ("Finishing a visit", "Clearing tables"),
        }
    }
    fn active(self, now: u64, person: Option<&Resident>) -> bool {
        self.opened <= now
            && now - self.opened < 18
            && person.is_some_and(|r| {
                r.target == Some(self.site) && r.leisure && !r.blocked && r.at == r.next
            })
    }
}
impl Economy {
    pub(super) fn open_ticket(&mut self, who: u64, site: Id, opened: u64, paid: bool) {
        self.tickets.insert(who, Ticket { site, opened, paid });
    }
    pub(super) fn clear_tickets(&mut self, now: u64) {
        self.tickets
            .retain(|id, t| t.active(now, self.residents.get(id)));
    }
    pub(super) fn valid_tickets(&self, now: u64) -> bool {
        self.tickets
            .iter()
            .all(|(id, t)| t.active(now, self.residents.get(id)))
    }
}
impl City {
    pub(super) fn counter_guest(&self, id: u64) -> Option<&'static str> {
        Some(
            self.world
                .economy
                .tickets
                .get(&id)?
                .phase(self.world.ticks)
                .0,
        )
    }
    pub(super) fn counter_worker(&self, site: Id) -> Option<&'static str> {
        let ticket = self
            .world
            .economy
            .tickets
            .values()
            .filter(|t| t.site == site)
            .min_by_key(|t| t.opened)?;
        Some(ticket.phase(self.world.ticks).1)
    }
}
#[test]
fn counter_service_is_saved_and_released() -> Result<(), String> {
    let mut c = City::house_walk([36, 12, 16, 30, 24])?;
    for _ in 0..720 {
        c.step();
        if let Some((&id, &ticket)) = c.world.economy.tickets.first_key_value() {
            assert_eq!(c.daily_action(id), ticket.phase(c.world.ticks).0);
            let bytes = c.encode()?;
            c.restore(&bytes)?;
            assert_eq!(c.world.economy.tickets[&id], ticket);
            assert_eq!(ticket.phase(ticket.opened + 6).1, "Serving guests");
            assert_eq!(ticket.phase(ticket.opened + 16).1, "Clearing tables");
            for _ in 0..19 {
                c.step();
            }
            assert!(!c.world.economy.tickets.contains_key(&id));
            return Ok(());
        }
    }
    Err("No guests arrived".into())
}
