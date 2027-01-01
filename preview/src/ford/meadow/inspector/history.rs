use super::*;

pub(super) fn rows(city: &City, id: Id, regulars: bool) -> Vec<Row> {
    let (visits, unique) = city.visits_today(id);
    let mut rows = vec![Row::heading(format!(
        "Today    {visits} visits   /   {unique} people"
    ))];
    if regulars {
        rows.push(Row::link("View recent events", I(Action::Regulars)));
        rows.push(Row::heading("Two or more visits in the last 7 days"));
        let frequent = city.place_regulars(id);
        if frequent.is_empty() {
            rows.push(Row::text("No repeat local visitors yet"));
        }
        for (who, count) in frequent {
            rows.push(Row::person(
                format!("{}    {count} visits", city.resident_name(who)),
                who,
            ));
        }
    } else {
        rows.push(Row::link(
            "Regular visitors   /   Last 7 days",
            I(Action::Regulars),
        ));
        let history = city.place_history(id);
        if history.is_empty() {
            rows.push(Row::text("No recorded visits or changes yet"));
        }
        for (who, event) in history {
            rows.push(match who {
                Some(person) => Row::person(event, person),
                None => Row::text(event),
            });
        }
        let deliveries = city.supplier_history(id);
        if !deliveries.is_empty() {
            rows.push(Row::heading("Supplier records"));
            rows.extend(deliveries.into_iter().map(Row::text));
        }
    }
    rows
}
#[test]
fn visitor_history_reopens_real_people_and_their_places() -> Result<(), String> {
    let mut g = Meadow::from_city(City::festival([36, 12, 16, 30, 24])?);
    let id = g
        .city
        .venue_ids()
        .into_iter()
        .max_by_key(|&i| g.city.visits_today(i).0)
        .unwrap();
    let before = g.city.encode()?;
    g.act(Button::Locate(id));
    g.act(I(Action::Tab(Tab::History)));
    let who = rows(&g.city, id, false)
        .into_iter()
        .find_map(|row| match row.action {
            Some(I(Action::Person(who)))
                if g.city
                    .favorite_destinations(who)
                    .iter()
                    .any(|(place, _)| *place == id) =>
            {
                Some(who)
            }
            _ => None,
        })
        .unwrap();
    g.act(I(Action::Page(2)));
    g.act(I(Action::Person(who)));
    assert_eq!(g.inspector.page, 0);
    g.act(I(Action::Back));
    assert_eq!(g.inspector.page, 2);
    g.act(I(Action::Regulars));
    assert!(g.inspector.regulars);
    assert_eq!(g.inspector.page, 0);
    assert!(before == g.city.encode()?);
    Ok(())
}
