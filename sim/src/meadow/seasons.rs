//! Calendar weather is deterministic for a valley and a five-day forecast.
use super::*;
pub const YEAR: u64 = 360;
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Seasons {
    pub(super) cover: bool,
    pub(super) funded: bool,
    spent: u64,
}
pub(super) fn climate(day: u64, seed: u32) -> (&'static str, &'static str, u64) {
    let date = day - 1;
    let weather = ((date / 5).wrapping_mul(37) + u64::from(seed) * 17) % 13;
    match date % YEAR / 90 {
        0 if date >= 15 && weather < 3 => ("Spring", "Heavy rain", 80),
        0 => ("Spring", "Showers", 100),
        1 if weather < 6 => ("Summer", "Drought", 55),
        1 => ("Summer", "Sunny", 110),
        2 if weather < 3 => ("Autumn", "Storm", 75),
        2 => ("Autumn", "Harvest", 125),
        _ if weather < 6 => ("Winter", "Hard frost", 45),
        _ => ("Winter", "Snow", 65),
    }
}
#[test]
fn weather_belongs_to_land() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(province::Extent::Village);
    let a = c.district_number();
    let b = a + 1;
    c.enter_district(b)?;
    let calendar = |c: &City| {
        (1..=360)
            .map(|d| climate(d, c.landscape_seed()))
            .collect::<Vec<_>>()
    };
    let one = calendar(c.regional_city(a).unwrap());
    let two = calendar(&c);
    assert_ne!(one, two);
    c.enter_district(a)?;
    c.restore(&c.encode()?)?;
    assert_eq!(calendar(c.regional_city(b).unwrap()), two);
    assert_eq!(calendar(&c), one);
    Ok(())
}
impl City {
    pub fn weather(&self) -> &'static str {
        climate(self.day(), self.landscape_seed()).1
    }
    pub fn season_action(&mut self) -> Result<&'static str, String> {
        self.checkpoint();
        let s = &mut self.world.seasons;
        s.cover = !s.cover;
        Ok(if s.cover {
            "Farm relief authorized from next midnight."
        } else {
            "Relief ends at next midnight."
        })
    }
    pub(super) fn seasons_day(&mut self) {
        let bad = self.world.crises.drought_rate().is_some()
            || climate(self.day(), self.landscape_seed()).2 < 100;
        let cost = self.cover_cost();
        let w = &mut self.world;
        let s = &mut w.seasons;
        s.funded = s.cover && bad && cost > 0 && w.finance.cash >= cost && w.finance.arrears == 0;
        if s.funded {
            w.finance.cash -= cost;
            w.finance.outside += cost;
            s.spent += cost as u64;
        }
    }
    fn cover_cost(&self) -> i64 {
        3 * self
            .world
            .plots
            .keys()
            .filter(|id| {
                floor(**id) != 1 && self.world.lots[id].kind == Farms && self.world.lots[id].built()
            })
            .count() as i64
    }
    pub(super) fn valid_seasons(&self) -> bool {
        let s = &self.world.seasons;
        s.spent.is_multiple_of(3)
            && (!s.funded || s.spent > 0)
            && s.spent <= self.day().saturating_mul(3 * u64::from(SIZE))
    }
    pub(super) fn crop_rate(&self) -> u64 {
        let rate = self
            .world
            .crises
            .drought_rate()
            .unwrap_or_else(|| climate(self.day(), self.landscape_seed()).2);
        if self.world.seasons.funded {
            rate.max(95)
        } else if self.world.cultures.benefit(2) {
            rate.max(85)
        } else {
            rate
        }
    }
    pub fn season_lines(&self) -> Vec<String> {
        let d = self.day();
        let date = (d - 1) % YEAR;
        let (season, weather, rate) = climate(d, self.landscape_seed());
        let s = &self.world.seasons;
        let next = 5 - (date % 5);
        let (_, forecast, expected) = climate(d + next, self.landscape_seed());
        let mut stock = [0u64; 3];
        for (id, n) in &self.world.economy.stock {
            stock[match self.world.lots[id].kind {
                Farms => 0,
                Commerce => 1,
                _ => 2,
            }] += u64::from(*n);
        }
        vec![
            format!("{season}   Year {}", 1 + (d - 1) / YEAR),
            format!("Month {}   Day {}", 1 + date / 30, 1 + date % 30),
            format!("Today   {weather}   {rate}%"),
            format!("In {next} days   {forecast} {expected}%"),
            format!("Season ends in {} days", 90 - date % 90),
            format!("Field output {}%", self.crop_rate()),
            if self.world.works.is_some() {
                if date >= 90 {
                    "Sowing closed until spring".into()
                } else {
                    format!("{} days to sow / 14 wet days", 90 - date)
                }
            } else {
                "Indoor farms stay at 100%".into()
            },
            format!("Aid policy   {}", if s.cover { "on" } else { "off" }),
            format!("Paid today   {}", if s.funded { "Yes" } else { "No" }),
            format!("3 crowns per field   {} total", self.cover_cost()),
            self.provision_forecast(),
            "Irrigation and covers to 95%".into(),
            format!("Spent {} crowns", s.spent),
            format!("Farm {}   Market {}", stock[0], stock[1]),
            format!("Home stock {}   Need {}", stock[2], self.total.people),
            {
                let a = self.provision_audit();
                format!("Missed {} / {} homes short next", a.missed, a.short_homes)
            },
        ]
    }
}
#[test]
fn funded_frost_recovery() -> Result<(), String> {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..900 {
        c.step();
    }
    c.project(271 - c.day(), None);
    let mut bare = c.clone();
    c.season_action()?;
    let mut copy = c.clone();
    copy.restore(&c.encode()?)?;
    for town in [&mut bare, &mut c, &mut copy] {
        for _ in 0..1440 {
            town.step();
        }
        assert!(
            town.valid_finance() && !town.world.finance.unlimited && town.world.economy.conserved()
        );
    }
    assert!(
        c.world == copy.world && c.world.seasons.spent == 6 && c.crop_rate() > bare.crop_rate()
    );
    assert_eq!(climate(361, 46).0, "Spring");
    assert!(climate(185, 46).2 > climate(275, 46).2);
    Ok(())
}
