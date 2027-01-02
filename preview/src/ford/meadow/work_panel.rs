//! The map's work summary reads the same duties, stores and sites as the actors.
use super::super::ui::{Canvas, GOLD, SOFT, WHITE};
use super::*;
use observer_sim::meadow::{
    settlers::{Camp, Duty},
    works::Project,
};

#[derive(Default)]
struct Report {
    title: String,
    detail: String,
    status: String,
    meter: Option<(u64, u64)>,
    site: Option<Id>,
}

fn duty_label(d: Duty) -> &'static str {
    use Duty::*;
    match d {
        Unload => "Unloading the wagon",
        Pitch => "Raising tents",
        Water => "Fetching water",
        Rest => "Resting at camp",
        Sleep => "Sleeping",
        Watch => "Keeping watch",
        Fuel => "Collecting fuel",
        Cook => "Cooking meals",
        Tend => "Tending animals",
        Care => "Caring for children",
        MakeNet => "Making nets",
        Gather => "Gathering food",
        Fish => "Fishing",
        Hunt => "Hunting",
        Trap => "Setting traps",
        Timber => "Cutting timber",
        Search => "Searching for supplies",
        Survey => "Surveying land",
        Build => "Construction shift",
        Repair => "Making repairs",
        Fence => "Building fences",
        Sow => "Sowing seed",
        Reap => "Harvesting",
        Dry => "Drying food",
        Share => "Sharing food",
        Mend => "Mending clothes",
        CutHay => "Cutting hay",
        SplitLogs => "Splitting logs",
        AwaitRescue => "Waiting for rescue",
        CollectAid => "Collecting aid",
        RaiseBarn => "Raising the barn",
        FitBench => "Fitting a workbench",
    }
}

fn camp_report(c: &Camp, who: Option<u64>, d: Duty) -> Report {
    let n = c.people.values().filter(|p| p.duty == d).count();
    let label = who.and_then(|id| c.people.get(&id)).map_or_else(
        || {
            if n == 1 {
                "1 settler".into()
            } else {
                format!("{n} settlers")
            }
        },
        |p| p.name.clone(),
    );
    let mut r = Report {
        title: format!("{}  /  {label}", duty_label(d)),
        site: Some(c.site),
        ..Default::default()
    };
    let stores = c.stores;
    let packed = c.cargo.kg();
    match d {
        Duty::Unload => {
            let kg = stores.kg();
            r.detail = "Crates go from the wagon into shared camp stores.".into();
            r.status = format!("{kg} kg in camp    /    {packed} kg still packed");
            r.meter = Some((kg, kg + packed));
        }
        Duty::Water => {
            let goal = 2 * (c.people.len() as u32 * 2 + stores.horses * 20 + stores.livestock * 5);
            r.detail = "Filling the camp barrels for settlers and animals.".into();
            r.status = format!("Water {}    /    Two-day target {goal}", stores.water);
            r.meter = Some((stores.water.into(), goal.into()));
        }
        Duty::Pitch => {
            r.detail = "Putting up temporary shelter before building homes.".into();
            r.status = format!(
                "{} tents up    /    {} people without shelter",
                c.pitched,
                c.exposed()
            );
            let n = c.people.len() as u64;
            r.meter = Some((n.saturating_sub(c.exposed() as u64), n));
        }
        Duty::Cook => {
            r.detail = "Preparing food for the camp.".into();
            r.status = format!(
                "{} portions ready for {} settlers",
                c.cooked,
                c.people.len()
            );
            r.meter = Some((c.cooked.into(), c.people.len() as u64));
        }
        _ => {
            r.detail = format!(
                "Camp stores    Food {}    Water {}    Fuel {}    Timber {}",
                stores.food, stores.water, stores.fuel, stores.timber
            );
            r.status = if packed > 0 {
                format!("{packed} kg still packed")
            } else if c.exposed() > 0 {
                format!("{} people need shelter", c.exposed())
            } else {
                format!("{} people in temporary shelter", c.people.len())
            };
        }
    }
    r
}

