//! Report 11 reconstruction. The log omits seed, curved paths and brush state.
//! Use seed 46, default brushes and endpoint edits. Samples are observations, not targets.
use super::super::{
    City,
    Use::{self, *},
};
const EDITS: &[(u64, Use, u16, u16)] = &[
    (0, Road, 5105, 5132),
    (0, Road, 5245, 6109),
    (0, Road, 6109, 6481),
    (0, Road, 6481, 7229),
    (0, Road, 5106, 6094),
    (0, Road, 6218, 6965),
    (0, Road, 6965, 7962),
    (0, Road, 7229, 7852),
    (0, Road, 7962, 7976),
    (0, Homes, 5231, 5244),
    (0, Homes, 5367, 5726),
    (0, Homes, 5849, 5985),
    (0, Homes, 6220, 5851),
    (0, Homes, 6344, 6720),
    (0, Homes, 7838, 6729),
    (0, Homes, 6605, 6103),
    (0, Homes, 6841, 6969),
    (0, Homes, 7713, 7093),
    (0, Homes, 7464, 6968),
    (0, Homes, 7215, 6843),
    (0, Homes, 7850, 7225),
    (0, Homes, 7103, 6727),
    (0, Homes, 7846, 6726),
    (0, Road, 5128, 7980),
    (0, Road, 7976, 7980),
    (0, Road, 5104, 5097),
    (0, Road, 5097, 7949),
    (0, Road, 7961, 7949),
    (0, Road, 6094, 6089),
    (0, Road, 6964, 6957),
    (0, Road, 7587, 7577),
    (0, Road, 6234, 6243),
    (0, Road, 6115, 5247),
    (0, Road, 6363, 7479),
    (0, Road, 7231, 7235),
    (0, Commerce, 6110, 5990),
    (0, Commerce, 5246, 5866),
    (0, Commerce, 5863, 5865),
    (0, Commerce, 5493, 5864),
    (0, Commerce, 6362, 6358),
    (0, Commerce, 7230, 6363),
    (0, Commerce, 7105, 6361),
    (0, Commerce, 6980, 6361),
    (0, Commerce, 6731, 6359),
    (0, Commerce, 6482, 6482),
    (0, Commerce, 6090, 6090),
    (0, Commerce, 6214, 6714),
    (0, Commerce, 6840, 6589),
    (0, Commerce, 6834, 6836),
    (0, Industry, 7082, 7460),
    (0, Industry, 7462, 7088),
    (0, Road, 7587, 7587),
    (0, Road, 7587, 7587),
    (0, Industry, 7826, 7712),
    (0, Farms, 5229, 5346),
    (0, Farms, 5970, 5346),
    (0, Farms, 5477, 5349),
    (0, Farms, 5600, 5596),
    (0, Farms, 5724, 5722),
    (0, Farms, 5847, 5847),
    (0, Farms, 7108, 6367),
    (0, Farms, 7356, 7855),
    (0, Farms, 6119, 5248),
    (52, School, 5718, 5718),
    (56, Clinic, 6984, 6984),
    (63, Homes, 7706, 7836),
    (63, Homes, 7356, 7855),
    (76, Road, 5133, 7985),
    (77, Road, 7981, 7984),
    (79, Road, 7237, 7240),
    (80, Road, 6245, 6248),
    (88, Homes, 7860, 5252),
    (110, Road, 7986, 7990),
    (113, Road, 7990, 5138),
    (117, Road, 5133, 5138),
    (119, Road, 6249, 6254),
    (121, Road, 7241, 7246),
    (126, Homes, 7865, 5258),
    (140, Road, 7991, 7995),
    (142, Road, 7996, 5144),
    (143, Road, 5138, 5144),
    (145, Road, 6254, 6259),
    (147, Road, 7246, 7251),
    (152, Commerce, 7371, 7871),
    (154, Industry, 5263, 6135),
    (158, Homes, 6379, 7251),
    (168, Road, 7997, 8002),
    (172, Road, 8002, 5274),
    (175, Road, 5274, 5274),
    (177, Road, 5144, 5274),
    (180, Road, 6260, 6265),
    (182, Road, 7252, 7258),
    (185, Homes, 7877, 5269),
    (198, Road, 8002, 8008),
    (200, Road, 5150, 5156),
    (205, Road, 8009, 5157),
    (207, Road, 6266, 6272),
    (209, Road, 7258, 7264),
    (212, Farms, 7884, 5275),
    (219, Road, 8009, 8016),
    (223, Road, 8014, 5286),
    (224, Road, 5157, 5286),
    (226, Road, 6273, 6278),
    (228, Road, 7265, 7270),
    (232, Homes, 7889, 5282),
    (238, Road, 8017, 8019),
    (240, Road, 8019, 5291),
    (242, Road, 5162, 5291),
    (244, Road, 6279, 6283),
    (246, Road, 7270, 7275),
    (250, Homes, 7894, 5411),
    (251, Homes, 5163, 5163),
    (252, Homes, 5287, 5290),
    (264, Road, 7949, 8445),
    (266, Road, 8445, 8478),
    (267, Road, 8479, 8485),
    (271, Road, 8019, 8515),
    (273, Road, 8486, 8515),
    (278, Homes, 8390, 8119),
    (280, Homes, 8366, 7852),
    (282, Homes, 8347, 8090),
    (284, Homes, 8074, 8340),
    (302, Commerce, 7383, 7885),
    (310, Clinic, 8127, 8127),
    (312, Clinic, 8135, 8135),
    (320, School, 8632, 8632),
];
fn replay(large: bool) {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.family_plots = true;
    c.start_residential_growth();
    if !large {
        c.edit(5747, 5762, Road);
        c.edit(5871, 6120, Homes);
    }
    for t in 0..332 {
        if large {
            for &(_, k, a, b) in EDITS.iter().filter(|x| x.0 == t) {
                c.edit(a, b, k);
            }
        }
        c.step();
        if let Some((_, reported)) = [
            (60, 84),
            (120, 172),
            (180, 247),
            (240, 337),
            (300, 476),
            (332, 532),
        ]
        .into_iter()
        .find(|p| p.0 == t + 1)
        {
            println!("large={large} tick={} reported={reported} people={} homes={} pupils={} open={:?} pending={:?}",t+1,c.total.people,c.total.households,c.total.pupils,c.total.open,c.total.pending);
        }
    }
    assert!(c.total.households > 0);
    let data = c.encode().unwrap();
    c.restore(&data).unwrap();
}
#[test]
fn report_11() {
    replay(true);
    replay(false);
}

