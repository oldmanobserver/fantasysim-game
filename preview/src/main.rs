#![forbid(unsafe_code)]
mod gpu;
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
    let mesh = scene::build(&terrain);
    let instance = wgpu::Instance::default();
    if let Some(flag) = args.next() {
        if flag != "--capture" {
            return Err("expected --capture DIRECTORY".into());
        }
        let dir = args.next().ok_or("missing output directory")?;
        return pollster::block_on(gpu::Gpu::new(&instance, None, mesh))?
            .capture(dir.as_ref(), terrain.seed);
    }
    let events = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(format!("Fantasy Observer | Valley {}", terrain.seed))
            .with_inner_size(winit::dpi::PhysicalSize::new(1280, 720))
            .build(&events)?,
    );
    let surface = instance.create_surface(window.clone())?;
    let gpu = pollster::block_on(gpu::Gpu::new(&instance, Some(&surface), mesh))?;
    let size = window.inner_size();
    let mut cfg = surface
        .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
        .ok_or("unsupported surface")?;
    surface.configure(&gpu.device, &cfg);
    let mut depth = gpu.texture(cfg.width, cfg.height, true);
    let mut cam = Camera::default();
    let (mut orbit, mut pan, mut last) = (false, false, None::<(f32, f32)>);
    events.run(move |event, el| {
        let Event::WindowEvent { event, .. } = event else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) if s.width > 0 && s.height > 0 => {
                cfg.width = s.width;
                cfg.height = s.height;
                surface.configure(&gpu.device, &cfg);
                depth = gpu.texture(s.width, s.height, true);
            }
            WindowEvent::Focused(false) => {
                orbit = false;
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
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::KeyR) => cam = Camera::default(),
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
                match surface.get_current_texture() {
                    Ok(frame) => {
                        gpu.draw(&frame.texture, &depth, &cam);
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
    })?;
    Ok(())
}
