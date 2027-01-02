//! A verified slot owns both its town and its lesson progress.
use super::*;

impl Meadow {
    pub(in crate::ford::meadow) fn can_save_town(&self) -> bool {
        !self.guided() || self.settlement() || self.training.journey != 0
    }

    fn journey_record(&self) -> Option<JourneyRecord> {
        let completed = self.completed_mask();
        let resume = if self.journey_end() {
            0
        } else if self.training.journey != 0 {
            self.training.journey
        } else {
            self.training.resume
        };
        let opening = if self.settlement() && !self.visit_end() {
            Some(OpeningRecord {
                step: self.lesson? as u8,
                camera_exercise: self.view_step().map(|view| view as u8),
                start_tick: self.training.start_tick,
            })
        } else {
            None
        };
        if completed == 0 && resume == 0 && opening.is_none() && !self.training.can_review {
            return None;
        }
        Some(JourneyRecord {
            completed,
            resume,
            opening,
        })
    }

    pub(in crate::ford::meadow) fn save_town(
        &mut self,
        path: &std::path::Path,
    ) -> Result<(), String> {
        // Leave the running simulation and its undo history untouched even on a failed write.
        let saved = self.city.world.journey;
        self.city.world.journey = self.journey_record();
        let result = self.city.save_verified(path);
        log_event(format_args!(
            "save tick={} success={}",
            self.city.world.ticks,
            result.is_ok()
        ));
        self.city.world.journey = saved;
        result
    }

    pub(in crate::ford::meadow) fn restore_journey(&mut self) {
        let Some(record) = self.city.world.journey.take() else {
            return;
        };
        self.training.completed = record.completed;
        if let Some(step) = record.opening.filter(|o| o.step < 29) {
            self.restore_opening(step);
            return;
        }
        self.training.resume = if record.resume < 16 { record.resume } else { 0 };
        self.training.can_review = true;
        self.message.push_str("    /    F1 Guide > Town tutorials");
    }

