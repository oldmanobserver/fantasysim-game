//! A connected world is a separate save. Original single-town slots stay independent.
use super::*;
#[cfg(test)]
mod civilization;
mod logistics;
pub use logistics::*;
mod alliance;
pub use alliance::*;
mod peace;
pub use peace::*;
mod border;
pub use border::*;
mod security;
pub use security::*;
mod wardens;
pub use wardens::*;
mod council;
mod diplomacy;
mod factions;
mod government;
mod office;
mod relations;
pub use factions::*;
pub use government::*;
pub use office::*;
pub use relations::*;
mod land;
mod mutual;
mod planning;
mod relief;
pub use council::*;
pub use planning::*;
mod migration;
pub use land::*;
mod trade;
pub use migration::*;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
pub use trade::*;

pub const LIMIT: usize = 6;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
    #[serde(default)]
    pub warden: Warden,
    #[serde(default)]
    pub government: Government,
    #[serde(default)]
    pub supply: Supply,
    #[serde(default)]
    pub bulletin: String,
    #[serde(default)]
    pub frontier: Frontier,
    pub id: u64,
    pub source: Option<usize>,
    pub joined: u64,
    pub initial_tick: u64,
    #[serde(default)]
    pub away: Report,
    #[serde(default)]
    pub report: Report,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    #[serde(default)]
    pub security: Security,
    pub world_id: u64,
    pub generation: u64,
    pub tick: u64,
    pub members: Vec<Member>,
    next: u64,
    pub active: usize,
    sizes: Vec<usize>,
    #[serde(default)]
    pub lines: Vec<Line>,
    #[serde(default)]
    pub journeys: Vec<Journey>,
    #[serde(default)]
    pub descent: Vec<(society::Passport, [society::Passport; 2])>,
    #[serde(default)]
    pub events: VecDeque<Event>,
}
struct Candidate {
    path: PathBuf,
    world: Realm,
    // Only retained while updating the last validated checkpoint.
    raw: Vec<u8>,
}

impl Candidate {
    fn reusable(&self, index: usize, current: &City) -> Option<&[u8]> {
        let older = self.world.towns.get(index)?.as_ref()?;
        // A map can change even while paused. Compare all persisted state,
        // never just the tick. Nested regions have additional state.
        if current.province.is_some()
            || older.province.is_some()
            || current.world.ticks != older.world.ticks
            || current.world != older.world
        {
            return None;
        }
        let sizes = &self.world.book.sizes;
        let end = self
            .raw
            .len()
            .checked_sub(4 + sizes[index + 1..].iter().sum::<usize>())?;
        self.raw.get(end.checked_sub(sizes[index])?..end)
    }
}
pub struct Checkpoint {
    realm: Realm,
    live: City,
}
impl Checkpoint {
    pub fn write(mut self, dir: &Path) -> Result<Book, String> {
        self.realm.save(dir, &self.live)?;
        Ok(self.realm.book)
    }
}

pub struct Realm {
    pub book: Book,
    // The active map lives in the game. A checkpoint temporarily fills its slot.
    pub towns: Vec<Option<City>>,
}
fn io(e: std::io::Error) -> String {
    format!("Realm storage: {e}")
}
const MAX: usize = 400_000_000;

