use crate::scene::{Camera, Mesh};
use wgpu::{util::DeviceExt, *};
pub struct Gpu {
    pub device: Device,
    queue: Queue,
    vertices: Buffer,
    count: u32,
    pipeline: RenderPipeline,
    camera: Buffer,
    group: BindGroup,
    pub adapter: Adapter,
}
impl Gpu {
    pub async fn new(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
        mesh: Mesh,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                ..Default::default()
            })
            .await
            .ok_or("No compatible graphics adapter")?;
        let (device, queue) = adapter
            .request_device(&DeviceDescriptor::default(), None)
            .await
            .map_err(|e| e.to_string())?;
        let format = surface
            .map(|s| s.get_capabilities(&adapter).formats[0])
            .unwrap_or(TextureFormat::Rgba8UnormSrgb);
        let vertices = device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&mesh.0),
            usage: BufferUsages::VERTEX,
        });
        let camera = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shader = device.create_shader_module(include_wgsl!("view.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: "vs",
                buffers: &[VertexBufferLayout {
                    array_stride: 24,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3],
                }],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "fs",
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::Less,
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview: None,
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        Ok(Self {
            device,
            queue,
            vertices,
            count: mesh.0.len() as u32,
            pipeline,
            camera,
            group,
            adapter,
        })
    }
    pub fn texture(&self, w: u32, h: u32, depth: bool) -> Texture {
        self.device.create_texture(&TextureDescriptor {
            label: None,
            size: Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: if depth {
                TextureFormat::Depth32Float
            } else {
                TextureFormat::Rgba8UnormSrgb
            },
            usage: TextureUsages::RENDER_ATTACHMENT
                | if depth {
                    TextureUsages::empty()
                } else {
                    TextureUsages::COPY_SRC
                },
            view_formats: &[],
        })
    }
    pub fn draw(&self, target: &Texture, depth: &Texture, cam: &Camera) {
        let matrix = cam.matrix(target.width() as f32 / target.height() as f32);
        self.queue.write_buffer(
            &self.camera,
            0,
            bytemuck::cast_slice(&matrix.to_cols_array()),
        );
        let mut enc = self.device.create_command_encoder(&Default::default());
        {
            let color_view = target.create_view(&Default::default());
            let depth_view = depth.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &color_view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.54,
                            g: 0.77,
                            b: 0.89,
                            a: 1.,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.vertices.slice(..));
            pass.draw(0..self.count, 0..1);
        }
        self.queue.submit(Some(enc.finish()));
    }
    pub fn capture(
        &self,
        out: &std::path::Path,
        seed: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::{fs, time::Instant};
        fs::create_dir_all(out)?;
        let (w, h) = (1280, 720);
        let color = self.texture(w, h, false);
        let depth = self.texture(w, h, true);
        for (name, pose) in [
            ("overhead", Camera::overhead()),
            ("street", Camera::street()),
            ("preview", Camera::default()),
        ] {
            let mut times = vec![];
            for i in 0..13 {
                let now = Instant::now();
                self.draw(&color, &depth, &pose);
                self.device.poll(Maintain::Wait);
                if i >= 3 {
                    times.push(now.elapsed().as_secs_f64() * 1000.)
                }
            }
            let buf = self.device.create_buffer(&BufferDescriptor {
                label: None,
                size: (w * h * 4) as u64,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut enc = self.device.create_command_encoder(&Default::default());
            enc.copy_texture_to_buffer(
                color.as_image_copy(),
                ImageCopyBuffer {
                    buffer: &buf,
                    layout: ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(w * 4),
                        rows_per_image: None,
                    },
                },
                color.size(),
            );
            self.queue.submit(Some(enc.finish()));
            let (tx, rx) = std::sync::mpsc::channel();
            buf.slice(..).map_async(MapMode::Read, move |v| {
                let _ = tx.send(v);
            });
            self.device.poll(Maintain::Wait);
            rx.recv()??;
            let data = buf.slice(..).get_mapped_range();
            let path = out.join(format!("{name}.png"));
            let mut png = png::Encoder::new(fs::File::create(&path)?, w, h);
            png.set_color(png::ColorType::Rgba);
            {
                let mut writer = png.write_header()?;
                writer.write_image_data(&data)?;
                writer.finish()?;
            }
            let mut decoder = png::Decoder::new(fs::File::open(path)?).read_info()?;
            let mut pixels = vec![0; decoder.output_buffer_size()];
            let frame = decoder.next_frame(&mut pixels)?;
            if (frame.width, frame.height) != (w, h)
                || pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .filter(|p| p[..3] != pixels[..3])
                    .count()
                    < 10000
            {
                return Err("invalid or blank capture".into());
            }
            let info = self.adapter.get_info();
            let report = serde_json::json!({"seed":seed,"adapter":info.name,"backend":format!("{:?}",info.backend),"type":format!("{:?}",info.device_type),"driver":info.driver_info,"limits":format!("{:?}",self.adapter.limits()),"viewport":[w,h],"warmup":3,"synchronized_frame_ms":times,"triangles":self.count/3});
            fs::write(
                out.join(if name == "preview" {
                    "graphics.json".to_string()
                } else {
                    format!("{name}.json")
                }),
                serde_json::to_vec_pretty(&report)?,
            )?;
        }
        Ok(())
    }
}
