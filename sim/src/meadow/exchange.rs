//! The only package payload is a bounded meadow snapshot. Dependencies are
//! local identifiers, never paths or commands. CRCs detect accidental damage.
use super::*;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
const MAGIC: &[u8; 8] = b"FO-PLAY9";
const WORLD_LIMIT: usize = 64_000_000;
const HEADER: usize = 16;
const MANIFEST_LIMIT: usize = 8188;
const PRIMARY: &str = "meadow.sav";
const BACKUP: &str = "meadow.bak";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    author: String,
    permission: String,
    required: String,
    decoration: String,
    seed: u32,
    capacity: [u32; 5],
    civic: [(u8, u8); 2],
    day: u64,
}
fn bundle(info: &Manifest, world: &[u8]) -> Result<Vec<u8>, String> {
    let manifest = serde_json::to_vec(info).map_err(|e| e.to_string())?;
    if manifest.len() > MANIFEST_LIMIT || world.len() > WORLD_LIMIT {
        return Err("Package too large".into());
    }
    let mut bytes = Vec::with_capacity(HEADER + manifest.len() + world.len());
    bytes.extend(MAGIC);
    bytes.extend((manifest.len() as u32).to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(manifest);
    bytes.extend(world);
    let checksum = crc32fast::hash(&bytes[HEADER..]);
    bytes[12..16].copy_from_slice(&checksum.to_le_bytes());
    Ok(bytes)
}
fn read_slot(dir: &Path, name: &str) -> Result<Vec<u8>, String> {
    let mut data = Vec::new();
    File::open(dir.join(name))
        .and_then(|f| f.take(WORLD_LIMIT as u64 + 1).read_to_end(&mut data))
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(data)
}
fn unique() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    format!(
        "observer-{}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos(),
        COUNT.fetch_add(1, Ordering::Relaxed)
    )
}
#[derive(Clone, Copy)]
enum Fault {
    None,
    DiskFull,
    Interrupt,
}
fn replace(dir: &Path, name: &str, data: &[u8], fault: Fault) -> Result<(), String> {
    let tmp = dir.join(format!("{}.part", unique()));
    let mut file = File::create_new(&tmp).map_err(|e| format!("Create staging file: {e}"))?;
    let commit = || -> io::Result<()> {
        if matches!(fault, Fault::DiskFull) {
            file.write_all(&data[..data.len() / 2])?;
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        file.write_all(data)?;
        file.sync_all()?;
        drop(file);
        let mut staged = Vec::new();
        File::open(&tmp)?
            .take(data.len() as u64 + 1)
            .read_to_end(&mut staged)?;
        if staged != data {
            return Err(io::Error::other("Staging mismatch"));
        }
        if matches!(fault, Fault::Interrupt) {
            return Err(io::Error::from(io::ErrorKind::Interrupted));
        }
        fs::rename(&tmp, dir.join(name))
    };
    commit().map_err(|e| {
        let _ = fs::remove_file(tmp);
        format!("Commit {name}: {e}")
    })
}
pub fn publish_file(dir: &Path, name: &str, data: &[u8]) -> Result<(), String> {
    if !matches!(name, "AlderVale.foworld" | "Chronicle.html") {
        return Err("Unknown export".into());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    replace(dir, name, data, Fault::None)
}
impl City {
    fn manifest(&self) -> Manifest {
        Manifest {
            author: "Local Alder Vale creator".into(),
            permission: "independent local play".into(),
            required: "terrain.preview.valley@1 / Observer Engine LAND9".into(),
            decoration: "bundled meadow kit@1".into(),
            seed: self.world.seed,
            capacity: self.capacity,
            civic: self.civic,
            day: self.day(),
        }
    }
    fn isolated_city(&self) -> Self {
        let mut city = Self::new(self.world.seed, self.capacity);
        city.civic = self.civic;
        city
    }
    pub fn package(&self) -> Result<Vec<u8>, String> {
        let bytes = self.encode()?;
        self.isolated_city().restore(&bytes)?;
        bundle(&self.manifest(), &bytes)
    }
    pub fn import_package(&mut self, bytes: &[u8]) -> Result<String, String> {
        if bytes.len() < HEADER
            || bytes.len() > HEADER + MANIFEST_LIMIT + WORLD_LIMIT
            || &bytes[..8] != MAGIC
        {
            return Err("Expected a current FO-PLAY9 package".into());
        }
        let len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        if len > MANIFEST_LIMIT
            || HEADER + len > bytes.len()
            || bytes[12..16] != crc32fast::hash(&bytes[HEADER..]).to_le_bytes()
        {
            return Err("Damaged package".into());
        }
        let (header, world) = bytes[HEADER..].split_at(len);
        let info: Manifest =
            serde_json::from_slice(header).map_err(|_| "Invalid package manifest")?;
        let local = self.manifest();
        if info.permission != local.permission || info.author != local.author {
            return Err("Missing creator credit or local play permission".into());
        }
        if info.required != local.required
            || info.seed != local.seed
            || info.capacity != local.capacity
            || info.civic != local.civic
        {
            return Err("Requires matching Valley terrain v1 and rules LAND9".into());
        }
        let mut branch = self.isolated_city();
        branch.fork(world)?;
        if branch.day() != info.day {
            return Err("Package date mismatch".into());
        }
        *self = branch;
        Ok(if info.decoration == local.decoration {
            "Local Alder Vale creator / Independent play copy"
        } else {
            "Local creator / Play copy / Missing art replaced by bundled kit"
        }
        .into())
    }
    pub fn save_verified(&self, dir: &Path) -> Result<(), String> {
        self.save_checkpoint(dir, Fault::None)
    }
    fn save_checkpoint(&self, dir: &Path, fault: Fault) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| format!("Save folder: {e}"))?;
        let data = self.encode()?;
        let mut verifier = self.isolated_city();
        verifier.restore(&data)?;
        if let Ok(previous) = read_slot(dir, PRIMARY) {
            if verifier.restore(&previous).is_ok() {
                replace(dir, BACKUP, &previous, Fault::None)?
            }
        }
        replace(dir, PRIMARY, &data, fault)
    }
    pub fn load_verified(&mut self, dir: &Path) -> Result<String, String> {
        for (slot, message) in [
            (PRIMARY, "Meadow loaded"),
            (BACKUP, "Recovered previous verified save"),
        ] {
            if let Ok(data) = read_slot(dir, slot) {
                if self.restore(&data).is_ok() {
                    return Ok(message.into());
                }
            }
        }
        Err("No valid current save or backup".into())
    }
}
fn check_slots(dir: &Path) -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    city.edit(100, 104, Road);
    let first = city.encode()?;
    city.save_verified(dir)?;
    city.edit(110, 115, Stone);
    for fault in [Fault::DiskFull, Fault::Interrupt] {
        if city.save_checkpoint(dir, fault).is_ok() || read_slot(dir, PRIMARY)? != first {
            return Err("Fault replaced live save".into());
        }
    }
    city.save_verified(dir)?;
    fs::write(dir.join(PRIMARY), b"broken").map_err(|e| e.to_string())?;
    city.load_verified(dir)?;
    if city.encode()? != first {
        return Err("Backup mismatch".into());
    }
    let mut recipient = city.isolated_city();
    let original = recipient.encode()?;
    let mut manifest = city.manifest();
    manifest.required = "missing".into();
    if recipient
        .import_package(&bundle(&manifest, &first)?)
        .is_ok()
        || recipient.encode()? != original
    {
        return Err("Missing dependency accepted".into());
    }
    manifest = city.manifest();
    manifest.decoration = "missing".into();
    if !recipient
        .import_package(&bundle(&manifest, &first)?)?
        .contains("Missing art")
    {
        return Err("No art fallback".into());
    }
    let package = city.package()?;
    recipient.import_package(&package)?;
    if recipient.world.archive.parent.is_none() || recipient.world.lots != city.world.lots {
        return Err("Incorrect play copy".into());
    }
    recipient.edit(100, 104, Erase);
    if city.encode()? != first {
        return Err("Source changed".into());
    }
    Ok(())
}
pub fn exchange_check() -> Result<serde_json::Value, String> {
    let dir = std::env::temp_dir().join(unique());
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    let result = check_slots(&dir);
    for name in [PRIMARY, BACKUP] {
        let _ = fs::remove_file(dir.join(name));
    }
    fs::remove_dir(dir).map_err(|e| e.to_string())?;
    result?;
    Ok(
        serde_json::json!({"dependency":true,"interruption":true,"disk_full":true,"recovery":true,"faults":"injected staging errors"}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_recovery() {
        exchange_check().unwrap();
    }
    #[test]
    fn malformed_import_keeps_active_world() {
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        let before = c.encode().unwrap();
        let mut data = c.package().unwrap();
        for n in [0, 7, 8, 12, 16, 45, data.len() - 1] {
            assert!(c.import_package(&data[..n]).is_err())
        }
        data[16] ^= 1;
        assert!(c.import_package(&data).is_err());
        let mut m = c.manifest();
        m.permission.clear();
        assert!(c.import_package(&bundle(&m, &before).unwrap()).is_err());
        assert_eq!(c.encode().unwrap(), before);
    }
}
