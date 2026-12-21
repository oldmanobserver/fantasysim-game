#[cfg(windows)]
pub fn memory() -> Option<[u64; 2]> {
    let script = format!(
        "$p=Get-Process -Id {}; $p.WorkingSet64; $p.PeakWorkingSet64",
        std::process::id()
    );
    let report = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok()?;
    let s = std::str::from_utf8(&report.stdout).ok()?;
    let mut numbers = s.split_whitespace().filter_map(|n| n.parse().ok());
    Some([numbers.next()?, numbers.next()?])
}
#[cfg(target_os = "linux")]
pub fn memory() -> Option<[u64; 2]> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let read = |name: &str| -> Option<u64> {
        Some(
            s.lines()
                .find(|line| line.starts_with(name))?
                .split_whitespace()
                .nth(1)?
                .parse::<u64>()
                .ok()?
                * 1024,
        )
    };
    Some([read("VmRSS:")?, read("VmHWM:")?])
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn memory() -> Option<[u64; 2]> {
    None
}
