//! Parcel community controls. A draft belongs to its selected parcel, separate from the brush.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use Action::*;
use Button::{Tool, Zone};

#[derive(Default)]
pub(super) struct Menu {
    pub brush: ZoneRule,
    pub pending: Option<(Id, ZoneRule)>,
    pub naming: Option<(u8, String)>,
    pub overlay: bool,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Action {
    Extract,
    Mode(u8),
    Race(u8),
    Only(u8),
    NextGroup,
    Name,
    Habitat,
    Density,
    Vertical,
    Overlay,
    Apply,
    SetDistrict,
    Clear,
    CopyRule,
}

const RACES: [&str; 3] = ["Human", "Dwarf", "Elf"];
const HABITATS: [&str; 4] = ["Auto", "Surface", "Mine", "Canopy"];
const DENSITIES: [&str; 4] = ["Auto", "Low", "Medium", "High"];
const MODES: [&str; 3] = ["Open", "Preferred", "Restricted"];
const GROUPS: [&str; 8] = [
    "",
    "Human",
    "Dwarf",
    "Human + Dwarf",
    "Elf",
    "Human + Elf",
    "Dwarf + Elf",
    "Everyone",
];

impl Meadow {
    fn zone_target(&self) -> Option<Id> {
        if self.tray != 0 || self.tool != Inspect || self.build.is_some() || self.estate.is_some() {
            return None;
        }
        let id = self.city.root(self.selected?);
        self.city
            .world
            .lots
            .get(&id)
            .filter(|l| matches!(l.kind, Homes | Commerce | Industry | Farms))
            .map(|_| id)
    }
    pub(super) fn zone_active(&self) -> bool {
        ribbon::standard(self) && (self.tray == 2 || self.zone_target().is_some())
    }
    fn current_rule(&self) -> ZoneRule {
        if let Some(id) = self.zone_target() {
            self.zone
                .pending
                .filter(|p| p.0 == id)
                .map_or_else(|| self.city.zone_rule(id), |p| p.1)
        } else {
            self.zone.brush
        }
    }
    pub(super) fn zone_action(&mut self, a: Action) {
        let mut r = self.current_rule();
        let target = self.zone_target();
        match a {
            Extract => {
                self.act(Tool(Industry));
                self.zone.brush.extraction = true;
                return;
            }
            Mode(m) => {
                r.mode = m;
                if m == 0 {
                    r.mask = 7;
                }
            }
            Race(bit) => {
                if r.mask == bit {
                    self.message = "Keep at least one community selected.".into();
                    return;
                }
                r.mask ^= bit;
                if r.mode == 0 {
                    r.mode = 2;
                }
            }
            Only(bit) => {
                r.mode = 2;
                r.mask = bit;
            }
            NextGroup => {
                r.mask = r.mask % 7 + 1;
                r.mode = if r.mask == 7 { 0 } else { 2 };
            }
            Name => {
                self.zone.naming = Some((r.mask, String::new()));
                self.message = "Type a group name, then Enter. Esc cancels.".into();
                return;
            }
            Habitat => {
                r.habitat = if self.layer == 0 && target.is_none() {
                    (r.habitat + 1) % 4
                } else if r.habitat == 0 && self.layer < 3 {
                    self.layer as u8 + 1
                } else {
                    0
                };
            }
            Vertical => r.vertical = (r.vertical + 1) % 3,
            Density => r.density = (r.density + 1) % 4,
            Overlay => {
                self.zone.overlay = !self.zone.overlay;
                return;
            }
            Apply | SetDistrict | Clear | CopyRule => {
                let Some(id) = target else { return };
                if a == CopyRule {
                    self.act(Tool(self.city.world.lots[&id].kind));
                    self.zone.brush = r;
                    return;
                }
                let ok = match a {
                    Apply => self.city.set_rule(id, r),
                    Clear => self.city.clear_rule(id),
                    _ => self.city.set_district_rule(id, r) > 0,
                };
                if ok {
                    self.zone.pending = None;
                    self.refresh();
                    let note = match a {
                        SetDistrict => "District updated. Overrides and occupants stay.",
                        Clear => "Parcel now follows its district community.",
                        _ => "Parcel updated. Existing occupants stay.",
                    };
                    self.message = note.into();
                } else {
                    self.message = "No change. Check road access, level and existing rules.".into();
                }
                return;
            }
        }
        if let Some(id) = target {
            self.zone.pending = Some((id, r));
        } else {
            self.zone.brush = r;
        }
    }
    pub(super) fn zone_name_key(&mut self, k: KeyCode, text: Option<&str>) -> bool {
        let Some((mask, name)) = &mut self.zone.naming else {
            return false;
        };
        self.hud = true;
        match k {
            KeyCode::Escape => {
                self.zone.naming = None;
                self.message.clear();
            }
            KeyCode::Enter => {
                if self.city.name_group(*mask, name) {
                    self.zone.naming = None;
                    self.message = "Group name saved.".into();
                } else {
                    self.message = "Use a group name of 1 to 18 characters.".into();
                }
            }
            _ => {
                if k == KeyCode::Backspace {
                    name.pop();
                } else if let Some(text) = text {
                    for ch in text.chars() {
                        if name.len() < 18 && (ch.is_ascii_alphanumeric() || " -'".contains(ch)) {
                            name.push(ch);
                        }
                    }
                }
                self.message = format!("Group name   {name}_    Enter to save   Esc to cancel");
            }
        }
        true
    }
}

pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let id = g.zone_target();
    let r = g.current_rule();
    ribbon::frame(c, [15., 63., 283., 536.]);
    if let Some(id) = id {
        let lot = g.city.world.lots[&id];
        c.text(26., 76., 1, g.city.site_label(id), GOLD);
        let owner = if lot.kind == Homes && g.city.mixed(id) {
            "Mixed"
        } else if lot.built() {
            RACES
                .get(g.city.operator(id) as usize)
                .copied()
                .unwrap_or("Mixed")
        } else {
            "Vacant"
        };
        c.text(
            26.,
            104.,
            0,
            &format!("{}   /   {}", owner, g.city.rule_source(id)),
            WHITE,
        );
        let old = g.city.zone_rule(id);
        c.text(
            26.,
            130.,
            0,
            &format!(
                "{}   {}",
                MODES[old.mode as usize], GROUPS[old.mask as usize]
            ),
            SOFT,
        );
        c.button(
            [26., 156., 128., 29.],
            "Use as brush",
            Zone(CopyRule),
            false,
        );
        c.button(
            [158., 156., 128., 29.],
            "Inherit district",
            Zone(Clear),
            false,
        );
    } else {
        c.text(26., 76., 1, "Zone land", GOLD);
        let label = [
            "Build: Surface",
            "Build: Mine",
            "Build: Canopy",
            "Build: Loft",
        ][g.layer as usize];
        c.button(
            [149., 69., 137., 28.],
            label,
            Button::Level((g.layer + 1) % 4),
            g.layer != 0,
        );
        for (i, (label, k)) in [
            ("3  Homes", Homes),
            ("4  Commerce", Commerce),
            ("5  Industry", Industry),
            ("6  Farms", Farms),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 26. + (i % 2) as f32 * 132.;
            let y = 103. + (i / 2) as f32 * 31.;
            c.button(
                [x, y, 128., 28.],
                label,
                Tool(k),
                g.tool == k && !r.extraction,
            );
            c.rect([x + 2., y + 3., 4., 22.], view::color(k));
        }
        c.button(
            [26., 165., 260., 28.],
            "Extraction",
            Zone(Extract),
            g.tool == Industry && r.extraction,
        );
    }
    c.text(26., 204., 1, "Community", GOLD);
    c.text(26., 231., 0, "Households and business owners", SOFT);
    for (i, mode) in MODES.into_iter().enumerate() {
        let x = 26. + 88. * i as f32;
        let bit = 1 << i;
        c.button(
            [x, 255., 84., 29.],
            mode,
            Zone(Mode(i as u8)),
            r.mode == i as u8,
        );
        c.button(
            [x, 289., 84., 29.],
            RACES[i],
            Zone(Race(bit)),
            r.mask & bit != 0,
        );
    }
    let mut name = g.city.group_name(r.mask).unwrap_or(GROUPS[r.mask as usize]);
    while super::super::ui::width(0, name) > 157. {
        name = &name[..name.len() - 1];
    }
    c.button(
        [26., 324., 183., 29.],
        &format!("{name}  >"),
        Zone(NextGroup),
        false,
    );
    c.button([213., 324., 73., 29.], "Name", Zone(Name), false);
    c.button(
        [26., 356., 260., 29.],
        [
            "Plots   Exclusive",
            "Plots   Same community",
            "Plots   Shared layers",
        ][r.vertical as usize],
        Zone(Vertical),
        r.vertical != 0,
    );
    c.button(
        [26., 390., 128., 29.],
        &format!("Site   {}", HABITATS[r.habitat as usize]),
        Zone(Habitat),
        false,
    );
    c.button(
        [158., 390., 128., 29.],
        &format!("Density   {}", DENSITIES[r.density as usize]),
        Zone(Density),
        false,
    );
    c.button(
        [26., 427., 260., 29.],
        "Community overlay",
        Zone(Overlay),
        g.zone.overlay,
    );
    c.text(
        26.,
        463.,
        0,
        if r.vertical == 1 {
            "Both plots need one matching race."
        } else if r.vertical == 2 {
            "Both plots must allow sharing."
        } else if g.zone.overlay {
            "* Preferred     ! Restricted"
        } else {
            "Select races to restrict eligibility."
        },
        SOFT,
    );
    if let Some(id) = id {
        let count = g.city.district(id).map(|net| {
            g.city
                .world
                .lots
                .iter()
                .filter(|(i, l)| {
                    matches!(l.kind, Homes | Commerce | Industry | Farms)
                        && g.city.root(**i) == **i
                        && !g.city.custom_rule(**i)
                        && g.city.district(**i) == Some(net)
                })
                .count()
        });
        c.button(
            [26., 491., 260., 30.],
            "Apply to parcel",
            Zone(Apply),
            g.zone.pending.is_some(),
        );
        c.button(
            [26., 526., 260., 30.],
            "Set district community",
            Zone(SetDistrict),
            false,
        );
        let affected = count.map_or_else(
            || "No district. Connect a road.".to_string(),
            |n| {
                if n == 1 {
                    "1 lot inherits. Occupants stay.".into()
                } else {
                    format!("{n} lots inherit. Occupants stay.")
                }
            },
        );
        c.text(26., 566., 0, &affected, SOFT);
    } else {
        c.text(
            26.,
            497.,
            0,
            match r.habitat {
                1 => "Surface only. No family projects.",
                2 => "Mine plots need street access.",
                3 => "Canopy plots need street access.",
                _ if g.layer == 0 && g.tool == Homes => match r.density {
                    3 => "Hall or great tree   4x4",
                    2 => "Hall or great tree   3x3",
                    _ => "Hall 2x2 / Great tree 2x3",
                },
                _ => "Auto uses the build target.",
            },
            WHITE,
        );
        c.text(
            26.,
            527.,
            0,
            if r == ZoneRule::default() {
                "Open inherits district defaults."
            } else if r.mode == 0 {
                "Everyone can apply."
            } else if r.mode == 1 {
                "Other groups can still apply."
            } else {
                "Only selected groups may apply."
            },
            SOFT,
        );
        if matches!(g.tool, Homes | Industry | Farms | Commerce) && r.habitat < 2 {
            for (i, label) in ["Human only", "Dwarf only", "Elf only"].iter().enumerate() {
                let bit = 1 << i;
                c.button(
                    [26. + i as f32 * 88., 554., 84., 30.],
                    label,
                    Zone(Only(bit)),
                    r.mode == 2 && r.mask == bit,
                );
            }
            return;
        }
        let tip = if g.tool == Inspect {
            "Choose land use, then drag."
        } else if r.habitat >= 2 && g.layer == 0 {
            "Adds access roads at 2 cr / tile."
        } else {
            "Inspect a plot to edit its rules."
        };
        c.text(26., 563., 0, tip, GOLD);
    }
}

