#![forbid(unsafe_code)]
use std::{io::Read, path::Path};
#[derive(serde::Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    schema_version: u32,
    id: String,
    pub seed: u32,
    pub side_samples: u32,
    pub spacing_cm: u32,
}
pub fn load(path: &Path) -> Result<Terrain, String> {
    let read = || -> Result<Terrain, Box<dyn std::error::Error>> {
        let mut data = Vec::new();
        std::fs::File::open(path)?
            .take(4097)
            .read_to_end(&mut data)?;
        if data.len() > 4096 {
            return Err("definition exceeds 4096 bytes".into());
        }
        let t: Terrain = serde_json::from_slice(&data)?;
        if t.schema_version != 1 {
            return Err("schema_version must be 1".into());
        }
        if t.id != "terrain.preview.valley" {
            return Err("id must be terrain.preview.valley".into());
        }
        if !(2..=257).contains(&t.side_samples) {
            return Err("side_samples outside 2..257".into());
        }
        if !(1..=1000).contains(&t.spacing_cm) {
            return Err("spacing_cm outside 1..1000".into());
        }
        Ok(t)
    };
    read().map_err(|e| format!("{}: {e}", path.display()))
}
#[test]
fn rejects_bad_content() {
    let p = std::env::temp_dir().join(format!("observer-{}-test", std::process::id()));
    std::fs::create_dir(&p).unwrap();
    let f = p.join("trial.json");
    assert!(load(&f).is_err());
    let valid = r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#;
    for bad in [
        "{".into(),
        " ".repeat(4097),
        valid.replace("33", "258"),
        valid.replace("100", "0"),
        valid.replace(":1,", ":2,"),
        valid.replace("46", "false"),
        valid.replace("seed", "extra"),
        valid.replace("valley", "bad"),
    ] {
        std::fs::write(&f, bad).unwrap();
        assert!(load(&f).is_err())
    }
    std::fs::write(&f, valid).unwrap();
    assert_eq!(load(&f).unwrap().seed, 46);
    std::fs::remove_dir_all(p).unwrap()
}
