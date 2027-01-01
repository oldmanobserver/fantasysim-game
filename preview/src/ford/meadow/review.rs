use super::*;
use serde_json::{json, Value};
use std::time::Instant;

fn distribution(samples: Vec<u64>) -> Value {
    let mut sorted = samples.clone();
    sorted.sort_unstable();
    let n = sorted.len();
    json!({"samples":samples, "p50": sorted[(n-1)/2], "p95":sorted[(95*n).div_ceil(100)-1], "worst":sorted[n-1]})
}

impl Meadow {
    fn plan(&self) -> City {
        neighborhood(self.city.world.seed, self.city.capacity)
    }

    pub(super) fn review_capture(&mut self, name: &str) {
        self.act(Button::Tool(Inspect));
        self.paused = true;
        self.clock = 0.;
        self.camera = home();
        self.camera.radius = 14.;
        self.camera.pitch = 0.76;
        self.camera.yaw = 0.25;
        match name {
            "lf_council" | "lf_village" | "lf_planning" => self.capture_frontier(name),
            "connected_security" | "connected_muster" | "connected_peace" | "connected_allies" => {
                let allies = name == "connected_allies";
                let peace = name == "connected_peace";
                let mut city = City::new_game(46, [36, 12, 16, 30, 24]);
                let a = tile(44, 46).unwrap();
                city.author(creator::Action::Village, a, a).unwrap();
                for _ in 0..64 {
                    city.step();
                }
                let corner = tile(123, 46).unwrap();
                city.edit(a, corner, Road);
                city.edit(corner, city.east_exit(), Road);
                city.trade_action(a, TradeAction::Gate).unwrap();
                city.defense_action(0, DefenseAction::Threats).unwrap();
                let e = &mut city.world.economy;
                for amount in e.stock.values_mut() {
                    let stock = if peace { 900 } else { 120 };
                    *amount += stock;
                    e.produced += u64::from(stock);
                }
                if peace {
                    city.world.economy.spares = 100;
                    for order in [Muster::Budget, Muster::Claims, Muster::Contest] {
                        city.muster_policy(order);
                    }
                } else if name == "connected_muster" {
                    city.world.economy.spares = 40;
                    for order in [
                        Muster::Budget,
                        Muster::Claims,
                        Muster::Pact,
                        Muster::Campaign,
                    ] {
                        city.muster_policy(order);
                    }
                }
                let mut realm = connected::Realm::create(12);
                realm.add(city.clone(), None).unwrap();
                realm.add(city, None).unwrap();
                let k = connected::Key {
                    from: 1,
                    to: 2,
                    cargo: connected::Cargo::Grain,
                };
                realm.book.adjust(k, 0, 30).unwrap();
                let (mut realm, mut city) = realm.activate(1).unwrap();
                realm.book.adjust(k, 0, 30).unwrap();
                if allies {
                    let reverse = connected::Key {
                        from: 2,
                        to: 1,
                        cargo: connected::Cargo::Tools,
                    };
                    city.world.economy.spares = 100;
                    realm.toggle_government();
                    realm.book.adjust(reverse, 0, 10).unwrap();
                    (realm, city) = realm.stage(&city).unwrap().activate(0).unwrap();
                    realm.toggle_government();
                    realm.book.adjust(reverse, 0, 10).unwrap();
                }
                city.toggle_insurance();
                for _ in 0..if allies {
                    22 * connected::DAY
                } else if peace {
                    20 * connected::DAY
                } else if name == "connected_muster" {
                    5216
                } else {
                    550
                } {
                    realm.step(&mut city);
                }
                assert!(!realm.book.security.camps.is_empty());
                self.city = city;
                self.realm = Some(Box::new(realm));
                self.breach_command(breach::Command::Page(breach::Tab::Frontiers));
                self.breach_command(if allies {
                    assert!(self.realm.as_ref().unwrap().book.members[0]
                        .government
                        .relation(2)
                        .regional
                        .active());
                    breach::Command::Allies
                } else if peace || name == "connected_muster" {
                    breach::Command::Forces
                } else {
                    breach::Command::Routes
                });
                if peace {
                    assert_eq!(
                        self.realm.as_ref().unwrap().book.security.camps[0]
                            .border
                            .peace
                            .signed,
                        1
                    );
                    self.breach_command(breach::Command::Accords);
                    self.camera.target = point(a);
                    self.camera.radius = 19.;
                } else if name == "connected_muster" {
                    self.breach_command(breach::Command::Locate);
                    assert_eq!(self.camera.radius, 9.);
                } else {
                    self.camera.target = point(a + 5);
                    self.camera.radius = 19.;
                }
            }
            "connected_government" | "connected_cabinet" => {
                let cabinet = name == "connected_cabinet";
                self.capture_atlas(false);
                self.menu.government_open = true;
                self.menu.cabinet_open = cabinet;
                let w = self.realm.as_mut().unwrap();
                for m in &mut w.book.members[..3] {
                    m.government.enabled = true;
                }
                for _ in 0..720 * if cabinet { 28 } else { 7 } {
                    w.step(&mut self.city);
                }
            }
            "connected_prosperity" => {
                self.capture_atlas(false);
                self.menu.crisis_open = true;
                self.city
                    .finance_action(observer_sim::meadow::finance::Action::Markets)
                    .unwrap();
                self.city.world.finance.market.as_mut().unwrap().cycle =
                    Some(observer_sim::meadow::crisis::Cycle::new(2));
                self.city.cycle_mut().unwrap().toggle_events(2);
                for _ in 0..720 {
                    self.city.step();
                }
            }
            "connected_atlas" | "connected_orders" => {
                self.capture_atlas(name == "connected_orders")
            }
            "copper_exit" | "freight_map" => {
                self.city = City::new(46, [36, 12, 16, 30, 24]);
                let a = tile(44, 46).unwrap();
                self.city.author(creator::Action::Village, a, a).unwrap();
                while self.city.day() < 4 {
                    self.city.step();
                }
                let corner = tile(123, 46).unwrap();
                self.city.edit(a, corner, Road);
                self.city.edit(corner, self.city.east_exit(), Road);
                self.city.trade_action(a, TradeAction::Gate).unwrap();
                self.city.circuit_order();
                while self.city.day() < 7 && self.city.world.neighbors.circuit.position != 64 {
                    self.city.step();
                }
                assert!(!self.city.world.neighbors.circuit.approach.is_empty());
                if name == "copper_exit" {
                    self.region_action(2);
                    self.fly(1.);
                    self.camera.radius = 12.;
                } else {
                    self.tray = 30;
                }
            }
            "north_freight" => {
                self.city = City::new(46, [36, 12, 16, 30, 24]);
                let a = tile(44, 46).unwrap();
                self.city.author(creator::Action::Village, a, a).unwrap();
                while self.city.day() < 65 {
                    self.city.step();
                    let pos = regions::freight_pose(self, false).0;
                    if pos.y > 2.3
                        && (pos.x - observer_sim::meadow::river_reach(-130.).0).abs() < 0.4
                    {
                        break;
                    }
                }
                assert!(self.city.world.neighbors.freight.moving());
                let before = self.city.world.clone();
                self.region_action(8);
                self.fly(1.);
                self.camera.radius = 12.;
                self.camera.pitch = 0.51;
                assert!(self.camera.target.z < -129.);
                assert!(self.city.world == before);
            }
            "neighbor_haven" | "neighbor_copperdeep" => {
                self.city = self.plan();
                while self.city.day() < 45 || self.city.minute() < 660 {
                    self.city.step();
                }
                let saved = self.city.world.clone();
                self.region_action(u8::from(name == "neighbor_copperdeep"));
                self.fly(1.);
                self.region_action(6);
                self.region_action(7);
                self.fly(1.);
                self.camera.radius = self.zoom;
                assert_eq!(self.region.member, 1);
                assert!(self.camera.target.x.abs() > 124.);
                assert!(saved == self.city.world);
            }
            "working_plan" => {
                self.city = self.plan();
                self.camera.radius = 108.;
                self.camera.target = point(tile(51, 49).unwrap());
                self.camera.pitch = 1.3;
                self.camera.yaw = 0.;
            }
            "worker" | "shopping" => {
                self.city = self.plan();
                let shopping = name == "shopping";
                for _ in 0..300 {
                    self.city.step();
                    if let Some((&id, r)) =
                        self.city.world.economy.residents.iter().find(|(_, r)| {
                            r.shopping == shopping
                                && if shopping {
                                    r.basket > 0
                                } else {
                                    r.job.is_some() && self.city.world.ticks >= 23
                                }
                                && r.at != r.next
                                && r.next < SIZE
                                && r.at < SIZE
                        })
                    {
                        self.selected = Some(r.home);
                        self.follow = Some(Focus::Person(id));
                        break;
                    }
                }
                assert!(self.follow.is_some(), "Missing {name} trip");
                if !shopping {
                    self.camera.pitch = 0.32;
                    self.camera.radius = 8.;
                    self.camera.yaw = 1.47;
                }
            }
            "freight" | "closure" | "supplied" => {
                self.city = self.plan();
                let cut = self.city.run_to_cut();
                if name == "freight" {
                    assert!(self.city.undo(false));
                }
                let d = self
                    .city
                    .world
                    .economy
                    .deliveries
                    .values()
                    .find(|d| d.picked)
                    .expect("active freight");
                self.selected = Some(d.farm);
                self.follow = Some(Focus::Freight(d.farm));
                if name != "freight" {
                    let market = d.market;
                    self.follow = None;
                    self.camera.target = point(cut);
                    self.camera.radius = 29.;
                    self.camera.yaw = 0.;
                    if name == "supplied" {
                        let before = self.city.world.economy.receipts;
                        self.city.edit(cut, cut, Road);
                        for _ in 0..300 {
                            self.city.step();
                            if self.city.world.economy.receipts > before {
                                break;
                            }
                        }
                        assert!(self.city.world.economy.receipts > before);
                        self.selected = Some(market);
                        self.camera.target = point(market);
                        self.camera.radius = 19.;
                    }
                }
            }
            _ => return,
        }
        self.zoom = self.camera.radius;
        self.tick(0.);
        self.refresh();
    }

