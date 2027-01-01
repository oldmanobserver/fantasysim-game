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
        title: "Meet the first settlers",
        text: if selected.is_some() {
            format!("{} belongs to a family of {}. Adults share work while children learn. Use Hint to see what this family's tradition means for the land.", p.name, kin)
        } else {
            format!("{} and the other families brought supplies for their first days. Select a name in the camp list to follow one settler into town.",p.name)
        },
        hint: if selected.is_some() {
            format!(
                "{} practice. {} Follow this settler as duties change.",
                p.tradition.label(),
                practice(p.tradition)
            )
        } else {
            "Keep time paused. Use Inspect on the camp and select a settler's name to follow them."
                .into()
        },
        evidence: format!(
            "{} / age {} / {}",
            if p.ancestry.count_ones() > 2 {
                "Mixed ancestry"
            } else {
                heritage_label(p.ancestry)
            },
            p.age_days / 360,
            skill
        ),
        done: selected.is_some(),
        visit: Some(10),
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
    if n == 1 {
        if let Some(name) = founder.and_then(|id| c.home.moved.get(&id)) {
            return Lesson{
                title: "Meet the first settlers",
                text: format!("{} has already left camp for a home. Follow the family in town to see how their work changes.",name),
                hint: "Use Inspect on the new home to see who lives there.".into(),
                evidence: format!("{} settlers moved",c.home.moved.len()),done: true,visit: Some(13)
            };
        }
    }
    if c.people.is_empty() {
        return Lesson{title: "The families moved on",text: "Camp work ends when the last household moves out. Their previous duties belong to the founding story.".into(),hint: "Continue to the town lessons. Inspect homes to find former settlers.".into(),evidence: format!("{} settlers moved",c.home.moved.len()),done: false,visit: Some(13)};
    }
    if c.winter.abandoned && n > 2 {
        return Lesson{
            title: "Help a stranded camp",
            text: "After seven bad dawns work stops. A fit adult needs a clear route to an open, staffed market within twelve steps between 08:00 and 17:00.".into(),
            hint: "Enable emergency food relief. Reserve two crowns and one market portion per settler. Check the route during opening hours.".into(),
            evidence: format!("{} portions / {} crowns needed / {} rescues",c.people.len(),c.people.len()*2,c.winter.rescues),
            done: false,visit: Some(0)
        };
    }
    let s = c.stores;
    let a = c.cargo;
    let dawn = c.hours >= 22;
    match n {
        1 => meet(c,founder),
        2 => Lesson{
            title: "What did they bring?",
            text: format!("{}. {}. Supplies are finite. Adults unload them before they pitch tents.",c.scenario.label(),c.scenario.purpose()),
            hint: format!("Select the camp with Inspect. Count the {} tents, {} horses and {} wagons brought or held here. Food days include cargo.",s.tents+a.tents+c.pitched,s.horses+a.horses,s.wagons+a.wagons),
            evidence: format!("{} days of food / {} L water / {} tools / {} seed", c.food_days(),s.water+a.water,s.tools+a.tools,s.seed+a.seed),
            done: g.selected==Some(c.site),visit: Some(6)
        },
        3 => {
            let land=survey::scout(&g.city,c.site,c.site,c.calendar_day());
            let unsafe_site=land.as_ref().is_some_and(|v|v.slope>50||v.flood>35);
            Lesson{
                title: "Read the campsite",
                text: "Resume time so adults can unload. Compare water, soil and timber. Flooding or a steep slope can block permanent shelter.".into(),
                hint: if unsafe_site {"Cabins need flood risk at most 35 and slope at most 50. Plan nearby homes. Resume to watch the crew unload."}else{"Resume at 1x. Watch adults unload. Leave neighboring land clear for water runs and later gathering."}.into(),
                evidence: land.as_ref().map_or_else(||"Site survey unavailable".into(),|v| format!("Water {} / soil {} / timber {} / flood {} / slope {}",v.water,v.soil,v.timber,v.flood,v.slope)),
                done: land.is_some() && c.hours>0 && a.kg()==0,visit: Some(13)
            }
        },
        4 => Lesson{
            title: "Water, fuel and supper",
            text: "Adults fetch water, find fuel and cook automatically. Each settler needs two litres of water and one cooked portion at dawn. Animals drink too.".into(),
            hint: if a.kg()>0 {"Wait for unloading. Water runs start after the tents go up."}else if s.water==0 {"Keep adjacent water sources open. Floodwater takes fuel to boil."}else{"Follow a worker until supper is ready. After the first dawn, look for trips to gather, fish or hunt."}.into(),
            evidence: format!("{} L water / {} fuel / {} meals ready / {} hungry",s.water,s.fuel,c.cooked,c.hungry),
            done: c.cooked>=c.people.len() as u32 || (dawn && c.hungry==0),visit: Some(13)
        },
        5 => Lesson{
            title: "The first night",
            text: "At night adults take turns on watch while others sleep. Dawn records who went hungry, how much water was missing and who still needs shelter.".into(),
            hint: if !dawn {"Resume until the first 06:00. Follow a settler overnight to see their duty change."}else if c.hungry+c.dry>0 {"Leave gathering routes open. Check supplies again after the next dawn to see whether the shortage eases."}else{"Check the camp for exposed sleepers. Three people can share one tent or cabin."}.into(),
            evidence: format!("{} h in camp / {} hungry / {} L short / {} exposed",c.hours,c.hungry,c.dry,c.exposed()),
            done: dawn,visit: Some(0)
        },
        _ => survival(c,n),
    }
}

