#![forbid(unsafe_code)]

mod actors;
#[cfg(windows)]
mod branding;
mod cottage;
mod density;
mod diagnostics;
mod foliage;
mod ford;
mod gpu;
mod hud;
mod paint;
mod placement;
mod report;
mod route;
mod scene;
mod survey;
mod telemetry;
mod village;
use scene::Camera;
use std::{path::PathBuf, sync::Arc};
use winit::{
    event::*,
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};
/// Optional platform integration, supplied only by a distribution-specific binary.
/// Tickets are opaque, short-lived and never saved to disk.
pub trait Platform {
    fn update(&mut self) {}
    fn player_name(&self) -> Option<String> {
        None
    }
    fn request_ticket(&mut self) {}
    fn poll_ticket(&mut self) -> Option<Result<String, String>> {
        None
    }
    fn cancel_ticket(&mut self) {}
}

pub fn run(platform: Box<dyn Platform>) -> Result<(), Box<dyn std::error::Error>> {
    if !std::env::args_os()
        .skip(1)
        .any(|arg| arg == "--capture" || arg == "--metro-check" || arg == "--visit-check")
    {
        diagnostics::start();
    }
    let result = run_game(platform);
    diagnostics::event(format_args!("session ended success={}", result.is_ok()));
    result
}