    /// Repeatable 1080p input-to-GPU completion, excluding OS presentation.
    fn save_benchmark(city: &City) -> Result<Value, String> {
        let start = Instant::now();
        let bytes = city.encode()?;
        let encode_us = start.elapsed().as_micros() as u64;
        let mut copy = city.clone();
        let start = Instant::now();
        copy.restore(&bytes)?;
        let restore_us = start.elapsed().as_micros() as u64;
        if copy.world != city.world || copy.encode()? != bytes {
            return Err("Benchmark save changed on restore".into());
        }
        Ok(
            json!({"bytes":bytes.len(),"encode_us":encode_us,"restore_us":restore_us,"people":city.total.people}),
        )
    }
    pub fn metro_check(&mut self, g: &mut Gpu) -> Result<Value, String> {
        self.city = observer_sim::meadow::metro(19)?;
        for _ in 0..1440 {
            self.city.step();
        }
        if self.city.total.people < 10000 || self.city.world.finance.unlimited {
            return Err("Expected a funded metropolis".into());
        }
        let initial = self.city.clone();
        let color = g.texture(1920, 1080, false);
        let depth = g.texture(1920, 1080, true);
        let mut runs = vec![];
        for speed in [0, 1, 4, 12] {
            self.city = initial.clone();
            self.paused = speed == 0;
            self.speed = speed.max(1);
            self.clock = 0.;
            self.camera = home();
            self.camera.target = point(tile(44, 42).unwrap());
            self.camera.radius = 21.;
            self.zoom = self.camera.radius;
            self.refresh();
            self.act(Button::Tool(Inspect));
            let mut present = |m: &mut Self| {
                let start = Instant::now();
                m.render(g, color.width(), color.height());
                let prepared = Instant::now();
                g.draw(&color, &depth, &m.surface_camera(), 8., m.time());
                let submitted = Instant::now();
                g.device.poll(wgpu::Maintain::Wait);
                [prepared - start, submitted - prepared, submitted.elapsed()]
                    .map(|d| d.as_micros() as u64)
            };
            // Warm the same camera and pipeline for every speed before measuring.
            for _ in 0..12 {
                present(self);
            }
            let mut stages = [vec![], vec![], vec![]];
            let mut input = vec![];
            let mut frames = vec![];
            let mut simulation = vec![];
            for i in 0..24 {
                let start = Instant::now();
                self.tick(0.25);
                simulation.push(start.elapsed().as_micros() as u64);
                let timings = present(self);
                frames.push(start.elapsed().as_micros() as u64);
                for (series, value) in stages.iter_mut().zip(timings) {
                    series.push(value);
                }
                let start = Instant::now();
                self.cursor = (620. + 10. * (i % 5) as f32, 360.);
                let h = self.hit().ok_or("Metro pick failed")?;
                self.commit(h, h);
                present(self);
                input.push(start.elapsed().as_micros() as u64);
            }
            let mut reference = initial.clone();
            for _ in 0..3 * speed {
                reference.step();
            }
            reference.restore(&reference.encode()?)?;
            for _ in 0..3 * speed {
                reference.step();
            }
            if self.city.world != reference.world || self.city.encode()? != reference.encode()? {
                return Err(format!("Inspect changed simulation at speed {speed}"));
            }
            let [prepare, submit, wait] = stages.map(distribution);
            runs.push(json!({"prepare_us":prepare,"submit_us":submit,"wait_us":wait,"speed":speed,"inspect_us":distribution(input),"update_us":distribution(simulation),"frame_us":distribution(frames)}));
        }
        let mut soak = Vec::new();
        if let Ok(count) = std::env::var("OBSERVER_SOAK_DAYS") {
            let days = count.parse::<u32>().map_err(|_| "Invalid day count")?;
            self.paused = false;
            self.speed = 12;
            for _ in 0..days {
                let start = self.city.world.ticks;
                for _ in 0..240 {
                    self.tick(0.25);
                    self.render(g, 1920, 1080);
                    g.draw(
                        &color,
                        &depth,
                        &self.surface_camera(),
                        self.hour(),
                        self.time(),
                    );
                    g.device.poll(wgpu::Maintain::Wait);
                }
                if self.city.world.ticks != start + 720 {
                    return Err("Soak checkpoint missed a day".into());
                }
                let bytes = self.city.encode()?;
                let mut restored = self.city.clone();
                restored.restore(&bytes)?;
                if restored.encode()? != bytes {
                    return Err("Soak restore diverged".into());
                }
                soak.push(json!({"tick":self.city.world.ticks,"people":self.city.total.people,"bytes":bytes.len()}));
            }
        }
        Ok(
            json!({"soak":soak,"save":Self::save_benchmark(&initial)?,"people":initial.total.people,"cash":initial.world.finance.cash,"unlimited":false,"runs":runs,"midpoint_reload":true,"matched":true}),
        )
    }
    // Measure offscreen input through synchronized GPU completion, excluding OS presentation.
    pub fn benchmark(
        &mut self,
        g: &mut Gpu,
        color: &wgpu::Texture,
        depth: &wgpu::Texture,
    ) -> Result<Value, String> {
        let empty = self.city.clone();
        let mut town = self.plan();
        for _ in 0..200 {
            town.step();
        }
        let mut runs = vec![];
        for populated in [false, true] {
            for speed in [0, 1, 4, 12] {
                self.city = if populated {
                    town.clone()
                } else {
                    empty.clone()
                };
                let mut reference = self.city.clone();
                self.paused = speed == 0;
                self.speed = speed.max(1);
                self.clock = 0.;
                self.refresh();
                self.act(Button::Tool(Road));
                self.camera.target = point(tile(43, 39).unwrap());
                self.camera.yaw = std::f32::consts::FRAC_PI_4;
                let mut frame = vec![];
                let mut preview = vec![];
                let mut commit = vec![];
                let mut simulation = vec![];
                let mut present = |m: &mut Self| {
                    m.render(g, color.width(), color.height());
                    g.draw(color, depth, &m.camera, 8., m.time());
                    g.device.poll(wgpu::Maintain::Wait);
                };
                present(self);
                for i in 0..24 {
                    let start = Instant::now();
                    self.tick(0.25);
                    simulation.push(start.elapsed().as_micros() as u64);
                    present(self);
                    frame.push(start.elapsed().as_micros() as u64);

                    let start = Instant::now();
                    self.cursor = (640., 360.);
                    let a = self.hit().ok_or("rotated picking missed road start")?;
                    self.stroke = Some(a);
                    self.cursor = (710. + (i % 3) as f32 * 10., 360.);
                    self.hover = self.hit();
                    let b = self.hover.ok_or("rotated picking missed road end")?;
                    self.mark = true;
                    present(self);
                    preview.push(start.elapsed().as_micros() as u64);
                    if a == b || view::brush(self).0.is_empty() {
                        return Err("empty road preview".into());
                    }
                    let start = Instant::now();
                    self.stroke = None;
                    self.commit(a, b);
                    present(self);
                    commit.push(start.elapsed().as_micros() as u64);
                    if !self.city.world.lots.get(&a).is_some_and(|l| l.kind == Road)
                        || !self.city.undo(false)
                    {
                        return Err("rotated road commit failed".into());
                    }
                    self.hover = None;
                    self.refresh();
                    present(self);
                }
                for _ in 0..6 * speed {
                    reference.step();
                }
                if self.city.world != reference.world {
                    return Err("Alder Vale camera, preview or speed changed replay".into());
                }
                runs.push(json!({"populated":populated,"people":self.city.total.people,"speed":speed,"frame_us":distribution(frame),"simulation_us":distribution(simulation),"preview_us":distribution(preview),"commit_us":distribution(commit)}));
            }
        }
        self.city = empty;
        self.camera = home();
        self.clock = 0.;
        self.paused = true;
        self.speed = 1;
        self.hover = None;
        self.cursor = (0., 0.);
        self.refresh();
        Ok(
            json!({"scene":"Alder Vale","seed":self.city.world.seed,"viewport":[color.width(),color.height()],"dt_seconds":0.25,"runs":runs}),
        )
    }
}

