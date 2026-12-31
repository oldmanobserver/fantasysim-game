//! Presentation for the guided settlement. Inputs stay with the normal HUD.
use super::*;
use crate::ford::ui::width;

/// Only recolor triangles contained in inactive hit boxes. This keeps icons
/// and prices readable and leaves the map, report text and panel frames alone.
pub(super) fn mute(g: &Meadow, c: &mut Canvas<Button>, inactive: &[[f32; 4]]) {
    let unit = 2. * g.scale();
    let sx = unit / g.size.0 as f32;
    let sy = unit / g.size.1 as f32;
    // Group the controls by vertical band to keep the work linear on busy screens.
    let mut rows: [Vec<[f32; 4]>; 24] = Default::default();
    let row = |y: f32| ((y / 30.) as usize).min(23);
    for &[x, y, w, h] in inactive {
        let bounds = [
            (x - 640.1) * sx,
            (360.1 - y) * sy,
            (x + w - 639.9) * sx,
            (359.9 - y - h) * sy,
        ];
        for band in &mut rows[row(y)..=row(y + h)] {
            band.push(bounds);
        }
    }
    for tri in c.mesh.as_chunks_mut::<3>().0 {
        let band = &rows[row(360. - tri[0][1] / sy)];
        if band.iter().any(|&[left, top, right, bottom]| {
            tri.iter()
                .all(|v| v[0] >= left && v[0] <= right && v[1] >= bottom && v[1] <= top)
        }) {
            // Canvas stores linear RGB with red encoded as -4 - red.
            let [_, _, _, r, g, b] = tri[0];
            let gray = ((-4. - r) * 0.21 + g * 0.72 + b * 0.07) * 0.30;
            for v in tri {
                v[3] = -4. - gray - 0.003;
                v[4] = gray + 0.008;
                v[5] = gray + 0.014;
            }
        }
    }
}

/// Adjacent names represent one choice. Avoid stacking rings across text.
pub(super) fn resident_choices(rings: &mut Vec<[f32; 4]>) {
    let Some([x, y, w, h]) = rings.first().copied() else {
        return;
    };
    let mut bottom = y + h;
    let mut n = 1;
    for &[left, top, width, height] in &rings[1..] {
        if x != left || w != width || (top - bottom).abs() > 2. {
            break;
        }
        bottom = top + height;
        n += 1;
    }
    rings[0][3] = bottom - y;
    rings.drain(1..n);
}

pub(super) fn header(c: &mut Canvas<Button>, x: f32, y: f32, i: usize, count: usize) {
    let stage = settlement::stage(i);
    let counter = format!("Step {}/{count}", i + 1);
    c.text(x + 12., y, 0, stage, GOLD);
    c.text(x + 254. - width(0, &counter), y, 0, &counter, SOFT);
}

