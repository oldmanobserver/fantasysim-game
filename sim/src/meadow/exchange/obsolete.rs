//! Only known, intact game saves may be offered for retirement.
//! Moving a slot aside preserves the original bytes for support and recovery.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OldSlot {
    files: [Option<[u8; 12]>; 2],
}
#[derive(Deserialize)]
struct TownStamp {
    seed: u32,
    ticks: u64,
}
#[derive(Deserialize)]
struct Region<T> {
    town: T,
}

fn plain(path: &Path) -> io::Result<bool> {
    let meta = fs::symlink_metadata(path)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x400 != 0 {
            return Ok(false);
        }
    }
    Ok(!meta.file_type().is_symlink())
}

fn identify(bytes: &[u8]) -> Option<[u8; 12]> {
    if !(12..=WORLD_LIMIT).contains(&bytes.len()) {
        return None;
    }
    let head: [u8; 12] = bytes[..12].try_into().ok()?;
    let payload = &bytes[12..];
    if head[8..] != crc32fast::hash(payload).to_le_bytes() {
        return None;
    }
    let region = payload.starts_with(b"{\"atlas\":");
    let stamp: TownStamp = if region {
        serde_json::from_slice::<Region<TownStamp>>(payload)
            .ok()?
            .town
    } else {
        serde_json::from_slice(payload).ok()?
    };
    if stamp.ticks > u64::MAX / 2 {
        return None;
    }
    let _seed = stamp.seed;
    if &head[..8] == SAVE_FORMAT.as_bytes() {
        // The format marker was shared by several builds. Only classify an older
        // schema when a required field is missing, never a validation or seed error.
        let error = if region {
            serde_json::from_slice::<Region<World>>(payload).err()?
        } else {
            serde_json::from_slice::<World>(payload).err()?
        };
        if !error.to_string().starts_with("missing field ") {
            return None;
        }
    } else if !matches!(
        &head[..8],
        [b'F', b'O', b'-', b'L', b'A', b'N', b'D', b'1'..=b'9' | b'A'..=b'F']
    ) {
        return None;
    }
    Some(head)
}

impl OldSlot {
    pub fn inspect(dir: &Path) -> Option<Self> {
        if !plain(dir).ok()? {
            return None;
        }
        let mut files = [None; 2];
        for (idx, name) in [PRIMARY, BACKUP].iter().enumerate() {
            match plain(&dir.join(name)) {
                Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
                Ok(true) => files[idx] = Some(identify(&try_read_slot(dir, name).ok()?)?),
                _ => return None,
            }
        }
        files.iter().any(Option::is_some).then_some(Self { files })
    }

    pub fn retire(&self, dir: &Path) -> io::Result<()> {
        if Self::inspect(dir).as_ref() != Some(self) {
            return Err(io::Error::other("The save changed since startup"));
        }
        let dest = dir.join(format!("old-map-{}", unique()));
        fs::create_dir(&dest)?;
        for (idx, name) in [PRIMARY, BACKUP].iter().enumerate() {
            if self.files[idx].is_some() {
                if let Err(e) = fs::rename(dir.join(name), dest.join(name)) {
                    if idx == 1 && self.files[0].is_some() && !dir.join(PRIMARY).exists() {
                        let _ = fs::rename(dest.join(PRIMARY), dir.join(PRIMARY));
                    }
                    return Err(e);
                }
            }
        }
        Ok(())
    }
}

#[test]
fn old_map_and_backup_are_rechecked_before_removal() -> io::Result<()> {
    let dir = std::env::temp_dir().join(unique());
    fs::create_dir(&dir)?;
    let current = City::new(46, [36, 12, 16, 30, 24]).encode().unwrap();
    let mut old = current.clone();
    old[7] = b'F';
    let a = dir.join(PRIMARY);
    let b = dir.join(BACKUP);
    fs::write(&a, &old)?;
    let candidate = OldSlot::inspect(&dir).unwrap();
    fs::write(&b, &current)?;
    assert!(OldSlot::inspect(&dir).is_none());
    assert!(candidate.retire(&dir).is_err());
    assert_eq!(fs::read(&b)?, current);
    fs::write(&b, b"unreadable")?;
    assert!(OldSlot::inspect(&dir).is_none());
    fs::write(&b, &old)?;
    fs::write(dir.join("prefs"), b"preserve")?;
    OldSlot::inspect(&dir).unwrap().retire(&dir)?;
    assert!(!a.exists() && !b.exists());
    assert_eq!(fs::read(dir.join("prefs"))?, b"preserve");
    let archive = fs::read_dir(&dir)?
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap();
    assert_eq!(fs::read(archive.path().join(BACKUP))?, old);
    old[7] = b'H';
    assert!(identify(&old).is_none());
    old[7] = b'D';
    old[8] ^= 1;
    assert!(identify(&old).is_none());
    fs::remove_dir_all(dir)
}
