// X03 prototype. All files are created only in a newly allocated scratch directory.
use observer_sim::households::{District, Household};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::{self, Write},
    path::Path,
    time::Instant,
};
type Result<T> = io::Result<T>;
fn bad() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid checkpoint or journal")
}
fn words(out: &mut Vec<u8>, fields: &[u32]) {
    for n in fields {
        out.extend(n.to_le_bytes())
    }
}
fn seal(out: &mut Vec<u8>) {
    let crc = crc32fast::hash(out);
    words(out, &[crc]);
}
fn verify(bytes: &[u8]) -> Result<&[u8]> {
    if bytes.len() < 4 {
        return Err(bad());
    }
    let (data, crc) = bytes.split_at(bytes.len() - 4);
    if crc32fast::hash(data).to_le_bytes() != crc {
        return Err(bad());
    }
    Ok(data)
}
fn encode(d: &District, seed: u32, branch: u32) -> Vec<u8> {
    let mut out = b"FO01".to_vec();
    words(&mut out, &[seed, branch, d.day, d.homes.len() as u32]);
    for (id, h) in d.homes.iter().enumerate() {
        words(
            &mut out,
            &[
                h.food,
                h.due,
                h.period,
                h.deliveries,
                h.hungry_days,
                h.first_shortage,
            ],
        );
        // Four permanent resident identities and a reproducible appearance seed.
        for n in 0..4 {
            let person = id as u32 * 4 + n;
            words(&mut out, &[1, person, id as u32, seed ^ person])
        }
    }
    seal(&mut out);
    out
}
fn decode(bytes: &[u8], seed: u32, branch: u32) -> Result<District> {
    let data = verify(bytes)?;
    let mut it = data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| u32::from_le_bytes(*b));
    let mut read = || it.next().ok_or_else(bad);
    if read()? != u32::from_le_bytes(*b"FO01") || read()? != seed || read()? != branch {
        return Err(bad());
    }
    let day = read()?;
    let count = read()?;
    if count > 100000 || data.len() != 20 + 88 * count as usize {
        return Err(bad());
    }
    let mut homes = Vec::new();
    for id in 0..count {
        let h = Household {
            food: read()?,
            due: read()?,
            period: read()?,
            deliveries: read()?,
            hungry_days: read()?,
            first_shortage: read()?,
        };
        if h.due <= day || !(13..=42).contains(&h.period) {
            return Err(bad());
        }
        for n in 0..4 {
            let person = id * 4 + n;
            if [read()?, read()?, read()?, read()?] != [1, person, id, seed ^ person] {
                return Err(bad());
            }
        }
        homes.push(h)
    }
    Ok(District { day, homes })
}
fn persist(path: &Path, data: &[u8]) -> Result<()> {
    let mut f = File::create_new(path)?;
    f.write_all(data)?;
    f.sync_all()
}
fn recover(dir: &Path, seed: u32) -> Result<District> {
    let mut d = decode(&fs::read(dir.join("base"))?, seed, 1)?;
    let log = fs::read(dir.join("journal"))?;
    // A record is a complete deterministic command plus checksum. Ignore only an incomplete tail.
    for item in log.as_chunks::<16>().0 {
        let fields = verify(item)?;
        let [branch, from, days] = std::array::from_fn(|i| {
            u32::from_le_bytes(fields[i * 4..i * 4 + 4].try_into().unwrap())
        });
        if branch != 1 || from != d.day || days > 360 {
            return Err(bad());
        }
        d.advance(days)
    }
    Ok(d)
}
fn fits(history: u64, annual: u64, years: u64, limit: u64) -> bool {
    annual
        .checked_mul(years)
        .and_then(|n| n.checked_add(history))
        .is_some_and(|n| n <= limit)
}
pub fn probe(dir: &Path, seed: u32, mib: u32) -> Result<Value> {
    let d = District::new(seed, 2500);
    let mut write_times = Vec::new();
    let mut read_times = Vec::new();
    for i in 0..6 {
        let path = dir.join(format!("trial-{i}"));
        let now = Instant::now();
        let data = encode(&d, seed, 1);
        persist(&path, &data)?;
        let save = now.elapsed().as_secs_f64() * 1000.;
        let now = Instant::now();
        let restored = decode(&fs::read(&path)?, seed, 1)?;
        let load = now.elapsed().as_secs_f64() * 1000.;
        if restored != d {
            return Err(bad());
        }
        if i > 0 {
            write_times.push(save);
            read_times.push(load)
        }
    }
    let base = encode(&d, seed, 1);
    persist(&dir.join("base"), &base)?;
    let mut log = Vec::new();
    words(&mut log, &[1, 0, 81]);
    seal(&mut log);
    let mut next = Vec::new();
    words(&mut next, &[1, 81, 33]);
    seal(&mut next);
    log.extend(&next[..9]);
    persist(&dir.join("journal"), &log)?;
    persist(&dir.join("pending"), &base[..base.len() / 2])?;
    if decode(&fs::read(dir.join("pending"))?, seed, 1).is_ok() {
        return Err(bad());
    }
    let mut expected = d.clone();
    expected.daily(81);
    let mut fork = recover(dir, seed)?;
    if fork != expected {
        return Err(bad());
    }
    fork.homes[0].food += 47;
    fork.advance(33);
    persist(&dir.join("branch-2"), &encode(&fork, seed, 2))?;
    let fork_data = fs::read(dir.join("branch-2"))?;
    let mut other = expected.clone();
    other.homes[0].food += 47;
    other.daily(33);
    if decode(&fork_data, seed, 2)? != other
        || decode(&fork_data, seed, 1).is_ok()
        || recover(dir, seed)? != expected
    {
        return Err(bad());
    }
    // Store dated first shortages permanently. Routine delivery facts expire after 30 days.
    let mut current = d;
    let mut protected = Vec::new();
    let mut rolling: [Vec<u8>; 30] = std::array::from_fn(|_| Vec::new());
    let mut yearly = Vec::new();
    let limit = u64::from(mib) * 1024 * 1024;
    let reserve = current.homes.len() as u64 * 16;
    for _ in 0..5 {
        if !fits(protected.len() as u64, reserve, 1, limit) {
            return Err(bad());
        }
        let before = protected.len();
        for _ in 0..360 {
            current.daily(1);
            let day = current.day;
            let deliveries = &mut rolling[day as usize % 30];
            deliveries.clear();
            for (id, h) in current.homes.iter().enumerate() {
                if h.first_shortage == day {
                    words(&mut protected, &[1, id as u32, day, 1])
                }
                if h.due == day + h.period {
                    words(deliveries, &[1, id as u32, day, 96])
                }
            }
        }
        yearly.push(json!({"protected_added_bytes":protected.len()-before,"protected_total_bytes":protected.len(),"rolling_bytes":rolling.iter().map(Vec::len).sum::<usize>(),"terrain_bytes":0,"pose_bytes":0}));
    }
    persist(&dir.join("facts"), &protected)?;
    persist(&dir.join("rolling"), &rolling.concat())?;
    if fs::read(dir.join("facts"))? != protected
        || fs::read(dir.join("rolling"))? != rolling.concat()
    {
        return Err(bad());
    }
    let safe = (limit - protected.len() as u64) / reserve;
    if fits(protected.len() as u64, reserve, safe + 1, limit) {
        return Err(bad());
    }
    Ok(
        json!({"format":"FO01","residents":10000,"resident_id_bytes":16,"snapshot_bytes":base.len(),"snapshot_ms":write_times,"restore_ms":read_times,"journal_complete_bytes":16,"discarded_tail_bytes":9,"recovered_day":expected.day,"fork_day":fork.day,"parent_preserved":true,"branch_restored":true,"history":yearly,"history_budget_bytes":limit,"annual_reservation_bytes":reserve,"reserved_additional_years":safe,"over_budget_refused":true}),
    )
}
#[test]
fn rejects_damage_and_wrong_lineage() {
    let mut data = encode(&District::new(46, 10), 46, 1);
    assert!(decode(&data, 46, 2).is_err());
    data[36] ^= 1;
    assert!(decode(&data, 46, 1).is_err());
    assert!(!fits(0, u64::MAX, 2, u64::MAX));
}