fn survival(c: &Camp, n: u8) -> Lesson {
    let s = c.stores;
    let h = &c.home;
    let w = &c.winter;
    let bare = c.people.values().filter(|p| !p.clothing).count();
    let beds = (c.people.len() as u32).saturating_sub(c.cabins() * 3);
    let hay = s.horses + s.livestock.div_ceil(4);
    let dawn = c.hours >= 22;
    match n {
        6 => Lesson{
            title: "From tents to cabins",
            text: "A tent shelters three for now. In winter they need a cabin. Builders can fill walls with local stone, earth or reeds, but the roof takes timber.".into(),
            hint: if s.food<9 {"Builders need nine food portions in stores. Keep wild food routes open and let the adults gather."}
            else if s.timber==0 {"Leave woodland accessible. Watch for timber trips after dawn. On steep or flooded ground, plan homes instead."}
            else {"Watch for the first cabin. Each takes twelve sections. If flood risk exceeds 35 or slope exceeds 50, plan nearby homes."}.into(),
            evidence: format!("{} tents / {} sections / {} cabins / {} timber",c.pitched,h.beams,c.cabins(),s.timber),
            done: c.cabins()>0,visit: Some(13)
        },
        7 => {
            let wild=h.planted+h.harvest==0 && (s.seed+c.cargo.seed==0 || c.calendar_day()%360>=210);
            Lesson{
                title: "Wild food and seed",
                text: "A hungry camp may cook its last seed. A fenced garden on fertile soil can return both food and seed. A drying rack keeps some surplus for lean days.".into(),
                hint: if wild {"Without seed or outside sowing season, follow a gatherer. Keep a path to wild supplies until a harvest is possible."}
                    else if !h.fenced {"Watch for workers to spend four timber on a fence. Cabins come first. Leave soil and timber accessible."}
                    else {"Look for planting before day 210 of the growing year. You can continue as soon as seed is in the ground."}.into(),
                evidence: format!("{} seed / {} eaten / {} planted / {} reaped / {} gathered",s.seed+c.cargo.seed,w.seed_eaten,h.planted,h.harvest,c.field.harvested),
                done: h.planted+h.harvest>0 || (wild && c.field.harvested>0),visit: Some(3)
            }
        },
        8 if hay+c.cargo.horses+c.cargo.livestock==0 => Lesson{
            title: if w.animals_lost>0 {"After losing the herd"} else {"Living without a herd"},
            text: "This camp has no animals to feed. Families rely on stored food and what workers can carry back from nearby land.".into(),
            hint: "Follow a worker on a gathering trip. Keep nearby land open. Compare this camp with a livestock start in Harvest and Foaling.".into(),
            evidence: format!("{} gathered / {} food days / {} animals lost",c.field.harvested,c.food_days(),w.animals_lost),
            done: c.field.harvested>0 && c.food_days()>0,visit: Some(3)
        },
        8 => Lesson{
            title: "Feed the animals",
            text: "Each horse uses one fodder a day and up to four smaller animals share another. Four unfed dawns in a row cost the camp an animal.".into(),
            hint: "Wait for unloading and the first dawn. Check tomorrow's fodder. Keep pasture available for cutting hay before winter.".into(),
            evidence: format!("{} horses / {} livestock / {} fodder / {} per day",s.horses,s.livestock,s.fodder,hay),
            done: dawn && hay>0 && s.fodder>=hay && c.cargo.horses+c.cargo.livestock==0,visit: Some(3)
        },
        9 => Lesson{
            title: "Make and mend",
            text: "Workers use cloth for clothing and fishing gear. With stone, timber and cloth a carpenter can replace a missing tool. Those materials also matter for shelter.".into(),
            hint: if bare>0 {"Check cloth and follow an uncovered worker. Without spare cloth, plan a supply route as your town grows."}
                else {"Look for evidence of work after unloading. Watch for fishing gear, wear on tools or new tools made from stone."}.into(),
            evidence: format!("{} unclothed / {} cloth / {} tools / wear {} / net {}",bare,s.cloth,s.tools,h.wear,if c.field.gear {"yes"}else{"no"}),
            done: dawn && bare==0 && (c.field.gear || h.wear>0 || h.tool_stones>0 || c.cabins()>0), visit: Some(4)
        },
        _ => {
            let ready=dawn && beds==0 && bare==0 && s.fuel>=4 && c.food_days()>0 && w.short_days==0 && s.fodder>=hay;
            Lesson{
                title: "Prepare for winter",
                text: "Check supplies for one hard frost. Everyone needs clothing, cabin space and food. Heating alone takes four fuel. A long winter takes repeated deliveries.".into(),
                hint: if w.short_days>0 {"Check hunger and water at dawn. Seven consecutive bad days strand the camp. Prepare a staffed market, funds and emergency relief."}
                    else if beds+bare as u32>0 {"Check cabins and clothing. Leave building materials accessible. Try First Winter to see what happens in a cold snap."}
                    else if s.fodder<hay {"Check the herd. Keep pasture available for hay before frost."}
                    else if !ready {"Check for a full food day and four fuel. Keep timber nearby. Workers split logs as winter approaches."}
                    else {"A one-night reserve can run out. Inspect supplies each dawn and watch for rationing, cold nights and lost animals."}.into(),
                evidence: format!("{}d food / {} fuel / {} beds short / {} unclothed / {} cold nights",c.food_days(),s.fuel,beds,bare,w.cold_nights),
                done: ready, visit: Some(0)
            }
        }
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
    #[test]
    fn observe_real_cabins_garden_and_crafts() {
        let mut city = City::new_game(13, [1; 5]);
        city.world.camp = Some(Camp::new(Scenario::Wilderness, &mut city, 4500, 1).unwrap());
        let mut g = Meadow::from_city(city);
        for n in 6..=10 {
            assert!(!lesson(&g, n, None).done);
        }
        run(&mut g, 55 * 24);
        for n in 6..=9 {
            let l = lesson(&g, n, None);
            assert!(l.done, "{} {}", l.title, l.evidence);
        }
    }
    #[test]
    fn lesson_copy_fits_guide() {
        for s in Scenario::ALL {
            let mut g = party(s, 255);
            for hours in [0, 22, 48, 24 * 7] {
                run(&mut g, hours);
                for n in 1..=10 {
                    let l = lesson(&g, n, None);
                    assert!(
                        l.text.len() <= 170 && l.hint.len() <= 145 && l.evidence.len() <= 75,
                        "{} / {} / {}",
                        l.text,
                        l.hint,
                        l.evidence
                    );
                }
            }
        }
    }
    #[test]
    fn check_reserves_and_stranded_recovery() {
        let mut g = party(Scenario::Homesteaders, 255);
        run(&mut g, 24);
        assert!(lesson(&g, 8, None).done);
        {
            let c = g.city.world.camp.as_mut().unwrap();
            c.home.beams = 24;
            c.stores.fuel = 4;
        }
        assert!(
            lesson(&g, 10, None).done,
            "{}",
            lesson(&g, 10, None).evidence
        );
        g.city.world.camp.as_mut().unwrap().stores.fodder = 0;
        assert!(!lesson(&g, 8, None).done);
        assert!(!lesson(&g, 10, None).done);
        {
            let c = g.city.world.camp.as_mut().unwrap();
            c.winter.animals_lost = c.stores.horses + c.stores.livestock;
            c.stores.horses = 0;
            c.stores.livestock = 0;
            c.field.harvested = 0;
        }
        let l = lesson(&g, 8, None);
        assert!(!l.done && l.title.contains("losing"));
        g.city.world.camp.as_mut().unwrap().winter.abandoned = true;
        assert!(lesson(&g, 10, None).hint.contains("relief"));
        assert!(!lesson(&g, 6, None).done);
    }
}