#[test]
fn phase388_market_street() {
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.family_plots = true;
    c.start_residential_growth();
    c.start_frontier().unwrap();
    for t in 0..332 {
        for &(_, k, a, b) in EDITS.iter().filter(|x| x.0 == t) {
            c.edit(a, b, k);
        }
        c.step();
    }
    println!(
        "Report 11 / 37 shops and 23 workshops. Paced day one {:?}, pending {:?}",
        c.total.open, c.total.pending
    );
    assert!(c.total.open[1] + c.total.pending[1] < 37);
    assert!(c.total.open[2] + c.total.pending[2] < 23);
    assert!(c.valid_capital());
    for (&site, l) in &c.world.lots {
        if matches!(l.kind, Commerce | Industry) && l.progress > 0 {
            assert!(c.world.capital.projects.contains_key(&site));
            println!("Funded {site} {:?}", c.investment_report(site));
        }
    }
    let data = c.encode().unwrap();
    c.restore(&data).unwrap();
    assert!(c.valid_capital());
}

#[test]
fn phase420_report_replay_and_reference_district() -> Result<(), String> {
    use crate::meadow::{
        briefing::{Remedy, Urgency},
        needs::Plan,
        settlers::{Camp, Scenario},
        tile,
    };
    let mut c = City::new_game(46, [36, 12, 16, 30, 24]);
    c.world.camp = Some(Camp::new(
        Scenario::Homesteaders,
        &mut c,
        tile(48, 43).unwrap(),
        1,
    )?);
    c.begin_frontier(0)?;
    assert_eq!(c.register().camping.len(), 6);
    let opening = c.briefing();
    assert_eq!(opening[0].row.action, Plan::Zone(Homes));
    assert_eq!(opening[0].urgency, Urgency::Shortage);
    assert!(opening[0].row.detail.contains("unplaced 2"));
    let mut replay = City::new_game(46, [36, 12, 16, 30, 24]);
    replay.world.family_plots = true;
    replay.start_residential_growth();
    for t in 0..332 {
        for &(_, kind, a, b) in EDITS.iter().filter(|e| e.0 == t) {
            replay.edit(a, b, kind);
        }
        replay.step();
    }
    let r = replay.planning_totals(None);
    assert_eq!(r.missed, replay.world.economy.relief.missed);
    assert_eq!(r.hungry as usize, replay.short_homes().len());
    assert_eq!(
        r.services[4].demand,
        replay.districts.values().map(|d| d.pupils).sum::<u32>()
    );
    eprintln!("Report 11, recorded 532, reconstructed {}. {} homes short / {} missed / {} clinic places / {} schools",replay.total.people,r.hungry,r.missed,r.services[3].capacity,r.services[4].open);
    // The incomplete edit log is not a save. Exercise the exact population
    // separately as a planning fixture, without pretending it was replayed.
    let mut reference = City::new_game(46, [36, 12, 16, 30, 24]);
    reference.total.people = 532;
    reference.total.open = [14, 34, 23, 2, 2];
    reference.total.staffed = [14, 33, 23, 2, 2];
    reference.total.needs[1] = 1;
    reference.districts.insert(0, reference.total.clone());
    reference.world.economy.relief.missed = 10;
    let snapshot = reference.planning_totals(None);
    assert_eq!(snapshot.services[3].demand, 532);
    assert_eq!(snapshot.services[4].open, 2);
    let rows = reference.briefing();
    assert_eq!(rows[0].urgency, Urgency::Critical);
    assert_eq!(
        rows.iter()
            .find(|a| a.row.action == Plan::Zone(Commerce))
            .unwrap()
            .remedy,
        Remedy::Hire
    );
    Ok(())
}

/// The historical trace records user edits, not all fields of a saved game.
/// Check the complete arrival balance at each observed timestamp.
#[test]
fn phase436_report_release_gate() -> Result<(), String> {
    let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
    city.world.family_plots = true;
    city.start_residential_growth();
    city.start_frontier()?;
    let mut original = None;
    for t in 0..332 {
        for &(_, kind, a, b) in EDITS.iter().filter(|e| e.0 == t) {
            city.edit(a, b, kind);
        }
        city.step();
        if [60, 120, 180, 240, 300, 332].contains(&(t + 1)) {
            let people = city.register();
            let ids = people.present();
            assert_eq!(ids.len(), 6);
            assert_eq!(&ids, original.get_or_insert_with(|| ids.clone()));
            assert_eq!(city.world.settlement_source.as_ref().unwrap().arrived, 0);
            println!(
                "Tick {} present {} housed {} homes {} open {:?} pending {:?} pupils {} missed {}",
                t + 1,
                ids.len(),
                people.housed.len(),
                city.total.households,
                city.total.open,
                city.total.pending,
                city.total.pupils,
                city.world.economy.relief.missed
            );
        }
    }
    let saved = city.encode()?;
    city.restore(&saved)?;
    assert_eq!(Some(city.register().present()), original);
    Ok(())
}
