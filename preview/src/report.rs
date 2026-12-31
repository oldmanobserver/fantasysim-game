//! The F9 modal owns input until dismissal. The simulation does not advance while it is open.
mod capture;
#[cfg(test)]
pub(crate) use capture::read as read_gallery;
mod net;
mod view;

use crate::{gpu::Gpu, scene::Camera, Platform};
use egui::{Color32, Context, RichText, TextureHandle};
use net::ResultState;
use serde_json::{json, Value};
use std::{
    sync::mpsc,
    time::{Duration, Instant},
};
use winit::window::Window;

pub struct Dialog {
    view: view::View,
    draft: Draft,
}

struct Draft {
    image: Option<(TextureHandle, Vec<u8>)>,
    metadata: Value,
    name: Option<String>,
    include_name: bool,
    include_image: bool,
    logs: (Option<Vec<u8>>, Option<Vec<u8>>),
    include_logs: bool,
    feature: bool,
    summary: String,
    description: String,
    status: String,
    request: Option<Value>,
    waiting: Option<Instant>,
    upload: Option<mpsc::Receiver<ResultState>>,
    done: bool,
    partial: bool,
}

impl Dialog {
    pub fn open(
        window: &Window,
        gpu: &mut Gpu,
        depth: &wgpu::Texture,
        cfg: &wgpu::SurfaceConfiguration,
        scene: (&str, Camera, f32, f32),
        name: Option<String>,
    ) -> Self {
        let (map, cam, hour, time) = scene;
        let view = view::View::new(window, gpu, cfg.format);
        let (w, h) = (cfg.width, cfg.height);
        let metadata = json!({"os":std::env::consts::OS, "resolution":[w,h], "map":map,
           "time":time,"hour":hour,"camera":{"target":cam.target.to_array(),"yaw":cam.yaw,"pitch":cam.pitch,"radius":cam.radius}});
        let image = if w as u64 * h as u64 <= 32 * 1024 * 1024 {
            let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Feedback frame"),
                size: depth.size(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: cfg.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            gpu.draw(&target, depth, &cam, hour, time);
            capture::read(gpu, &target).map(|s| {
                (
                    view.ctx
                        .load_texture("preview", s.preview, Default::default()),
                    s.jpeg,
                )
            })
        } else {
            None
        };
        let logs = crate::diagnostics::attachments();
        Self {
            view,
            draft: Draft {
                include_name: name.is_some(),
                name,
                include_image: image.is_some(),
                image,
                include_logs: logs.0.is_some() || logs.1.is_some(),
                logs,
                metadata,
                feature: false,
                summary: String::new(),
                description: String::new(),
                status: String::new(),
                request: None,
                waiting: None,
                upload: None,
                done: false,
                partial: false,
            },
        }
    }
    pub fn input(&mut self, window: &Window, event: &winit::event::WindowEvent) {
        let _ = self.view.input.on_window_event(window, event);
    }
    pub fn render(
        &mut self,
        window: &Window,
        gpu: &Gpu,
        frame: &wgpu::Texture,
        platform: &mut dyn Platform,
    ) -> bool {
        self.draft.poll(platform);
        self.view
            .draw(window, gpu, frame, |ctx| self.draft.show(ctx, platform))
    }
}

fn report_id() -> Option<String> {
    let mut id = [0u8; 16];
    getrandom::fill(&mut id).ok()?;
    Some(format!("{:032x}", u128::from_le_bytes(id)))
}

impl Draft {
    fn submit(&mut self, platform: &mut dyn Platform) {
        if self.include_name && self.name != platform.player_name() {
            self.finish(ResultState::Unverified);
            return;
        }
        if self.request.is_none() {
            let Some(id) = report_id() else {
                self.status = "Could not create a report ID.".into();
                return;
            };
            self.request = Some(json!({
                "clientReportId":id, "type":if self.feature {"feature"} else {"bug"},
                "summary":self.summary.trim(),"description":self.description.trim(),
                "gameVersion":env!("CARGO_PKG_VERSION"),"metadata":self.metadata,
            }));
        }
        if self.include_name {
            platform.request_ticket();
            self.waiting = Some(Instant::now());
            self.status = "Confirming account…".into();
        } else {
            self.start(None);
        }
    }
    fn start(&mut self, ticket: Option<String>) {
        let Some(body) = self.request.clone() else {
            return;
        };
        let jpeg = self
            .image
            .as_ref()
            .filter(|_| self.include_image)
            .map(|i| i.1.clone());
        let attachments = net::Attachments::selected(jpeg, &self.logs, self.include_logs);
        let (tx, rx) = mpsc::channel();
        self.upload = Some(rx);
        self.status = "Sending report…".into();
        std::thread::spawn(move || {
            let _ = tx.send(net::send(body, ticket, attachments));
        });
    }
    fn poll(&mut self, platform: &mut dyn Platform) {
        if let Some(start) = self.waiting {
            match platform.poll_ticket() {
                Some(Ok(ticket)) => {
                    self.waiting = None;
                    self.start(Some(ticket));
                }
                None if start.elapsed() < Duration::from_secs(12) => return,
                _ => {
                    self.waiting = None;
                    platform.cancel_ticket();
                    self.finish(ResultState::Unverified);
                }
            }
        }
        if let Some(rx) = &self.upload {
            let result = match rx.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Empty) => return,
                Err(_) => ResultState::Failed("No confirmation. Please retry."),
            };
            platform.cancel_ticket();
            self.upload = None;
            self.finish(result);
        }
    }
    fn finish(&mut self, result: ResultState) {
        self.status = match result {
            ResultState::Unverified => {
                if !self.partial {
                    self.include_name = false;
                    self.request = None;
                    "Account verification failed. Send anonymously or select your account to retry."
                        .into()
                } else {
                    "Report saved. Reconnect your account to retry attachments.".into()
                }
            }
            ResultState::Failed(text) => text.into(),
            ResultState::Complete(n) => {
                self.done = true;
                format!("Thank you! Report #{n} received.")
            }
            ResultState::Partial(n, missing) => {
                self.partial = true;
                format!("Report #{n} saved. Failed to upload {missing}. Retry or close.")
            }
        };
    }
    fn fields(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.feature, false, "Report a bug");
            ui.selectable_value(&mut self.feature, true, "Suggest a feature");
        });
        ui.label("Summary");
        ui.add(
            egui::TextEdit::singleline(&mut self.summary)
                .char_limit(160)
                .desired_width(f32::INFINITY)
                .hint_text("A short title"),
        );
        ui.label("Description");
        let hint = if self.feature {
            "What would you like to see?"
        } else {
            "What happened? How can we reproduce it?"
        };
        ui.add(
            egui::TextEdit::multiline(&mut self.description)
                .char_limit(4000)
                .desired_rows(if ui.ctx().screen_rect().height() < 540. {
                    3
                } else {
                    5
                })
                .desired_width(f32::INFINITY)
                .hint_text(hint),
        );
        if let Some((texture, _)) = &self.image {
            ui.horizontal_wrapped(|ui| {
                let size = texture.size_vec2();
                let height = if ui.ctx().screen_rect().height() < 540. {
                    60.
                } else {
                    85.
                };
                ui.image((texture.id(), size * (135. / size.x).min(height / size.y)));
                ui.checkbox(&mut self.include_image, "Include game screenshot");
            });
        } else {
            ui.label("Screenshot unavailable");
        }
        let log_label = match (&self.logs.0, &self.logs.1) {
            (Some(_), Some(_)) => Some("Include game logs from this and the previous session"),
            (Some(_), None) => Some("Include this session's game log"),
            (None, Some(_)) => Some("Include the previous session's game log"),
            (None, None) => None,
        };
        if let Some(label) = log_label {
            ui.checkbox(&mut self.include_logs, label);
            ui.small("Logs include recent actions, simulation details and errors.");
        } else {
            ui.label("Game logs unavailable");
        }
        if let Some(name) = &self.name {
            ui.checkbox(
                &mut self.include_name,
                format!("Include account ID and display name ({name})"),
            );
        }
        ui.small(format!("Sends to fantasyobserver.com with version {}, OS, resolution, scene, time and camera position. Leave out personal details.",env!("CARGO_PKG_VERSION")));
    }
    fn actions(&mut self, ui: &mut egui::Ui, platform: &mut dyn Platform, gold: Color32) -> bool {
        if self.waiting.is_some() || self.upload.is_some() {
            ui.spinner();
            return false;
        }
        if !self.done {
            let ready = !self.summary.trim().is_empty() && !self.description.trim().is_empty();
            let label = if self.partial {
                "Retry attachments"
            } else if self.request.is_some() {
                "Retry"
            } else if self.include_name {
                "Send report"
            } else {
                "Send anonymously"
            };
            let button = egui::Button::new(RichText::new(label).strong().color(Color32::BLACK))
                .fill(gold)
                .min_size(egui::vec2(120., 32.));
            if ui.add_enabled(ready, button).clicked() {
                self.submit(platform);
            }
        }
        ui.button(if self.done || self.partial {
            "Close"
        } else {
            "Cancel"
        })
        .clicked()
    }
    fn show(&mut self, ctx: &Context, platform: &mut dyn Platform) -> bool {
        let gold = Color32::from_rgb(255, 207, 117);
        let busy = self.waiting.is_some() || self.upload.is_some();
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !busy;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::from_rgb(4, 21, 27)))
            .show(ctx, |ui| {
                if let Some((image, _)) = &self.image {
                    ui.painter().image(
                        image.id(),
                        ui.max_rect(),
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                        Color32::from_gray(92),
                    );
                }
            });
        egui::Window::new("Feedback")
            .anchor(egui::Align2::CENTER_CENTER, [0., 0.])
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .fixed_size(egui::vec2(
                (ctx.screen_rect().width() - 46.).clamp(220., 530.),
                (ctx.screen_rect().height() - 54.).clamp(160., 630.),
            ))
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(Color32::from_rgb(8, 32, 39))
                    .inner_margin(18.),
            )
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10., 9.);
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(250, 243, 220));
                ui.heading(RichText::new("Fantasy Observer   /   Send feedback").color(gold));
                ui.separator();
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add_enabled_ui(self.request.is_none(), |ui| self.fields(ui));
                        if !self.status.is_empty() {
                            ui.colored_label(gold, &self.status);
                        }
                        close |= ui
                            .horizontal_wrapped(|ui| self.actions(ui, platform, gold))
                            .inner;
                    });
            });
        close
    }
}
#[test]
fn retries_use_opaque_ids() {
    let id = report_id().unwrap();
    assert_eq!(id.len(), 32);
    assert!(id.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_ne!(id, report_id().unwrap());
}
#[cfg(windows)]
#[test]
#[ignore = "Hidden-window GPU test on a Windows desktop"]
fn feedback_offscreen() -> Result<(), Box<dyn std::error::Error>> {
    use winit::{
        event_loop::EventLoopBuilder, platform::windows::EventLoopBuilderExtWindows,
        window::WindowBuilder,
    };
    struct Local;
    impl Platform for Local {}
    let events = EventLoopBuilder::new().with_any_thread(true).build()?;
    let (w, h) = (1277, 720);
    let window = WindowBuilder::new()
        .with_visible(false)
        .with_inner_size(winit::dpi::PhysicalSize::new(w, h))
        .build(&events)?;
    let terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut vale = crate::ford::meadow::Meadow::new(&terrain);
    vale.capture("vale_home");
    let instance = wgpu::Instance::default();
    let surface = instance.create_surface(&window)?;
    let mut gpu = pollster::block_on(Gpu::new(&instance, Some(&surface), terrain))?;
    let cfg = surface.get_default_config(&gpu.adapter, w, h).unwrap();
    let depth = gpu.texture(w, h, true);
    let color = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: depth.size(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: cfg.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    vale.render(&mut gpu, w, h);
    let mut dialog = Dialog::open(
        &window,
        &mut gpu,
        &depth,
        &cfg,
        ("Alder Vale", vale.surface_camera(), 12., 1.),
        Some("Playtester".into()),
    );
    assert!(dialog.draft.image.is_some());
    dialog.draft.logs = (Some(b"current".to_vec()), Some(b"previous".to_vec()));
    dialog.draft.include_logs = true;
    for _ in 0..5 {
        assert!(!dialog.render(&window, &gpu, &color, &mut Local));
    }
    let shot = capture::read(&gpu, &color).unwrap();
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/f9-review.jpg");
    std::fs::write(out, shot.jpeg)?;
    Ok(())
}
