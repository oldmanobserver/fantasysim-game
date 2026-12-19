// Authoring coordinates are centimeters. Origin is the center of the front wall,
// +Z faces the public path. Render meshes never determine structural anchors.
use crate::Materials;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};
pub const COUNT: usize = 12;
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Kit {
    pub version: u32,
    pub seed: u32,
    pub footprints_cm: [[i32; 2]; 3],
    pub root_radius_cm: i32,
}
impl Default for Kit {
    fn default() -> Self {
        Self {
            version: 1,
            seed: 4625,
            footprints_cm: [[800, 900], [640, 740], [900, 970]],
            root_radius_cm: 145,
        }
    }
}
impl Kit {
    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1 || !(80..=200).contains(&self.root_radius_cm) {
            return Err("cottage version or root radius invalid".into());
        }
        for [w, d] in self.footprints_cm {
            // west passage 1.5m, northeast tree at (4.5,-12), back roof clearance 0.4m
            if !(640..=900).contains(&w)
                || !(650..=980).contains(&d)
                || d + 40 + self.root_radius_cm > 1200
            {
                return Err("cottage footprint conflicts with passage or tree roots".into());
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct House {
    pub footprint_cm: [i32; 2],
    pub door_cm: i32,
    pub locked: bool,
    pub porch: bool,
    pub roof_roll: u32,
    pub facade_seed: u32,
    pub entry_variant: u32,
}
impl House {
    pub fn hipped(&self) -> bool {
        self.roof_roll % 2 == 1
    }
    pub fn rise(&self) -> f32 {
        2.35 + ((self.roof_roll / 2) % 4) as f32 * 0.24
    }
    pub fn reroll(&mut self) {
        self.roof_roll = self.roof_roll.wrapping_add(1)
    }
    pub fn vary(&mut self) {
        self.entry_variant = self.entry_variant.wrapping_add(1);
        if !self.locked {
            self.door_cm = -self.door_cm
        }
        if self.footprint_cm[0] >= 720 {
            self.porch = !self.porch
        }
    }
    pub fn anchors(&self) -> [[i32; 3]; 3] {
        let [w, d] = self.footprint_cm;
        [
            [self.door_cm, 30, 0],
            [self.door_cm, 0, 400],
            [w / 2 - 74, 0, -d / 2],
        ]
    }
}
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub kit: Kit,
    pub materials: Materials,
    pub plots: [House; COUNT],
    pub rejected: Vec<u32>,
    pub fallback_count: u32,
}
fn mix(mut n: u32) -> u32 {
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n ^ (n >> 15)
}
impl Row {
    pub fn new(kit: &Kit, materials: &Materials) -> Self {
        let mut rejected = vec![];
        let mut fallback_count = 0;
        let mut previous = None;
        let plots = std::array::from_fn(|i| {
            let family = (i + 1) % 3;
            let footprint_cm = kit.footprints_cm[family];
            let mut seed = kit.seed.wrapping_add((i as u32).wrapping_mul(7919));
            let mut chosen = None;
            for _ in 0..8 {
                let r = mix(seed);
                let porch = if i == 5 { true } else { r & 1 == 1 };
                let roof = if i == 5 { 0 } else { (r >> 2) % 8 };
                let key = (porch, roof % 2);
                if (porch && footprint_cm[0] < 720)
                    || (previous == Some(key) && i != 5)
                    || (i == 4 && key == (true, 0))
                {
                    rejected.push(seed);
                    seed = seed.wrapping_add(1);
                    continue;
                }
                chosen = Some((porch, roof));
                break;
            }
            let (porch, roof_roll) = chosen.unwrap_or_else(|| {
                fallback_count += 1;
                (false, u32::from(previous == Some((false, 0))))
            });
            previous = Some((porch, roof_roll % 2));
            let sign = if i == 5 || mix(seed) & 2 == 0 { -1 } else { 1 };
            House {
                footprint_cm,
                door_cm: sign * (footprint_cm[0] / 8),
                locked: i == 5,
                porch,
                roof_roll,
                facade_seed: seed,
                entry_variant: 0,
            }
        });
        Self {
            kit: kit.clone(),
            materials: materials.clone(),
            plots,
            rejected,
            fallback_count,
        }
    }
    pub fn validate(&self) -> Result<(), String> {
        self.kit.validate()?;
        let original = Self::new(&self.kit, &self.materials);
        for (h, base) in self.plots.iter().zip(original.plots) {
            if h.footprint_cm != base.footprint_cm
                || h.facade_seed != base.facade_seed
                || h.door_cm.unsigned_abs() != base.door_cm.unsigned_abs()
                || (h.porch && h.footprint_cm[0] < 720)
            {
                return Err("invalid plot or door anchor".into());
            }
        }
        Ok(())
    }
    pub fn save(&self, dir: &Path, slot: usize) -> Result<u32, String> {
        self.validate()?;
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        for revision in 1..=99999 {
            let path = dir.join(format!("row-{revision:05}.json"));
            let mut file = match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
            {
                Ok(f) => f,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.to_string()),
            };
            let data = serde_json::to_vec_pretty(&Preset {
                generator: 1,
                revision,
                slot,
                row: self.clone(),
            })
            .map_err(|e| e.to_string())?;
            file.write_all(&data)
                .and_then(|_| file.sync_all())
                .map_err(|e| e.to_string())?;
            return Ok(revision);
        }
        Err("revision capacity reached".into())
    }
    pub fn reload(&self, dir: &Path) -> Result<Preset, String> {
        let path = fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|s| s.starts_with("row-") && s.ends_with(".json") && s.len() == 14)
            })
            .max()
            .ok_or("no saved revision")?;
        let preset: Preset = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        if preset.generator != 1 || preset.slot >= COUNT || preset.row.materials != self.materials {
            return Err("incompatible generator or palette".into());
        }
        preset.row.validate()?;
        Ok(preset)
    }
}
#[derive(Serialize, Deserialize)]
pub struct Preset {
    pub generator: u32,
    pub revision: u32,
    pub slot: usize,
    pub row: Row,
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invariants() {
        for seed in 0..256 {
            let k = Kit {
                seed,
                ..Default::default()
            };
            let mut r = Row::new(&k, &Materials::default());
            r.validate().unwrap();
            for h in &mut r.plots {
                h.locked = true;
                let anchors = h.anchors();
                let hip = h.hipped();
                h.reroll();
                h.vary();
                assert_eq!(anchors, h.anchors());
                assert_ne!(hip, h.hipped());
            }
        }
    }
    #[test]
    fn exclusion() {
        let mut k = Kit::default();
        k.footprints_cm[0] = [920, 900];
        assert!(k.validate().is_err());
        k.footprints_cm[0] = [800, 980];
        k.root_radius_cm = 200;
        assert!(k.validate().is_err())
    }
    #[test]
    fn revisions() {
        let root = std::env::temp_dir().join(format!("g05-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let mut r = Row::new(&Kit::default(), &Materials::default());
        r.save(&root, 5).unwrap();
        r.plots[5].reroll();
        r.save(&root, 5).unwrap();
        let s = r.reload(&root).unwrap();
        assert_eq!(s.revision, 2);
        assert_eq!(s.row, r);
        fs::remove_dir_all(root).unwrap();
    }
}