/// Keep labels legible in crowded towns. Inspect still shows the exact parcel rule.
pub(super) fn overlay(c: &mut Canvas<Button>, g: &Meadow) {
    if !g.zone.overlay || !g.zone_active() {
        return;
    }
    let cam = g.surface_camera();
    let (s, r) = cam.yaw.sin_cos();
    let (h, v) = cam.pitch.sin_cos();
    let mut eye = cam.target + cam.radius * V::new(s * v, h, r * v);
    eye.y = eye.y.max(cam.eye_floor());
    let view = (cam.target - eye).normalize();
    let right = V::new(r, 0., -s);
    let up = right.cross(view);
    let pixels = g.size.1 as f32 / (2. * g.scale() * 0.39_f32.tan());
    let mut taken = Vec::<(f32, f32)>::new();
    for (&id, lot) in &g.city.world.lots {
        if (floor(id) != g.layer && !(g.layer == 0 && g.city.surface_owner(id % PLANE) == Some(id)))
            || !matches!(lot.kind, Homes | Commerce | Farms | Industry)
            || g.city.root(id) != id
        {
            continue;
        }
        let p = point(id);
        let offset = p + V::Y * (if g.layer == 0 { g.relief.rise(p) } else { 0. } + 0.55) - eye;
        let depth = offset.dot(view);
        if depth <= 0.08 {
            continue;
        }
        let x = 640. + offset.dot(right) * pixels / depth;
        let y = 360. - offset.dot(up) * pixels / depth;
        if !(321.0..1250.).contains(&x)
            || !(70.0..600.).contains(&y)
            || taken
                .iter()
                .any(|(a, b)| (x - a).abs() < 48. && (y - b).abs() < 23.)
        {
            continue;
        }
        taken.push((x, y));
        let rule = g.city.zone_rule(id);
        let tag = if rule.mode == 0 {
            "Open".into()
        } else {
            format!(
                "{}{}",
                if rule.mode == 1 { "*" } else { "!" },
                ["", "H", "D", "HD", "E", "HE", "DE", "HDE"][rule.mask as usize]
            )
        };
        c.panel([x - 22., y - 10., 44., 20.], BG);
        c.rect([x - 22., y + 9., 44., 2.], view::color(lot.kind));
        c.center(x, y - 8., 0, &tag, if rule.mode == 0 { SOFT } else { GOLD });
        if taken.len() >= 128 {
            break;
        }
    }
}