fn project(city: &City, id: Id, p: &Project) -> Report {
    let level = ["Surface", "Underground", "Canopy", "Loft"][floor(id) as usize];
    let kind = if p.kind == Homes {
        "Home"
    } else {
        p.kind.label()
    };
    let mut r = Report {
        title: format!("{kind}  /  {level}  {}, {}", id % SIDE, id % PLANE / SIDE),
        site: Some(id),
        ..Default::default()
    };
    let delivery = p.delivered < p.timber;
    let task = if p.paused {
        "Work suspended"
    } else if p.workers.is_empty() {
        "Waiting for a crew"
    } else if delivery {
        "Bringing timber"
    } else if p.kind.road() {
        match city.world.lots[&id].progress {
            0 | 1 => "Preparing the roadbed",
            2 | 3 => "Leveling the road",
            _ => "Packing the surface",
        }
    } else {
        match city.world.lots[&id].progress {
            0 | 1 => "Laying foundations",
            2 => "Raising the frame",
            3 | 4 => "Building walls",
            _ => "Finishing the roof",
        }
    };
    r.detail = if let Some(&who) = p.workers.first().filter(|_| !p.paused) {
        let name = city
            .world
            .camp
            .as_ref()
            .and_then(|c| c.people.get(&who))
            .map_or_else(|| city.resident_name(who), |s| s.name.clone());
        let extra = if p.workers.len() > 1 {
            format!(" + {}", p.workers.len() - 1)
        } else {
            String::new()
        };
        format!("{task}    /    {name}{extra}")
    } else {
        task.into()
    };
    if p.workers.is_empty() {
        r.detail = city.work_blocker(id, p).into();
    }
    r.detail = format!(
        "{}    /    Crew {}/{}    /    {}",
        r.detail,
        p.workers.len(),
        p.crew,
        p.activity_age(city.world.ticks)
    );
    if delivery {
        r.status = format!("Timber delivered    {} / {} bundles", p.delivered, p.timber);
        r.meter = Some((p.delivered.into(), p.timber.into()));
    } else if p.kind.road() {
        let stages = u64::from(city.world.lots[&id].progress.saturating_sub(1));
        r.status = format!("Road progress  {}%", stages * 20);
        r.meter = Some((stages, 5));
    } else {
        let pct = 100 * u64::from(p.minutes) / u64::from(p.required.max(1));
        r.status = format!(
            "Work {pct}%   Timber {}/{}   {} labor h left",
            p.delivered,
            p.timber,
            p.required.saturating_sub(p.minutes).div_ceil(60)
        );
        r.meter = Some((p.minutes.into(), p.required.into()));
    }
    r
}

