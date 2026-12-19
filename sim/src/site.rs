// X04. Integer centimetres relative to the village terrace. Cell boundaries
// are offset by half a tile, just like the renderer. All ranges are half open.
pub const ANCHOR: i32 = -4800;
pub const PORTAL: i32 = 0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Miner,
    Merchant,
    Warden,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume {
    pub floor: i32,
    pub ceiling: i32,
    pub owner: Role,
    pub public: bool,
}
pub const TUNNEL: Volume = Volume {
    floor: -400,
    ceiling: -80,
    owner: Role::Miner,
    public: true,
};
pub const SHOP: Volume = Volume {
    floor: 0,
    ceiling: 825,
    owner: Role::Merchant,
    public: true,
};
pub const CANOPY: Volume = Volume {
    floor: 900,
    ceiling: 1400,
    owner: Role::Warden,
    public: false,
};
#[derive(Default)]
struct Site(Vec<Volume>);
impl Site {
    fn insert(&mut self, v: Volume, role: Role) -> bool {
        if role != v.owner
            || v.floor >= v.ceiling
            || self
                .0
                .iter()
                .any(|a| a.floor < v.ceiling && v.floor < a.ceiling)
        {
            return false;
        }
        self.0.push(v);
        true
    }
    fn query(&self, [x, y, z]: [i32; 3], role: Role, edit: bool) -> Option<Role> {
        if !(ANCHOR - 400..ANCHOR + 400).contains(&x) || !(PORTAL - 140..PORTAL + 140).contains(&z)
        {
            return None;
        }
        self.0
            .iter()
            .find(|v| (v.floor..v.ceiling).contains(&y) && (role == v.owner || v.public && !edit))
            .map(|v| v.owner)
    }
}
pub fn address(x: i32) -> (i32, i32) {
    ((x + 1600).div_euclid(3200), (x + 1600).rem_euclid(3200))
}
pub fn verify() -> Result<usize, String> {
    use Role::*;
    let mut site = Site::default();
    if !site.insert(SHOP, Merchant)
        || !site.insert(CANOPY, Warden)
        || site.insert(TUNNEL, Merchant)
        || site.insert(
            Volume {
                ceiling: 1,
                ..TUNNEL
            },
            Miner,
        )
        || !site.insert(TUNNEL, Miner)
    {
        return Err("X04 excavation conflict".into());
    }
    let mut n = 0;
    for x in ANCHOR - 300..=ANCHOR + 300 {
        let (cell, l) = address(x);
        if cell * 3200 + l - 1600 != x || cell != if x < ANCHOR { -2 } else { -1 } {
            return Err("X04 seam drift".into());
        }
        for v in [TUNNEL, SHOP, CANOPY] {
            for actor in [Miner, Merchant, Warden] {
                for edit in [true, false] {
                    let pos = [x, v.floor + 50, PORTAL];
                    let expected = if actor == v.owner || (!edit && v != CANOPY) {
                        Some(v.owner)
                    } else {
                        None
                    };
                    if site.query(pos, actor, edit) != expected {
                        return Err(format!("X04 permission drift at {pos:?}"));
                    }
                    n += 1;
                }
            }
        }
    }
    site.0.retain(|v| v.owner != Miner);
    if site.0 != [SHOP, CANOPY] || site.query([ANCHOR, -200, 0], Miner, false).is_some() {
        return Err("X04 removal affected another layer".into());
    }
    Ok(n)
}
#[test]
fn independent_layers_across_negative_boundary() {
    assert_eq!(verify(), Ok(10818))
}
