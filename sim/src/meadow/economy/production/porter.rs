//! Buyers send a named courier. Equipment remains booked until the lot arrives.
use super::*;
#[derive(PartialOrd, Ord, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Booking {
    kit: u64,
    horse: Option<u64>,
    mounted: bool,
}
impl Booking {
    pub(super) fn wheels(self) -> bool {
        self.horse.is_none()
    }
    pub(super) fn label(self) -> &'static str {
        if self.wheels() {
            "Handcart"
        } else if self.mounted {
            "Riding"
        } else {
            "Pack horse"
        }
    }
}
impl Production {
    pub(super) fn hired(&self, serial: u64) -> bool {
        self.transport.values().any(|b| b.horse == Some(serial))
    }
    pub(super) fn choose_mode(
        &self,
        site: Id,
        good: Good,
        units: u16,
        distance: u16,
        wide: bool,
        skilled: bool,
    ) -> Option<(i64, Option<Booking>)> {
        let mass = u32::from(units)
            * match good {
                Timber | Good::Stone | Ore | Iron => 15,
                Boards | Clay | Water => 6,
                _ => 2,
            };
        let legs = u32::from(distance) * 2;
        let mut choices = Vec::new();
        if mass <= 30 && legs <= 240 {
            choices.push((legs * 2, None));
        }
        let kit = |g| {
            self.lots.iter().find_map(|(&key, l)| {
                (l.good == g && l.place == site && l.reserved.is_none() && l.carrier.is_none())
                    .then_some(key)
            })
        };
        if wide && mass <= 120 && legs <= 320 {
            if let Some(key) = kit(Cart) {
                choices.push((
                    10 + legs * 3 / 2,
                    Some(Booking {
                        kit: key,
                        horse: None,
                        mounted: false,
                    }),
                ));
            }
        }
        if mass <= 90 && legs <= 480 && self.available(site, Hay) > 0 {
            if let (Some(key), Some(horse)) = (
                kit(Tack),
                self.herds
                    .get(&site)
                    .into_iter()
                    .flatten()
                    .find(|a| a.ready() && !self.hired(a.serial)),
            ) {
                let mounted = skilled && mass <= 20;
                choices.push((
                    22 + if mounted { legs.div_ceil(2) } else { legs },
                    Some(Booking {
                        kit: key,
                        horse: Some(horse.serial),
                        mounted,
                    }),
                ));
            }
        }
        choices
            .into_iter()
            .min()
            .map(|(duration, book)| (i64::from(duration / 48), book))
    }
    pub(super) fn book(&mut self, id: u64, b: Booking) {
        if b.horse.is_some() {
            let site = self.lots[&b.kit].place;
            assert!(self.take_goods(site, Hay, 1));
        }
        assert!(self.reserve(b.kit, id));
        self.transport.insert(id, b);
    }
    pub(super) fn release_booking(&mut self, id: u64) {
        if let Some(b) = self.transport.remove(&id) {
            self.cancel(b.kit, id);
        }
    }
    fn booking_live(&self, id: u64, b: Booking) -> bool {
        self.hauls.contains_key(&id)
            && self.lots.get(&b.kit).is_some_and(|l| {
                l.reserved == Some(id)
                    && if let Some(s) = b.horse {
                        l.good == Tack
                            && self
                                .herds
                                .get(&l.place)
                                .is_some_and(|h| h.iter().any(|a| a.serial == s && a.ready()))
                    } else {
                        l.good == Cart && !b.mounted
                    }
            })
    }
    pub(super) fn valid_bookings(&self) -> bool {
        let mut horses = BTreeSet::new();
        self.transport
            .iter()
            .all(|(&id, &b)| self.booking_live(id, b) && b.horse.is_none_or(|h| horses.insert(h)))
    }
    pub(super) fn clean_bookings(&mut self) {
        let stale: Vec<_> = self
            .transport
            .iter()
            .filter_map(|(&id, &b)| (!self.booking_live(id, b)).then_some(id))
            .collect();
        for id in stale {
            self.release_booking(id);
        }
    }
}
#[test]
fn porter_chooses_a_real_return_team() {
    let mut p = Production::default();
    p.deposit(3, Cart, 1, 0);
    p.deposit(3, Tack, 1, 0);
    p.deposit(3, Hay, 1, 0);
    let mut a = Animal::new(Species::Horse, 3, 1000, false);
    a.serial = 19;
    a.training = 60;
    a.health = 100;
    p.herds.insert(3, vec![a]);
    assert_eq!(p.choose_mode(3, Grain, 1, 2, true, true), Some((0, None)));
    assert!(p
        .choose_mode(3, Timber, 8, 21, true, false)
        .unwrap()
        .1
        .unwrap()
        .wheels());
    assert!(p.choose_mode(3, Timber, 8, 21, false, false).is_none());
    let b = p
        .choose_mode(3, Grain, 2, 41, false, false)
        .unwrap()
        .1
        .unwrap();
    assert_eq!(b.label(), "Pack horse");
    assert!(
        p.choose_mode(3, Grain, 2, 41, false, true)
            .unwrap()
            .1
            .unwrap()
            .mounted
    );
    p.book(10, b);
    assert!(p.take_horse(3).is_none());
    assert_eq!(p.available(3, Hay), 0);
    p.release_booking(10);
    assert_eq!(p.take_horse(3).unwrap().serial, 19);
    assert!(p.balanced());
}
