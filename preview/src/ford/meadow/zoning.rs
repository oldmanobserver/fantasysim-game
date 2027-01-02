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
    Suite(Use),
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
    ApplyGroup,
    Facade,
    Clear,
    CopyRule,
}

const RACES: [&str; 3] = ["Human", "Dwarf", "Elf"];
const HABITATS: [&str; 4] = ["Auto", "Surface", "Mine", "Canopy"];
const DENSITIES: [&str; 4] = ["Auto", "Low", "Medium", "High"];
const MODES: [&str; 3] = ["Open", "Preferred", "Restricted"];
fn household(city: &City, home: Id) -> &'static str {
    let roots = city
        .world
        .economy
        .residents
        .values()
        .filter(|r| r.home == home)
        .fold(0, |mask, r| mask | r.ancestry);
    if roots == 0 {
        "Vacant"
    } else {
        heritage_label(roots)
    }
}

fn group_label(city: &City, rule: ZoneRule, all: u8) -> String {
    let mask = if rule.mode == 0 { all } else { rule.mask };
    if let Some(name) = city.group_name(mask) {
        name.into()
    } else if mask == all {
        "Everyone".into()
    } else if mask.count_ones() > 3 {
        format!("{} peoples", mask.count_ones())
    } else {
        heritage_label(mask).replace('/', " + ")
    }
}

fn everyone(city: &City, homes: bool, r: ZoneRule) -> u8 {
    if (city.world.economy.all_peoples && homes) || r.mask > 7 {
        u8::MAX
    } else {
        7
    }
}

