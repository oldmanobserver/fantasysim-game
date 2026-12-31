//! Voluntary Hearth congregations and their annual lantern ceremony.
//! Dates of the ceremony use the street clock. The museum keeps its own dates.
use super::*;

const FEE: i64 = 60;
const YEAR: u64 = 360;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Hearth {
    // A household passes on its rite the first time two generations
    // worship together. Once learned the lantern custom survives closure.
    lantern: bool,
    attending: bool,
    joy_left: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rites {
    homes: BTreeMap<Id, Hearth>,
    enabled: bool,
    day: u64,
    first: u64,
    last: u64,
    held: u64,
    absent: u64,
    last_homes: u32,
    last_lanterns: u32,
    lamp: Option<u64>,
}
impl Rites {
    pub(super) fn retain_sites(&mut self, sites: &BTreeMap<Id, Use>) {
        self.homes.retain(|id, _| sites.get(id) == Some(&Homes));
    }
    pub(super) fn attending(&self, id: Id) -> bool {
        self.homes.get(&id).is_some_and(|h| h.attending)
    }
    pub(super) fn joy(&self, home: Id) -> u32 {
        self.homes.get(&home).map_or(0, |h| {
            2 * u32::from(h.attending)
                + if h.joy_left > 0 {
                    if h.lantern {
                        8
                    } else {
                        6
                    }
                } else {
                    0
                }
        })
    }
    fn until(&self) -> u64 {
        if self.first == 0 {
            1
        } else {
            YEAR - (self.day - self.first) % YEAR
        }
    }
}
impl City {
    pub fn rites_action(&mut self) -> Result<&'static str, String> {
        self.checkpoint();
        let r = &mut self.world.rites;
        r.enabled = !r.enabled;
        Ok(if r.enabled {
            "Annual festival approved. 60 crowns per celebration."
        } else {
            "Festival paused. The congregation keeps its customs."
        })
    }

    pub(super) fn rites_day(&mut self) {
        let tick = self.world.ticks;
        let day = (tick + 240) / 720;
        if tick % 720 != 480 || day <= self.world.rites.day {
            return;
        }
        let mut seats = BTreeMap::<Id, u32>::new();
        for s in self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.kind == services::Kind::Temple && s.served > 0)
        {
            if let Some(road) = s.road {
                *seats.entry(self.network[road as usize]).or_default() += s.served;
            }
        }
        let mut household = BTreeMap::<Id, (bool, bool)>::new();
        if !seats.is_empty() {
            for (&id, p) in &self.world.economy.residents {
                let pair = household.entry(p.home).or_default();
                if self.working_age(id) {
                    pair.0 = true;
                } else {
                    pair.1 = true;
                }
            }
        }
        for h in self.world.rites.homes.values_mut() {
            h.attending = false;
            h.joy_left = h.joy_left.saturating_sub(1);
        }
        let mut count = 0;
        let mut young = 0;
        for (home, (adult, child)) in household {
            let Some(left) = self.district(home).and_then(|n| seats.get_mut(&n)) else {
                continue;
            };
            let need = 1 + u32::from(child);
            if !adult || *left < need {
                continue;
            }
            *left -= need;
            let h = self.world.rites.homes.entry(home).or_default();
            h.attending = true;
            h.lantern |= child;
            count += 1;
            young += u32::from(h.lantern);
        }
        let w = &mut self.world;
        let r = &mut w.rites;
        r.day = day;
        if !r.enabled || (r.first != 0 && !(day - r.first).is_multiple_of(YEAR)) {
            return;
        }
        if count == 0 || w.finance.cash < FEE || w.finance.arrears != 0 {
            if r.first != 0 {
                r.absent += 1;
            }
            return;
        }
        w.finance.cash -= FEE;
        w.finance.outside += FEE;
        if r.first == 0 {
            r.first = day;
        }
        if let Some(d) = w.evidence.festival {
            r.lamp = Some(d);
        }
        r.held += 1;
        r.last = day;
        r.last_homes = count;
        r.last_lanterns = young;
        for h in r.homes.values_mut().filter(|h| h.attending) {
            h.joy_left = 7;
        }
    }

    pub(super) fn valid_rites(&self) -> bool {
        let r = &self.world.rites;
        r.day <= (self.world.ticks + 240) / 720
            && r.first <= r.last
            && r.last <= r.day
            && r.last_homes <= u32::from(SIZE)
            && r.last_lanterns <= r.last_homes
            && r.lamp
                .is_none_or(|d| Some(d) == self.world.evidence.festival)
            && (if r.first == 0 {
                r.held == 0 && r.last == 0 && r.last_homes == 0 && r.absent == 0 && r.lamp.is_none()
            } else {
                r.last_homes > 0
                    && r.held > 0
                    && (r.last - r.first).is_multiple_of(YEAR)
                    && r.held <= 1 + (r.last - r.first) / YEAR
                    && r.absent <= 1 + (r.day - r.first) / YEAR - r.held
            })
            && r.homes.iter().all(|(id, h)| {
                self.world
                    .lots
                    .get(id)
                    .is_some_and(|l| l.kind == Homes && l.built())
                    && h.joy_left <= 7
                    && (h.joy_left == 0
                        || (r.held > 0 && r.day - r.last == u64::from(7 - h.joy_left)))
            })
    }
    pub fn rites_lines(&self) -> Vec<String> {
        let r = &self.world.rites;
        let attending = r.homes.values().filter(|h| h.attending).count();
        let young = r.homes.values().filter(|h| h.lantern).count();
        let mut out = vec![
            format!("Hearth faith   {} homes", r.homes.len()),
            format!("At temple   {attending}   Joy +2"),
            format!("Lamp bearers   {young} homes"),
            "Adults teach children at temple".into(),
            "Families keep the lantern rite".into(),
            format!("Annual vigil   {}", if r.enabled { "on" } else { "off" }),
            "60 crowns each   7 days of joy".into(),
            "Hearth +6   Lamp bearers +8".into(),
        ];
        out.push(if !r.enabled {
            "Enable to fund the vigil".into()
        } else if attending == 0 {
            "Connect and staff a temple".into()
        } else if self.world.finance.cash < FEE || self.world.finance.arrears > 0 {
            "Need 60 crowns and no arrears".into()
        } else {
            format!("Due in {} live days", r.until())
        });
        if r.first > 0 {
            out.extend([
                format!("First Day {}   Last Day {}", r.first, r.last),
                format!("Held {}   Missed {}", r.held, r.absent),
                format!("Total spent {} crowns", r.held * FEE as u64),
                format!("Last vigil   {} homes", r.last_homes),
                format!("Lanterns lit   {}", r.last_lanterns),
                r.lamp.map_or_else(
                    || "Honoring the first vigil".into(),
                    |d| format!("Black Tor tribute   H day {d}"),
                ),
            ]);
        }
        out
    }
}
#[test]
fn annual_vigil_passes_to_children() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    c.place_service(a - 2 * SIDE, services::Kind::Temple)?;
    while c.day() < 3 {
        c.step();
    }
    c.rites_action()?;
    while c.day() < 4 {
        c.step();
    }
    assert_eq!(c.world.rites.held, 1);
    assert_eq!(c.world.rites.last_lanterns, 0);
    while c.day() < 363 {
        c.step();
    }
    let mut replay = City::new(46, c.capacity);
    replay.restore(&c.encode()?)?;
    let mut paused = c.clone();
    paused.rites_action()?;
    for city in [&mut c, &mut replay, &mut paused] {
        while city.day() < 364 {
            city.step();
        }
        assert!(city.valid_rites() && city.valid_finance() && !city.world.finance.unlimited);
    }
    assert!(c.world == replay.world);
    assert_eq!(c.world.rites.held, 2);
    assert_eq!(paused.world.rites.held, 1);
    assert_eq!(paused.world.finance.cash - c.world.finance.cash, FEE);
    assert!(c.world.rites.last_lanterns > 0);
    assert!(c
        .world
        .rites
        .homes
        .keys()
        .any(|&id| c.world.rites.joy(id) == 10));
    c.world.rites.last_lanterns = u32::MAX;
    assert!(!c.valid_rites());
    Ok(())
}

#[test]
fn vigil_waits_for_temple_access() -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    city.author(creator::Action::Village, a, a)?;
    let spur = a - 3;
    city.edit(spur, a - 1, Road);
    city.place_service(spur - 2 * SIDE, services::Kind::Temple)?;
    while city.day() < 3 {
        city.step();
    }
    assert!(city.world.rites.homes.values().any(|h| h.attending));
    city.edit(spur, spur + 1, Erase);
    city.rites_action()?;
    while city.day() < 4 {
        city.step();
    }
    assert_eq!(city.world.rites.held, 0);
    assert!(city.world.rites.homes.values().all(|h| !h.attending));
    city.edit(spur, spur + 1, Road);
    while city.day() < 5 {
        city.step();
    }
    assert_eq!(city.world.rites.held, 1);
    assert!(city.valid_rites() && !city.world.finance.unlimited);
    Ok(())
}
