#![forbid(unsafe_code)]
mod cottage;
mod foliage;
mod gpu;
mod hud;
mod paint;
mod route;
mod scene;
use scene::Camera;
use std::{path::PathBuf, sync::Arc};
use winit::{
    event::*,
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| "../fantasysim-items/fixtures/observer/v1/terrain.json".into());
    let terrain = observer_content::load(&path)?;
    let seed = terrain.seed;
    let instance = wgpu::Instance::default();
    if let Some(flag) = args.next() {
        if flag != "--capture" {
            return Err("expected --capture DIRECTORY".into());
        }
        let dir = args.next().ok_or("missing output directory")?;
        return pollster::block_on(gpu::Gpu::new(&instance, None, terrain))?
            .capture(dir.as_ref(), seed);
    }
    let mut studio = cottage::Studio::new(observer_content::cottage::Row::new(
        &terrain.cottage,
        &terrain.materials,
    ));
    let events = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(format!("Fantasy Observer | Valley {}", terrain.seed))
            .with_inner_size(winit::dpi::PhysicalSize::new(1280, 720))
            .build(&events)?,
    );
    let surface = instance.create_surface(window.clone())?;
    let mut gpu = pollster::block_on(gpu::Gpu::new(&instance, Some(&surface), terrain))?;
    let size = window.inner_size();
    let mut cfg = surface
        .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
        .ok_or("unsupported surface")?;
    surface.configure(&gpu.device, &cfg);
    let mut depth = gpu.texture(cfg.width, cfg.height, true);
    studio.active = false;
    studio.refresh(&mut gpu);
    let mut crossing = 0;
    let mut cam = route::view(crossing);
    let mut actual = cam;
    let mut hour = gpu.hour();
    let mut cycle = false;
    let mut stats = true;
    let start = std::time::Instant::now();
    let mut last_frame = start;
    let mut last_stats = start;
    let mut frames = 0;
    let mut keys = std::collections::HashSet::new();
    let (mut orbit, mut pan, mut last) = (false, false, None::<(f32, f32)>);
    let handler = move |event: Event<()>, el: &winit::event_loop::EventLoopWindowTarget<()>| {
        let Event::WindowEvent { event, .. } = event else {
            return;
        };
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
                        hour = (hour + 0.5).min(18.)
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
                    if hour > 18. {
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
                actual.ease(cam, dt);
                let elapsed = (now - last_stats).as_secs_f32();
                if elapsed >= 0.5 {
                    let fps = frames as f32 / elapsed;
                    let title = if studio.active {
                        studio.title()
                    } else if stats {
                        format!("Fantasy Observer | G07 | 0 crossing   5 cottage | {fps:.0} FPS | {:.1} ms | {:.0}:{:02} | 25 cells",1000./fps.max(1.),hour.floor(),(hour.fract()*60.) as u32)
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
                            start.elapsed().as_secs_f32(),
                        );
                        frames += 1;
                        frame.present();
                        return;
                    }
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        surface.configure(&gpu.device, &cfg)
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => {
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
