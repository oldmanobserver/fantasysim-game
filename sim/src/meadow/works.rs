//! Material and labor accounts for settlements with real founding parties.
use super::*;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Works {
    pub sites: BTreeMap<Id, Project>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub kind: Use,
    pub owner: Option<u64>,
    pub tiles: u16,
    pub minutes: u32,
    pub required: u32,
    pub timber: u32,
    pub delivered: u32,
    pub crew: u8,
    pub workers: Vec<u64>,
}

impl Project {
    /// Labor in person-minutes and construction timber in 5 kg bundles.
    pub fn plan(kind: Use, tiles: u16, owner: Option<u64>) -> Option<Self> {
        let (hours, timber, crew) = match kind {
            Road => (1, 0, 2),
            Stone => (4, 0, 3),
            Homes => (42, 6, 2),
            Farms => (48, 5, 2),
            Commerce => (84, 12, 3),
            Industry => (126, 18, 3),
            School => (450, 32, 4),
            Clinic => (600, 42, 4),
            _ => return None,
        };
        let extra = u32::from(tiles.saturating_sub(4));
        Some(Self {
            kind,
            owner,
            tiles,
            minutes: 0,
            required: (hours + extra * 2) * 60,
            timber: timber + extra,
            delivered: 0,
            crew,
            workers: Vec::new(),
        })
    }
}
impl City {
    pub fn enable_works(&mut self) {
        self.world.works.get_or_insert_with(Works::default);
    }
    /// Painted land has no bill. Only claimed properties can become projects.
    pub fn construction_plan(&self, id: Id) -> Option<Project> {
        let lot = self.world.lots.get(&id)?;
        if lot.built() || lot.progress == 0 {
            return None;
        }
        let tiles = if lot.kind.road() {
            1
        } else {
            let p = self.world.plots.get(&id)?;
            u16::from(p.width) * u16::from(p.depth)
        };
        let owner = if lot.kind == Homes {
            self.world
                .camp
                .as_ref()
                .and_then(|c| c.people.values().next().map(|p| p.family))
        } else {
            None
        };
        Project::plan(lot.kind, tiles, owner)
    }
}

#[test]
fn phase365_scope() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.enable_works();
    c.edit(248, 252, Homes);
    assert!(c.construction_plan(248).is_none());
    let quote = Project::plan(Homes, 3, Some(1)).unwrap();
    assert_eq!(quote.required, 42 * 60);
    assert!(Project::plan(Clinic, 6, None).unwrap().timber > quote.timber);
    assert!(Project::plan(Inspect, 1, None).is_none());
    c.restore(&c.encode().unwrap()).unwrap();
    assert!(c.world.works.unwrap().sites.is_empty());
}