#[test]
fn paint_and_edit_community() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let p = tile(44, 46).unwrap();
    fn click(g: &mut Meadow, button: Button) {
        panel::draw(g);
        let [x, y, w, h] = g.buttons.iter().find(|(_, b)| *b == button).unwrap().0;
        g.cursor = (x + w * 0.5, y + h * 0.5);
        assert!(g.button() == Some(button));
        g.left_button(true);
        g.left_button(false);
    }
    click(&mut g, Button::Tray(2));
    click(&mut g, Tool(Homes));
    click(&mut g, Zone(Race(1)));
    for target in [1, 2, 3, 0] {
        click(&mut g, Button::Level(target));
        assert_eq!(g.layer, target);
        assert!(g.tool == Homes && g.tray == 2 && g.zone.brush.mask == 6);
    }
    click(&mut g, Zone(Overlay));
    click(&mut g, Zone(Name));
    assert!(g.zone_name_key(KeyCode::KeyG, Some("Grove")));
    assert!(g.zone_name_key(KeyCode::Enter, None));
    assert_eq!(g.city.group_name(6), Some("Grove"));
    assert_eq!(g.zone.brush.mask, 6);
    assert_eq!(g.zone.brush.mode, 2);
    g.commit(p, p + 2);
    assert_eq!(g.city.zone_rule(p).mask, 6);
    g.act(Tool(Inspect));
    g.commit(p, p);
    click(&mut g, Zone(Race(4)));
    click(&mut g, Zone(Apply));
    assert_eq!(g.city.zone_rule(p).mask, 2);
    assert_eq!(g.city.zone_rule(p + 1).mask, 6);
    click(&mut g, Zone(CopyRule));
    assert_eq!(g.zone.brush.mask, 2);
    g.act(Zone(Extract));
    assert!(g.zone.brush.extraction);
    g.act(Tool(Industry));
    assert!(!g.zone.brush.extraction);
}
