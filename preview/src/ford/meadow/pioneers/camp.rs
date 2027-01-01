use super::*;
use observer_sim::meadow::{
    heritage_label,
    settlers::{Camp, Skill, Tradition},
    survey,
};

fn practice(t: Tradition) -> &'static str {
    match t {
        Tradition::RiverFarm => "Look for water with low flood risk.",
        Tradition::StoneTerrace => "Stone nearby helps terrace gardens.",
        Tradition::ForestGarden => "Mature trees help forest gardens.",
        Tradition::FishTrap => "Look for fish near the camp.",
        Tradition::KitchenGarden => "Rich soil helps kitchen gardens.",
        Tradition::Dryland => "Dryland growers can use drier sites.",
        Tradition::Pastoral => "Look for pasture and game.",
        Tradition::Wetland => "Wetland growers favor abundant water.",
    }
}

fn meet(c: &Camp, founder: Option<u64>) -> Lesson {
    let selected = founder.and_then(|id| c.people.get(&id));
    let p = selected.unwrap_or_else(|| c.people.values().next().unwrap());
    let kin = c.people.values().filter(|q| q.family == p.family).count();
    let skill = match p.skill {
        Skill::AnimalCare => "animal care",
        Skill::Carpentry => "carpentry",
        Skill::Gardening => "gardening",
        Skill::Foraging => "foraging",
        Skill::Learning => "learning",
    };
    Lesson {
        title:"Meet the first settlers",
        text:format!("{} is one of {} in this family. Adults share camp duties. Children learn during care. Each settler brings a tradition.", p.name, kin),
        hint:if selected.is_some() { format!("{} practice. {} Follow this settler as duties change.",p.tradition.label(),practice(p.tradition)) }
             else {"Keep time paused. Use Inspect on the camp and select a settler's name to follow them.".into()},
        evidence:format!("{} / age {} / {}", if p.ancestry.count_ones()>2 {"Mixed ancestry"} else {heritage_label(p.ancestry)},p.age_days/360,skill),
        done:selected.is_some(), visit:Some(10)
    }
}

pub(super) fn lesson(g: &Meadow, n: u8, founder: Option<u64>) -> Lesson {
    let Some(c) = g.city.world.camp.as_ref() else {
        return Lesson {
            title: "Start with settlers",
            text: "This map has no expedition to inspect.".into(),
            hint: "Choose Founding expedition in New Game or skip to the town lessons.".into(),
            evidence: "No camp".into(),
            done: false,
            visit: None,
        };
    };
    if c.people.is_empty() {
        return Lesson{title:"The families moved on",text:"Camp work ends when the last household moves out. Their previous duties belong to the founding story.".into(),hint:"Continue to the town lessons. Inspect homes to find former settlers.".into(),evidence:format!("{} settlers moved",c.home.moved.len()),done:n==1 && founder.is_some_and(|id| c.home.moved.contains_key(&id)),visit:Some(13)};
    }
    let s = c.stores;
    let a = c.cargo;
    let dawn = c.hours >= 22;
    match n {
        1=>meet(c,founder),
        2=> Lesson{
            title:"What did they bring?",
            text:format!("{}. {}. Supplies are finite. Adults unload them before they pitch tents.",c.scenario.label(),c.scenario.purpose()),
            hint:format!("Select the camp with Inspect. Count the {} tents, {} horses and {} wagons brought or held here. Food days include cargo.",s.tents+a.tents+c.pitched,s.horses+a.horses,s.wagons+a.wagons),
            evidence:format!("{} days of food / {} L water / {} tools / {} seed", c.food_days(),s.water+a.water,s.tools+a.tools,s.seed+a.seed),
            done:g.selected==Some(c.site),visit:Some(6)
        },
        3=>{
            let land=survey::scout(&g.city,c.site,c.site,c.calendar_day());
            let unsafe_site=land.as_ref().is_some_and(|v|v.slope>50||v.flood>35);
            Lesson{
                title:"Read the campsite",
                text:"You chose this site at departure. Compare its water, soil and timber. High flood risk or a steep slope can block permanent shelter.".into(),
                hint:if unsafe_site {"Cabins need flood risk at most 35 and slope at most 50. Plan nearby homes. Resume to watch the crew unload."}else{"Resume at 1x. Watch adults unload. Leave neighboring land clear for water runs and later gathering."}.into(),
                evidence:land.as_ref().map_or_else(||"Site survey unavailable".into(),|v| format!("Water {} / soil {} / timber {} / flood {} / slope {}",v.water,v.soil,v.timber,v.flood,v.slope)),
                done:land.is_some() && c.hours>0 && a.kg()==0,visit:Some(13)
            }
        },
        4=>Lesson{
            title:"Water, fuel and supper",
            text:"Adults fetch water, find fuel and cook automatically. Each settler needs two litres of water and one cooked portion at dawn. Animals drink too.".into(),
            hint:if a.kg()>0 {"Wait for unloading. Water runs start after the tents go up."}else if s.water==0 {"Keep adjacent water sources open. Floodwater takes fuel to boil."}else{"Follow a worker until supper is ready. After the first dawn, look for trips to gather, fish or hunt."}.into(),
            evidence:format!("{} L water / {} fuel / {} meals ready / {} hungry",s.water,s.fuel,c.cooked,c.hungry),
            done:c.cooked>=c.people.len() as u32 || (dawn && c.hungry==0),visit:Some(13)
        },
        5=>Lesson{
            title:"The first night",
            text:"At night adults take turns on watch while others sleep. Dawn records who went hungry, how much water was missing and who still needs shelter.".into(),
            hint:if !dawn {"Resume until the first 06:00. Follow a settler overnight to see their duty change."}else if c.hungry+c.dry>0 {"Leave gathering routes open. Check supplies again after the next dawn to see whether the shortage eases."}else{"Check the camp for exposed sleepers. Three people can share one tent or cabin."}.into(),
            evidence:format!("{} h in camp / {} hungry / {} L short / {} exposed",c.hours,c.hungry,c.dry,c.exposed()),
            done:dawn,visit:Some(0)
        },
        _=>survival(c,n),
    }
}