impl Meadow {
    fn zone_target(&self) -> Option<Id> {
        if self.tray != 0 || self.tool != Inspect || self.build.is_some() || self.estate.is_some() {
            return None;
        }
        let id = self.city.root(self.selected?);
        if inspector::available(self, id) && !self.inspector.managing(id) {
            return None;
        }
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
        let homes = target.map_or(self.tool == Homes, |id| {
            self.city.world.lots[&id].kind == Homes
        });
        let all = everyone(&self.city, homes, r);
        // Open is stored as the original default rule so it still inherits district rules.
        let selected = if r.mode == 0 { all } else { r.mask };
        match a {
            Suite(kind) => {
                if let Some(id) = target {
                    match self.city.add_suite(id, kind) {
                        Err(e) => self.message = e,
                        Ok(upper) => {
                            self.act(Button::Level(3));
                            self.selected = Some(upper);
                            self.message = if kind == Homes {
                                "Apartment zoned. A new household can move in."
                            } else {
                                "Shop zoned with a freight lift."
                            }
                            .into();
                        }
                    }
                }
                return;
            }
            Extract => {
                self.act(Tool(Industry));
                self.zone.brush.extraction = true;
                return;
            }
            Mode(m) => {
                r.mask = selected;
                r.mode = m;
                if m == 0 {
                    r.mask = 7;
                }
            }
            Race(bit) => {
                if selected == bit {
                    self.message = "Keep at least one community selected.".into();
                    return;
                }
                r.mask = selected ^ bit;
                if r.mode == 0 {
                    r.mode = 2;
                }
            }
            Only(bit) => {
                r.mode = 2;
                r.mask = bit;
            }
            NextGroup => {
                // Skip unnamed combinations in eight-people mode. Every combination
                // is available directly through the toggles.
                let next = (selected.saturating_add(1)..=all)
                    .find(|&mask| {
                        all == 7
                            || mask.is_power_of_two()
                            || self.city.group_name(mask).is_some()
                            || mask == all
                    })
                    .unwrap_or(all);
                if selected == all {
                    r.mask = 1;
                    r.mode = 2;
                } else if next == all {
                    r.mask = 7;
                    r.mode = 0;
                } else {
                    r.mask = next;
                    r.mode = 2;
                }
            }
            Name => {
                self.zone.naming = Some((selected, String::new()));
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
            Facade => r.facade = (r.facade + 1) % 9,
            Vertical => r.vertical = (r.vertical + 1) % 3,
            Density => r.density = (r.density + 1) % 4,
            Overlay => {
                self.zone.overlay = !self.zone.overlay;
                return;
            }
            Apply | ApplyGroup | SetDistrict | Clear | CopyRule => {
                let Some(id) = target else { return };
                if a == CopyRule {
                    self.act(Tool(self.city.world.lots[&id].kind));
                    self.zone.brush = r;
                    return;
                }
                let ok = match a {
                    ApplyGroup => self.city.set_zone_group(id, r) > 0,
                    Apply => self.city.set_rule(id, r),
                    Clear => self.city.clear_rule(id),
                    _ => self.city.set_district_rule(id, r) > 0,
                };
                if ok {
                    self.zone.pending = None;
                    self.refresh();
                    let note = match a {
                        ApplyGroup => "Matching adjacent lots updated. Occupants stay.",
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
    let residential = id.map_or(g.tool == Homes, |i| g.city.world.lots[&i].kind == Homes);
    let all = everyone(&g.city, residential, r);
    let wide = all == u8::MAX;
    ribbon::frame(c, [15., 63., 283., 536.]);
    if let Some(id) = id {
        let lot = g.city.world.lots[&id];
        let label = if let Some(label) = g.city.suite_label(id) {
            label
        } else if g.city.home_storeys(id) > 1 {
            g.city.home_name(id)
        } else {
            g.city.site_label(id)
        };
        let business = (lot.kind == Commerce && lot.built()).then(|| g.city.venue_name(id));
        c.fitted(
            26.,
            76.,
            260.,
            1,
            business.as_deref().unwrap_or(label),
            GOLD,
        );
        let owner = if lot.kind == Homes {
            household(&g.city, id)
        } else if lot.built() {
            RACES
                .get(g.city.operator(id) as usize)
                .copied()
                .unwrap_or("Mixed")
        } else {
            "Vacant"
        };
        c.fitted(
            26.,
            104.,
            260.,
            0,
            &format!("{}   /   {}", owner, g.city.rule_source(id)),
            WHITE,
        );
        let old = g.city.zone_rule(id);
        c.fitted(
            26.,
            130.,
            260.,
            0,
            &format!(
                "{}   {}",
                MODES[old.mode as usize],
                group_label(&g.city, old, everyone(&g.city, residential, old))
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
    if !wide {
        c.text(26., 204., 1, "Community", GOLD);
        if g.zone.overlay {
            symbol(c, 35., 238., 1);
            c.text(49., 231., 0, "Preferred", SOFT);
            symbol(c, 162., 238., 2);
            c.text(177., 231., 0, "Restricted", SOFT);
        } else {
            c.text(26., 231., 0, "Households and business owners", SOFT);
        }
    }
    for (i, mode) in MODES.into_iter().enumerate() {
        let x = 26. + 88. * i as f32;
        c.button(
            [x, if wide { 198. } else { 255. }, 84., 29.],
            mode,
            Zone(Mode(i as u8)),
            r.mode == i as u8,
        );
    }
    if wide {
        grid(c, 230., if r.mode == 0 { all } else { r.mask }, false);
    } else {
        for (i, label) in RACES.iter().enumerate() {
            let x = 26. + 88. * i as f32;
            let bit = 1 << i;
            c.button(
                [x, 289., 84., 29.],
                &format!("    {label}"),
                Zone(Race(bit)),
                r.mask & bit != 0,
            );
            crest(c, x + 12., 303., i);
        }
    }
    let name = group_label(&g.city, r, all);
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
    let homes = g.layer == 0 && residential;
    if homes {
        c.button(
            [132., 427., 154., 29.],
            &format!(
                "Style   {}",
                if r.facade == 0 {
                    "Auto"
                } else {
                    PEOPLES[usize::from(r.facade - 1)]
                }
            ),
            Zone(Facade),
            r.facade > 0,
        );
    }
    c.button(
        [26., 427., if homes { 102. } else { 260. }, 29.],
        if homes { "Badges" } else { "Community overlay" },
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
        } else if let Some(i) =
            id.filter(|&i| homes && g.zone.pending.is_none() && g.city.world.lots[&i].progress == 0)
        {
            g.city.family_project_hint(i)
        } else if homes && r.habitat == 1 {
            "Style changes looks, not access."
        } else if homes && !g.city.world.organic.enabled {
            "Tree and hall projects paused."
        } else if homes && r.habitat == 0 && r.mode == 2 && matches!(r.mask, 2 | 4) {
            if g.city.world.finance.arrears > 0 || g.city.world.finance.cash < 502 {
                "Access needs 502 crowns, no arrears"
            } else if r.mask == 2 {
                "Hall needs clear 2x2+ by road"
            } else {
                "Tree needs clear 2x3+ by road"
            }
        } else if g.zone.overlay {
            if matches!(g.tool, Farms | Commerce | Industry) {
                "Bid % / Need / Daily profit"
            } else {
                "Hover a crest for its rule."
            }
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
        let count_group = g.city.zone_group(id).len();
        c.button(
            [154., 491., 132., 30.],
            &format!("Group ({count_group})"),
            Zone(ApplyGroup),
            false,
        );
        c.button(
            [26., 491., 124., 30.],
            "Apply parcel",
            Zone(Apply),
            g.zone.pending.is_some(),
        );
        let lease = id < PLANE
            && matches!(g.city.world.lots[&id].kind, Homes | Commerce)
            && g.city.world.lots[&id].built()
            && !g.city.world.lots.contains_key(&(id + 3 * PLANE));
        if lease {
            c.button([120., 526., 80., 30.], "+ Flat", Zone(Suite(Homes)), false);
            c.button(
                [204., 526., 82., 30.],
                "+ Shop",
                Zone(Suite(Commerce)),
                false,
            );
        }
        c.button(
            [26., 526., if lease { 90. } else { 260. }, 30.],
            if lease {
                "District"
            } else {
                "Set district community"
            },
            Zone(SetDistrict),
            false,
        );
        let affected = count.map_or_else(
            || {
                if panel::waiting_for_road(&g.city, id) {
                    "Waiting for road construction".to_string()
                } else {
                    "No district. Connect a road.".to_string()
                }
            },
            |n| {
                if n == 1 {
                    "1 lot inherits. Occupants stay.".into()
                } else {
                    format!("{n} lots inherit. Occupants stay.")
                }
            },
        );
        c.text(
            26.,
            566.,
            0,
            if (154.0..286.).contains(&g.cursor.0) && (491.0..521.).contains(&g.cursor.1) {
                "Adjacent lots with this rule."
            } else {
                &affected
            },
            SOFT,
        );
    } else if wide && residential && r.habitat < 2 {
        c.text(26., 490., 0, "Single-group shortcuts", GOLD);
        grid(c, 509., if r.mode == 2 { r.mask } else { 0 }, true);
    } else {
        c.text(
            26.,
            497.,
            0,
            match r.habitat {
                1 => "Surface only. No layer growth.",
                2 => "Mine plots need street access.",
                3 => "Canopy plots need street access.",
                _ if g.layer == 0 && g.tool == Homes => match r.density {
                    0 if g.city.world.family_plots => "Family homes prefer 2x3 plots.",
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
            "Adds access roads at 2 crowns per tile."
        } else {
            "Inspect a plot to edit its rules."
        };
        c.text(26., 563., 0, tip, GOLD);
    }
}

fn grid(c: &mut Canvas<Button>, top: f32, selected: u8, only: bool) {
    for (i, name) in PEOPLES.iter().enumerate() {
        let slot = [0, 1, 2, 3, 4, 7, 5, 6][i];
        let x = 26. + (slot % 3) as f32 * 88.;
        let y = top + (slot / 3) as f32 * if only { 28. } else { 31. };
        let w = if i == 5 { 172. } else { 84. };
        let bit = 1 << i;
        c.button(
            [x, y, w, if only { 25. } else { 28. }],
            name,
            Zone(if only { Only(bit) } else { Race(bit) }),
            if only {
                selected == bit
            } else {
                selected & bit != 0
            },
        );
        c.rect(
            [x + 3., y + 3., 3., if only { 19. } else { 22. }],
            HERALDRY[i],
        );
    }
}

pub(super) const HERALDRY: [[f32; 3]; 8] = [
    [0.74, 0.115, 0.06],
    [0.098, 0.28, 0.73],
    [0.027, 0.42, 0.166],
    [0.038, 0.55, 0.66],
    [0.85, 0.48, 0.034],
    [0.65, 0.16, 0.32],
    [0.39, 0.18, 0.62],
    [0.42, 0.57, 0.04],
];
fn crest(c: &mut Canvas<Button>, x: f32, y: f32, i: usize) {
    let ink = HERALDRY[i];
    for (w, col) in [(8., GOLD), (7., ink)] {
        c.rect([x - w, y - w, 2. * w, w + 3.], col);
        c.triangle([[x - w, y + 3.], [x + w, y + 3.], [x, y + w + 2.]], col);
    }
    match i {
        0 => {
            // castle
            c.rect([x - 4., y - 2., 8., 5.], WHITE);
            for s in [-4., -1., 2.] {
                c.rect([x + s, y - 4., 2., 3.], WHITE);
            }
            c.rect([x - 1., y, 2., 3.], ink);
        }
        1 => {
            // hammer
            c.rect([x - 5., y - 4., 9., 4.], WHITE);
            c.rect([x - 1., y, 2., 5.], WHITE);
        }
        3..=7 => c.center(x, y - 8., 0, ["G", "H", "D", "O", "G"][i - 3], WHITE),
        _ => {
            c.triangle(
                [[x - 4., y + 2.], [x - 3., y - 3.], [x + 4., y - 6.]],
                WHITE,
            );
            c.triangle(
                [[x - 4., y + 2.], [x + 4., y - 6.], [x + 3., y + 1.]],
                WHITE,
            );
            c.rect([x - 4., y + 2., 2., 3.], WHITE);
        }
    }
}
fn symbol(c: &mut Canvas<Button>, x: f32, y: f32, mode: u8) {
    if mode == 1 {
        for i in 0..5 {
            let p = |j: f32, r: f32| {
                let (s, t) = ((j + i as f32) * std::f32::consts::TAU / 5.).sin_cos();
                [x + s * r, y - t * r]
            };
            c.triangle([p(0., 7.5), p(-0.5, 3.6), p(0.5, 3.6)], GOLD);
            c.triangle([[x, y], p(-0.5, 3.6), p(0.5, 3.6)], GOLD);
        }
    } else {
        c.rect([x - 4., y - 7., 8., 7.], GOLD);
        c.rect([x - 2., y - 5., 4., 5.], BG);
        c.rect([x - 6., y - 1., 12., 8.], GOLD);
        c.rect([x - 1., y + 1., 2., 4.], BG);
    }
}
fn badge(c: &mut Canvas<Button>, rule: ZoneRule, x: f32, y: f32, small: bool) {
    if rule.mode == 0 {
        if !small {
            c.panel([x - 20., y - 10., 40., 20.], BG);
            c.center(x, y - 8., 0, "Open", WHITE);
        }
        return;
    }
    let count = rule.mask.count_ones() as f32;
    let stripes = small || count > 3.;
    let spacing = if stripes {
        let available = if small { 20. } else { 56. };
        (available / count).min(6.)
    } else {
        18.
    };
    let mut left = x - spacing * count * 0.5;
    c.panel([left - 10., y - 11., spacing * count + 20., 22.], BG);
    for (i, &color) in HERALDRY.iter().enumerate() {
        if rule.mask & (1 << i) != 0 {
            if stripes {
                c.rect([left - spacing * 0.4, y - 7., spacing * 0.85, 14.], color);
            } else {
                crest(c, left, y, i);
            }
            left += spacing;
        }
    }
    symbol(c, left + if small { 4. } else { 0. }, y, rule.mode);
}

const SELECTED: [f32; 3] = [0.05, 0.93, 1.];

/// Dashed tutorial footprints stay distinct from an inspected site and from button focus.
pub(super) fn target(c: &mut Canvas<Button>, [x, y, w, h]: [f32; 4], pulse: f32) {
    let color = [1., 0.54 + 0.3 * pulse, 0.09];
    for (a, b, len, vertical) in [
        (x, y, w, false),
        (x, y + h, w, false),
        (x, y, h, true),
        (x + w, y, h, true),
    ] {
        let n = ((len.abs() / 17.).round() as usize).clamp(2, 120);
        let d = len / n as f32;
        for i in 0..n {
            let pos = d * (i as f32 + 0.1);
            for (t, ink) in [(2.6, BG), (1.5, color)] {
                c.rect(
                    if vertical {
                        [a - t, b + pos, 2. * t, d * 0.8]
                    } else {
                        [a + pos, b - t, d * 0.8, 2. * t]
                    },
                    ink,
                );
            }
        }
    }
}

fn selection(c: &mut Canvas<Button>, g: &Meadow, project: impl Fn(V) -> Option<glam::Vec2>) {
    let Some(id) = g
        .selected
        .filter(|&i| i < SIZE && g.city.estate_at(i).is_none())
    else {
        return;
    };
    let cells = g
        .city
        .service_at(id)
        .and_then(|root| g.city.world.services.sites[&root].kind.cells(root))
        .unwrap_or_else(|| g.city.property(id));
    let mut lo = point(id);
    let mut hi = lo;
    let base = if floor(id) == 0
        || (g.layer != floor(id) && g.city.surface_owner(id % PLANE) == Some(g.city.root(id)))
    {
        cells
            .iter()
            .flat_map(|&i| {
                [V::X + V::Z, V::X - V::Z, -V::X + V::Z, -V::X - V::Z]
                    .map(|d| g.relief.rise(point(i) + d))
            })
            .fold(0f32, f32::max)
    } else {
        height(floor(id))
    };
    lo.y += base;
    hi.y += base;
    for i in cells {
        lo = lo.min(point(i) + V::Y * base);
        hi = hi.max(point(i) + V::Y * base);
    }
    let pad = V::new(0.96, 0., 0.96);
    lo -= pad;
    hi += pad;
    let corners = [lo, V::new(lo.x, lo.y, hi.z), hi, V::new(hi.x, hi.y, lo.z)].map(&project);
    if (154.0..286.).contains(&g.cursor.0)
        && (491.0..521.).contains(&g.cursor.1)
        && g.zone_target().is_some()
    {
        for root in g.city.zone_group(id) {
            let delta = point(root) + V::Y * base;
            let Some(p) = project(delta) else { continue };
            if (308.0..1230.).contains(&p.x) && (60.0..606.).contains(&p.y) {
                c.rect([p.x - 5., p.y - 5., 10., 10.], BG);
                c.rect([p.x - 3., p.y - 3., 6., 6.], SELECTED);
            }
        }
    }
    // A screen-space perimeter stays visible even behind canopy and roof geometry.
    for i in 0..4 {
        let (Some(a), Some(b)) = (corners[i], corners[(i + 1) % 4]) else {
            continue;
        };
        let normal = (b - a).normalize_or_zero().perp();
        for (t, ink) in [(2.6, BG), (1.5, SELECTED)] {
            let n = normal * t;
            c.triangle([a - n, a + n, b + n].map(|p| p.to_array()), ink);
            c.triangle([a - n, b + n, b - n].map(|p| p.to_array()), ink);
        }
    }
    if let Some(p) = corners
        .into_iter()
        .flatten()
        .max_by(|a, b| a.y.total_cmp(&b.y))
    {
        let name =
            buildings::business(&g.city, g.city.root(id)).unwrap_or_else(|| "Selected".into());
        let width = super::super::ui::width(0, &name) + 14.;
        c.panel([p.x - width * 0.5, p.y + 3., width, 19.], BG);
        c.center(p.x, p.y + 4., 0, &name, SELECTED);
    }
}

/// Keep labels legible in crowded towns. Inspect still shows the exact parcel rule.
pub(super) fn overlay(c: &mut Canvas<Button>, g: &Meadow) {
    let estates = matches!(g.tray, 42 | 201..=205);
    if g.in_district || (!estates && g.selected.is_none() && (!g.zone.overlay || !g.zone_active()))
    {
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
    let project = |p: V| {
        let delta = p - eye;
        let depth = delta.dot(view);
        (depth > 0.08).then(|| {
            glam::Vec2::new(
                640. + delta.dot(right) * pixels / depth,
                360. - delta.dot(up) * pixels / depth,
            )
        })
    };
    selection(c, g, project);
    inspector::overlay(c, g, project);
    if !estates && (!g.zone.overlay || !g.zone_active()) {
        return;
    }
    let small = cam.radius > 42.;
    let mut tip = None;
    let mut taken = Vec::<(f32, f32)>::new();
    for (&id, lot) in &g.city.world.lots {
        if (floor(id) != g.layer && !(g.layer == 0 && g.city.surface_owner(id % PLANE) == Some(id)))
            || !matches!(lot.kind, Homes | Commerce | Farms | Industry)
            || g.city.root(id) != id
        {
            continue;
        }
        let rule = g.city.zone_rule(id);
        if estates && (lot.kind != Homes || !lot.built()) {
            continue;
        }
        let business = !estates && rule.mode == 0 && lot.kind != Homes && lot.kind == g.tool;
        if !estates && small && rule.mode == 0 && !business {
            continue;
        }
        let p = point(id);
        let offset = p + V::Y
            * (if g.layer == 0 {
                g.relief.rise(p)
            } else {
                height(g.layer)
            } + 0.55)
            - eye;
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
                .any(|(a, b)| (x - a).abs() < if small { 43. } else { 79. } && (y - b).abs() < 23.)
        {
            continue;
        }
        if taken.len() >= 128 {
            break;
        }
        if business {
            if let Some(label) = g.city.investment_badge(id) {
                taken.push((x, y));
                c.panel([x - 20., y - 10., 40., 20.], BG);
                c.fitted(
                    x - 18.,
                    y - 8.,
                    36.,
                    0,
                    &label,
                    if label.starts_with('-') || label == "Shut" {
                        [1., 0.54, 0.32]
                    } else {
                        GOLD
                    },
                );
            }
            continue;
        }
        taken.push((x, y));
        if estates {
            if x < 880. {
                if let Some(m) = &g.city.world.finance.housing {
                    let label = if g.tray >= 201 {
                        g.city.estate_badge(id, g.tray - 201)
                    } else if small {
                        format!("T{}", m.grade(id) + 1)
                    } else {
                        m.residence(id).to_string()
                    };
                    let w = if small { 40. } else { 78. };
                    c.panel([x - w * 0.5, y - 10., w, 20.], BG);
                    c.fitted(
                        x - w * 0.5 + 2.,
                        y - 8.,
                        w - 4.,
                        0,
                        &label,
                        if m.wear(id) >= 2 {
                            [1., 0.54, 0.32]
                        } else {
                            WHITE
                        },
                    );
                }
            }
            continue;
        }
        badge(c, rule, x, y, small);
        if (g.cursor.0 - x).abs() < if small { 21. } else { 38. } && (g.cursor.1 - y).abs() < 11. {
            tip = Some((x, y, rule, lot.kind == Homes));
        }
        if taken.len() >= 128 {
            break;
        }
    }
    if let Some((x, y, r, homes)) = tip {
        let x = x.clamp(464., 1088.);
        let all = everyone(&g.city, homes, r);
        if r.mode != 0
            && r.mask != all
            && (r.mask.count_ones() > 3 || g.city.group_name(r.mask).is_some())
        {
            c.panel([x - 142., y - 61., 284., 24.], BG);
            c.fitted(x - 136., y - 58., 272., 0, heritage_label(r.mask), GOLD);
        }
        c.panel([x - 142., y - 37., 284., 23.], BG);
        c.fitted(
            x - 136.,
            y - 35.,
            272.,
            0,
            &format!(
                "{}   {}",
                MODES[usize::from(r.mode)],
                group_label(&g.city, r, all)
            ),
            WHITE,
        );
    }
}

#[cfg(test)]
fn click(g: &mut Meadow, button: Button) {
    panel::draw(g);
    let [x, y, w, h] = g.buttons.iter().find(|(_, b)| *b == button).unwrap().0;
    g.cursor = (x + w * 0.5, y + h * 0.5);
    assert!(g.button() == Some(button));
    g.left_button(true);
    g.left_button(false);
}

#[test]
fn urban_flat_click() {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    city.edit(300, 304, Road);
    city.edit(300 + SIDE, 300 + 3 * SIDE, Homes);
    for _ in 0..50 {
        city.step();
    }
    let mut g = Meadow::from_city(city);
    g.act(Tool(Inspect));
    g.commit(300 + SIDE, 300 + SIDE);
    assert!(!g.zone_active());
    click(&mut g, Button::InspectSite(inspector::Action::Manage));
    click(&mut g, Zone(Suite(Homes)));
    assert_eq!(g.layer, 3);
    assert_eq!(g.selected, Some(300 + SIDE + 3 * PLANE));
}
#[test]
fn paint_and_edit_community() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    let p = tile(44, 46).unwrap();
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

#[test]
fn expanded_housing_controls_keep_saved_groups_and_styles_separate() -> Result<(), String> {
    let mut city = City::new(46, [36, 12, 16, 30, 24]);
    city.welcome_all_peoples();
    let mut g = Meadow::from_city(city);
    let p = tile(44, 46).unwrap();
    click(&mut g, Button::Tray(2));
    click(&mut g, Tool(Homes));
    for i in 0..8 {
        click(&mut g, Zone(Only(1 << i)));
        assert_eq!(g.zone.brush.mask, 1 << i);
        click(&mut g, Zone(Mode(0)));
        assert_eq!(g.zone.brush, ZoneRule::default());
        click(&mut g, Zone(Race(1 << i)));
        assert_eq!(g.zone.brush.mask, u8::MAX ^ (1 << i));
    }
    click(&mut g, Zone(Only(128)));
    click(&mut g, Zone(Race(128)));
    assert_eq!(g.zone.brush.mask, 128);
    click(&mut g, Zone(Race(32)));
    click(&mut g, Zone(Facade));
    assert_eq!(g.zone.brush.facade, 1);
    click(&mut g, Zone(Name));
    assert!(g.zone_name_key(KeyCode::KeyG, Some("Grove")));
    assert!(g.zone_name_key(KeyCode::Enter, None));
    g.commit(p, p);
    let save = g.city.encode()?;
    g.city.restore(&save)?;
    let rule = g.city.zone_rule(p);
    assert_eq!(rule.mask, 160);
    assert_eq!(rule.facade, 1);
    assert_eq!(group_label(&g.city, rule, 255), "Grove");
    g.act(Tool(Inspect));
    g.commit(p, p);
    click(&mut g, Zone(Race(32)));
    click(&mut g, Zone(Apply));
    assert_eq!(g.city.zone_rule(p).mask, 128);
    click(&mut g, Zone(NextGroup));
    assert_eq!(g.current_rule().mask, 160);
    click(&mut g, Zone(NextGroup));
    assert_eq!(g.current_rule().mode, 0);
    for mask in 1..=u8::MAX {
        let mut c = Canvas::<Button>::new(1., 1.);
        let r = ZoneRule { mask, ..rule };
        assert!(!group_label(&g.city, r, 255).is_empty());
        badge(&mut c, r, 200., 200., false);
        badge(&mut c, r, 200., 200., true);
    }
    Ok(())
}

#[test]
fn residents_define_household_heritage() -> Result<(), String> {
    let mut city = City::living_street([36, 12, 16, 30, 24])?;
    let residents = &mut city.world.economy.residents;
    let home = residents.values().next().unwrap().home;
    for resident in residents.values_mut().filter(|r| r.home == home) {
        resident.ancestry = 8 | 128;
    }
    assert_eq!(household(&city, home), "Gnome/Goblin");
    Ok(())
}
