use super::super::super::ui::{width, Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use settings::Edit::*;
type Board = Canvas<Action>;
const QUALITY: [&str; 4] = ["Low", "Medium", "High", "Ultra"];
const NAMES: [&str; 10] = [
    "Master",
    "Music",
    "Environment",
    "Effects",
    "Interface",
    "Settlement",
    "Wildlife",
    "Weather",
    "Notifications",
    "Narration",
];
const PREVIEW: [&str; 9] = [
    "Off",
    "Village",
    "Forest",
    "Dwarven halls",
    "Treetops",
    "Marketplace",
    "Rain",
    "Narrator",
    "Alert",
];
pub(super) const TRACK: f32 = 310.;
pub(super) const LENGTH: f32 = 216.;
fn yes(on: bool) -> &'static str {
    if on {
        "On"
    } else {
        "Off"
    }
}
fn short(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        let ch = if ch.is_ascii_graphic() || ch == ' ' {
            ch
        } else {
            '?'
        };
        out.push(ch);
        if width(0, &out) > 197. {
            out.push_str("...");
            break;
        }
    }
    out
}
fn choice(c: &mut Board, x: f32, y: f32, name: &str, value: &str, op: settings::Edit) {
    c.text(x, y + 8., 1, name, WHITE);
    c.button([x + 192., y, 31., 34.], "<", Adjust(op, -1), false);
    c.button(
        [x + 227., y, 224., 34.],
        &short(value),
        Adjust(op, 1),
        false,
    );
    c.button([x + 455., y, 31., 34.], ">", Adjust(op, 1), false);
}
impl Meadow {
    pub(super) fn preferences(&self, c: &mut Board, tab: usize) {
        let m = &self.menu;
        let p = &m.prefs;
        let d = &p.data;
        let s = &m.session;
        c.rect([93., 31., 1094., 658.], GOLD);
        c.panel([95., 33., 1090., 654.], [0.012, 0.048, 0.053]);
        if s.deadline.is_some() {
            c.center(640., 252., 3, "Keep display changes?", WHITE);
            c.center(
                640.,
                327.,
                2,
                &format!("Reverting in {} seconds", self.seconds_left()),
                GOLD,
            );
            c.button(
                [394., 400., 230., 47.],
                "Revert   Esc",
                Adjust(Revert, 1),
                false,
            );
            c.button([654., 400., 230., 47.], "Keep", Adjust(Keep, 1), true);
            return;
        }
        c.text(126., 51., 3, "Settings", WHITE);
        c.text(
            815.,
            63.,
            0,
            "Arrows to browse    /    Enter to select",
            SOFT,
        );
        for (col, (i, name)) in [
            (0, "Display"),
            (4, "Graphics"),
            (1, "Audio"),
            (2, "Gameplay"),
            (3, "Controls"),
            (5, "Accessibility"),
        ]
        .iter()
        .enumerate()
        {
            c.button(
                [125. + col as f32 * 173., 106., 166., 39.],
                name,
                Go(Tab(*i)),
                tab == *i,
            )
        }
        let mut left = 173.;
        let mut right = 173.;
        let mut row = |c: &mut Board, r: bool, name: &str, value: &str, op| {
            let y = if r { &mut right } else { &mut left };
            choice(c, if r { 663. } else { 125. }, *y, name, value, op);
            *y += 50.;
        };
        match tab {
            0 => {
                row(
                    c,
                    false,
                    "Display mode",
                    ["Windowed", "Borderless", "Fullscreen"][d.mode],
                    Mode,
                );
                row(
                    c,
                    false,
                    "Monitor",
                    s.monitors
                        .get(d.monitor)
                        .map_or("Automatic", String::as_str),
                    Monitor,
                );
                if d.mode != 2 {
                    row(
                        c,
                        false,
                        "Window size",
                        [
                            "Remember last",
                            "960 x 540",
                            "1280 x 720",
                            "1600 x 900",
                            "1920 x 1080",
                            "2560 x 1440",
                            "3840 x 2160",
                        ][d.size],
                        Size,
                    )
                }
                row(c, false, "VSync", yes(d.vsync), Vsync);
                row(
                    c,
                    false,
                    "Frame limit",
                    [
                        "Unlimited",
                        "30",
                        "60",
                        "75",
                        "90",
                        "120",
                        "144",
                        "165",
                        "240",
                    ][d.fps],
                    Cap,
                );
                row(
                    c,
                    false,
                    "Background FPS",
                    ["5", "15", "30", "Same as game"][d.idle],
                    Idle,
                );
                row(
                    c,
                    false,
                    "Performance",
                    ["Off", "FPS", "Detailed"][d.overlay],
                    Overlay,
                );
                row(
                    c,
                    true,
                    "3D resolution",
                    &format!("{}%", settings::SCALE[d.scale]),
                    Scale,
                );
                c.text(
                    663.,
                    241.,
                    1,
                    "Windowed remembers your last position and size",
                    GOLD,
                );
                c.text(
                    663.,
                    272.,
                    0,
                    "Select Remember last and close normally to save placement.",
                    WHITE,
                );
                c.text(
                    663.,
                    303.,
                    0,
                    "Fullscreen uses the desktop resolution of the chosen display.",
                    WHITE,
                );
                c.text(
                    663.,
                    334.,
                    0,
                    "The interface stays sharp when you lower 3D resolution.",
                    WHITE,
                );
                c.text(
                    663.,
                    365.,
                    0,
                    "Apply starts a 15 second check for display changes.",
                    SOFT,
                );
                c.button(
                    [663., 432., 364., 42.],
                    "Reset window position",
                    Adjust(Reset, 1),
                    false,
                );
            }
            4 => {
                row(
                    c,
                    false,
                    "Quality",
                    if d.quality.iter().all(|v| *v == d.quality[0]) {
                        QUALITY[d.quality[0] as usize]
                    } else {
                        "Custom"
                    },
                    Quality,
                );
                for (i, name) in [
                    "Shadows",
                    "Shadow distance",
                    "Foliage",
                    "Grass and flowers",
                    "Building detail",
                    "Citizen distance",
                    "Water",
                    "Weather",
                    "Particles",
                    "Lighting",
                    "Anti-aliasing",
                    "Ambient occlusion",
                ]
                .iter()
                .enumerate()
                {
                    row(c, i >= 6, name, QUALITY[d.quality[i] as usize], Detail(i))
                }
                c.button(
                    [663., 473., 486., 34.],
                    &format!("Use recommended   /   {}", QUALITY[s.recommended as usize]),
                    Adjust(Recommend, 1),
                    false,
                );
                c.text(
                    126.,
                    533.,
                    0,
                    &format!(
                        "Adapter    {}     /     Recommendation uses GPU type",
                        short(&s.adapter)
                    ),
                    SOFT,
                );
            }
            1 => {
                for (i, name) in NAMES.iter().enumerate() {
                    let y = 170. + 38. * i as f32;
                    let v = d.levels[i];
                    let muted = d.mute[i]
                        || match i {
                            0 => self.access.bells.level == 0,
                            1 => self.access.bells.music_off,
                            2 => self.access.bells.ambience_off,
                            9 => self.access.bells.voice_off,
                            _ => false,
                        };
                    c.text(124., y + 7., 1, name, WHITE);
                    c.text(249., y + 8., 0, &format!("{v}%"), SOFT);
                    c.buttons
                        .push(([TRACK, y, LENGTH, 30.], Adjust(Volume(i), 5)));
                    c.rect([TRACK, y + 12., LENGTH, 6.], BG);
                    let fill = LENGTH * v as f32 / 100.;
                    c.rect([TRACK, y + 12., fill, 6.], if muted { SOFT } else { GOLD });
                    c.rect([TRACK + fill - 4., y + 4., 8., 22.], WHITE);
                    c.button(
                        [540., y, 77., 30.],
                        if muted { "Muted" } else { "Mute" },
                        Adjust(Mute(i), 1),
                        muted,
                    );
                }
                row(
                    c,
                    true,
                    "Output",
                    s.devices
                        .get(d.output)
                        .map_or("System default", String::as_str),
                    Output,
                );
                row(c, true, "Preview", PREVIEW[s.sample], Sample);
                row(
                    c,
                    true,
                    "During narration",
                    if d.duck {
                        "Lower background"
                    } else {
                        "Keep levels"
                    },
                    Duck,
                );
                row(
                    c,
                    true,
                    "Dynamic range",
                    ["Normal", "Headphones", "Night"][d.range],
                    Range,
                );
                row(
                    c,
                    true,
                    "When unfocused",
                    ["Mute", "Reduce volume", "Keep playing"][d.background],
                    Background,
                );
                row(
                    c,
                    true,
                    "Narration speed",
                    ["1x", "0.8x", "1.2x"][d.pace],
                    Pace,
                );
                c.text(
                    664.,
                    492.,
                    0,
                    &format!("F11 game sound    {}", self.access.bells.label()),
                    GOLD,
                );
                c.text(
                    664.,
                    523.,
                    0,
                    "Drag a slider or use left and right to adjust volume.",
                    SOFT,
                );
            }
            2 => {
                c.text(125., 175., 2, "Town management", GOLD);
                row(
                    c,
                    true,
                    "Autosave",
                    ["Off", "5 minutes", "10 minutes", "15 minutes"][d.autosave],
                    Auto,
                );
                row(
                    c,
                    true,
                    "Advisor",
                    ["Contextual", "Experienced", "Off"][s.advisor as usize],
                    Advisor,
                );
                c.text(125., 234., 1, "Starting speed", WHITE);
                c.button(
                    [318., 227., 290., 38.],
                    &format!("{}x", p.speed),
                    Change(6),
                    false,
                );
                c.text(
                    125.,
                    320.,
                    1,
                    "Autosaves use a separate entry in Load Game.",
                    WHITE,
                );
                c.text(
                    125.,
                    365.,
                    1,
                    "For practice, open Tutorial chapters from the main menu or the F1 guide.",
                    SOFT,
                );
            }
            3 => {
                for (i, (_, name)) in options::KEYS.iter().enumerate() {
                    c.button(
                        [
                            125. + 538. * (i % 2) as f32,
                            174. + 55. * (i / 2) as f32,
                            486.,
                            41.,
                        ],
                        &format!("{}    /    {}", name, options::label(p.keys[i])),
                        Bind(i),
                        m.binding == Some(i),
                    );
                }
                choice(
                    c,
                    125.,
                    410.,
                    "Orbit speed",
                    ["Slow", "Normal", "Fast"][d.mouse],
                    Mouse,
                );
                choice(
                    c,
                    663.,
                    410.,
                    "Wheel zoom",
                    ["Slow", "Normal", "Fast"][d.wheel],
                    Wheel,
                );
                c.text(
                    125.,
                    487.,
                    1,
                    if m.binding.is_some() {
                        "Press a key to assign it. Esc cancels."
                    } else {
                        "Choose a control to reassign it. Shared keys swap places."
                    },
                    SOFT,
                );
            }
            _ => {
                row(
                    c,
                    false,
                    "Interface scale",
                    ["Auto", "75%", "85%", "100%", "115%", "125%", "150%"][d.ui],
                    Ui,
                );
                row(c, false, "High contrast", yes(d.contrast), Contrast);
                row(c, false, "Voice captions", yes(d.subtitles), Subtitles);
                for (i, (name, on, id)) in [
                    ("Grayscale", self.access.gray, 1),
                    ("Magnifier", self.access.large, 5),
                    ("Pulsing hints", !self.access.still, 4),
                ]
                .iter()
                .enumerate()
                {
                    c.button(
                        [663., 173. + i as f32 * 50., 486., 34.],
                        &format!("{name}     {}", yes(*on)),
                        Change(*id),
                        false,
                    )
                }
                c.text(
                    125.,
                    374.,
                    1,
                    "Auto fits the interface to the window. Manual scales use a 1080p reference.",
                    SOFT,
                );
                c.text(
                    125.,
                    412.,
                    1,
                    "Scale is limited to keep controls visible. Task titles always stay visible.",
                    SOFT,
                );
            }
        }
        let help = match m.focus.and_then(|i| c.buttons.get(i)).map(|v| v.1) {
            Some(Adjust(op, _)) => match op {
                Cap => "A lower limit can reduce GPU use and power draw.",
                Idle => "Limits rendering when another window has focus.",
                Vsync => "Sync to the display refresh rate to reduce tearing.",
                Scale => {
                    "Lower the resolution of the world while keeping text at native resolution."
                }
                Detail(i) => [
                    "Control shadow sharpness.",
                    "Limit distant shadows.",
                    "Reduce distant trees.",
                    "Adjust grass detail.",
                    "Simplify distant structures.",
                    "Limit distant walkers.",
                    "Adjust water effects.",
                    "Control rain and snow effects.",
                    "Adjust small moving effects.",
                    "Change surface lighting.",
                    "Smooth jagged edges.",
                    "Deepen contact shadows.",
                ][i],
                Recommend => {
                    "Apply a starting quality and render scale based on your graphics adapter."
                }
                Sample => "Select a scene to audition the mix. Off ends the preview.",
                Duck => "Lower music and ambience automatically while the narrator speaks.",
                Volume(_) => "Drag to hear changes. Muting a channel preserves its level.",
                _ => "Use the arrows to change the value. Apply to save changes.",
            },
            _ => "Apply saves all tabs. Cancel restores your previous settings.",
        };
        c.text(
            125.,
            568.,
            1,
            if m.note.is_empty() { help } else { &m.note },
            GOLD,
        );
        c.rect([125., 601., 1024., 1.], GOLD);
        for (i, (title, op)) in [
            ("Restore tab defaults", Adjust(ResetTab, 1)),
            ("Back", Back),
            ("Cancel", Adjust(Cancel, 1)),
            ("Apply", Adjust(Apply, 1)),
        ]
        .iter()
        .enumerate()
        {
            c.button(
                [125. + 259. * i as f32, 620., 247., 43.],
                title,
                *op,
                i == 3,
            );
        }
    }
}
