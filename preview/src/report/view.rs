use crate::gpu::Gpu;
use egui_wgpu::{Renderer, ScreenDescriptor};
use wgpu::*;
use winit::window::Window;

pub(super) struct View {
    pub ctx: egui::Context,
    pub input: egui_winit::State,
    painter: Renderer,
}

impl View {
    pub fn new(window: &Window, gpu: &Gpu, format: TextureFormat) -> Self {
        let ctx = egui::Context::default();
        let input = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            window,
            Some(window.scale_factor() as f32),
            Some(gpu.device.limits().max_texture_dimension_2d as usize),
        );
        Self {
            ctx,
            input,
            painter: Renderer::new(&gpu.device, format, None, 1),
        }
    }
    pub fn draw(
        &mut self,
        window: &Window,
        gpu: &Gpu,
        frame: &Texture,
        dialog: impl FnOnce(&egui::Context) -> bool,
    ) -> bool {
        let mut close = false;
        let output = self.ctx.run(self.input.take_egui_input(window), |ctx| {
            close = dialog(ctx)
        });
        self.input
            .handle_platform_output(window, output.platform_output);
        let ppp = output.pixels_per_point;
        let screen = ScreenDescriptor {
            size_in_pixels: [frame.width(), frame.height()],
            pixels_per_point: ppp,
        };
        let jobs = self.ctx.tessellate(output.shapes, ppp);
        for (id, delta) in output.textures_delta.set {
            self.painter
                .update_texture(&gpu.device, &gpu.queue, id, &delta);
        }
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        let pending =
            self.painter
                .update_buffers(&gpu.device, &gpu.queue, &mut enc, &jobs, &screen);
        {
            let view = frame.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                label: Some("Player feedback"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            self.painter.render(&mut pass, &jobs, &screen);
        }
        gpu.queue.submit(pending.into_iter().chain([enc.finish()]));
        for id in output.textures_delta.free {
            self.painter.free_texture(&id);
        }
        close
    }
}