fn verify_written(mut file: impl Read, expected: &[u8]) -> Result<(), String> {
    let mut buf = vec![0; expected.len().clamp(1, 256 * 1024)];
    for chunk in expected.chunks(buf.len()) {
        let part = &mut buf[..chunk.len()];
        file.read_exact(part).map_err(io)?;
        if part != chunk {
            return Err("Checkpoint readback mismatch".into());
        }
    }
    if file.read(&mut buf[..1]).map_err(io)? != 0 {
        return Err("Unexpected trailing checkpoint data".into());
    }
    Ok(())
}
#[test]
fn verify_checkpoint_boundaries() {
    let bytes = vec![37; 256 * 1024 + 1];
    verify_written(bytes.as_slice(), &bytes).unwrap();
    assert!(verify_written(&bytes[1..], &bytes).is_err());
    assert!(verify_written(bytes.as_slice(), &bytes[1..]).is_err());
    let mut damaged = bytes.clone();
    damaged[256 * 1024] = 0;
    assert!(verify_written(damaged.as_slice(), &bytes).is_err());
}
// The registry bounds each batch to six members. Join in registry order.
fn map_members<T: Send, U: Send>(
    items: Vec<T>,
    parallel: bool,
    f: impl Fn(T) -> Result<U, String> + Sync,
) -> Result<Vec<U>, String> {
    if !parallel || items.len() < 2 {
        return items.into_iter().map(f).collect();
    }
    std::thread::scope(|scope| {
        let f = &f;
        let tasks: Vec<_> = items
            .into_iter()
            .map(|item| scope.spawn(move || f(item)))
            .collect();
        tasks
            .into_iter()
            .map(|t| t.join().map_err(|_| "Member processing failed")?)
            .collect()
    })
}
impl Realm {
    pub fn create(id: u64) -> Self {
        Self {
            book: Book {
                world_id: id,
                next: 1,
                ..Default::default()
            },
            towns: vec![],
        }
    }
    pub fn citizen(&self, live: &City, i: usize, id: u64) -> Option<society::Passport> {
        let m = self.book.members.get(i)?;
        let c = self.town(live, i);
        c.world.economy.residents.get(&id)?;
        Some(c.world.society.passport(self.book.world_id, m.id, id))
    }
    pub fn town<'a>(&'a self, live: &'a City, i: usize) -> &'a City {
        self.towns[i].as_ref().unwrap_or(live)
    }
    pub fn add(&mut self, mut town: City, source: Option<usize>) -> Result<(), String> {
        if self.towns.len() >= LIMIT {
            return Err("This world already has six maps".into());
        }
        if let Some(slot) = source {
            if slot >= LIMIT || self.book.members.iter().any(|m| m.source == source) {
                return Err("This save slot is already linked".into());
            }
        }
        if town.region_totals().0 > 1 {
            return Err("Only single settlements can join a connected realm".into());
        }
        // Realm copies use the realm's own clock and navigation.
        town.province = None;
        town.world.crises.region_offset = (self.book.next % 75) as u8;
        town.undo.clear();
        town.redo.clear();
        self.book.members.push(Member {
            warden: Warden::default(),
            government: Default::default(),
            supply: Supply::Manual,
            bulletin: String::new(),
            frontier: Default::default(),
            id: self.book.next,
            joined: self.book.tick,
            initial_tick: town.world.ticks,
            away: Report::default(),
            report: Report::default(),
            source,
        });
        self.book.next += 1;
        self.towns.push(Some(town));
        Ok(())
    }
    pub fn detach(&mut self, i: usize) -> Result<(), String> {
        if self.towns.len() <= 1 || i >= self.towns.len() {
            return Err("Keep at least one member".into());
        }
        let id = self.book.members[i].id;
        if self
            .book
            .journeys
            .iter()
            .any(|j| j.from == id || j.to == id)
        {
            return Err("Wait for travelling families".into());
        }
        if self
            .book
            .lines
            .iter()
            .any(|l| l.key.includes(id) && l.load.is_some())
        {
            return Err("Wait for delivery before disconnecting".into());
        }
        if self.book.members[i].warden.busy {
            return Err("Wait for the town warden to finish the escort".into());
        }
        for m in &mut self.book.members {
            if m.warden.guest == Some(id) {
                m.warden.guest = None;
                m.warden.until = 0;
            }
        }
        self.book.security.camps.retain(|c| !c.towns.contains(&id));
        self.book.lines.retain(|l| !l.key.includes(id));
        self.book.withdraw(id);
        self.book.members.remove(i);
        for member in &mut self.book.members {
            member.government.ties.remove(&id);
        }
        self.towns.remove(i);
        self.book.active = 0;
        Ok(())
    }
    pub fn park(&mut self, i: usize, mut city: City) {
        city.undo.clear();
        city.redo.clear();
        self.towns[i] = Some(city);
    }
    pub fn visit(&mut self, index: usize) {
        if index != self.book.active {
            let m = &mut self.book.members[index];
            m.report = std::mem::take(&mut m.away);
            self.book.active = index;
        }
    }
    pub fn activate(mut self, index: usize) -> Result<(Self, City), String> {
        let city = self
            .towns
            .get_mut(index)
            .and_then(Option::take)
            .ok_or("Unknown map")?;
        self.visit(index);
        Ok((self, city))
    }
    /// Capture the live slot and parked maps together, before handing off to a worker.
    pub fn checkpoint(&self, live: &City, visit: Option<usize>) -> Result<Checkpoint, String> {
        if self.towns.get(self.book.active).is_none_or(Option::is_some)
            || visit.is_some_and(|i| !self.towns.get(i).is_some_and(Option::is_some))
        {
            return Err("Missing member".into());
        }
        let mut realm = Self {
            book: self.book.clone(),
            towns: self.towns.clone(),
        };
        if let Some(i) = visit {
            realm.visit(i);
        }
        let mut live = live.clone();
        live.undo.clear();
        live.redo.clear();
        Ok(Checkpoint { realm, live })
    }
    fn bytes(&self, live: &City) -> Result<Vec<u8>, String> {
        self.incremental(live, None)
    }
    fn incremental(&self, live: &City, previous: Option<&Candidate>) -> Result<Vec<u8>, String> {
        use std::borrow::Cow;
        let cities: Vec<_> = (0..self.towns.len())
            .map(|i| (i, self.town(live, i)))
            .collect();
        let large = cities.iter().any(|(_, c)| c.total.people >= 1000);
        let maps = map_members(cities, large, |(i, c)| {
            if let Some(bytes) = previous.and_then(|old| old.reusable(i, c)) {
                return Ok(Cow::Borrowed(bytes));
            }
            c.encode().map(Cow::Owned)
        })?;
        let mut book = self.book.clone();
        book.sizes = maps.iter().map(|m| m.len()).collect();
        let head = serde_json::to_vec(&book).map_err(|e| e.to_string())?;
        let mut buf = Vec::with_capacity(20 + head.len() + book.sizes.iter().sum::<usize>());
        buf.extend_from_slice(b"FO-CR001");
        buf.extend_from_slice(&(head.len() as u64).to_le_bytes());
        buf.extend(head);
        for map in maps {
            buf.extend_from_slice(&map);
        }
        buf.extend(crc32fast::hash(&buf).to_le_bytes());
        Ok(buf)
    }
    pub fn stage(&self, live: &City) -> Result<Self, String> {
        Self::parse(&self.bytes(live)?, live)
    }
    fn parse(data: &[u8], base: &City) -> Result<Self, String> {
        Self::parse_checkpoint(data, base, None)
    }
    fn parse_checkpoint(
        data: &[u8],
        base: &City,
        prior: Option<Candidate>,
    ) -> Result<Self, String> {
        let bad = "Invalid connected world";
        if data.len() < 21 || data.len() > MAX || &data[..8] != b"FO-CR001" {
            return Err(bad.into());
        }
        let (body, crc) = data.split_at(data.len() - 4);
        if crc != crc32fast::hash(body).to_le_bytes() {
            return Err(bad.into());
        }
        let len = u64::from_le_bytes(body[8..16].try_into().unwrap()) as usize;
        let body = &body[16..];
        let book: Book = serde_json::from_slice(body.get(..len).ok_or(bad)?).map_err(|_| bad)?;
        let mut rest = &body[len..];
        let n = book.members.len();
        if !(1..=LIMIT).contains(&n)
            || !book.valid_migration()
            || !book.valid_trade()
            || !book.valid_wardens()
            || !book.valid_security()
            || !book.valid_pacts()
            || !book.valid_relations()
            || book.active >= n
            || book.sizes.len() != n
            || book.world_id == 0
            || book.generation >= u64::MAX - 1
            || book.next >= u64::MAX - 1
            || book.tick > u64::MAX / 2
        {
            return Err(bad.into());
        }
        // Switching while paused normally changes only the book. The previous
        // generation has just been decoded and checked under the same file
        // lock. Transfer that validation only for identical payload bytes
        // with identical boundaries. Recheck all book-to-city references.
        let validated = prior.filter(|p| {
            p.world.book.sizes == book.sizes
                && p.raw
                    .len()
                    .checked_sub(4 + rest.len())
                    .and_then(|start| p.raw.get(start..p.raw.len() - 4))
                    == Some(rest)
        });
        let mut slices = Vec::with_capacity(n);
        for (i, m) in book.members.iter().enumerate() {
            if m.id == 0
                || m.id >= book.next
                || m.joined > book.tick
                || m.government.leader.is_some_and(|g| {
                    g.identity.world == 0 || g.since.checked_mul(DAY).is_none_or(|at| at < m.joined)
                })
                || m.source.is_some_and(|v| v >= LIMIT)
                || book.members[..i]
                    .iter()
                    .any(|p| p.id == m.id || (m.source.is_some() && m.source == p.source))
            {
                return Err(bad.into());
            }
            let size = book.sizes[i];
            slices.push(rest.get(..size).ok_or(bad)?);
            rest = &rest[size..];
        }
        if !rest.is_empty() {
            return Err(bad.into());
        }
        let towns = if let Some(p) = validated {
            p.world.towns
        } else {
            map_members(slices, data.len() > 2_000_000, |bytes| {
                let mut city = City::new(base.world.seed, base.capacity);
                city.civic = base.civic;
                city.restore(bytes)?;
                Ok(Some(city))
            })?
        };
        for (m, c) in book.members.iter().zip(&towns) {
            let councils = &c.as_ref().unwrap().world.finance.councils;
            let mut ids = std::collections::BTreeSet::new();
            if councils.len()
                != m.frontier
                    .sites
                    .iter()
                    .filter(|s| s.founded.is_some())
                    .count()
                || councils.iter().any(|v| {
                    !ids.insert(v.anchor)
                        || v.term > book.tick
                        || v.independent.is_some_and(|d| d > book.tick)
                        || !m.frontier.sites.iter().any(|s| {
                            s.anchor == v.anchor && s.extra == v.extra && s.founded.is_some()
                        })
                })
            {
                return Err(bad.into());
            }
        }
        Ok(Self { book, towns })
    }
    fn paths(dir: &Path) -> [PathBuf; 2] {
        [dir.join("realms-a.sav"), dir.join("realms-b.sav")]
    }
    // Read a bounded generation hint to order the two files. A hint is never
    // evidence of validity. Always verify the complete selected checkpoint.
    fn hint(path: &Path) -> Option<u64> {
        let mut f = File::open(path).ok()?;
        let mut header = [0; 16];
        f.read_exact(&mut header).ok()?;
        let len = u64::from_le_bytes(header[8..].try_into().ok()?);
        if len > 1_000_000 {
            return None;
        }
        let mut bytes = vec![0; len as usize];
        f.read_exact(&mut bytes).ok()?;
        Some(serde_json::from_slice::<Book>(&bytes).ok()?.generation)
    }
    fn candidates(
        dir: &Path,
        base: &City,
        previous: bool,
        retain: bool,
    ) -> Result<Vec<Candidate>, String> {
        let mut list = vec![];
        let mut exists = false;
        let mut paths = Self::paths(dir);
        let hints = paths.each_ref().map(|p| Self::hint(p));
        if hints[1] > hints[0] {
            paths.swap(0, 1);
        }
        for path in paths {
            if !path.try_exists().map_err(io)? {
                continue;
            }
            exists = true;
            if fs::metadata(&path).map_err(io)?.len() > MAX as u64 {
                continue;
            }
            let bytes = fs::read(&path).map_err(io)?;
            if let Ok(mut world) = Self::parse(&bytes, base) {
                let newest = Some(world.book.generation) == hints[0].max(hints[1])
                    && hints.iter().all(Option::is_some);
                // Recovery needs only the newer generation and ID counters.
                // Drop its town payloads before inflating the older generation.
                if previous && newest && hints[0] != hints[1] && list.is_empty() {
                    world.towns.clear();
                }
                list.push(Candidate {
                    path,
                    world,
                    raw: if retain { bytes } else { Vec::new() },
                });
                if newest && !previous {
                    break;
                }
            }
        }
        if exists && list.is_empty() {
            return Err("No intact realm checkpoint. Files preserved.".into());
        }
        list.sort_by_key(|r| r.world.book.generation);
        Ok(list)
    }
    pub fn load(dir: &Path, base: &City, previous: bool) -> Result<Option<Self>, String> {
        let mut list = Self::candidates(dir, base, previous, false)?;
        if previous {
            let latest = list.pop().ok_or("No checkpoint")?.world;
            let mut old = list.pop().ok_or("No previous checkpoint")?.world;
            if old.towns.is_empty() {
                return Err("Checkpoint order changed. Retry recovery.".into());
            }
            if old.book.world_id != latest.book.world_id {
                return Err("Wrong world".into());
            }
            old.book.generation = latest.book.generation;
            old.book.next = latest.book.next.max(old.book.next);
            return Ok(Some(old));
        }
        Ok(list.pop().map(|c| c.world))
    }
    pub fn save(&mut self, dir: &Path, live: &City) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(io)?;
        let lock = File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(dir.join("realms.lock"))
            .map_err(io)?;
        lock.try_lock().map_err(|_| "Another session is saving")?;
        let latest = Self::candidates(dir, live, false, true)?.pop();
        let [a, b] = Self::paths(dir);
        let dest = match latest {
            Some(Candidate {
                ref path,
                world: ref r,
                ..
            }) if (r.book.world_id, r.book.generation)
                == (self.book.world_id, self.book.generation) =>
            {
                if *path == a {
                    b
                } else {
                    a
                }
            }
            None if self.book.generation == 0 => a,
            _ => return Err("World changed. Reload before saving.".into()),
        };
        let next = self
            .book
            .generation
            .checked_add(1)
            .filter(|&n| n < u64::MAX - 1)
            .ok_or("Invalid checkpoint generation")?;
        self.book.generation = next;
        let result = (|| {
            let bytes = self.incremental(live, latest.as_ref())?;

            let tmp = dir.join("realms.pending");
            // Validate the exact payload while the disk flushes it. Compare
            // every byte on disk before replacing either recovery checkpoint.
            let store = || -> Result<(), String> {
                let mut f = File::create(&tmp).map_err(io)?;
                f.write_all(&bytes).map_err(io)?;
                f.sync_all().map_err(io)?;
                drop(f);
                verify_written(File::open(&tmp).map_err(io)?, &bytes)
            };
            if bytes.len() > 2_000_000 {
                std::thread::scope(|scope| -> Result<(), String> {
                    let writer = std::thread::Builder::new()
                        .spawn_scoped(scope, store)
                        .map_err(io)?;
                    let valid = Self::parse_checkpoint(&bytes, live, latest).map(drop);
                    writer.join().map_err(|_| "Checkpoint writer failed")??;
                    valid
                })?;
            } else {
                store()?;
                Self::parse_checkpoint(&bytes, live, latest)?;
            }
            fs::rename(tmp, dest).map_err(io)
        })();
        if result.is_err() {
            self.book.generation -= 1;
        }
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frontier_identity() -> Result<(), String> {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let a = tile(44, 46).unwrap();
        c.author(creator::Action::Village, a, a)?;
        for _ in 0..720 {
            c.step();
        }
        let mut w = Realm::create(1);
        w.add(c.clone(), None)?;
        w.add(c.clone(), None)?;
        let (&id, r) = c.world.economy.residents.iter().next().unwrap();
        let who = w.citizen(&c, 0, id).unwrap();
        assert_ne!(Some(who), w.citizen(&c, 1, id));
        let home = r.home;
        let (w, mut live) = w.activate(0)?;
        live.edit(home, home, Erase);
        live.edit(tile(59, 46).unwrap(), tile(65, 46).unwrap(), Road);
        live.edit(tile(61, 47).unwrap(), tile(61, 49).unwrap(), Homes);
        for _ in 0..60 {
            live.step();
        }
        let staged = w.stage(&live)?;
        assert!(live
            .world
            .economy
            .residents
            .keys()
            .any(|&i| i != id && staged.citizen(&live, 0, i) == Some(who)));
        assert!(live.valid_finance());
        Ok(())
    }
    #[test]
    fn checkpoint_snapshot() -> Result<(), String> {
        let base = City::new_game(46, [36, 12, 16, 30, 24]);
        let mut w = Realm::create(1);
        w.add(base.clone(), None)?;
        w.add(base, None)?;
        let (w, mut live) = w.activate(0)?;
        assert!(w.checkpoint(&live, Some(2)).is_err());
        let snap = w.checkpoint(&live, Some(1))?;
        let before = snap.realm.bytes(&snap.live)?;
        live.step();
        assert_eq!(w.book.active, 0);
        assert_eq!(snap.realm.book.active, 1);
        assert_eq!(before, snap.realm.bytes(&snap.live)?);
        assert_ne!(live.world.ticks, snap.live.world.ticks);
        Ok(())
    }
    #[test]
    fn incremental_rechecks_paused_edits() -> Result<(), String> {
        let c = City::new_game(46, [36, 12, 16, 30, 24]);
        let mut w = Realm::create(19);
        for _ in 0..3 {
            w.add(c.clone(), None)?;
        }
        let (w, mut live) = w.activate(1)?;
        let raw = w.bytes(&live)?;
        let prior = Candidate {
            path: PathBuf::new(),
            world: Realm::parse(&raw, &live)?,
            raw,
        };
        assert!(prior.reusable(1, &live).is_some());
        live.world.finance.cash += 1;
        assert!(prior.reusable(1, &live).is_none());
        assert_eq!(w.incremental(&live, Some(&prior))?, w.bytes(&live)?);
        Ok(())
    }
    #[test]
    fn paused_switch_revalidates_book_and_detects_changed_payload() -> Result<(), String> {
        let mut r = Realm::create(90);
        r.add(trade::tests::village(), None)?;
        r.add(trade::tests::village(), None)?;
        let (mut r, live) = r.activate(0)?;
        let raw = r.bytes(&live)?;
        let prior = || -> Result<Candidate, String> {
            Ok(Candidate {
                path: PathBuf::new(),
                world: Realm::parse(&raw, &live)?,
                raw: raw.clone(),
            })
        };
        r.visit(1);
        let p = prior()?;
        let ptr = p.world.towns.as_ptr();
        let switched = Realm::parse_checkpoint(&r.bytes(&live)?, &live, Some(p))?;
        assert_eq!(switched.book.active, 1);
        assert_eq!(switched.towns.as_ptr(), ptr);
        r.towns[1].as_mut().unwrap().world.economy.spares += 1;
        let changed = r.bytes(&live)?;
        let verified = Realm::parse_checkpoint(&changed, &live, Some(prior()?))?;
        assert!(verified.town(&live, 1).world == r.town(&live, 1).world);
        r.book.active = 99;
        assert!(Realm::parse_checkpoint(&r.bytes(&live)?, &live, Some(prior()?)).is_err());
        Ok(())
    }
    #[test]
    fn live_checkpoint_continues_trade() -> Result<(), String> {
        let dir = std::env::temp_dir().join(format!(
            "trade-checkpoint-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut w = Realm::create(31);
        let mut producer = trade::tests::village();
        producer.world.economy.spares = 40;
        w.add(producer, None)?;
        w.add(trade::tests::village(), None)?;
        let key = Key {
            from: 1,
            to: 2,
            cargo: Cargo::Tools,
        };
        for i in 0..2 {
            w.book.active = i;
            w.book.adjust(key, 0, 30)?;
        }
        let (mut w, mut live) = w.activate(0)?;
        w.step(&mut live);
        assert!(w.book.line(key).load.is_some());
        w.book = w.checkpoint(&live, None)?.write(&dir)?;
        let (mut replay, mut other) = Realm::load(&dir, &live, false)?.unwrap().activate(0)?;
        assert_eq!(w.bytes(&live)?, replay.bytes(&other)?);
        for _ in 0..DAY {
            w.step(&mut live);
            replay.step(&mut other);
        }
        assert!(w.town(&live, 1).world.economy.spares >= 30);
        assert_eq!(w.bytes(&live)?, replay.bytes(&other)?);
        fs::remove_dir_all(dir).map_err(io)?;
        Ok(())
    }
    #[test]
    fn atomic_pair_and_recovery() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!(
            "fo-crowns-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let base = City::new_game(46, [36, 12, 16, 30, 24]);
        let mut w = Realm::create(17);
        w.add(base.clone(), Some(0))?;
        assert!(w.add(base.clone(), Some(0)).is_err());
        w.save(&root, &base)?;
        let mut stale = w.stage(&base)?;
        w.add(base.clone(), None)?;
        w.save(&root, &base)?;
        assert!(stale.save(&root, &base).is_err());
        let pair = Realm::candidates(&root, &base, true, false)?;
        assert!(pair[1].world.towns.is_empty());
        assert_eq!(pair[0].world.towns.len(), 1);
        assert_eq!(Realm::load(&root, &base, true)?.unwrap().towns.len(), 1);
        // A readable, newer header alone cannot win over an intact backup.
        let file = root.join("realms-b.sav");
        let first = fs::read(root.join("realms-a.sav")).map_err(io)?;
        let second = fs::read(&file).map_err(io)?;
        // An interrupted temp write must never become an atlas candidate.
        let tmp = root.join("realms.pending");
        fs::write(&tmp, &second[..second.len() / 2]).map_err(io)?;
        assert_eq!(
            Realm::load(&root, &base, false)?.unwrap().book.generation,
            2
        );
        fs::remove_file(&tmp).map_err(io)?;
        fs::create_dir(&tmp).map_err(io)?;
        assert!(w.save(&root, &base).is_err());
        assert_eq!(w.book.generation, 2);
        assert_eq!(fs::read(root.join("realms-a.sav")).map_err(io)?, first);
        assert_eq!(fs::read(&file).map_err(io)?, second);
        fs::remove_dir(tmp).map_err(io)?;
        let mut bytes = fs::read(&file).map_err(io)?;
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&file, bytes).map_err(io)?;
        assert_eq!(Realm::load(&root, &base, false)?.unwrap().towns.len(), 1);
        fs::write(file, b"broken").map_err(io)?;
        assert_eq!(Realm::load(&root, &base, false)?.unwrap().towns.len(), 1);
        fs::remove_dir_all(root).map_err(io)?;
        Ok(())
    }
}
#[cfg(test)]
mod scale;