fn report(g: &Meadow) -> Option<Report> {
    let city = &g.city;
    let w = &city.world;
    let camp = w.camp.as_ref().filter(|c| !c.people.is_empty());
    let who = if let Some(Focus::Person(id)) = g.follow {
        Some(id)
    } else {
        None
    };
    let tracked = who.and_then(|id| camp?.people.get(&id));
    let selected = g.selected.map(|id| city.root(id));
    let mut first: Option<(Id, &Project)> = None;
    let mut active = 0;
    let mut roads = 0;
    if let Some(works) = &w.works {
        for (&id, p) in &works.sites {
            if !w
                .lots
                .get(&id)
                .is_some_and(|l| l.kind == p.kind && !l.built())
            {
                continue;
            }
            if who.is_some_and(|person| p.workers.contains(&person))
                || (who.is_none() && selected == Some(id))
            {
                return Some(project(city, id, p));
            }
            roads += usize::from(p.kind.road());
            if p.paused || p.workers.is_empty() {
                continue;
            }
            active += 1;
            let rank = |at, job: &Project| {
                (
                    job.kind == Homes,
                    floor(at) == g.reading_floor(),
                    !job.kind.road(),
                )
            };
            if first.is_none_or(|(other, q)| rank(id, p) > rank(other, q)) {
                first = Some((id, p));
            }
        }
    }
    if let (Some(c), Some(person)) = (camp, tracked) {
        return Some(camp_report(c, who, person.duty));
    }
    if who.is_none() {
        if let Some((id, p)) = first {
            let mut r = project(city, id, p);
            if active > 1 {
                r.title.push_str(&format!("    /    {active} active sites"));
            }
            return Some(r);
        }
        if let Some(c) = camp {
            let d = c
                .people
                .values()
                .filter(|p| p.adult())
                .map(|p| p.duty)
                .max_by_key(|&d| c.people.values().filter(|p| p.duty == d).count())
                .unwrap_or(Duty::Rest);
            return Some(camp_report(c, None, d));
        }
    }
    let people = &w.economy.residents;
    let id = who
        .filter(|i| people.contains_key(i))
        .or_else(|| people.keys().next().copied());
    let total = w.works.as_ref().map_or(0, |w| w.sites.len());
    if let Some(id) = id {
        let r = &people[&id];
        if who.is_none()
            && city.founding_phase()
            && total > 0
            && !(480..1320).contains(&city.minute())
        {
            // The 07:00 shift is posted at the end of that simulation hour.
            let left = (1440 + 480 - city.minute()) % 1440;
            return Some(Report {
                title: "Construction crews off duty".into(),
                detail: city
                    .arrival_timeline()
                    .unwrap_or_else(|| format!("{total} projects waiting")),
                status: format!("Next crew check in {} h {} min", left / 60, left % 60),
                meter: Some(((600 - left).into(), 600)),
                site: Some(r.at),
            });
        }
        return Some(Report {
            title: format!("{}  /  {}", city.resident_name(id), city.daily_action(id)),
            detail: format!(
                "{} residents    /    {} homes",
                people.len(),
                city.total.households
            ),
            status: format!("{total} open projects    /    {roads} unfinished road tiles"),
            site: Some(r.at),
            ..Default::default()
        });
    }
    (total > 0).then(|| Report {
        title: "Waiting for workers".into(),
        detail: format!("{total} open projects"),
        status: format!("{roads} unfinished road tiles"),
        ..Default::default()
    })
}

pub(super) fn show_activity(g: &Meadow) -> bool {
    match g.menu.activity {
        1 => true,
        2 => false,
        _ => {
            if g.tool == Inspect
                && g.selected.is_some_and(|id| {
                    g.city
                        .world
                        .works
                        .as_ref()
                        .is_some_and(|w| w.sites.contains_key(&g.city.root(id)))
                })
            {
                return true;
            }
            g.city
                .world
                .camp
                .as_ref()
                .is_some_and(|c| !c.people.is_empty())
                && g.city
                    .world
                    .settlement_source
                    .as_ref()
                    .is_none_or(|o| o.arrived == 0)
        }
    }
}