#[test]
fn crossing_matches_headless_at_every_speed() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    let mut reference = g.plan();
    let cut = reference.run_to_cut();
    let closed = reference.encode().unwrap();
    for _ in 0..96 {
        reference.step();
    }
    reference.edit(cut, cut, Road);
    for _ in 0..96 {
        reference.step();
    }
    for speed in [1, 4, 12] {
        g.city.restore(&closed).unwrap();
        g.speed = speed;
        for leg in 0..2 {
            g.paused = true;
            let paused = g.city.encode().unwrap();
            g.tick(10.);
            assert_eq!(paused, g.city.encode().unwrap());
            g.paused = false;
            for _ in 0..384 / speed {
                g.camera.yaw += 0.02;
                g.tick(0.25);
            }
            if leg == 0 {
                g.city.edit(cut, cut, Road);
            }
        }
        assert_eq!(g.city.world, reference.world);
    }
}

#[cfg(test)]
mod living;

#[test]
fn save_benchmark_reports_actual_bytes_without_mutation() -> Result<(), String> {
    let mut town = City::new(46, [36, 12, 16, 30, 24]);
    let x = tile(48, 48).unwrap();
    town.edit(x, x + 8, Road);
    town.edit(x + SIDE, x + SIDE + 8, Homes);
    for _ in 0..120 {
        town.step();
    }
    let save = town.encode()?;
    let metrics = Meadow::save_benchmark(&town)?;
    assert_eq!(metrics["bytes"], save.len());
    assert_eq!(metrics["people"], town.total.people);
    assert!(town.total.people > 0);
    assert_eq!(save, town.encode()?);
    Ok(())
}
