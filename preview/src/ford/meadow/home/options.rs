use super::*;
use KeyCode::*;
pub(super) const KEYS: [(KeyCode, &str); 8] = [
    (Space, "Pause"),
    (KeyT, "Speed"),
    (KeyQ, "Rotate left"),
    (KeyE, "Rotate right"),
    (KeyG, "Reset camera"),
    (KeyI, "Inspect"),
    (F5, "Save game"),
    (Insert, "Load game"),
];
const EXTRA: [KeyCode; 4] = [ArrowLeft, ArrowRight, ArrowDown, ArrowUp];
pub(super) fn label(k: KeyCode) -> String {
    format!("{k:?}").trim_start_matches("Key").to_owned()
}
#[derive(Clone)]
pub(super) struct Prefs {
    pub(super) data: settings::SettingsData,
    pub(super) full: bool,
    pub(super) speed: u32,
    pub(super) keys: [KeyCode; 8],
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            data: Default::default(),
            full: false,
            speed: 1,
            keys: KEYS.map(|k| k.0),
        }
    }
}
impl Menu {
    pub(in super::super) fn translate(&self, k: KeyCode) -> Option<KeyCode> {
        if let Some(i) = self.prefs.keys.iter().position(|&key| key == k) {
            Some(KEYS[i].0)
        } else if KEYS.iter().any(|key| key.0 == k) {
            None
        } else {
            Some(k)
        }
    }
}
impl Meadow {
    pub(super) fn read_prefs(&mut self) {
        let path = self.menu.root.join("options.json");
        if !fs::metadata(&path).is_ok_and(|m| m.len() < 4096) {
            return;
        }
        let Some(v) = fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        else {
            return;
        };
        self.menu.prefs.full = v["fullscreen"] == true;
        let mut d: settings::SettingsData =
            serde_json::from_value(v["preferences"].clone()).unwrap_or_default();
        d.validate();
        if self.menu.prefs.full {
            d.mode = 2
        }
        self.menu.prefs.data = d;
        self.access.gray = v["gray"] == true;
        self.access.large = v["lens"] == true;
        self.access.still = v["steady"] == true;
        self.access.bells.music_off = v["mute_music"] == true;
        self.menu.activity = v["activity"]
            .as_u64()
            .filter(|&n| n <= 2)
            .unwrap_or_default() as u8;
        self.access.bells.ambience_off = v["mute_ambience"] == true;
        self.access.bells.voice_off = v["mute_voice"] == true;
        if let Some(n @ 0..=2) = v["audio"].as_u64() {
            self.access.bells.level = n as u8;
        }
        if let Some(n @ (1 | 4 | 12)) = v["speed"].as_u64() {
            self.menu.prefs.speed = n as u32;
        }
        let mut keys = Vec::new();
        for i in 0..KEYS.len() {
            let saved = match v["keys"][i].as_str() {
                Some("F9") => "Insert",
                Some("R") => "G",
                Some("W") => "ArrowUp",
                Some("S") => "ArrowDown",
                Some("A") => "ArrowLeft",
                Some("D") => "ArrowRight",
                Some(other) => other,
                None => return,
            };
            let Some(k) = KEYS
                .map(|e| e.0)
                .into_iter()
                .chain(EXTRA)
                .find(|&k| saved == label(k))
            else {
                return;
            };
            if keys.contains(&k) {
                return;
            }
            keys.push(k);
        }
        self.menu.prefs.keys.copy_from_slice(&keys);
    }
    pub(in crate::ford::meadow) fn persist(&mut self) {
        let p = &self.menu.prefs;
        let a = &self.access;
        let data = serde_json::json!({"activity":self.menu.activity,"preferences":p.data,"fullscreen":p.full,"gray":a.gray,"lens":a.large,"steady":a.still,"mute_music":a.bells.music_off,"mute_ambience":a.bells.ambience_off,"mute_voice":a.bells.voice_off,"audio":a.bells.level,"speed":p.speed,"keys":p.keys.map(label)});
        let dir = &self.menu.root;
        let tmp = dir.join(format!("options-{}.tmp", std::process::id()));
        self.menu.note = if fs::create_dir_all(dir)
            .and_then(|_| fs::write(&tmp, data.to_string()))
            .and_then(|_| fs::rename(tmp, dir.join("options.json")))
            .is_ok()
        {
            String::new()
        } else {
            "Could not save options. Previous settings restored.".into()
        };
        self.hud = true;
    }
    pub(super) fn change_pref(&mut self, i: usize) {
        let p = &mut self.menu.prefs;
        match i {
            0 => {
                p.full ^= true;
                p.data.mode = if p.full { 2 } else { 0 }
            }
            1 => self.access.gray ^= true,
            2 => self.access.bells.cycle(),
            3 => self.access.bells.voice_off ^= true,
            7 => self.access.bells.music_off ^= true,
            8 => self.access.bells.ambience_off ^= true,
            4 => self.access.still ^= true,
            5 => self.access.large ^= true,
            6 => {
                p.speed = match p.speed {
                    1 => 4,
                    4 => 12,
                    _ => 1,
                }
            }
            _ => return,
        }
        if self.menu.session.original.is_none() {
            self.persist();
        }
    }
    pub(super) fn bind_key(&mut self, k: KeyCode) {
        self.hud = true;
        let Some(i) = self.menu.binding else {
            return;
        };
        if !KEYS.iter().any(|key| key.0 == k) && !EXTRA.contains(&k) {
            self.menu.note = "Reserved key. Use a listed key or W, A, S, D.".into();
            return;
        }
        let keys = &mut self.menu.prefs.keys;
        if let Some(j) = keys.iter().position(|&v| v == k) {
            keys.swap(i, j);
        } else {
            keys[i] = k;
        }
        self.menu.binding = None;
        if self.menu.session.original.is_none() {
            self.persist();
        }
    }
}
