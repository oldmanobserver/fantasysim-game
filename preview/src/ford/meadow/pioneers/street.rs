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
        13 => {
            let camp = c.world.camp.as_ref();
            let moved = camp.map_or(0, |k| {
                k.home
                    .moved
                    .keys()
                    .filter(|id| e.residents.contains_key(id))
                    .count()
            });
            let done = founder.map_or_else(
                || camp.map_or(!e.residents.is_empty(), |_| moved > 0),
                |id| e.residents.contains_key(&id),
            );
            let evidence = if let Some(id) = founder.filter(|_| done) {
                format!(
                    "{} / {}",
                    c.resident_name(id),
                    c.street_address(e.residents[&id].home)
                )
            } else if let Some(k) = camp {
                let next = k.people.values().next().map_or(0, |first| {
                    k.people
                        .values()
                        .filter(|p| p.family == first.family)
                        .count()
                });
                format!("{moved} settlers housed / next family needs {next} places")
            } else {
                format!("{} residents", e.residents.len())
            };
            let hint = if done {
                "Inspect the new home. Look for familiar names on the household list."
            } else if camp.is_some_and(|k| k.village.loan.is_some()) {
                "Wait for the borrowed horse to return before a family can move."
            } else {
                "Zone Homes by a road. Make room for the whole family, allow their ancestry and unload all cargo before the last family leaves."
            };
            make("Follow the move from camp into town. Families move together, in order. Look for your first settler among the new residents.",hint,evidence,done,Some(13))
        }
        14 => {
            let [farms, shops, mills, ..] = c.total.staffed;
            let hint = if farms == 0 {
                "Zone Farms on good land along the road. Keep a route open to workers."
            } else if shops == 0 {
                "Zone Commerce on the same road network so shops can receive deliveries."
            } else if mills == 0 {
                "Zone Industry for a workshop. An empty workplace may need more working adults."
            } else {
                "Inspect each workplace to see who works there and when."
            };
            make(
"Build a local economy. Farmers raise food, shops supply families and workshops make tools. Staff all three.",
hint,
format!("Staffed farms {farms} / shops {shops} / workshops {mills}"),
farms>0&&shops>0&&mills>0,Some(4))
        }
        15 => {
            let blocked = e.deliveries.values().filter(|d| d.blocked).count();
            let hint = if blocked > 0 {
                "Restore the road between farm and shop. A blocked delivery cannot reach the counter."
            } else if e.produced == 0 {
                "Check the farm has staff, then resume through a work shift."
            } else {
                "Connect the staffed farm and shop by road. Resume and watch for a delivery, then inspect a home's meals."
            };
            make(
"Trace the first food delivery. Farmers put food into stock. A carrier takes it to market, where shoppers can buy it for their families.",
hint,
format!("Produced {} / received {} / blocked {blocked}",e.produced,e.received),
e.produced>0&&e.receipts>0&&e.received>0,Some(2))
        }
        16 => {
            let reader = (g.tray == 12)
                .then(|| c.journal_id(g.selected, g.resident_index))
                .flatten();
            let target = reader
                .or_else(|| founder.filter(|id| e.residents.contains_key(id)))
                .or_else(|| e.residents.keys().next().copied());
            let evidence = target.map_or_else(
                || "No settled residents yet".into(),
                |id| format!("{} / {}", c.resident_name(id), c.resident_stage(id)),
            );
            make(
"A resident's journal connects a name to a life. Open one and compare the day's events with what you see on the street.",
"Inspect an occupied home, choose a name and open Read journal. Keep the journal open to check this step.",
evidence,reader.is_some(),Some(10))
        }
        17 | 19 | 20 => {
            let selected = g.selected.map(|s| c.root(s));
            let Some((&pid, person)) = e.residents.iter().find(|(_, r)| Some(r.home) == selected)
            else {
                return make(match n{
17=>"A home can hold several generations. Find a household and see which stages of life the residents have reached.",
19=>"Compare the size of a family with its sleeping space. A crowded family may need time to improve its home or move.",
_=>"Meet the people behind a home's design. Inspect a household to see how ancestry and community rules differ."
},"Choose Inspect and select an occupied home.",format!("{} occupied households",c.total.households),false,Some(if n==20{10}else{9}));
            };
            let home = person.home;
            let members = e.residents.iter().filter(|(_, r)| r.home == home);
            let count = members.clone().count();
            match n {
                17 => {
                    let children = members
                        .filter(|(id, _)| c.resident_stage(**id) == "Child")
                        .count();
                    make(
"Children grow up here. Adults look for work and elders share the household. Age and ancestry shape when each resident reaches a new stage.",
"Choose a name to read a journal. Compare family members or visit another home.",
format!("{count} residents / {children} children / {} {}",c.resident_name(pid),c.resident_stage(pid)),true,Some(9))
                }
                19 => {
                    let (beds, spare) = c.sleeping_spaces(home);
                    let hint = if count > beds as usize {
                        "Leave room for a family project or zone a larger home nearby. Check meals and wages while the family waits."
                    } else {
                        "Look for a larger plot to compare. House Walk also shows households under pressure."
                    };
                    make(
"Beds measure comfort. A family can use spare space briefly, but prolonged crowding weighs on morale. Families may expand or relocate.",
hint,format!("{count} residents / {beds} beds / {spare} spare places"),true,Some(9))
                }
                _ => {
                    let rule = match c.zone_rule(home).mode {
                        1 => "Preferred",
                        2 => "Restricted",
                        _ => "Open",
                    };
                    make(
"Ancestry travels with a resident. A community rule guides future arrivals. The building style can be chosen separately.",
"Compare a name in the household with the parcel's community rule. Living Street shows all eight peoples.",
format!("{} / {} / {rule}",c.resident_name(pid),person.heritage()),true,Some(10))
                }
            }
        }
        18 => {
            let workers = e.residents.values().filter(|r| r.job.is_some()).count();
            let receipt = e.residents.keys().find_map(|&id| c.wage_receipt(id));
            make(
"Work keeps the household fed. A job creates a shift. Look for a wage payment that actually reached a household.",
if workers==0{"Check road access from homes to workplaces and allow adults time to find jobs."}else{"Resume past the daily accounts. Inspect a staffed business to check whether it can pay."},
receipt.clone().unwrap_or_else(||format!("{workers} workers / waiting for wages")),receipt.is_some(),Some(4))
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

#[test]
fn moving_tracks_the_settler_by_id() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    c.world.camp =
        Some(settlers::Camp::new(settlers::Scenario::Wilderness, &mut c, 6000, 1).unwrap());
    let mut g = Meadow::from_city(c);
    assert!(!lesson(&g, 13, Some(1)).done);
    g.city
        .edit(tile(8, 48).unwrap(), tile(87, 48).unwrap(), Road);
    g.city
        .edit(tile(25, 49).unwrap(), tile(39, 51).unwrap(), Homes);
    for _ in 0..600 {
        g.city.step();
        if lesson(&g, 13, Some(1)).done {
            break;
        }
    }
    assert!(lesson(&g, 13, Some(1)).done);
    assert!(!lesson(&g, 13, Some(99999)).done);
}
#[test]
fn village_progress_requires_real_supply_and_wages() {
    let mut g = village();
    for _ in 0..2880 {
        if lesson(&g, 15, None).done && lesson(&g, 18, None).done {
            break;
        }
        g.city.step();
    }
    assert!(lesson(&g, 15, None).done);
    assert!(lesson(&g, 18, None).done);
    assert_eq!(
        lesson(&g, 14, None).done,
        g.city.total.staffed[..3].iter().all(|n| *n > 0)
    );
}
#[test]
fn journal_and_household_use_current_selection() {
    let mut g = village();
    let id = *g.city.world.economy.residents.keys().next().unwrap();
    for n in [16, 17, 19, 20] {
        assert!(!lesson(&g, n, Some(id)).done);
    }
    g.act(Button::Journal(id));
    for n in [16, 17, 19, 20] {
        assert!(lesson(&g, n, Some(id)).done);
    }
    assert!(lesson(&g, 20, None)
        .evidence
        .contains(g.city.world.economy.residents[&id].heritage()));
}