pub(super) fn summary(g: &Meadow, c: &mut Canvas<Button>) {
    let mask = g.completed_mask();
    let next = g.next_chapter();
    ribbon::frame(c, [175., 65., 930., 555.]);
    c.center(640., 82., 2, "Your journey", GOLD);
    let t = &g.city.total;
    c.center(
        640.,
        115.,
        0,
        &format!(
            "{} of 16 complete    /    {} residents    /    {} homes    /    {} meals delivered",
            mask.count_ones(),
            t.people,
            t.households,
            g.city.world.economy.received
        ),
        WHITE,
    );
    c.rect([205., 145., 870., 4.], SOFT);
    c.rect(
        [205., 145., 870. * mask.count_ones() as f32 / 16., 4.],
        GOLD,
    );
    for n in 0..16u8 {
        let x = 201. + 444. * f32::from(n / 8);
        let y = 163. + 42. * f32::from(n % 8);
        let title = if n == 7 {
            "Opening Night  /  Skyball"
        } else if n == 10 {
            "The People's Voice  /  Politics"
        } else if n == 0 {
            "First Settlement"
        } else {
            journey::LESSONS[n as usize - 1].last().unwrap().1
        };
        let done = mask & (1 << n) != 0;
        let available = g.available(n);
        let tag = if done {
            "Done"
        } else if next == Some(n) {
            "Next"
        } else if available {
            "Start"
        } else {
            "Later"
        };
        let b = match n {
            10 => Tray(35),
            7 => VenuePage(0),
            _ => Journey(n),
        };
        if available {
            c.button([x, y, 430., 38.], "", b, next == Some(n));
        }
        let color = if next == Some(n) {
            BG
        } else if available {
            WHITE
        } else {
            SOFT
        };
        c.text(
            x + 10.,
            y + 12.,
            0,
            &format!("{:02}   {}", n + 1, title),
            color,
        );
        c.text(x + 366., y + 12., 0, tag, color);
    }
    c.center(
        640.,
        510.,
        0,
        if next.is_none() {
            "Every chapter complete. Keep building or revisit a lesson."
        } else {
            "Choose a chapter. Later chapters unlock as the town grows."
        },
        SOFT,
    );
    if next.is_some() {
        let label = if g.training.resume == 0 {
            "Next"
        } else {
            "Resume"
        };
        c.button(
            [202., 544., 493., 50.],
            &format!("{label}   /   {}", g.next_title()),
            NextGuide,
            true,
        );
    }
    c.button([708., 544., 365., 50.], "Free play", Graduate, false);
}
pub(super) fn finish(g: &Meadow, c: &mut Canvas<Button>) {
    let (_, title, detail) = g.steps().last().unwrap();
    ribbon::frame(c, [336., 412., 594., 205.]);
    c.center(640., 430., 2, &format!("{title} complete"), GOLD);
    c.center(640., 467., 0, detail, WHITE);
    let mut summary = g.results();
    if summary.is_empty() {
        summary = format!(
            "{} residents    /    {} homes",
            g.city.total.people, g.city.total.households
        );
    }
    if width(0, &summary) > 566. {
        summary = format!(
            "{} residents    /    {} crowns",
            g.city.total.people, g.city.world.finance.cash
        );
    }
    c.center(640., 502., 0, &summary, GOLD);
    c.button([346., 548., 115., 46.], "Chapters", ExploreBack, false);
    if !g.next_title().is_empty() {
        c.button(
            [466., 548., 326., 46.],
            &format!("Next  /  {}", g.next_title()),
            NextGuide,
            true,
        );
    } else {
        c.center(620., 564., 0, "Journey complete", WHITE);
    }
    c.button([797., 548., 123., 46.], "Free play", FreeGuide, false);
}

#[test]
fn settlement_copy_fits_its_card() {
    let steps = settlement::OPENING;
    for (i, (_, title, caption)) in steps.iter().enumerate() {
        let step = format!("Step {}/{}", i + 1, steps.len());
        assert!(
            width(0, settlement::stage(i)) + width(0, &step) <= 234.,
            "chapter title at {step}"
        );
        assert!(width(2, title) <= 602., "title at {step}");
        assert!(width(0, caption) <= 602., "caption at {step}");
    }
}

#[test]
fn inactive_buttons_leave_neighbors_and_panel_intact() {
    let mut g = Meadow::from_city(City::new(46, [36, 12, 16, 30, 24]));
    g.size = (1280, 720);
    let scale = 2. * g.scale();
    let mut c = Canvas::<Button>::new(scale / 1280., scale / 720.);
    let button = [512., 301., 128., 36.];
    c.panel([500., 280., 350., 90.], BG);
    c.rect([640., 301., 128., 36.], WHITE);
    c.rect(button, GOLD);
    let original = c.mesh.clone();
    mute(&g, &mut c, &[button]);
    assert_eq!(c.mesh[..12], original[..12]);
    assert!(c.mesh[12..].iter().all(|v| v[4] < GOLD[1]));
}