fn survival(_c: &Camp, _n: u8) -> Lesson {
    Lesson {
        title: "After dawn",
        text: "Camp work continues with shelter and provisions.".into(),
        hint: "Inspect the camp to compare stocks each dawn.".into(),
        evidence: "".into(),
        done: false,
        visit: Some(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use observer_sim::meadow::settlers::Scenario;
    fn party(s: Scenario, roots: u8) -> Meadow {
        let mut city = City::new(46, [36, 12, 16, 30, 24]);
        let c = Camp::new(s, &mut city, tile(41, 48).unwrap(), roots).unwrap();
        city.world.camp = Some(c);
        Meadow::from_city(city)
    }
    fn run(g: &mut Meadow, hours: usize) {
        let mut c = g.city.world.camp.take().unwrap();
        for _ in 0..hours {
            c.advance_hour(&g.city)
        }
        g.city.world.camp = Some(c);
    }
    #[test]
    fn meet_each_people_before_departing_camp() {
        for i in 0..8 {
            let g = party(Scenario::Homesteaders, 1 << i);
            let (&id, p) = g
                .city
                .world
                .camp
                .as_ref()
                .unwrap()
                .people
                .first_key_value()
                .unwrap();
            assert!(!lesson(&g, 1, None).done);
            assert!(!lesson(&g, 1, Some(u64::MAX)).done);
            let l = lesson(&g, 1, Some(id));
            assert!(l.done && l.text.contains(&p.name) && l.hint.contains(practice(p.tradition)));
            assert!(l.evidence.contains(heritage_label(1 << i)));
        }
    }
    #[test]
    fn founding_supplies_and_first_dawn() {
        for s in Scenario::ALL {
            let mut g = party(s, 255);
            g.selected = None;
            assert!(!lesson(&g, 2, None).done);
            g.selected = Some(g.city.world.camp.as_ref().unwrap().site);
            let l = lesson(&g, 2, None);
            assert!(l.done && l.text.contains(s.label()));
            assert!(!lesson(&g, 3, None).done && !lesson(&g, 4, None).done);
            run(&mut g, 21);
            assert!(!lesson(&g, 5, None).done);
            run(&mut g, 1);
            assert!(lesson(&g, 5, None).done);
            run(&mut g, 24);
            assert!(lesson(&g, 3, None).done);
        }
    }
}
