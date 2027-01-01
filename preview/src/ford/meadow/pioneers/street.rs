use super::*;
pub(super) fn title(n: u8) -> &'static str {
    match n {
        11 => "A street with a purpose",
        12 => "Land for a family",
        13 => "Moving day",
        14 => "Fields, shops and tools",
        15 => "From field to table",
        16 => "A resident's journal",
        17 => "Who lives here?",
        18 => "A working household",
        19 => "Room to grow",
        20 => "Roots and traditions",
        21 => "Upstairs and below",
        22 => "Care and learning",
        23 => "Who owns the shop?",
        24 => "An evening together",
        25 => "Keeping watch",
        26 => "Making tools",
        27 => "Supplies in reserve",
        28 => "Horse and harness",
        29 => "The public purse",
        30 => "When supplies run low",
        _ => unreachable!(),
    }
}
pub(super) fn lesson(g: &Meadow, n: u8, founder: Option<u64>) -> Lesson {
    let c = &g.city;
    let e = &c.world.economy;
    let make = |text: &str, hint: &str, evidence: String, done, visit| Lesson {
        title: title(n),
        text: text.into(),
        hint: hint.into(),
        evidence,
        done,
        visit,
    };
    match n {
        11 => {
            let roads = c.world.lots.values().filter(|l| l.kind.road()).count();
            make("Start a village street on flat ground near camp. A family needs room beside the road for its home and a route to food.",if roads==0{"Choose Road, then Dirt. Drag across clear ground."}else{"Extend a short stretch and leave open land alongside it for Homes."},format!("{roads} road tiles"),roads>=2,None)
        }
        12 => {
            let mut sites = 0;
            let mut linked = 0;
            let mut built = 0;
            for (&id, l) in &c.world.lots {
                if l.kind == Homes {
                    sites += 1;
                    if c.door(id).is_some() {
                        linked += 1;
                        if l.built() {
                            built += 1;
                        }
                    }
                }
            }
            make("Zone land for a household. Builders need time to finish a road-linked home before anyone can move in.",if sites==0{"Choose Zone, Homes and drag beside the street."}else if linked==0{"Reconnect a road to the front of a home site."}else{"Resume and inspect a home site to check construction and access."},format!("{sites} home sites / {linked} linked / {built} ready"),built>0,Some(9))
        }
        _ => make("", "", String::new(), false, None),
    }
}

#[cfg(test)]
fn village() -> Meadow {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let t = tile(44, 46).unwrap();
    c.author(creator::Action::Village, t, t).unwrap();
    for _ in 0..180 {
        c.step();
    }
    Meadow::from_city(c)
}
#[test]
fn roads_alone_do_not_house_people() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.edit(tile(42, 46).unwrap(), tile(46, 46).unwrap(), Road);
    let g = Meadow::from_city(c);
    assert!(lesson(&g, 11, None).done);
    assert!(!lesson(&g, 12, None).done);
    assert!(lesson(&village(), 12, None).done);
}