    // Reopen at the nearest tool selection. Never repeat a purchase, a stroke,
    // or a clock advance to reconstruct a missing inspector or tool selection.
    fn restore_opening(&mut self, record: OpeningRecord) {
        self.start_tutorial();
        if self.founding_lesson() {
            self.lesson = Some(match record.step {
                0 => 0,
                1 | 2 => 1,
                3..=5 => 3,
                6 => 6,
                _ => 7,
            });
            if self.lesson == Some(0) {
                self.begin_arrival(tile(48, 43).unwrap())
            } else if self.lesson != Some(1) {
                self.act(Tool(Inspect));
            }
            self.training.start_tick = record.start_tick.min(self.city.world.ticks);
            self.timing.paused_for_first = self
                .city
                .world
                .camp
                .as_ref()
                .is_some_and(|c| !c.home.moved.is_empty());
            self.paused = true;
            self.clock = 0.;
            self.speed = if self.lesson == Some(6) { 12 } else { 1 };
            self.refresh();
            return;
        }
        let i = match record.step {
            0..=1 => 0,
            2..=5 => 2,
            6 => 6,
            7..=9 => 7,
            10..=11 => 10,
            12..=13 => 12,
            14..=16 => 14,
            17..=18 => 17,
            19 => 19,
            20..=22 => 20,
            23..=24 => 23,
            25..=26 => 25,
            27 => 27,
            _ => 28,
        };
        self.lesson = Some(i);
        match i {
            0 => {}
            10..=17 => {
                self.act(Tray(2));
                if i == 17 {
                    self.act(Tool(Homes));
                }
            }
            23 => self.act(Tray(3)),
            _ => self.act(Tool(Inspect)),
        }
        self.enter_opening(i);
        if i == 25 {
            use ViewStep::*;
            self.training.start_tick = record.start_tick.min(self.city.world.ticks);
            // Reopen the active exercise with a neutral camera. Close-up uses
            // a transient camera target, so rediscover the cottage on reload.
            self.training.view = record.camera_exercise.map(|index| {
                [Move, Closer, Wider, Rotate, Return, Focus, Growing]
                    .into_iter()
                    .find(|&view| view as u8 == index)
                    .unwrap_or(Focus)
            });
            if self.training.view.is_none() {
                self.act(Tray(3));
            }
        }
        self.paused = true;
        self.speed = match i {
            19 => 12,
            25 if self.view_step() == Some(ViewStep::Growing) => 8,
            27 => 36,
            _ => 1,
        };
        self.refresh();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town() -> Meadow {
        Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]))
    }

    #[test]
    fn bookmark_round_trip_and_backup() {
        let dir = std::env::temp_dir().join(format!(
            "journey-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut game = town();
        assert!(game.journey_record().is_none());
        game.walk_opening(29);
        let original = game.city.encode().unwrap();
        game.save_town(&dir).unwrap();
        assert_eq!(game.city.encode().unwrap(), original);
        game.lesson = Some(0);
        game.training.opening = false;
        game.training.journey = 2;
        game.training.completed = 3;
        game.save_town(&dir).unwrap();
        let mut loaded = town();
        loaded.city.load_verified(&dir).unwrap();
        loaded.restore_journey();
        assert_eq!(loaded.training.completed, 3);
        assert_eq!(loaded.training.resume, 2);
        assert!(loaded.training.can_review && loaded.paused);
        assert_eq!(loaded.city.encode().unwrap(), original);
        assert_eq!(loaded.journey_record(), game.journey_record());
        std::fs::write(dir.join("meadow.sav"), b"damaged").unwrap();
        let mut backup = town();
        backup.city.load_verified(&dir).unwrap();
        backup.restore_journey();
        assert_eq!(backup.training.completed, 1);
        assert_eq!(backup.training.resume, 0);
        assert_eq!(backup.city.encode().unwrap(), original);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn growth_and_camera_resume_without_replaying_completed_exercises() {
        fn reload(game: &mut Meadow) -> Meadow {
            game.city.world.journey = game.journey_record();
            let mut resumed = town();
            resumed.city.restore(&game.city.encode().unwrap()).unwrap();
            resumed.restore_journey();
            resumed
        }

        let mut game = town();
        game.walk_opening(25);
        let started = game.city.world.ticks;
        game.tick(1.);
        let mut growing = reload(&mut game);
        assert_eq!(growing.view_step(), Some(ViewStep::Growing));
        growing.lesson_action(Play);
        for _ in 0..6 {
            growing.tick(1.);
        }
        assert_eq!(growing.city.world.ticks, started + 36);
        assert_eq!(growing.view_step(), Some(ViewStep::Move));
        growing.view_key(KeyCode::KeyD);
        growing.view_key(KeyCode::Enter);
        let mut zoom = reload(&mut growing);
        assert_eq!(zoom.view_step(), Some(ViewStep::Closer));
        zoom.view_key(KeyCode::Equal);
        zoom.view_key(KeyCode::Enter);
        assert_eq!(zoom.view_step(), Some(ViewStep::Wider));
    }

    #[test]
    fn opening_bookmarks_reconstruct_tools_without_rebuilding_town() {
        let mut game = town();
        game.start_tutorial();
        for step in 0..29 {
            assert_eq!(game.lesson, Some(step));
            let before = game.city.encode().unwrap();
            let mut loaded = town();
            loaded.city.restore(&before).unwrap();
            loaded.city.world.journey = game.journey_record();
            loaded.restore_journey();
            assert!(loaded.paused);
            assert_eq!(before, loaded.city.encode().unwrap());
            while let Some(i) = loaded.lesson.filter(|&i| i <= step) {
                if i == 25 && loaded.view_step().is_some() {
                    if loaded.view_step() == Some(ViewStep::Growing) {
                        loaded.lesson_action(Play);
                    }
                    loaded.practice_view();
                }
                if matches!(loaded.steps()[i].0, Wait) {
                    if loaded.paused {
                        loaded.lesson_action(Play);
                    }
                    for _ in 0..100 {
                        if loaded.paused {
                            break;
                        }
                        loaded.tick(1.);
                    }
                    assert_ne!(loaded.lesson, Some(i));
                } else {
                    loaded.exercise_step();
                }
            }
            game = loaded;
        }
        assert!(game.visit_end());
    }
}

#[test]
fn phase427_restore_paced_wait_uses_original_pause_clip() -> Result<(), String> {
    let mut g = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    g.city.begin_frontier(0)?;
    g.start_tutorial();
    g.lesson = Some(6);
    g.city.world.journey = g.journey_record();
    let data = g.city.encode()?;
    let mut r = Meadow::from_city(City::new_game(46, [36, 12, 16, 30, 24]));
    r.city.restore(&data)?;
    r.restore_journey();
    assert!(r.paused && r.founding_lesson());
    assert_eq!(r.narration_line(), Some(MAIN_VOICE + 30));
    r.access.bells.level = 1;
    r.access.bells.voice_off = true;
    r.coach_action(Coach::Replay);
    assert!(!r.access.bells.voice_off);
    r.lesson_action(Play);
    assert_eq!(r.narration_line(), Some(MAIN_VOICE + 6));
    for i in 0..r.steps().len() {
        assert!(duration(r.lesson_line(i)) > 0.5);
    }
    Ok(())
}