fn run_game(mut platform: Box<dyn Platform>) -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1).peekable();
    let terrain = match args.peek() {
        Some(path) if path != "--capture" && path != "--metro-check" && path != "--visit-check" => {
            observer_content::load(&PathBuf::from(args.next().ok_or("missing terrain path")?))?
        }
        _ => observer_content::read_terrain(
            &include_bytes!("../../../fantasysim-items/fixtures/observer/v1/terrain.json")[..],
        )?,
    };
    let seed = terrain.seed;
    let instance = wgpu::Instance::default();
    if let Some(flag) = args.next() {
        if flag == "--visit-check" {
            let out = PathBuf::from(args.next().ok_or("missing visit directory")?);
            let mut meadow = ford::meadow::Meadow::new(&terrain);
            let mut gpu = pollster::block_on(gpu::Gpu::new(&instance, None, terrain))?;
            std::fs::create_dir_all(&out)?;
            for n in 0..16 {
                meadow.visit_check(&mut gpu, &out, n)?;
            }
            return Ok(());
        }
        if flag == "--metro-check" {
            let mut meadow = ford::meadow::Meadow::new(&terrain);
            let mut gpu = pollster::block_on(gpu::Gpu::new(&instance, None, terrain))?;
            println!("{}", meadow.metro_check(&mut gpu)?);
            return Ok(());
        }
        if flag != "--capture" {
            return Err("expected --capture DIRECTORY".into());
        }
        let dir = args.next().ok_or("missing output directory")?;
        return pollster::block_on(gpu::Gpu::new(&instance, None, terrain))?
            .capture(dir.as_ref(), seed);
    }
    let mut game = ford::Game::new(&terrain);
    let mut meadow = ford::meadow::Meadow::new(&terrain);
    meadow.start_home();
    let mut legacy = false;
    const TITLE: &str = "Fantasy Observer   |   Alder Vale RC3   |   R/F Elevation   |   Home Surface   |   F3 East Ford   |   F2 Preview";
    let mut studio = cottage::Studio::new(observer_content::cottage::Row::new(
        &terrain.cottage,
        &terrain.materials,
    ));
    let events = EventLoop::new()?;
    let mut placement = placement::Placement::new(&events, meadow.profile());
    let builder = WindowBuilder::new().with_title(TITLE);
    // Windows may cache the generic taskbar image as soon as the window
    // becomes visible. Supply both icon sizes before the first show.
    #[cfg(windows)]
    let builder = branding::configure(builder)?;
    let window = Arc::new(placement.builder(builder).build(&events)?);
    #[cfg(windows)]
    window.set_visible(true);
    let surface = instance.create_surface(window.clone())?;
    let mut gpu = pollster::block_on(gpu::Gpu::new(&instance, Some(&surface), terrain))?;
    meadow.hardware(placement.names(), gpu.adapter.get_info());
    let mut display = meadow.display();
    placement.apply(&window, display.0, display.1, display.2, false, false);
    let mut next_frame = std::time::Instant::now();
    let size = window.inner_size();
    let mut cfg = surface
        .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
        .ok_or("unsupported surface")?;
    surface.configure(&gpu.device, &cfg);
    let mut depth = gpu.texture(cfg.width, cfg.height, true);
    studio.active = false;
    studio.refresh(&mut gpu);
    let mut crossing = 0;
    let mut cam = gpu.pose(0);
    let mut tour = None::<std::time::Instant>;
    let mut density = 0;
    let mut stop = 0usize;
    let mut actual = cam;
    let mut hour = gpu.hour();
    let mut cycle = false;
    let mut stats = true;
    let start = std::time::Instant::now();
    let mut animation_origin = 0.;
    let mut timing = telemetry::Frames::open();
    let mut last_frame = start;
    let mut presented = None::<(Camera, f32, f32)>;
    let mut last_stats = start;
    let mut frames = 0;
    let mut keys = std::collections::HashSet::new();
    let (mut orbit, mut pan, mut last) = (false, false, None::<(f32, f32)>);
    let mut feedback: Option<report::Dialog> = None;
    let handler = move |event: Event<()>, el: &winit::event_loop::EventLoopWindowTarget<()>| {
        if matches!(event, Event::LoopExiting) {
            placement.save();
            return;
        }
        if feedback.is_some() && matches!(event, Event::AboutToWait) {
            if std::time::Instant::now() >= next_frame {
                window.request_redraw();
                next_frame = std::time::Instant::now() + std::time::Duration::from_millis(16);
            }
            el.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(next_frame));
            return;
        }
        if matches!(event, Event::AboutToWait) && game.active && !legacy {
            let now = std::time::Instant::now();
            let size = window.inner_size();
            let drawing = now >= next_frame;
            let mut wake = next_frame;
            if size.width > 0 && size.height > 0 {
                if meadow.pump(&mut last_frame, now, drawing) {
                    if let Some(t) = &mut timing {
                        t.update(now);
                    }
                }
                if let Some(due) = meadow.step_due(last_frame) {
                    wake = wake.min(due);
                }
            } else {
                last_frame = now;
            }
            if drawing {
                window.request_redraw();
                el.set_control_flow(winit::event_loop::ControlFlow::Wait)
            } else {
                el.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(wake))
            }
            return;
        }
        let Event::WindowEvent { event, .. } = event else {
            return;
        };
        if let Some(t) = &mut timing {
            if game.active && !legacy && feedback.is_none() {
                t.event(&event);
            } else {
                t.reset();
            }
        }
        placement.track(&window, &event);
        if matches!(event, WindowEvent::RedrawRequested) {
            platform.update();
        }
        if let WindowEvent::KeyboardInput { event: key, .. } = &event {
            if key.physical_key == PhysicalKey::Code(KeyCode::F9) {
                if key.state.is_pressed() && !key.repeat && feedback.is_none() {
                    let scene = if !game.active {
                        (
                            "Preview",
                            actual,
                            hour,
                            start.elapsed().as_secs_f32() - animation_origin,
                        )
                    } else if legacy {
                        ("East Ford", game.camera, game.hour(), game.time())
                    } else {
                        let (camera, hour, time) =
                            presented.unwrap_or_else(|| meadow.frame_state());
                        ("Alder Vale", camera, hour, time)
                    };
                    diagnostics::event(format_args!("report opened scene={}", scene.0));
                    if game.active && !legacy {
                        meadow.log_snapshot();
                    }
                    feedback = Some(report::Dialog::open(
                        &window,
                        &mut gpu,
                        &depth,
                        &cfg,
                        scene,
                        platform.player_name(),
                    ));
                    meadow.suspend_input();
                    meadow.live_audio(false);
                    game.suspend_input();
                    keys.clear();
                    orbit = false;
                    pan = false;
                    last = None;
                    window.request_redraw();
                }
                return;
            }
        }
        if let Some(dialog) = &mut feedback {
            dialog.input(&window, &event);
            match event {
                WindowEvent::RedrawRequested => {
                    last_frame = std::time::Instant::now();
                    match surface.get_current_texture() {
                        Ok(frame) => {
                            let close =
                                dialog.render(&window, &gpu, &frame.texture, platform.as_mut());
                            frame.present();
                            if close {
                                feedback = None;
                                window.set_cursor_icon(winit::window::CursorIcon::Default);
                                window.set_ime_allowed(false);
                                window.request_redraw();
                            }
                        }
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            diagnostics::event(format_args!(
                                "WARN display surface lost or outdated"
                            ));
                            surface.configure(&gpu.device, &cfg)
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            diagnostics::event(format_args!("ERROR GPU out of memory"));
                            el.exit()
                        }
                        _ => {}
                    }
                }
                WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                    cfg.width = s.width;
                    cfg.height = s.height;
                    surface.configure(&gpu.device, &cfg);
                    depth = gpu.texture(s.width, s.height, true);
                }
                WindowEvent::CloseRequested => {
                    platform.cancel_ticket();
                    feedback = None;
                    window.request_redraw();
                }
                WindowEvent::Focused(focused) => meadow.audio_focus(focused),
                _ => {}
            }
            return;
        }
        meadow.check_preview();
        match &event {
            WindowEvent::Focused(focused) => meadow.audio_focus(*focused),
            WindowEvent::CloseRequested => meadow.live_audio(false),
            WindowEvent::RedrawRequested => meadow.live_audio(
                game.active
                    && !legacy
                    && !window.is_minimized().unwrap_or(false)
                    && window.inner_size().width > 0
                    && window.inner_size().height > 0,
            ),
            _ => {}
        }
        if let WindowEvent::KeyboardInput { event: ref key, .. } = event {
            if (meadow.guided() || meadow.menu_open())
                && matches!(
                    key.physical_key,
                    PhysicalKey::Code(KeyCode::F2 | KeyCode::F3)
                )
            {
                return;
            }
            if key.physical_key == PhysicalKey::Code(KeyCode::F3)
                && game.active
                && key.state.is_pressed()
                && !key.repeat
            {
                legacy = !legacy;
                gpu.set_row(None, None);
                gpu.stats(cfg.width, cfg.height, None);
                if legacy {
                    game.refresh();
                    window.set_title("Fantasy Observer   |   East Ford   |   F3 Alder Vale")
                } else {
                    meadow.refresh();
                    window.set_title(TITLE)
                }
                last_frame = std::time::Instant::now();
                window.request_redraw();
                return;
            }
            if key.physical_key == PhysicalKey::Code(KeyCode::F2)
                && key.state.is_pressed()
                && !key.repeat
            {
                game.active = !game.active;
                keys.clear();
                orbit = false;
                pan = false;
                tour = None;
                density = 0;
                studio.active = false;
                studio.refresh(&mut gpu);
                gpu.plan = false;
                gpu.stats(cfg.width, cfg.height, None);
                if game.active {
                    window.set_title(if legacy {
                        "Fantasy Observer   |   East Ford   |   F3 Alder Vale"
                    } else {
                        TITLE
                    });
                    meadow.refresh();
                    game.refresh()
                } else {
                    cam = gpu.pose(0);
                    actual = cam
                }
                last_frame = std::time::Instant::now();
                window.request_redraw();
                return;
            }
        }
        if game.active {
            if legacy {
                game.event(&event)
            } else {
                let running = meadow.running();
                meadow.event(&event);
                if !running && meadow.running() {
                    last_frame = std::time::Instant::now();
                }
                if meadow.quitting() {
                    el.exit();
                    return;
                }
                if matches!(event, WindowEvent::CloseRequested) {
                    return;
                }
                let request = meadow.display();
                if request != display {
                    placement.apply(
                        &window,
                        request.0,
                        request.1,
                        request.2,
                        request.3 != display.3,
                        request.4,
                    );
                    display = request;
                }
            }
            match event {
                WindowEvent::RedrawRequested => {
                    let s = window.inner_size();
                    let (scale, detail, sync, cap) = meadow.rendering(window.has_focus());
                    next_frame = std::time::Instant::now()
                        + if cap == 0 {
                            std::time::Duration::ZERO
                        } else {
                            std::time::Duration::from_secs_f64(1. / cap as f64)
                        };
                    if game.active && !legacy {
                        let wake = if s.width > 0 && s.height > 0 {
                            meadow
                                .step_due(last_frame)
                                .map_or(next_frame, |at| at.min(next_frame))
                        } else {
                            next_frame
                        };
                        el.set_control_flow(winit::event_loop::ControlFlow::WaitUntil(wake));
                    }
                    if !legacy && s.width > 0 && s.height > 0 {
                        let mode = if sync {
                            wgpu::PresentMode::AutoVsync
                        } else {
                            wgpu::PresentMode::AutoNoVsync
                        };
                        if cfg.present_mode != mode {
                            cfg.present_mode = mode;
                            surface.configure(&gpu.device, &cfg);
                        }
                        gpu.quality(scale, detail);
                        meadow.visual_detail(detail);
                    }
                    if s.width == 0 || s.height == 0 {
                        return;
                    }
                    let now = std::time::Instant::now();
                    let (camera, hour, time) = if legacy {
                        let dt = (now - last_frame).as_secs_f32().min(0.5);
                        last_frame = now;
                        game.tick(dt);
                        game.render(&mut gpu, s.width, s.height);
                        (game.camera, game.hour(), game.time())
                    } else {
                        // A system redraw can occur independently of either
                        // clock. Only present the most recent complete state.
                        meadow.render(&mut gpu, s.width, s.height);
                        meadow.frame_state()
                    };
                    if legacy {
                        window.request_redraw();
                    }
                    match surface.get_current_texture() {
                        Ok(frame) => {
                            gpu.draw(&frame.texture, &depth, &camera, hour, time);
                            let submit = timing.as_ref().map(|_| std::time::Instant::now());
                            frame.present();
                            if !legacy {
                                if let (Some(t), Some(submit)) = (&mut timing, submit) {
                                    t.present(
                                        now,
                                        submit,
                                        std::time::Instant::now(),
                                        meadow.frame_scene([s.width, s.height], window.has_focus()),
                                    );
                                }
                            }
                            presented = (!legacy).then_some((camera, hour, time));
                        }
                        Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                            diagnostics::event(format_args!(
                                "WARN display surface lost or outdated"
                            ));
                            surface.configure(&gpu.device, &cfg)
                        }
                        Err(wgpu::SurfaceError::OutOfMemory) => {
                            diagnostics::event(format_args!("ERROR GPU out of memory"));
                            el.exit()
                        }
                        _ => {}
                    }
                    return;
                }
                WindowEvent::Resized(_) | WindowEvent::CloseRequested => {}
                _ => return,
            }
        }
        match event {
            WindowEvent::KeyboardInput { event, .. } if !event.state.is_pressed() => {
                keys.remove(&event.physical_key);
            }
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                cfg.width = s.width;
                cfg.height = s.height;
                surface.configure(&gpu.device, &cfg);
                depth = gpu.texture(s.width, s.height, true);
            }
            WindowEvent::Focused(false) => {
                orbit = false;
                keys.clear();
                pan = false;
                last = None
            }
            WindowEvent::MouseInput { button, state, .. } => match button {
                MouseButton::Left => orbit = state.is_pressed(),
                MouseButton::Right => pan = state.is_pressed(),
                _ => {}
            },
            WindowEvent::CursorMoved { position, .. } => {
                let p = (position.x as f32, position.y as f32);
                if let Some((x, y)) = last {
                    if orbit {
                        cam.orbit((x - p.0) * 0.008, (p.1 - y) * 0.008)
                    }
                    if pan {
                        cam.pan((x - p.0) * 0.001, (y - p.1) * 0.001)
                    }
                }
                last = Some(p);
            }
            WindowEvent::MouseWheel { delta, .. } => cam.zoom(match delta {
                MouseScrollDelta::LineDelta(_, y) => -y * 0.12,
                MouseScrollDelta::PixelDelta(p) => -p.y as f32 * 0.002,
            }),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                keys.insert(event.physical_key);
                if let PhysicalKey::Code(key) = event.physical_key {
                    if !event.repeat && key == KeyCode::F7 {
                        tour = None;
                        cycle = false;
                        hour = 14.;
                        studio.active = false;
                        density = match density {
                            0 => 1,
                            1 => 2,
                            2 => 4,
                            _ => 0,
                        };
                        if density > 0 {
                            gpu.district_scene(density);
                            cam = density::view();
                        } else {
                            studio.refresh(&mut gpu);
                            cam = gpu.pose(0);
                        }
                        actual = cam;
                        return;
                    }
                    if density != 0
                        && !event.repeat
                        && !matches!(key, KeyCode::F3 | KeyCode::KeyJ | KeyCode::Escape)
                    {
                        density = 0;
                        studio.refresh(&mut gpu);
                        cam = gpu.pose(0);
                        actual = cam;
                    }
                    if !event.repeat && key == KeyCode::KeyP {
                        if tour.is_some() {
                            tour = None
                        } else {
                            studio.active = false;
                            studio.refresh(&mut gpu);
                            gpu.plan = false;
                            cycle = false;
                            let now = std::time::Instant::now();
                            animation_origin = now.duration_since(start).as_secs_f32() + 33.;
                            tour = Some(now);
                        }
                        return;
                    }
                    if !event.repeat
                        && !(studio.active && key == KeyCode::KeyN)
                        && matches!(
                            key,
                            KeyCode::KeyI | KeyCode::KeyN | KeyCode::KeyO | KeyCode::KeyU
                        )
                    {
                        tour = None;
                        cycle = false;
                        studio.active = false;
                        studio.refresh(&mut gpu);
                        stop = match key {
                            KeyCode::KeyN => 6,
                            KeyCode::KeyO => 7,
                            KeyCode::KeyU => {
                                if stop == 8 {
                                    9
                                } else {
                                    8
                                }
                            }
                            _ => (stop + 1) % 10,
                        };
                        gpu.plan = stop == 7 && (key != KeyCode::KeyO || !gpu.plan);
                        if stop == 5 || stop == 6 {
                            animation_origin = start.elapsed().as_secs_f32();
                        }
                        cam = gpu.pose(stop);
                        actual = cam;
                        hour = match stop {
                            6 => 22.,
                            5 => 18.,
                            _ => 14.,
                        };
                        return;
                    }
                    if !event.repeat && key != KeyCode::F3 {
                        tour = None;
                    }
                    if key == KeyCode::Digit0 && !event.repeat {
                        crossing = if studio.active { 0 } else { (crossing + 1) % 4 };
                        studio.active = false;
                        studio.refresh(&mut gpu);
                        cam = route::view(crossing);
                        return;
                    }
                    if !event.repeat && studio.input(key, &mut cam, &mut gpu) {
                        window.request_redraw();
                        return;
                    }
                }
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyJ) if !event.repeat => {
                        gpu.plants.wind = !gpu.plants.wind
                    }
                    PhysicalKey::Code(KeyCode::KeyM) if !event.repeat => {
                        gpu.gallery = (gpu.gallery + 1) % 6
                    }
                    PhysicalKey::Code(KeyCode::Digit4) => {
                        gpu.gallery = 0;
                        cam = Camera::detail()
                    }
                    PhysicalKey::Code(KeyCode::KeyT) if !event.repeat => cycle = !cycle,
                    PhysicalKey::Code(KeyCode::F3) if !event.repeat => stats = !stats,
                    PhysicalKey::Code(KeyCode::BracketLeft) => {
                        cycle = false;
                        hour = (hour - 0.5).max(6.)
                    }
                    PhysicalKey::Code(KeyCode::BracketRight) => {
                        cycle = false;
                        hour = (hour + 0.5).min(23.)
                    }
                    PhysicalKey::Code(KeyCode::Digit3) => cam = Camera::crossing(17.),

                    PhysicalKey::Code(KeyCode::KeyR) => {
                        gpu.gallery = 0;
                        cam = studio.pose();
                        cycle = false;
                        hour = gpu.hour()
                    }
                    PhysicalKey::Code(KeyCode::Digit1) => cam = Camera::overhead(),
                    PhysicalKey::Code(KeyCode::Digit2) => cam = Camera::street(),
                    PhysicalKey::Code(KeyCode::Escape) => el.exit(),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let s = window.inner_size();
                if s.width == 0 || s.height == 0 {
                    return;
                }
                let now = std::time::Instant::now();
                let dt = (now - last_frame).as_secs_f32().min(0.08);
                last_frame = now;
                if cycle {
                    hour += dt * 0.32;
                    if hour > 23. {
                        hour = 6.
                    }
                }
                let down = |k| {
                    if keys.contains(&PhysicalKey::Code(k)) {
                        1.0
                    } else {
                        0.0
                    }
                };
                cam.pan(
                    (down(KeyCode::KeyD) - down(KeyCode::KeyA)) * dt * 0.54,
                    (down(KeyCode::KeyS) - down(KeyCode::KeyW)) * dt * 0.54,
                );
                if let Some(instant) = tour {
                    let e = instant.elapsed().as_secs_f32();
                    (cam, hour) = gpu.tour(e);
                    actual = cam;
                    if e >= village::DURATION {
                        tour = None
                    }
                } else {
                    actual.ease(cam, dt);
                }
                let elapsed = (now - last_stats).as_secs_f32();
                if elapsed >= 0.5 {
                    let fps = frames as f32 / elapsed;
                    let title = if density > 0 {
                        format!("Engine Validation | {} districts | {} cottages | F7 next | {fps:.0} FPS",density,12*density)
                    } else if studio.active {
                        studio.title()
                    } else if stats {
                        format!("Fantasy Observer | F7 districts | P tour  I views  N night  O road  U layers  5 cottage | {fps:.0} FPS | {:.1} ms | {:.0}:{:02} | 25 cells",1000./fps.max(1.),hour.floor(),(hour.fract()*60.) as u32)
                    } else {
                        "Fantasy Observer".into()
                    };
                    gpu.stats(s.width, s.height, stats.then_some(fps));
                    window.set_title(&format!(
                        "{} | {} plants | Wind {}",
                        title,
                        gpu.plants.counts.iter().sum::<u32>(),
                        if gpu.plants.wind { "on" } else { "off" }
                    ));
                    frames = 0;
                    last_stats = now;
                }
                window.request_redraw();
                match surface.get_current_texture() {
                    Ok(frame) => {
                        gpu.draw(
                            &frame.texture,
                            &depth,
                            &actual,
                            hour,
                            start.elapsed().as_secs_f32() - animation_origin,
                        );
                        frames += 1;
                        frame.present();
                        return;
                    }
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        diagnostics::event(format_args!("WARN display surface lost or outdated"));
                        surface.configure(&gpu.device, &cfg)
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => {
                        diagnostics::event(format_args!("ERROR GPU out of memory"));
                        eprintln!("GPU memory exhausted");
                        el.exit()
                    }
                    Err(wgpu::SurfaceError::Timeout) => {}
                }
            }
            _ => return,
        }
        window.request_redraw();
    };
    events.run(handler)?;
    Ok(())
}
