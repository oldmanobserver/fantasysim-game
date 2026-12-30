#![forbid(unsafe_code)]
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

struct Standalone;
impl observer_preview::Platform for Standalone {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    observer_preview::run(Box::new(Standalone))
}
