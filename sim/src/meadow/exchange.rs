//! The only package payload is a bounded meadow snapshot. Dependencies are
//! local identifiers, never paths or commands. CRCs detect accidental damage.
use super::*;
mod obsolete;
pub use obsolete::OldSlot;
use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
const MAGIC: &[u8; 8] = b"FO-PLAYA";
const WORLD_LIMIT: usize = 64_000_000;
const HEADER: usize = 16;
const MANIFEST_LIMIT: usize = 8188;
const PIN: (&str, &str) = ("pinned.sav", "pinned.bak");
const SOURCE: (&str, &str) = ("source.sav", "source.bak");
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
    try_read_slot(dir, name).map_err(|e| format!("{name}: {e}"))
}
fn try_read_slot(dir: &Path, name: &str) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    File::open(dir.join(name))
        .and_then(|f| f.take(WORLD_LIMIT as u64 + 1).read_to_end(&mut data))?;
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
            required: format!("terrain.preview.valley@1 / Observer Engine {SAVE_FORMAT}"),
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
            return Err("Expected a current FO-PLAYA package".into());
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
            return Err(format!(
                "Requires matching Valley terrain v1 and {SAVE_FORMAT}"
            ));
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
        self.save_pair(dir, (PRIMARY, BACKUP), fault)
    }
    pub fn pin_history(&self, dir: &Path) -> Result<(), String> {
        self.save_pair(dir, PIN, Fault::None)
    }
    pub fn restore_history(&mut self, dir: &Path, source: bool) -> Result<bool, String> {
        let (primary, backup) = if source { SOURCE } else { PIN };
        for name in [primary, backup] {
            let Ok(bytes) = read_slot(dir, name) else {
                continue;
            };
            let mut next = self.isolated_city();
            if source {
                if next.restore(&bytes).is_err() {
                    continue;
                }
            } else {
                if next.fork(&bytes).is_err() {
                    continue;
                }
                self.save_pair(dir, SOURCE, Fault::None)?;
            }
            *self = next;
            return Ok(name == backup);
        }
        Err(format!("No valid {primary} or backup"))
    }
    fn save_pair(
        &self,
        dir: &Path,
        (primary, backup): (&str, &str),
        fault: Fault,
    ) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| format!("Save folder: {e}"))?;
        let data = self.encode()?;
        let mut verifier = self.isolated_city();
        verifier.restore(&data)?;
        match try_read_slot(dir, primary) {
            Ok(previous) if verifier.restore(&previous).is_ok() => {
                replace(dir, backup, &previous, Fault::None)?
            }
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                return Err(format!(
                    "Cannot back up {primary}. Close other users of the save and retry. {e}"
                ))
            }
            _ => {}
        }
        replace(dir, primary, &data, fault)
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
    if !manifest.required.ends_with(SAVE_FORMAT) || !first.starts_with(SAVE_FORMAT.as_bytes()) {
        return Err("Mismatched world format".into());
    }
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
    fn funded_history_recovery() -> Result<(), String> {
        let dir = std::env::temp_dir().join(unique());
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(100, 104, Road);
        c.pin_history(&dir)?;
        let old = c.world.lots.clone();
        c.edit(110, 115, Stone);
        let source = c.encode()?;
        for fault in [Fault::Interrupt, Fault::DiskFull] {
            assert!(c.save_pair(&dir, PIN, fault).is_err());
        }
        c.pin_history(&dir)?;
        fs::write(dir.join(PIN.0), b"broken").unwrap();
        assert!(c.restore_history(&dir, false)?);
        assert_eq!(c.world.lots, old);
        assert!(!c.restore_history(&dir, true)?);
        assert_eq!(c.encode()?, source);
        assert!(c.restore_history(&dir, false)?);
        fs::write(dir.join(SOURCE.0), b"broken").unwrap();
        assert!(c.restore_history(&dir, true)?);
        assert_eq!(c.encode()?, source);
        fs::write(dir.join(PIN.1), b"broken").unwrap();
        assert!(c.restore_history(&dir, false).is_err());
        assert_eq!(c.encode()?, source);
        assert!(!c.world.finance.unlimited);
        for name in [PIN.0, PIN.1, SOURCE.0, SOURCE.1] {
            fs::remove_file(dir.join(name)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
        Ok(())
    }
    #[test]
    #[cfg(windows)]
    fn occupied_slot_keeps_verified_save() -> Result<(), String> {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(unique());
        let mut c = City::new(46, [36, 12, 16, 30, 24]);
        c.edit(100, 104, Road);
        c.save_verified(&dir)?;
        c.edit(110, 115, Stone);
        c.save_verified(&dir)?;
        let previous = c.encode()?;
        c.edit(120, 128, Road);
        for name in [PRIMARY, BACKUP] {
            let held = fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(dir.join(name))
                .unwrap();
            let err = c.save_verified(&dir).unwrap_err();
            assert!(err.contains(name));
            drop(held);
            assert_eq!(read_slot(&dir, PRIMARY)?, previous);
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        }
        c.save_verified(&dir)?;
        assert_eq!(read_slot(&dir, BACKUP)?, previous);
        assert!(!c.world.finance.unlimited);
        for slot in [PRIMARY, BACKUP] {
            fs::remove_file(dir.join(slot)).unwrap();
        }
        fs::remove_dir(dir).unwrap();
        Ok(())
    }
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
