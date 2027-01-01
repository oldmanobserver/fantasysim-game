//! Author operations use the normal land validator. The scenario is a typed,
//! single-successor graph: access -> continuous interval -> commemorative title.
use super::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Village,
    Ferry,
    CopyRoad,
    Stamp,
    Banks,
    Duration,
    Threshold,
    Cycle,
    Start,
    Sail,
    Buy,
    Stop,
}
use Action::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize)]
enum Event {
    Flood,
    Recovery,
    LeftShort,
    RightShort,
    LeftRoad,
    RightRoad,
    Title,
    Halt,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interval {
    serial: u64,
    from: u64,
    due: u64,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Creator {
    #[serde(default)]
    pub(super) depot_authored: bool,
    pub(super) depot: Vec<province::Conveyance>,
    roads: Vec<(Id, Id, Use)>,
    banks: Option<[Id; 2]>,
    edits: VecDeque<(u64, Action, Id, Id)>,
    // Successors indexed by trigger, timer and title nodes.
    next: [Option<usize>; 3],
    duration: u64,
    threshold: u8,
    active: bool,
    stores: [u8; 2],
    sailing: bool,
    warning: [bool; 2],
    serial: u64,
    timer: Option<Interval>,
    pub award: Option<u64>,
    events: VecDeque<(u64, Event)>,
}
impl Default for Creator {
    fn default() -> Self {
        Self {
            depot_authored: false,
            depot: Vec::new(),
            roads: vec![],
            banks: None,
            edits: VecDeque::new(),
            next: [Some(1), Some(2), None],
            duration: 90,
            threshold: 3,
            active: false,
            stores: [7; 2],
            sailing: true,
            warning: [false; 2],
            serial: 0,
            timer: None,
            award: None,
            events: VecDeque::new(),
        }
    }
}
fn append<T>(q: &mut VecDeque<T>, item: T) {
    if q.len() >= 64 {
        q.pop_front();
    }
    q.push_back(item);
}
impl Creator {
    fn validate_graph(&self) -> Result<(), String> {
        let mut seen = [false; 3];
        let mut node = Some(0);
        while let Some(n) = node {
            if n >= 3 {
                return Err("Missing rule node".into());
            }
            if seen[n] {
                return Err(format!("Rule cycle at node {}. Remove title link.", n + 1));
            }
            seen[n] = true;
            node = self.next[n];
        }
        if self.next != [Some(1), Some(2), None] {
            return Err("Invalid scenario node types".into());
        }
        Ok(())
    }
    fn settle(&mut self, day: u64, access: [(bool, u32, bool); 2], consume: bool) {
        if !self.active {
            return;
        }
        let mut ok = true;
        for (i, (road, people, farm)) in access.into_iter().enumerate() {
            let store = &mut self.stores[i];
            if consume && people > 0 {
                *store = store.saturating_sub(1);
                if road {
                    *store = (*store + u8::from(self.sailing) + 2 * u8::from(farm)).min(30);
                }
            }
            let short = people == 0 || *store < self.threshold;
            if !road || short {
                ok = false;
                if !self.warning[i] {
                    let event = match (road, i) {
                        (false, 0) => Event::LeftRoad,
                        (false, _) => Event::RightRoad,
                        (true, 0) => Event::LeftShort,
                        _ => Event::RightShort,
                    };
                    append(&mut self.events, (day, event));
                }
            }
            self.warning[i] = !road || short;
        }
        // Only the active interval owns a deadline. Losing access retires it
        // before dispatch, including on the same day that the title would fire.
        if !ok {
            self.timer = None;
            return;
        }
        if let Some(interval) = &self.timer {
            if day >= interval.due && interval.serial == self.serial && self.award.is_none() {
                self.award = Some(day);
                self.active = false;
                self.timer = None;
                append(&mut self.events, (day, Event::Title));
            }
        } else {
            self.serial = self.serial.saturating_add(1);
            self.timer = Some(Interval {
                serial: self.serial,
                from: day,
                due: day + self.duration,
            });
            append(&mut self.events, (day, Event::Recovery));
        }
    }
}

fn offset(a: Id, x: Id, z: Id) -> Result<Id, String> {
    tile(
        i32::from(a % SIDE) + i32::from(x),
        i32::from(a % PLANE / SIDE) + i32::from(z),
    )
    .map(|id| id + floor(a) * PLANE)
    .ok_or("Template crosses map boundary".into())
}
impl City {
    pub fn ferry_crossing(&self) -> Option<([Id; 2], bool)> {
        let c = &self.world.creator;
        let banks = c.banks?;
        let running = c.sailing
            && (c.active || c.award.is_some())
            && banks
                .iter()
                .all(|&id| self.network.get(id as usize).is_some_and(|&i| i != SIZE));
        Some((banks, running))
    }
    fn bank_access(&self) -> [(bool, u32, bool); 2] {
        self.world.creator.banks.unwrap_or([SIZE; 2]).map(|id| {
            let key = self.network.get(usize::from(id)).copied().unwrap_or(SIZE);
            if key == SIZE {
                return (false, 0, false);
            }
            self.districts
                .get(&key)
                .map_or((true, 0, false), |d| (true, d.people, d.staffed[0] > 0))
        })
    }
    pub fn creator_day(&mut self) {
        if self.world.creator.active {
            let access = self.bank_access();
            let day = self.day();
            self.world.creator.settle(day, access, true)
        }
    }
    fn template(&mut self, action: Action, a: Id) -> Result<(), String> {
        let mut marks = vec![];
        if action == Stamp {
            for &(x, z, k) in &self.world.creator.roads {
                let id = offset(a, x, z)?;
                marks.push((id, id, k));
            }
            if marks.is_empty() {
                return Err("Copy a road first".into());
            }
        } else {
            for x in [0, 10]
                .into_iter()
                .take(if action == Ferry { 2 } else { 1 })
            {
                marks.push((offset(a, x, 0)?, offset(a, x + 6, 0)?, Stone));
                marks.push((offset(a, x, 1)?, offset(a, x + 6, 2)?, Homes));
                if action == Village {
                    // Keep every front door on one road network, with
                    // enough frontage for a farm, market and workshop.
                    marks.push((offset(a, 7, 0)?, offset(a, 14, 0)?, Road));
                    marks.push((offset(a, 7, 1)?, offset(a, 10, 4)?, Farms));
                    marks.push((offset(a, 11, 1)?, offset(a, 12, 2)?, Commerce));
                    marks.push((offset(a, 13, 1)?, offset(a, 14, 2)?, Industry));
                }
            }
        }
        for (first, last, k) in marks {
            let cells = area(first, last, k);
            if cells.iter().any(|i| self.world.lots.contains_key(i))
                || self.edit(first, last, k) != cells.len()
            {
                return Err("Template requires clear prepared land".into());
            }
            self.undo.clear();
        }
        if action == Ferry {
            self.world.creator.banks = Some([offset(a, 6, 0)?, offset(a, 10, 0)?])
        }
        Ok(())
    }
    pub fn author(&mut self, action: Action, a: Id, b: Id) -> Result<&'static str, String> {
        if a >= SIZE || b >= SIZE {
            return Err("Select a site on the map".into());
        }
        let day = self.day();
        let c = &self.world.creator;
        if (c.active || c.award.is_some())
            && matches!(action, Banks | Ferry | Duration | Threshold | Cycle | Start)
        {
            return Err("Rules locked during or after play".into());
        }
        if matches!(action, Buy | Sail | Stop) && !c.active {
            return Err("Start The Last Ferry first".into());
        }
        let mut candidate = self.clone();
        candidate.undo.clear();
        candidate.redo.clear();
        let draft = &mut candidate.world.creator;
        let msg = match action {
            Village | Ferry | Stamp => {
                candidate.template(action, a)?;
                if action == Ferry {
                    "Banks selected. Start The Last Ferry."
                } else {
                    "Template placed"
                }
            }
            CopyRoad => {
                let mut roads = vec![];
                for id in area(a, b, Inspect) {
                    if let Some(l) = self.world.lots.get(&id).filter(|l| l.kind.road()) {
                        roads.push((
                            id % SIDE - (a % SIDE).min(b % SIDE),
                            id / SIDE - (a / SIDE).min(b / SIDE),
                            l.kind,
                        ));
                    }
                }
                if !(1..=128).contains(&roads.len()) {
                    return Err("Select 1 to 128 road cells".into());
                }
                draft.roads = roads;
                "Road pattern copied"
            }
            Banks => {
                if a == b || [a, b].iter().any(|&id| self.network[id as usize] == SIZE) {
                    return Err("Select two different roads".into());
                }
                draft.banks = Some([a, b]);
                "Bank roads selected"
            }
            Duration => {
                draft.duration = if draft.duration == 90 {
                    30
                } else {
                    draft.duration + 30
                };
                "Interval changed"
            }
            Threshold => {
                draft.threshold = if draft.threshold == 5 {
                    1
                } else {
                    draft.threshold + 2
                };
                "Food reserve changed"
            }
            Cycle => {
                draft.next[2] = draft.next[2].is_none().then_some(0);
                if draft.validate_graph().is_err() {
                    "Cycle at node 1. Rule isolated."
                } else {
                    "Title link removed"
                }
            }
            Start => {
                draft.validate_graph()?;
                let access = self.bank_access();
                if access.iter().any(|a| !a.0 || a.1 == 0) {
                    return Err("Resume until both bank roads have residents".into());
                }
                draft.active = true;
                draft.stores = [7; 2];
                draft.sailing = true;
                draft.warning = [false; 2];
                append(&mut draft.events, (day, Event::Flood));
                draft.settle(day, access, false);
                "Flood closed the bridge. Ferries supply both banks."
            }
            Sail => {
                draft.sailing = !draft.sailing;
                "Sailing schedule changed"
            }
            Buy => {
                for store in &mut draft.stores {
                    *store = (*store + 7).min(30)
                }
                "Emergency supplies purchased"
            }
            Stop => {
                draft.active = false;
                draft.timer = None;
                append(&mut draft.events, (day, Event::Halt));
                "Rule stopped"
            }
        };
        append(&mut candidate.world.creator.edits, (day, action, a, b));
        self.checkpoint();
        if matches!(action, Village | Ferry | Stamp) {
            self.world = candidate.world;
            if action == Village {
                self.author_depot(a);
            }
            self.rebuild();
        } else {
            self.world.creator = candidate.world.creator;
        }
        Ok(msg)
    }

    pub fn valid_creator(&self) -> bool {
        let c = &self.world.creator;
        let day = self.day();
        let mut used = std::collections::BTreeSet::new();
        c.roads.len() <= 128
            && c.roads
                .iter()
                .all(|&(x, z, k)| x < SIDE && z < SIDE && k.road() && used.insert((x, z)))
            && c.banks.is_none_or(|[a, b]| a != b && a < SIZE && b < SIZE)
            && c.edits.len() <= 64
            && c.edits
                .iter()
                .all(|&(d, _, a, b)| (1..=day).contains(&d) && a < SIZE && b < SIZE)
            && c.events.len() <= 64
            && c.events.iter().all(|&(d, _)| (1..=day).contains(&d))
            && c.stores.iter().all(|&s| s <= 30)
            && matches!(c.duration, 30 | 60 | 90)
            && matches!(c.threshold, 1 | 3 | 5)
            && c.award
                .is_none_or(|d| c.banks.is_some() && c.serial > 0 && d > c.duration)
            && (c.validate_graph().is_ok()
                || (!c.active && c.award.is_none() && c.next == [Some(1), Some(2), Some(0)]))
            && (!c.active
                || c.banks.is_some()
                    && c.award.is_none()
                    && (c.timer.is_some() != c.warning.contains(&true)))
            && c.timer.as_ref().is_none_or(|i| {
                c.active
                    && i.serial == c.serial
                    && i.serial > 0
                    && (1..=day).contains(&i.from)
                    && i.due == i.from + c.duration
                    && i.due > day
            })
            && c.events
                .iter()
                .filter(|e| e.1 == Event::Title)
                .map(|e| e.0)
                .eq(c.award)
    }
    pub fn creator_lines(&self) -> Vec<String> {
        let c = &self.world.creator;
        let mut lines = vec![format!(
            "Edits {}   Copied roads {}",
            c.edits.len(),
            c.roads.len()
        )];
        if let Some((d, a, _, _)) = c.edits.back() {
            lines.push(format!("Day {d}   {a:?}"))
        }
        lines.push(format!("1  Both banks  >={} days food", c.threshold));
        lines.push(format!("2  Hold {} days   >   3  Title", c.duration));
        if c.validate_graph().is_err() {
            lines.push("3 > 1   Cycle at 1. Rule isolated.".into())
        }
        if c.banks.is_none() {
            lines.push("Select two roads or place Ferry.".into());
            return lines;
        }
        for (i, (road, p, _)) in self.bank_access().into_iter().enumerate() {
            lines.push(format!(
                "Bank {}   {} people  {}d  {}",
                i + 1,
                p,
                c.stores[i],
                if !road {
                    "No road"
                } else if c.stores[i] < c.threshold {
                    "Low"
                } else {
                    "Safe"
                }
            ))
        }
        lines.push(
            if c.sailing {
                "Ferry running"
            } else {
                "Ferry stopped"
            }
            .into(),
        );
        if let Some(day) = c.award {
            lines.push(format!("Keeper of the Crossing  Day {day}"))
        } else if let Some(i) = &c.timer {
            lines.push(format!(
                "{} / {} days   Due Day {}",
                self.day() - i.from,
                c.duration,
                i.due
            ))
        } else if c.active {
            lines.push("Restart on recovery. Buy or farm.".into())
        } else {
            lines.push("Interruption restarts the count.".into())
        }
        for (d, e) in c.events.iter().rev().take(3) {
            lines.push(format!("Day {d}   {e:?}"))
        }
        lines
    }
}
pub fn session_check(seed: u32, capacity: [u32; 5]) -> Result<serde_json::Value, String> {
    let mut city = super::layered_town(seed, capacity)?;
    let start = std::time::Instant::now();
    let mut sizes = Vec::new();
    for _ in 0..12 {
        for _ in 0..3600 {
            city.step();
        }
        let data = city.encode()?;
        city.restore(&data)?;
        if city.encode()? != data {
            return Err("Long session checkpoint diverged".into());
        }
        sizes.push(data.len());
    }
    let ms = start.elapsed().as_millis();
    let source = city.encode()?;
    let mut imported = City::new(seed, capacity);
    imported.import_package(&city.package()?)?;
    imported.project(3650, None);
    let mut job = super::book::Export::new(&imported, 3650);
    while !job.step() {}
    let html = job.finish()?;
    if source != city.encode()? || imported.world.archive.parent.is_none() {
        return Err("Publishing altered source".into());
    }
    Ok(
        serde_json::json!({"ticks":43200,"milliseconds":ms,"snapshots":sizes,"html_bytes":html.len()}),
    )
}
pub fn creator_check() -> Result<serde_json::Value, String> {
    let a = tile(38, 48).unwrap();
    let mut city = City::new(51, [30; 5]);
    city.author(Ferry, a, a)?;
    for _ in 0..40 {
        city.step();
    }
    if city.bank_access().iter().any(|b| b.1 == 0) {
        return Err("Missing households".into());
    }
    city.author(Cycle, a, a)?;
    if city.author(Start, a, a).is_ok() {
        return Err("Cycle started".into());
    }
    city.author(Cycle, a, a)?;
    city.author(Start, a, a)?;
    let start = city.day();
    city.project(89, None);
    let package = city.package()?;
    let mut guest = City::new(51, [30; 5]);
    guest.import_package(&package)?;
    guest.project(1, None);
    let mut job = super::book::Export::new(&guest, 90);
    while !job.step() {}
    let book = String::from_utf8(job.finish()?).map_err(|_| "Invalid book")?;
    if !book.contains("The Last Ferry")
        || guest.world.creator.award != Some(start + 90)
        || city.package()? != package
    {
        return Err("Shared scenario failed".into());
    }

    let saved = city.encode()?;
    city.restore(&saved)?;
    city.project(1, None);
    if city.world.creator.award != Some(start + 90) || city.author(Start, a, a).is_ok() {
        return Err("Title mismatch".into());
    }
    city.restore(&saved)?;
    let road = a + 6;
    if city.edit(road, road, Erase) != 1 {
        return Err("Could not close bank".into());
    }
    city.project(1, None);
    if city.world.creator.award.is_some() || city.world.creator.timer.is_some() {
        return Err("Obsolete title".into());
    }
    city.edit(road, road, Stone);
    city.project(90, None);
    if city.world.creator.award.is_some() {
        return Err("Early reward".into());
    }
    city.project(2, None);
    let save = city.encode()?;
    city.restore(&save)?;
    if city.world.creator.award != Some(start + 181) {
        return Err("Missing recovery".into());
    }
    Ok(serde_json::json!({"cycle_isolated":true,"checkpoint":89,"interrupted":90,"award":181}))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ferry_recovery() {
        creator_check().unwrap();
    }
    #[test]
    fn shortage_issues_one_warning_per_bank_and_restarts_after_recovery() {
        let mut c = City::new(51, [30; 5]);
        let a = tile(38, 48).unwrap();
        c.author(Ferry, a, a).unwrap();
        for _ in 0..40 {
            c.step();
        }
        c.author(Start, a, a).unwrap();
        c.author(Sail, a, a).unwrap();
        c.project(12, None);
        assert!(c.world.creator.timer.is_none());
        assert_eq!(
            c.world
                .creator
                .events
                .iter()
                .filter(|e| matches!(e.1, Event::LeftShort | Event::RightShort))
                .count(),
            2
        );
        c.author(Buy, a, a).unwrap();
        c.author(Sail, a, a).unwrap();
        c.project(1, None);
        assert_eq!(c.world.creator.timer.as_ref().unwrap().serial, 2);
        assert!(c.valid_creator());
    }
    #[test]
    fn roads_are_atomic() {
        let mut c = City::new(11, [10; 5]);
        c.edit(0, 3, Road);
        c.author(CopyRoad, 0, 3).unwrap();
        let initial = c.encode().unwrap();
        assert!(c.author(Stamp, SIDE - 2, SIDE - 2).is_err());
        assert_eq!(c.encode().unwrap(), initial);
        c.author(Stamp, 100, 100).unwrap();
        assert_eq!(c.world.lots.len(), 8);
        assert!(c.undo(false));
        assert_eq!(c.encode().unwrap(), initial);
    }
}
