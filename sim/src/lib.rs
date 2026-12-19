#![forbid(unsafe_code)]
pub mod founding;
pub mod heights;
pub mod households;
pub mod meadow;
pub mod site;
use std::collections::BTreeSet;
#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
pub enum Event {
    Load,
    Receive,
}
#[derive(Debug, PartialEq, Eq)]
pub struct World {
    pub tick: u64,
    pub depot: u32,
    pub wagon: u32,
    pub market: u32,
    loaded: BTreeSet<u64>,
    delivered: BTreeSet<u64>,
}
impl World {
    pub fn start() -> Self {
        Self {
            tick: 0,
            depot: 12,
            wagon: 0,
            market: 0,
            loaded: BTreeSet::new(),
            delivered: BTreeSet::new(),
        }
    }
    pub fn apply(&mut self, event: Event, id: u64) -> Result<(), String> {
        match event {
            Event::Load if self.loaded.contains(&id) => return Ok(()),
            Event::Load if self.depot >= 12 => {
                self.depot -= 12;
                self.wagon += 12;
                self.loaded.insert(id);
            }
            Event::Receive if self.delivered.contains(&id) => return Ok(()),
            Event::Receive if self.loaded.contains(&id) && self.wagon >= 12 => {
                self.wagon -= 12;
                self.market += 12;
                self.delivered.insert(id);
            }
            _ => return Err(format!("invalid custody for {event:?} {id}")),
        }
        Ok(())
    }
    pub fn advance(&mut self, ticks: u32, reverse: bool) -> Result<(), String> {
        for _ in 0..ticks {
            self.tick += 1;
            let mut commands = vec![
                (2, Event::Load, 46),
                (6, Event::Receive, 46),
                (6, Event::Load, 46),
                (7, Event::Receive, 46),
            ];
            if reverse {
                commands.reverse()
            }
            commands.retain(|c| c.0 == self.tick);
            commands.sort_unstable();
            for (_, e, id) in commands {
                self.apply(e, id)?;
            }
            if self.depot + self.wagon + self.market != 12 {
                return Err("inventory drift".into());
            }
        }
        Ok(())
    }
    pub fn count(&self) -> usize {
        self.delivered.len()
    }
}
pub fn replay() -> Result<World, String> {
    let mut base = World::start();
    base.advance(8, false)?;
    for (steps, rev) in [
        (&[1; 8][..], false),
        (&[3, 0, 0, 5], false),
        (&[4, 4], true),
        (&[8], true),
    ] {
        let mut w = World::start();
        for &n in steps {
            w.advance(n, rev)?
        }
        w.apply(Event::Receive, 46)?;
        if w != base || w.count() != 1 || w.market != 12 || w.tick != 8 {
            return Err(format!("replay mismatch {w:?}"));
        }
    }
    Ok(base)
}
#[test]
fn equivalence() {
    replay().unwrap();
}
#[test]
fn failed_commands_are_atomic() {
    let mut w = World::start();
    assert!(w.apply(Event::Receive, 46).is_err());
    assert_eq!(w, World::start());
    w.advance(3, false).unwrap();
    assert_eq!(w.wagon, 12);
    assert!(w.apply(Event::Load, 99).is_err());
    w.advance(0, true).unwrap();
    assert_eq!(w.tick, 3);
    assert_eq!(w.wagon, 12);
}

#[test]
fn founding_constraints() {
    let (residents, households, food, funds, hold) = (24, 8, 720, 1000, 600);
    assert_eq!(residents / households, 3);
    assert_eq!(food / residents, 30);
    assert_eq!(funds - hold, 400);
}
