//! A connected world is a separate save. Original single-town slots stay independent.
use super::*;
mod trade;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
pub use trade::*;

pub const LIMIT: usize = 6;
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Member {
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
    pub events: VecDeque<Event>,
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
        town.undo.clear();
        town.redo.clear();
        self.book.members.push(Member {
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
            .lines
            .iter()
            .any(|l| l.key.includes(id) && l.load.is_some())
        {
            return Err("Wait for delivery before disconnecting".into());
        }
        self.book.lines.retain(|l| !l.key.includes(id));
        self.book.members.remove(i);
        self.towns.remove(i);
        self.book.active = 0;
        Ok(())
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
    fn bytes(&self, live: &City) -> Result<Vec<u8>, String> {
        let maps = self
            .towns
            .iter()
            .enumerate()
            .map(|(i, _)| self.town(live, i).encode())
            .collect::<Result<Vec<_>, _>>()?;
        let mut book = self.book.clone();
        book.sizes = maps.iter().map(Vec::len).collect();
        let head = serde_json::to_vec(&book).map_err(|e| e.to_string())?;
        let mut buf = b"FO-CR001".to_vec();
        buf.extend_from_slice(&(head.len() as u64).to_le_bytes());
        buf.extend(head);
        for map in maps {
            buf.extend(map);
        }
        buf.extend(crc32fast::hash(&buf).to_le_bytes());
        Ok(buf)
    }
    pub fn stage(&self, live: &City) -> Result<Self, String> {
        Self::parse(&self.bytes(live)?, live)
    }
    fn parse(data: &[u8], base: &City) -> Result<Self, String> {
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
            || !book.valid_trade()
            || book.active >= n
            || book.sizes.len() != n
            || book.world_id == 0
            || book.generation >= u64::MAX - 1
            || book.next >= u64::MAX - 1
            || book.tick > u64::MAX / 2
        {
            return Err(bad.into());
        }
        let mut towns = Vec::new();
        for (i, m) in book.members.iter().enumerate() {
            if m.id == 0
                || m.id >= book.next
                || m.joined > book.tick
                || m.source.is_some_and(|v| v >= LIMIT)
                || book.members[..i]
                    .iter()
                    .any(|p| p.id == m.id || (m.source.is_some() && m.source == p.source))
            {
                return Err(bad.into());
            }
            let size = book.sizes[i];
            let mut city = City::new(base.world.seed, base.capacity);
            city.civic = base.civic;
            city.restore(rest.get(..size).ok_or(bad)?)?;
            rest = &rest[size..];
            towns.push(Some(city));
        }
        if !rest.is_empty() {
            return Err(bad.into());
        }
        Ok(Self { book, towns })
    }
    fn paths(dir: &Path) -> [PathBuf; 2] {
        [dir.join("realms-a.sav"), dir.join("realms-b.sav")]
    }
    fn candidates(dir: &Path, base: &City) -> Result<Vec<(PathBuf, Self)>, String> {
        let mut list = vec![];
        let mut exists = false;
        for path in Self::paths(dir) {
            if !path.try_exists().map_err(io)? {
                continue;
            }
            exists = true;
            if fs::metadata(&path).map_err(io)?.len() > MAX as u64 {
                continue;
            }
            if let Ok(world) = Self::parse(&fs::read(&path).map_err(io)?, base) {
                list.push((path, world));
            }
        }
        if exists && list.is_empty() {
            return Err("No intact realm checkpoint. Files preserved.".into());
        }
        list.sort_by_key(|(_, r)| r.book.generation);
        Ok(list)
    }
    pub fn load(dir: &Path, base: &City, previous: bool) -> Result<Option<Self>, String> {
        let mut list = Self::candidates(dir, base)?;
        if previous {
            let (_, latest) = list.pop().ok_or("No checkpoint")?;
            let (_, mut old) = list.pop().ok_or("No previous checkpoint")?;
            if old.book.world_id != latest.book.world_id {
                return Err("Wrong world".into());
            }
            old.book.generation = latest.book.generation;
            old.book.next = latest.book.next.max(old.book.next);
            return Ok(Some(old));
        }
        Ok(list.pop().map(|(_, w)| w))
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
        let latest = Self::candidates(dir, live)?.pop();
        let [a, b] = Self::paths(dir);
        let dest = match latest {
            Some((path, r))
                if (r.book.world_id, r.book.generation)
                    == (self.book.world_id, self.book.generation) =>
            {
                if path == a {
                    b
                } else {
                    a
                }
            }
            None if self.book.generation == 0 => a,
            _ => return Err("World changed. Reload before saving.".into()),
        };
        self.book.generation += 1;
        let result = (|| {
            let bytes = self.bytes(live)?;
            let tmp = dir.join("realms.pending");
            let mut f = File::create(&tmp).map_err(io)?;
            f.write_all(&bytes).map_err(io)?;
            f.sync_all().map_err(io)?;
            drop(f);
            Self::parse(&fs::read(&tmp).map_err(io)?, live)?;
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
    fn atomic_pair_and_recovery() -> Result<(), String> {
        let root = std::env::temp_dir().join(format!(
            "fo-cr-{}-{}",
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
        assert_eq!(Realm::load(&root, &base, true)?.unwrap().towns.len(), 1);
        fs::write(root.join("realms-b.sav"), b"broken").map_err(io)?;
        assert_eq!(Realm::load(&root, &base, false)?.unwrap().towns.len(), 1);
        fs::remove_dir_all(root).map_err(io)?;
        Ok(())
    }
}