pub(super) fn draw(c: &mut Canvas<Button>, g: &Meadow) {
    if g.guided()
        || g.in_district
        || !ribbon::standard(g)
        || g.tray > 4
        || g.access.help
        || g.access.immersive
        || g.observing()
        || g.guide_index.is_some()
    {
        return;
    }
    if !show_activity(g) {
        return;
    }
    let Some(r) = report(g) else { return };
    let x = 372.;
    let y = 59.;
    let compact = g.work_folded;
    ribbon::frame(c, [x, y, 536., if compact { 36. } else { 107. }]);
    c.fitted(x + 13., y + 8., 346., 1, &r.title, GOLD);
    if let Some(id) = r.site.filter(|&id| id < SIZE) {
        let camp = g
            .city
            .world
            .camp
            .as_ref()
            .is_some_and(|c| c.site == id && !c.people.is_empty());
        c.button(
            [x + 367., y + 5., 78., 26.],
            "Find",
            if camp {
                Button::FindSettlers
            } else {
                Button::Locate(id)
            },
            false,
        );
    }
    c.button([x + 491., y + 5., 34., 26.], "X", Button::CloseWork, false);
    c.button(
        [x + 451., y + 5., 34., 26.],
        if compact { "+" } else { "-" },
        Button::FoldWork,
        false,
    );
    if compact {
        return;
    }
    c.fitted(x + 13., y + 37., 509., 0, &r.detail, WHITE);
    c.fitted(x + 13., y + 61., 313., 0, &r.status, SOFT);
    if let Some((id, p)) = r
        .site
        .and_then(|id| Some((id, g.city.world.works.as_ref()?.sites.get(&id)?)))
        .filter(|(id, p)| g.selected == Some(*id) && p.minutes < p.required)
    {
        c.button(
            [x + 332., y + 56., 90., 25.],
            if p.paused { "Resume" } else { "Pause job" },
            Button::WorkOrder(id, !p.paused, p.priority),
            false,
        );
        c.button(
            [x + 427., y + 56., 96., 25.],
            if p.priority { "Normal" } else { "Prioritize" },
            Button::WorkOrder(id, p.paused, !p.priority),
            p.priority,
        );
    } else if let Some((_, note)) = g
        .work_notice
        .filter(|(until, _)| g.city.world.ticks < *until && *until <= g.city.world.ticks + 20)
    {
        c.fitted(x + 338., y + 61., 184., 0, note, GOLD);
    } else if let Some(camp) = g.city.world.camp.as_ref().filter(|c| !c.people.is_empty()) {
        let waiting = camp.people.len();
        let housed = camp.home.moved.len();
        c.fitted(
            x + 344.,
            y + 61.,
            178.,
            0,
            &format!("Settlers housed  {housed} / {}", waiting + housed),
            GOLD,
        );
    }
    if let Some((n, total)) = r.meter.filter(|&(_, d)| d > 0) {
        c.rect([x + 13., y + 87., 510., 7.], [0.06, 0.09, 0.11]);
        c.rect(
            [
                x + 13.,
                y + 87.,
                510. * n.min(total) as f32 / total as f32,
                7.,
            ],
            [0.16, 0.69, 0.47],
        );
    } else {
        c.rect([x + 13., y + 89., 510., 1.], [0.25, 0.2, 0.1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn supplies_and_jobs_follow_the_town() {
        let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
        g.city.world.family_plots = true;
        g.city.start_frontier().unwrap();
        g.city.edit(5747, 5762, Road);
        g.city.edit(5747 + SIDE, 5762 + 3 * SIDE, Homes);
        for _ in 0..60 {
            if g.city.world.camp.is_some() {
                break;
            }
            g.city.step();
        }
        assert!(show_activity(&g));
        g.menu.activity = 2;
        assert!(!show_activity(&g));
        g.menu.activity = 0;
        let mut seen = [false; 5];
        for _ in 0..7200 {
            g.city.step();
            if !g.city.world.ticks.is_multiple_of(30) {
                continue;
            }
            let Some(r) = report(&g) else { continue };
            let c = g.city.world.camp.as_ref().unwrap();
            if r.title.starts_with("Unloading") {
                assert_eq!(r.meter, Some((c.stores.kg(), c.stores.kg() + c.cargo.kg())));
                seen[0] = true;
            }
            if r.title.starts_with("Fetching") {
                seen[1] = true;
            }
            if let Some(p) = r
                .site
                .and_then(|id| g.city.world.works.as_ref()?.sites.get(&id))
            {
                seen[2] |= p.kind.road();
                seen[3] |= p.kind == Homes;
            }
            if c.people.is_empty() && !g.city.world.economy.residents.is_empty() {
                assert!(!show_activity(&g));
                g.menu.activity = 1;
                assert!(show_activity(&g));
                seen[4] = true;
                break;
            }
        }
        assert_eq!(seen, [true; 5]);
    }
}
