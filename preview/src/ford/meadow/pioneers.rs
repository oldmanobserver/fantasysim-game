//! A town-owned guide. No build commands or simulation rewards.
use super::*;
mod camp;
mod realm;
mod street;

struct Lesson {
    title: &'static str,
    text: String,
    hint: String,
    evidence: String,
    done: bool,
    visit: Option<usize>,
}

fn lesson(g: &Meadow, p: PioneerRecord) -> Lesson {
    let n = p.chapter.clamp(1, 40);
    match n {
        1..=10 => camp::lesson(g, n, p.founder),
        11..=30 => street::lesson(g, n, p.founder),
        _ => realm::lesson(g, n, p.founder),
    }
}
fn advance(p: &mut PioneerRecord, done: bool) {
    let n = p.chapter.clamp(1, 40);
    let bit = 1u64 << (n - 1);
    if done {
        p.completed |= bit;
        p.skipped &= !bit;
    } else if p.completed & bit == 0 {
        p.skipped |= bit;
    }
    if n < 40 {
        p.chapter = n + 1;
    } else {
        p.folded = true;
    }
}
#[test]
fn skipped_is_not_completed() {
    let mut p = PioneerRecord {
        chapter: 1,
        ..Default::default()
    };
    advance(&mut p, false);
    assert_eq!((p.chapter, p.skipped, p.completed), (2, 1, 0));
    p.chapter = 1;
    advance(&mut p, true);
    assert_eq!((p.skipped, p.completed), (0, 1));
}
