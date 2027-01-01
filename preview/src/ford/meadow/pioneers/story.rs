use super::*;

pub(super) fn page(g: &Meadow, p: PioneerRecord) -> Lesson {
    let city = &g.city;
    let mut lines = Vec::new();
    let mut note = String::from("No local family record");
    if let Some(id) = p.founder {
        if let Some(r) = city.world.economy.residents.get(&id) {
            lines.push(format!(
                "{} / {} / {} / {}.",
                city.resident_name(id),
                city.resident_stage(id),
                city.street_address(r.home),
                city.workplace_label(id)
            ));
            if let Some(first) = city.founding_story(id) {
                lines.extend(first.into_iter().skip(1));
            }
            let kin = city.family_links(id);
            if let Some((kind, who)) = kin
                .iter()
                .find(|(label, _)| *label == "Child")
                .or(kin.first())
            {
                lines.push(format!("{} / {}", kind, city.resident_name(*who)));
            }
            if let Some(event) = city.resident_history(id).first() {
                note = event.clone();
            }
        } else if let Some(q) = city.world.camp.as_ref().and_then(|c| c.people.get(&id)) {
            lines.push(format!("{} / {} years / {}. Follow the household into a home to see how their work and family change.",q.name,q.age_days/360,q.tradition.label()));
            note = format!("At camp / {:?}", q.duty);
        } else if let Some(entry) = city.world.lineage.people.get(&id) {
            lines.push(format!(
                "{} / recorded at {}. Open History to trace the deed.",
                city.resident_name(id),
                city.street_address(entry.home)
            ));
            note = entry.heir.map_or_else(
                || "No heir recorded".into(),
                |h| format!("Heir / {}", city.resident_name(h)),
            );
        }
    }
    if lines.is_empty() {
        lines.push("Check the founding district or the destination of a charter.".into())
    }
    Lesson {
        title: "Founder's story",
        text: lines.join("  "),
        hint: String::new(),
        evidence: note,
        done: false,
        visit: None,
    }
}

#[test]
fn founder_card_retains_identity_after_move() {
    let mut c = City::new(46, [36, 12, 16, 30, 24]);
    let party = settlers::Camp::new(settlers::Scenario::Wilderness, &mut c, 6000, 1).unwrap();
    let (&id, q) = party.people.iter().next().unwrap();
    let name = q.name.clone();
    c.world.camp = Some(party);
    let p = PioneerRecord {
        chapter: 13,
        founder: Some(id),
        ..Default::default()
    };
    c.world.pioneers = Some(p);
    let mut g = Meadow::from_city(c);
    assert!(page(&g, p).text.contains(&name));
    g.city
        .edit(tile(8, 48).unwrap(), tile(87, 48).unwrap(), Road);
    g.city
        .edit(tile(25, 49).unwrap(), tile(39, 51).unwrap(), Homes);
    for _ in 0..600 {
        g.city.step();
        if g.city.world.economy.residents.contains_key(&id) {
            break;
        }
    }
    let home = g.city.world.economy.residents[&id].home;
    g.act(Button::Pioneer(Action::Find));
    assert!(page(&g, p).text.contains(&name));
    assert_eq!(g.selected, Some(home));
    assert_eq!(g.city.world.pioneers.unwrap().chapter, 13);
}
