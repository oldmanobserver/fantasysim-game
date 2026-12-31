//! Only emit controlled event names, game enums and numeric state. Never record
//! arbitrary errors, paths, player input, platform credentials or network bodies.
use observer_sim::meadow::{City, SERVICES};
use std::{
    fmt::Arguments,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    sync::{Mutex, OnceLock},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const LIMIT: usize = 2 * 1024 * 1024;
const HEADER: &str = "Fantasy Observer game log v1 ";
static LOG: OnceLock<Mutex<Session>> = OnceLock::new();

struct Session {
    start: Instant,
    current: String,
    previous: Option<Vec<u8>>,
    file: Option<File>,
}

impl Session {
    fn open(dir: Option<&Path>) -> Self {
        let mut previous = None;
        let file = dir.and_then(|dir| {
            fs::create_dir_all(dir).ok()?;
            let path = dir.join("game.log");
            let old = dir.join("game-prev.log");
            if path.exists() {
                // Preserve the last run even when it ended without a clean shutdown.
                fs::rename(&path, &old).ok()?;
                previous = read_previous(&old);
            }
            File::create_new(path).ok()
        });
        let mut log = Self {
            start: Instant::now(),
            current: String::new(),
            previous,
            file,
        };
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        log.append(&format!(
            "{HEADER}build={} os={} start_unix={epoch}\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS
        ));
        log
    }

    fn append(&mut self, line: &str) {
        let compact = self.current.len() + line.len() > LIMIT;
        if compact {
            // Keep the header and recent complete lines. Amortize disk rewrites.
            let first = self.current.find('\n').unwrap() + 1;
            let end = self.current[LIMIT / 2..].find('\n').unwrap() + LIMIT / 2 + 1;
            self.current.drain(first..end);
        }
        self.current.push_str(line);
        if let Some(f) = self.file.as_mut() {
            use std::io::Seek;
            let result = if compact {
                f.rewind()
                    .and_then(|_| f.write_all(self.current.as_bytes()))
                    .and_then(|_| f.set_len(self.current.len() as u64))
            } else {
                f.write_all(line.as_bytes())
            };
            if result.is_err() {
                self.file = None; // Continue capturing in memory.
            }
        }
    }
}

fn read_previous(path: &Path) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(LIMIT as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() <= LIMIT
        && bytes.starts_with(HEADER.as_bytes())
        && bytes
            .iter()
            .all(|b| b.is_ascii_graphic() || matches!(*b, b' ' | b'\n')))
    .then_some(bytes)
}

pub fn start() {
    LOG.get_or_init(|| {
        let dir = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("XDG_STATE_HOME"))
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|p| Path::new(&p).join(".local/state")))
            .map(|p| p.join("FantasyObserver/Logs"));
        let session = Session::open(dir.as_deref());
        let original = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            // Avoid arbitrary panic payloads and absolute source paths.
            let line = info.location().map_or(0, |l| l.line());
            if let Some(mut s) = LOG.get().and_then(|m| m.try_lock().ok()) {
                s.append(&format!("ERROR panic source_line={line}\n"));
            }
            original(info);
        }));
        Mutex::new(session)
    });
}

pub fn event(args: Arguments<'_>) {
    if let Some(mut s) = LOG.get().and_then(|m| m.lock().ok()) {
        let ms = s.start.elapsed().as_millis();
        s.append(&format!("+{ms}ms {args}\n"));
    }
}

pub fn attachments() -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    LOG.get()
        .and_then(|m| m.lock().ok())
        .map(|s| (Some(s.current.as_bytes().to_vec()), s.previous.clone()))
        .unwrap_or_default()
}

pub fn snapshot(city: &City, paused: bool, speed: u32, detailed: bool) {
    if LOG.get().is_none() {
        return;
    }
    event(format_args!(
        "tick={} paused={paused} speed={speed} people={} districts={} crowns={} missed_meals={}",
        city.world.ticks,
        city.total.people,
        city.districts.len(),
        city.world.finance.available(),
        city.world.economy.relief.missed
    ));
    let d = &city.total;
    if !detailed {
        event(format_args!("services [farms,commerce,industry,clinic,school] open={:?} staffed={:?} building={:?} needed={:?}",d.open,d.staffed,d.pending,d.needs));
        return;
    }
    // Only inspect individual sites on F9. These are current conditions,
    // not a prediction of which properties the next tick will select.
    for (i, kind) in SERVICES.into_iter().enumerate() {
        let (mut no_road, mut gated, mut no_need, mut no_fit, mut candidate) = (0, 0, 0, 0, 0);
        for (&id, lot) in &city.world.lots {
            if lot.kind != kind || lot.progress != 0 || city.root(id) != id {
                continue;
            }
            let Some(d) = city.district(id).and_then(|k| city.districts.get(&k)) else {
                no_road += 1;
                continue;
            };
            if !city.finance_allows(kind) {
                gated += 1;
            } else if d.needs[i] == 0 {
                no_need += 1;
            } else if city.placement(id, kind).is_none() {
                no_fit += 1;
            } else {
                candidate += 1;
            }
        }
        event(format_args!("{} open={} staffed={} building={} needed={} vacant_tiles(no_road={no_road} finance_gate={gated} no_demand={no_need} no_fit={no_fit} potential={candidate})",kind.label(),d.open[i],d.staffed[i],d.pending[i],d.needs[i]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rotation_keeps_only_last_session_and_bounded_recent_lines() {
        let dir = std::env::temp_dir().join(format!(
            "fo-logs-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let open = || Session::open(Some(&dir));
        let mut first = open();
        first.append("obsolete\n");
        for _ in 0..2200 {
            first.append(&format!("{}\n", "x".repeat(1000)));
        }
        first.append("latest\n");
        assert!(first.current.len() <= LIMIT && !first.current.contains("obsolete"));
        let expected = first.current.clone();
        drop(first);
        let mut second = open();
        assert_eq!(second.previous.as_deref(), Some(expected.as_bytes()));
        second.append("second run\n");
        drop(second);
        assert!(open().previous.unwrap().ends_with(b"second run\n"));
        fs::remove_file(dir.join("game-prev.log")).unwrap();
        fs::remove_file(dir.join("game.log")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn no_disk_still_records() {
        let mut log = Session::open(None);
        log.append("saved\n");
        assert!(log.current.ends_with("saved\n") && log.previous.is_none());
    }
}
