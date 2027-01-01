//! Player-created settlements use the region as their only foreign market.
use super::*;

impl City {
    pub fn found_region(&mut self, size: Extent) {
        self.world.independent = true;
        self.open_province(size);
    }
    pub fn region_independent(&self) -> bool {
        self.world.independent
    }
    pub fn regional_resource(&self, site: u16) -> Option<&'static str> {
        Some(match self.district_terrain(site)? {
            Landform::Ridges => "Ore",
            Landform::Lowlands => "Fish",
            Landform::Vale
                if (self.world.seed ^ u32::from(site))
                    .count_ones()
                    .is_multiple_of(2) =>
            {
                "Timber"
            }
            Landform::Vale => "Grain",
        })
    }
    pub fn town_name(&self, site: u16) -> Option<String> {
        self.regional_city(site)?;
        Some(self.survey(site)?.name)
    }
    /// One entry per physical road crossing, west to east or north to south.
    pub fn regional_links(&self) -> Vec<(u16, Id, u16, Id)> {
        let Some(p) = &self.province else {
            return vec![];
        };
        let side = p.state.size.side();
        let mut links = Vec::new();
        for &site in p.state.epochs.keys() {
            let Some(a) = self.regional_city(site) else {
                continue;
            };
            for (other, stride, first) in
                [(site + 1, SIDE, SIDE - 1), (site + side, 1, PLANE - SIDE)]
            {
                if stride == SIDE && other.is_multiple_of(side) {
                    continue;
                }
                let Some(b) = self.regional_city(other) else {
                    continue;
                };
                for k in 0..SIDE {
                    let x = k * stride;
                    let y = x + first;
                    if a.world
                        .lots
                        .get(&y)
                        .is_some_and(|l| l.kind.road() && l.built())
                        && b.world
                            .lots
                            .get(&x)
                            .is_some_and(|l| l.kind.road() && l.built())
                    {
                        links.push((site, y, other, x));
                    }
                }
            }
        }
        links
    }
}

#[test]
fn player_settlements_start_alone_and_remain_independent() -> Result<(), String> {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.found_region(Extent::Village);
    let a = tile(44, 46).unwrap();
    c.author(creator::Action::Village, a, a)?;
    for _ in 0..720 * 8 {
        c.step();
    }
    assert_eq!(c.region_totals().0, 1);
    assert!(c
        .reaches()
        .iter()
        .all(|r| r.population == 0 && r.towns == 0));
    assert!(c.regional_links().is_empty());
    c.enter_district(2)?;
    assert!(c.world.lots.is_empty() && c.region_independent());
    let data = c.encode()?;
    let mut copy = City::new_game(46, c.capacity);
    copy.restore(&data)?;
    assert!(copy.region_independent());
    assert!(copy
        .regional_city(copy.capital_number())
        .unwrap()
        .region_independent());
    Ok(())
}
