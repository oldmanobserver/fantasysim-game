#![forbid(unsafe_code)]
pub mod cottage;
#[derive(serde::Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Specialty {
    pub id: String,
    pub service: String,
    pub frontage: u8,
    pub depth: u8,
    pub entrance: String,
    pub workers: u8,
    pub residents: u32,
}
fn specialties() -> [Specialty; 2] {
    [("clinic", "health", 2, 30), ("school", "education", 3, 24)].map(
        |(id, service, frontage, residents)| Specialty {
            id: id.into(),
            service: service.into(),
            frontage,
            depth: 2,
            entrance: "road".into(),
            workers: 1,
            residents,
        },
    )
}

use std::{io::Read, path::Path};
#[derive(serde::Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Terrain {
    #[serde(default = "specialties")]
    pub specialties: [Specialty; 2],
    #[serde(default = "service_capacity")]
    pub service_capacity: [u32; 5],
    schema_version: u32,
    id: String,
    pub seed: u32,
    pub side_samples: u32,
    pub spacing_cm: u32,
    #[serde(default)]
    pub valley: Valley,
    #[serde(default)]
    pub materials: Materials,
    #[serde(default)]
    pub cottage: cottage::Kit,
    #[serde(default)]
    pub vegetation: Vegetation,
    #[serde(default)]
    pub crossing: Crossing,
    #[serde(default)]
    pub village: Village,
    #[serde(default)]
    pub validation: Validation,
    #[serde(default)]
    pub founding: Founding,
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Founding {
    #[serde(default = "phase_ticks")]
    pub phase_ticks: u64,
    #[serde(default = "works_prices")]
    pub works: [u32; 4],
    pub version: u32,
    pub food: u32,
    pub crowns: u32,
    pub hold: u32,
    pub shelters: u32,
    pub families: [String; 8],
}
fn phase_ticks() -> u64 {
    3
}
fn works_prices() -> [u32; 4] {
    [32, 64, 56, 16]
}
impl Default for Founding {
    fn default() -> Self {
        Self {
            version: 1,
            works: works_prices(),
            phase_ticks: phase_ticks(),
            food: 720,
            crowns: 1000,
            hold: 600,
            shelters: 12,
            families: [
                "Alder",
                "Reed",
                "Barley",
                "Vale",
                "Moss",
                "Stonehand",
                "Ironhill",
                "Deepwell",
            ]
            .map(str::to_owned),
        }
    }
}
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Validation {
    pub version: u32,
    pub households: [usize; 4],
    pub history_mib: u32,
    pub fast_day_ms: u32,
}
impl Default for Validation {
    fn default() -> Self {
        Self {
            version: 1,
            households: [250, 2500, 12500, 50000],
            history_mib: 256,
            fast_day_ms: 1,
        }
    }
}
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Village {
    pub version: u32,
    pub wardrobe_seed: u32,
    pub mill_rpm: f32,
    pub marker_plot: usize,
}
impl Default for Village {
    fn default() -> Self {
        Self {
            version: 1,
            wardrobe_seed: 841,
            mill_rpm: 7.,
            marker_plot: 0,
        }
    }
}
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Crossing {
    pub version: u32,
    pub farm_grade: f32,
}
impl Default for Crossing {
    fn default() -> Self {
        Self {
            version: 1,
            farm_grade: 0.075,
        }
    }
}
#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vegetation {
    pub version: u32,
    pub seed: u32,
    pub grass_attempts: u32,
    pub flower_attempts: u32,
    pub wind: f32,
    pub detail_m: f32,
}
impl Default for Vegetation {
    fn default() -> Self {
        Self {
            version: 1,
            seed: 606,
            grass_attempts: 240,
            flower_attempts: 54,
            wind: 0.82,
            detail_m: 24.,
        }
    }
}
impl Vegetation {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.grass_attempts > 800
            || self.flower_attempts > 240
            || !(0.0..=1.0).contains(&self.wind)
            || !(12.0..=40.0).contains(&self.detail_m)
        {
            return Err("vegetation requires version 1, grass_attempts <=800, flower_attempts <=240, wind 0..1 and detail_m 12..40".into());
        }
        Ok(())
    }
}
#[derive(Clone, PartialEq, serde::Serialize, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Materials {
    pub version: u32,
    pub seed: u32,
    pub stone: [u8; 3],
    pub timber: [u8; 3],
    pub roof: [u8; 3],
}
impl Default for Materials {
    fn default() -> Self {
        Self {
            version: 1,
            seed: 804,
            stone: [223, 189, 136],
            timber: [145, 81, 42],
            roof: [200, 76, 39],
        }
    }
}
#[derive(serde::Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Valley {
    pub river_width_m: f32,
    pub tree_attempts: u32,
    pub hour: f32,
    pub flow_mps: f32,
}
impl Default for Valley {
    fn default() -> Self {
        Self {
            river_width_m: 4.5,
            tree_attempts: 72,
            hour: 15.5,
            flow_mps: 1.35,
        }
    }
}
fn service_capacity() -> [u32; 5] {
    [36, 12, 16, 30, 24]
}
pub fn load(path: &Path) -> Result<Terrain, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    read_terrain(file).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn read_terrain(source: impl Read) -> Result<Terrain, String> {
    let read = || -> Result<Terrain, Box<dyn std::error::Error>> {
        let mut data = Vec::new();
        source.take(4097).read_to_end(&mut data)?;
        if data.len() > 4096 {
            return Err("definition exceeds 4096 bytes".into());
        }
        let mut t: Terrain = serde_json::from_slice(&data)?;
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
        let v = &t.valley;
        if !(2.0..=7.0).contains(&v.river_width_m) {
            return Err("river_width_m outside 2..7".into());
        }
        if !(6.0..=18.0).contains(&v.hour) {
            return Err("hour outside 6..18".into());
        }
        if v.tree_attempts > 200 {
            return Err("tree_attempts exceeds 200".into());
        }
        if !(0.1..=4.0).contains(&v.flow_mps) {
            return Err("flow_mps outside 0.1..4".into());
        }
        if t.materials.version != 1 {
            return Err("materials.version must be 1".into());
        }
        t.cottage.validate()?;
        t.vegetation.validate()?;
        if t.service_capacity.iter().any(|v| !(1..=256).contains(v)) {
            return Err("service capacities must be between 1 and 256".into());
        }
        for (i, (site, expected)) in t.specialties.iter().zip(specialties()).enumerate() {
            if site.id != expected.id
                || site.service != expected.service
                || site.entrance != "road"
                || site.workers != 1
                || !(2..=6).contains(&site.frontage)
                || !(2..=6).contains(&site.depth)
                || !(1..=256).contains(&site.residents)
            {
                return Err(format!("invalid specialty {}", site.id).into());
            }
            t.service_capacity[i + 3] = site.residents;
        }
        let f = &t.founding;
        if !(1..=60).contains(&f.phase_ticks)
            || f.works.iter().any(|n| !(12..=500).contains(n))
            || f.version != 1
            || !(24..=24000).contains(&f.food)
            || f.hold > f.crowns
            || f.crowns > 99999
            || !(8..=20).contains(&f.shelters)
            || f.families.iter().any(|v| {
                v.is_empty() || v.len() > 12 || !v.bytes().all(|b| b.is_ascii_alphabetic())
            })
            || f.families
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != 8
        {
            return Err("invalid founding party, food, treasury or shelter count".into());
        }
        let b = &t.validation;
        if b.version != 1
            || b.households[0] == 0
            || b.households[3] > 100000
            || !b.households.windows(2).all(|w| w[0] < w[1])
            || !(16..=1024).contains(&b.history_mib)
            || !(1..=1000).contains(&b.fast_day_ms)
        {
            return Err("validation needs version 1, four increasing household counts 1..100000, history_mib 16..1024 and fast_day_ms 1..1000".into());
        }
        if t.village.version != 1
            || !(2.0..=16.).contains(&t.village.mill_rpm)
            || t.village.marker_plot >= 12
        {
            return Err("village requires version 1, mill_rpm 2..16 and marker_plot 0..11".into());
        }
        if t.crossing.version != 1 || !(0.035..=0.095).contains(&t.crossing.farm_grade) {
            return Err("crossing requires version 1 and farm_grade 0.035..0.095".into());
        }
        Ok(t)
    };
    read().map_err(|e| e.to_string())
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
        valid.replace("100}",r#"100,"specialties":[{"id":"clinic","service":"health","frontage":0,"depth":2,"entrance":"road","workers":1,"residents":30},{"id":"school","service":"education","frontage":3,"depth":2,"entrance":"road","workers":1,"residents":24}]}"#),
        " ".repeat(4097),
        valid.replace("33", "258"),
        valid.replace("100}",r#"100,"materials":{"version":2,"seed":1,"stone":[1,2,3],"roof":[1,2,3],"timber":[1,2,3]}}"#),
        valid.replace(
            "100}",
            r#"100,"valley":{"river_width_m":4,"tree_attempts":201,"hour":12,"flow_mps":1}}"#,
        ),
        valid.replace(
            "100}",
            r#"100,"valley":{"river_width_m":9,"tree_attempts":32,"hour":12,"flow_mps":1}}"#,
        ),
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
