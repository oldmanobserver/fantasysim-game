use std::{env, fs, path::PathBuf, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn main() {
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let mut label = format!("v{version}");
    if let Some(revision) = git(&["rev-parse", "--short=8", "HEAD"]) {
        for name in [
            Some("HEAD".to_string()),
            git(&["symbolic-ref", "-q", "HEAD"]),
        ]
        .into_iter()
        .flatten()
        {
            if let Some(path) = git(&["rev-parse", "--git-path", &name]) {
                println!("cargo:rerun-if-changed={path}");
            }
        }
        label.push_str(&format!("   /   {revision}"));
    }
    println!("cargo:rustc-env=OBSERVER_VERSION={label}");
    println!("cargo:rerun-if-changed=observer.rc");
    println!("cargo:rerun-if-changed=observer.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc")
    {
        return;
    }

    // A regular PowerShell session may lack the SDK tools on PATH.
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap_or_default())
        .join("Windows Kits/10/bin");
    let rc = fs::read_dir(sdk)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let output = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("observer.res");
    let dir = output.parent().unwrap();
    let numbers = ["MAJOR", "MINOR", "PATCH"]
        .map(|key| env::var(format!("CARGO_PKG_VERSION_{key}")).unwrap())
        .join(",");
    fs::write(dir.join("version.h"),format!("#define OBSERVER_NUMBERS {numbers},0\n#define OBSERVER_PRODUCT \"{version}\"\n#define OBSERVER_FILE \"{label}\"\n")).expect("write version resource");
    let status = Command::new(rc)
        .arg("/i")
        .arg(dir)
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg("observer.rc")
        .status()
        .expect("Windows SDK resource compiler required for the app icon");
    assert!(status.success(), "failed to compile observer.rc");
    println!(
        "cargo:rustc-link-arg-bin=fantasy-observer={}",
        output.display()
    );
}
