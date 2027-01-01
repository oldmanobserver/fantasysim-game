use crate::scene::{self, Camera, Cell};
use glam::{Mat4, Vec3};
use observer_content::Terrain;
use std::collections::BTreeMap;
mod instances;
mod quality;
mod visibility;
type Batch = (Buffer, u32);
fn upload(device: &Device, data: &[[f32; 6]]) -> Batch {
    (
        device.create_buffer_init(&util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(data),
            usage: BufferUsages::VERTEX,
        }),
        data.len() as u32,
    )
}

use wgpu::{util::DeviceExt, *};
fn stream_vertices(
    device: &Device,
    queue: &Queue,
    slot: &mut Option<Batch>,
    vertices: &[[f32; 6]],
) {
    let bytes = bytemuck::cast_slice(vertices);
    if bytes.is_empty() {
        if let Some((_, n)) = slot {
            *n = 0
        }
        return;
    }
    if slot
        .as_ref()
        .is_none_or(|(b, _)| b.size() < bytes.len() as u64)
    {
        *slot = Some((
            device.create_buffer(&BufferDescriptor {
                label: Some("East Ford dynamic"),
                size: (bytes.len().next_power_of_two() as u64).min(device.limits().max_buffer_size),
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            0,
        ));
    }
    let (b, n) = slot.as_mut().unwrap();
    queue.write_buffer(b, 0, bytes);
    *n = vertices.len() as u32;
}
// Keep text and interaction geometry native even when shading a large viewport.
struct SceneTarget {
    color: Texture,
    depth: Texture,
    group: BindGroup,
}
fn scene_size(w: u32, h: u32) -> (u32, u32) {
    let scale = (2560. * 1440. / (w as f64 * h as f64)).sqrt().min(1.);
    (
        (w as f64 * scale).round().max(1.) as u32,
        (h as f64 * scale).round().max(1.) as u32,
    )
}
// Rasterize light once per change to the buildings. The brightest vertex
// in each stamp wins so tessellation cannot make a lamp brighter.
// Squared integer offsets of a 27 x 27 footprint. Keep the exact
// transfer function and channel rounding, including the zero-energy rim.
static SPILL: std::sync::LazyLock<[[[u8; 3]; 339]; 4]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|key| {
        let color = [
            [109., 39., 6.],
            [233., 93., 18.],
            [218., 36., 27.],
            [19., 143., 174.],
        ][key];
        let radius = if key == 0 { 9 } else { 13 };
        std::array::from_fn(|r2| {
            let d2 = r2 as f32 / (radius * radius) as f32;
            let energy = (1. - d2).max(0.).powi(2) / (1. + 3.2 * d2);
            color.map(|c| (energy * c) as u8)
        })
    })
});
fn glow_map(mesh: &[[f32; 6]]) -> Vec<u8> {
    let mut pixels = vec![0u8; 768 * 768 * 4];
    let mut seen = std::collections::BTreeSet::new();
    for &[x, _, z, tag, g, b] in mesh {
        let window = tag == 0.035 && g == 0.12 && b == 0.145;
        let oil = (tag, g, b) == (1., 0.52, 0.088) || (tag, g, b) == (1., 0.60, 0.14);
        if !window && !oil && !(18.9..19.3).contains(&tag) {
            continue;
        }
        let (u, v) = (
            (x * 4. + 384.).round() as i32,
            (z * 4. + 384.).round() as i32,
        );
        let key = if window {
            0
        } else if tag > 19.15 {
            3
        } else if tag > 19.05 {
            2
        } else {
            1
        };
        if !seen.insert((u, v, key)) {
            continue;
        }
        let kernel = &SPILL[key];
        // Lanterns spill across a two-unit street. Window light stays
        // near the facade. Keep each source local to avoid full-map work.
        let radius = if window { 9 } else { 13 };
        for j in (v - radius).max(0)..=(v + radius).min(767) {
            for i in (u - radius).max(0)..=(u + radius).min(767) {
                let index = ((j * 768 + i) * 4) as usize;
                let ink = kernel[((i - u).pow(2) + (j - v).pow(2)) as usize];
                for k in 0..3 {
                    pixels[index + k] = pixels[index + k].max(ink[k]);
                }
            }
        }
    }
    pixels
}
#[test]
fn spill_is_local_and_independent_of_vertex_count() {
    let light = [0., 1., 0., 19., 1., 0.];
    let a = glow_map(&[light]);
    assert_eq!(a, glow_map(&[light; 30]));
    let c = 4 * (384 * 768 + 384);
    assert!(
        a[c] > a[c + 1] && a[c] > a[c + 16] && a[c + 16] > 0 && a[c + 40] > 0 && a[c + 52] == 0
    );
}
#[test]
fn lamp_light_crosses_street_but_window_light_does_not() {
    let lit = glow_map(&[[0., 1., 0., 1., 0.52, 0.088]]);
    let glass = glow_map(&[[0., 1., 0., 0.035, 0.12, 0.145]]);
    let c = 4 * (384 * 768 + 384);
    assert!(lit[c + 40] > 0 && glass[c + 40] == 0 && lit[c + 56] == 0);
}
pub struct Gpu {
    scale: Option<u32>,
    detail: [u8; 12],
    weather: f32,
    lighting: Option<Mat4>,
    scaled: Option<SceneTarget>,
    resolve: RenderPipeline,
    format: TextureFormat,
    pub vale: bool,
    pub vale_level: u16,
    pub altitude: Option<f32>,
    pub cutaway: bool,
    native_scene: bool,
    lamplight: Texture,
    pub grayscale: bool,
    layers: [Vec<instances::Layer>; 5],
    #[cfg(test)]
    plain_blocks: bool,
    bounds: [Vec<Option<visibility::Bounds>>; 5],
    buildings: visibility::Buildings,
    pub plants: crate::foliage::Foliage,
    pub plan: bool,
    pub prepare_ms: f64,
    actors_at: Option<f32>,
    reduced: bool,
    wind_time: Option<f32>,
    studio: Option<Batch>,
    board_surface: u32,
    pub gallery: u32,
    hud: Option<Batch>,
    pub device: Device,
    pub(crate) queue: Queue,
    tiles: BTreeMap<Cell, Batch>,
    recent: std::collections::VecDeque<(Cell, Batch)>,
    pub reuse: bool,
    pub hits: usize,
    pub generated: usize,
    density: usize,
    sky: Batch,
    terrain: Terrain,
    shadow: TextureView,
    caster: RenderPipeline,
    caster_group: BindGroup,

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
        terrain: Terrain,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: surface,
                power_preference: PowerPreference::HighPerformance,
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
        let sky = upload(
            &device,
            &[
                [-1., -1., 0., -2., 0., 0.],
                [3., -1., 0., -2., 0., 0.],
                [-1., 3., 0., -2., 0., 0.],
            ],
        );
        let camera = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 336,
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
                buffers: &[
                    VertexBufferLayout {
                        array_stride: 24,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &vertex_attr_array![0=>Float32x3,1=>Float32x3],
                    },
                    VertexBufferLayout {
                        array_stride: 48,
                        step_mode: VertexStepMode::Instance,
                        attributes: &vertex_attr_array![2=>Float32x4,3=>Float32x4,4=>Float32x4],
                    },
                ],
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
        let resolve = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Native viewport composite"),
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: "fullscreen",
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "resolve",
                targets: &[Some(format.into())],
            }),
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: CompareFunction::Always,
                stencil: Default::default(),
                bias: Default::default(),
            }),
        });
        let caster = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: "shadow",
                buffers: &[
                    VertexBufferLayout {
                        array_stride: 24,
                        step_mode: VertexStepMode::Vertex,
                        attributes: &vertex_attr_array![0=>Float32x3],
                    },
                    VertexBufferLayout {
                        array_stride: 48,
                        step_mode: VertexStepMode::Instance,
                        attributes: &vertex_attr_array![2=>Float32x4,3=>Float32x4,4=>Float32x4],
                    },
                ],
            },
            fragment: None,
            primitive: Default::default(),
            multisample: Default::default(),
            multiview: None,
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: CompareFunction::Less,
                stencil: Default::default(),
                bias: DepthBiasState {
                    constant: 2,
                    slope_scale: 1.6,
                    clamp: 0.,
                },
            }),
        });
        let caster_group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &caster.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        let shadow = device
            .create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d {
                    width: 2048,
                    height: 2048,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Depth32Float,
                usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let sampler = device.create_sampler(&SamplerDescriptor {
            compare: Some(CompareFunction::LessEqual),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let albedo = crate::paint::atlas(&device, &queue, &terrain.materials);
        let filter = device.create_sampler(&SamplerDescriptor {
            address_mode_u: AddressMode::Repeat,
            address_mode_v: AddressMode::Repeat,
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            ..Default::default()
        });
        let lamplight = device.create_texture(&TextureDescriptor {
            label: Some("Local spill from Alder Vale lights"),
            size: Extent3d {
                width: 768,
                height: 768,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8Unorm,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 5,
                    resource: BindingResource::TextureView(
                        &lamplight.create_view(&Default::default()),
                    ),
                },
                BindGroupEntry {
                    binding: 0,
                    resource: camera.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&shadow),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::TextureView(&albedo),
                },
                BindGroupEntry {
                    binding: 4,
                    resource: BindingResource::Sampler(&filter),
                },
            ],
        });
        Ok(Self {
            scale: None,
            detail: [2; 12],
            weather: 0.,
            resolve,
            format,
            scaled: None,
            lighting: None,
            plants: crate::foliage::Foliage::new(&device),
            plan: false,
            prepare_ms: 0.,
            actors_at: None,
            reduced: false,
            wind_time: None,
            vale: false,
            vale_level: 0,
            altitude: None,
            cutaway: false,
            lamplight,
            native_scene: std::env::var_os("OBSERVER_NATIVE").is_some(),
            grayscale: false,
            layers: Default::default(),
            #[cfg(test)]
            plain_blocks: false,
            bounds: Default::default(),
            buildings: Default::default(),
            hud: None,
            studio: None,
            board_surface: 0,
            gallery: 0,
            device,
            queue,
            terrain,
            sky,
            tiles: BTreeMap::new(),
            recent: Default::default(),
            reuse: true,
            hits: 0,
            generated: 0,
            density: 0,
            shadow,
            caster,
            caster_group,
            count: 0,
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
                    TextureUsages::TEXTURE_BINDING
                } else {
                    TextureUsages::COPY_SRC
                },
            view_formats: &[],
        })
    }

    pub fn board(&mut self, m: &scene::Mesh) {
        self.density = 1;
        self.gallery = 0;
        self.lighting = None;
        self.board_surface = visibility::surface_count(&m.0);
        self.studio = Some(upload(&self.device, &m.0));
    }
    pub fn layer(&mut self, index: usize, m: &scene::Mesh) {
        if index == 0 && !self.vale {
            self.buildings = Default::default();
        }
        if self.vale && index == 0 {
            if self.buildings.reuse(bytemuck::cast_slice(&m.0)) {
                return;
            }
            self.queue.write_texture(
                self.lamplight.as_image_copy(),
                &glow_map(&m.0),
                ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(768 * 4),
                    rows_per_image: None,
                },
                self.lamplight.size(),
            );
        }
        if index <= 1 {
            self.lighting = None;
        }
        // Keep complete triangles together. Split large neighborhoods before
        // rounding allocation sizes, including on adapters with a 256 MiB cap.
        let limit = self.device.limits().max_buffer_size.min(64 * 1024 * 1024) as usize;
        let chunk = limit / (3 * std::mem::size_of::<[f32; 6]>()) * 3;
        let indexed = self.vale && index <= 1;
        let chunk = if indexed { chunk.min(3 * 16384) } else { chunk };
        self.bounds[index].clear();
        let layer = &mut self.layers[index];
        let mut old = std::mem::take(layer).into_iter();
        for vertices in m.0.chunks(chunk) {
            self.bounds[index].push(if indexed {
                visibility::Bounds::new(vertices)
            } else {
                None
            });
            let instance = self.vale && index == 0;
            #[cfg(test)]
            let instance = instance && !self.plain_blocks;
            layer.push(instances::stream(
                &self.device,
                &self.queue,
                old.next(),
                vertices,
                instance,
            ));
        }
    }
    pub fn overlay(&mut self, vertices: &[[f32; 6]]) {
        stream_vertices(&self.device, &self.queue, &mut self.hud, vertices);
    }
    pub fn stats(&mut self, width: u32, height: u32, fps: Option<f32>) {
        self.hud = fps.map(|v| upload(&self.device, &crate::hud::panel(width, height, v)));
    }
    pub fn set_row(&mut self, row: Option<&observer_content::cottage::Row>, mark: Option<usize>) {
        self.density = 0;
        if let Some(r) = row {
            self.plants.workshop(r, self.terrain.vegetation.seed);
        }
        self.vale = false;
        self.layers = Default::default();
        self.bounds = Default::default();
        self.buildings = Default::default();
        self.studio = row.map(|r| upload(&self.device, &crate::cottage::build(r, mark).0));
        self.gallery = 0;
    }
    pub fn pose(&self, i: usize) -> Camera {
        crate::village::pose(&self.terrain, i)
    }
    pub fn tour(&self, time: f32) -> (Camera, f32) {
        crate::village::tour(&self.terrain, time)
    }
    pub fn hour(&self) -> f32 {
        self.terrain.valley.hour
    }
    fn stream(&mut self, (x, z): Cell) {
        self.hits = 0;
        self.generated = 0;
        // Recover incoming cells before expiring outgoing ones. The active ring
        // stays exactly 5x5 and only immutable meshes enter the return cache.
        for i in x - 2..=x + 2 {
            for j in z - 2..=z + 2 {
                let cell = (i, j);
                if self.tiles.contains_key(&cell) {
                    continue;
                }
                let batch = if let Some(k) = self.recent.iter().position(|(id, _)| *id == cell) {
                    self.hits += 1;
                    self.recent.remove(k).unwrap().1
                } else {
                    self.generated += 1;
                    upload(&self.device, &scene::build(&self.terrain, cell).0)
                };
                self.tiles.insert(cell, batch);
            }
        }
        let mut bytes: u64 = self.recent.iter().map(|(_, b)| b.0.size()).sum();
        for (cell, batch) in self
            .tiles
            .extract_if(.., |&(i, j), _| (i - x).abs() > 2 || (j - z).abs() > 2)
        {
            if self.reuse {
                bytes += batch.0.size();
                self.recent.push_back((cell, batch));
                while self.recent.len() > 25 || bytes > 16 * 1024 * 1024 {
                    bytes -= self.recent.pop_front().unwrap().1 .0.size();
                }
            }
        }
        self.count = self.tiles.values().map(|b| b.1).sum();
    }
    pub fn district_scene(&mut self, n: usize) {
        self.gallery = 0;
        self.density = n;
        let mesh = crate::density::layout(&self.terrain, n);
        self.vale = false;
        self.layers = Default::default();
        self.bounds = Default::default();
        self.buildings = Default::default();
        self.studio = Some(upload(&self.device, &mesh.0));
    }
    pub fn district_config(&self) -> (u32, [usize; 4]) {
        (self.terrain.seed, self.terrain.validation.households)
    }
    pub fn reset_site(&mut self, reduced: bool) {
        self.set_row(None, None);
        self.tiles.clear();
        self.recent.clear();
        self.plants.evict();
        self.plants.wind = true;
        self.wind_time = None;
        self.actors_at = None;
        self.plan = false;
        self.reduced = reduced;
    }
    pub fn resident_bytes(&self) -> u64 {
        self.tiles
            .values()
            .chain(self.recent.iter().map(|(_, b)| b))
            .map(|b| b.0.size())
            .sum()
    }
    fn resize_scene(&mut self, w: u32, h: u32) {
        if self
            .scaled
            .as_ref()
            .is_some_and(|t| t.color.width() == w && t.color.height() == h)
        {
            return;
        }
        let color = self.device.create_texture(&TextureDescriptor {
            label: Some("Alder Vale scene"),
            size: Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: self.format,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let depth = self.texture(w, h, true);
        let group = self.device.create_bind_group(&BindGroupDescriptor {
            label: Some("Alder Vale composite"),
            layout: &self.resolve.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 3,
                    resource: self.camera.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(&depth.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&color.create_view(&Default::default())),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&self.device.create_sampler(
                        &SamplerDescriptor {
                            mag_filter: FilterMode::Linear,
                            min_filter: FilterMode::Linear,
                            ..Default::default()
                        },
                    )),
                },
            ],
        });
        self.scaled = Some(SceneTarget {
            color,
            group,
            depth,
        });
    }
    pub fn draw(&mut self, target: &Texture, depth: &Texture, cam: &Camera, hour: f32, time: f32) {
        let start = std::time::Instant::now();
        let studio = self.studio.is_some();
        let (eye, vp) = cam.project_world(
            &self.terrain,
            target.width() as f32 / target.height() as f32,
            studio,
            self.vale && self.altitude.is_some(),
        );
        if let Some((_, count)) = &self.studio {
            self.count = *count
                + self
                    .layers
                    .iter()
                    .flatten()
                    .map(|((_, n), _)| n)
                    .sum::<u32>();
        } else {
            self.stream(scene::cell(eye));
        }
        if self.density == 0 {
            self.count +=
                3 * self
                    .plants
                    .update(&self.device, &self.queue, &self.terrain, eye, studio);
        }
        let moving = if !studio && self.gallery == 0 {
            let mesh = crate::village::moving(&self.terrain, self.actors_at.unwrap_or(time), eye);
            self.count += mesh.0.len() as u32;
            (!mesh.0.is_empty()).then(|| upload(&self.device, &mesh.0))
        } else {
            None
        };
        let hour = if self.vale && hour < 6. {
            24. - hour
        } else {
            hour
        };
        let a = (hour.min(18.) - 6.) * std::f32::consts::PI / 12.;
        let sun = Vec3::new(a.cos(), 0.12 + a.sin(), 0.42).normalize();
        let center = if studio {
            cam.target
        } else {
            eye + (cam.target - eye) * 0.66
        };
        let span = if studio {
            (cam.radius * 0.85).clamp(18., 84.)
        } else {
            46.
        };
        let span = if self.vale {
            span * [0.55, 0.75, 1., 1.4][self.detail[1] as usize]
        } else {
            span
        };
        let light = Mat4::orthographic_rh(-span, span, -span, span, 1., 200.)
            * Mat4::look_at_rh(center + sun * 95., center, Vec3::Y);
        let mut data = [0f32; 84];
        data[68..80].copy_from_slice(&self.detail.map(f32::from));
        data[80] = self.weather;
        data[81] = f32::from(self.cutaway);
        if self.vale {
            if let Some(y) = self.altitude {
                data[64..68].copy_from_slice(&cam.target.extend(y).to_array());
            } else {
                data[67] = 500.;
            }
        }
        data[60] = if self.plants.wind {
            self.terrain.vegetation.wind
        } else {
            0.
        };
        data[61] = self.wind_time.unwrap_or(time);
        data[62] = if self.plan && !studio { 1. } else { 0. };
        data[63] = if self.reduced { 1. } else { 0. };
        data[..16].copy_from_slice(&vp.to_cols_array());
        data[16..32].copy_from_slice(&light.to_cols_array());
        data[32..48].copy_from_slice(&vp.inverse().to_cols_array());
        data[48..52].copy_from_slice(&eye.extend(time).to_array());
        data[52..56].copy_from_slice(&sun.extend(hour).to_array());
        data[56..60].copy_from_slice(&[
            self.terrain.seed as f32 * 0.13,
            self.terrain.valley.river_width_m * 0.5,
            if self.vale {
                self.vale_level as f32
            } else {
                self.terrain.valley.flow_mps
            },
            if self.vale {
                if self.grayscale {
                    -3.
                } else {
                    -2.
                }
            } else if studio && self.gallery == 0 {
                -1.
            } else {
                self.gallery as f32
            },
        ]);
        self.queue
            .write_buffer(&self.camera, 0, bytemuck::cast_slice(&data));
        self.prepare_ms = start.elapsed().as_secs_f64() * 1000.;
        let mut enc = self.device.create_command_encoder(&Default::default());
        let (w, h) = if self.native_scene {
            (target.width(), target.height())
        } else if let Some(scale) = self.scale {
            quality::scaled_size(target.width(), target.height(), scale)
        } else {
            scene_size(target.width(), target.height())
        };
        if self.vale {
            self.resize_scene(w, h);
        } else {
            self.scaled = None;
        }
        if !self.reduced && (!self.vale || (self.detail[0] > 0 && self.lighting != Some(light))) {
            self.lighting = self.vale.then_some(light);
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &self.shadow,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.caster);
            pass.set_bind_group(0, &self.caster_group, &[]);
            pass.set_vertex_buffer(1, self.plants.identity.slice(..));
            for (batch, plan) in self
                .tiles
                .values()
                .filter(|_| !studio)
                .chain(self.studio.iter())
                .map(|b| (b, None))
                .chain(
                    self.layers[..if self.vale { 2 } else { 4 }]
                        .iter()
                        .flatten()
                        .map(|(b, p)| (b, p.as_ref())),
                )
                .chain(moving.iter().map(|b| (b, None)))
            {
                instances::draw(&mut pass, &self.plants.identity, batch, plan);
            }
            if self.gallery == 0 && self.density == 0 {
                self.plants.draw(&mut pass);
            }
        }
        {
            let (target, depth) = self
                .scaled
                .as_ref()
                .map_or((target, depth), |t| (&t.color, &t.depth));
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
                        store: if self.scaled.is_some() {
                            StoreOp::Store
                        } else {
                            StoreOp::Discard
                        },
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(1, self.plants.identity.slice(..));
            // The color pass would discard the buried suffix. Shadows still
            // receive the complete board, including during the descent.
            if let Some((buffer, count)) = self.studio.as_ref().filter(|_| self.gallery == 0) {
                let visible = if self.vale && (0.0..100.).contains(&data[67]) {
                    self.board_surface
                } else {
                    *count
                };
                pass.set_vertex_buffer(0, buffer.slice(..));
                pass.draw(0..visible, 0..1);
            }
            for (batch, plan) in self
                .tiles
                .values()
                .filter(|_| !studio)
                .map(|b| (b, None))
                .chain(
                    self.layers
                        .iter()
                        .flatten()
                        .zip(self.bounds.iter().flatten())
                        .filter_map(|(batch, bounds)| {
                            bounds
                                .as_ref()
                                .is_none_or(|b| b.exposed(data[67]) && b.visible(vp))
                                .then_some((&batch.0, batch.1.as_ref()))
                        }),
                )
                .chain(moving.iter().map(|b| (b, None)))
                .filter(|_| self.gallery == 0)
                .chain(std::iter::once((&self.sky, None)))
                .chain(
                    self.hud
                        .iter()
                        .filter(|_| self.scaled.is_none())
                        .map(|b| (b, None)),
                )
            {
                instances::draw(&mut pass, &self.plants.identity, batch, plan);
            }
            if self.gallery == 0 && self.density == 0 {
                self.plants.draw(&mut pass);
            }
        }
        if let Some(layer) = &self.scaled {
            let color = target.create_view(&Default::default());
            let z = depth.create_view(&Default::default());
            let mut pass = enc.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &color,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::BLACK),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: &z,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.),
                        store: StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            pass.set_pipeline(&self.resolve);
            pass.set_bind_group(0, &layer.group, &[]);
            pass.draw(0..3, 0..1);
            if let Some((hud, n)) = &self.hud {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.group, &[]);
                pass.set_vertex_buffer(1, self.plants.identity.slice(..));
                pass.set_vertex_buffer(0, hud.slice(..));
                pass.draw(0..*n, 0..1);
            }
        }
        self.queue.submit(Some(enc.finish()));
    }
    pub(crate) fn save_frame(
        &self,
        color: &Texture,
        out: &std::path::Path,
        name: &str,
    ) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        use std::fs;
        let (w, h) = (color.width(), color.height());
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
        Ok(pixels)
    }
    pub fn capture(
        &mut self,
        out: &std::path::Path,
        seed: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        use std::{fs, time::Instant};
        fs::create_dir_all(out)?;
        let targets = [(1280, 720), (1920, 1080), (3840, 2160)]
            .map(|(w, h)| (w, h, self.texture(w, h, false), self.texture(w, h, true)));

        let hour = self.hour();
        let mut row =
            observer_content::cottage::Row::new(&self.terrain.cottage, &self.terrain.materials);
        row.validate()?;
        let mut rerolled: Option<Vec<u8>> = None;
        let mut original: Option<Vec<u8>> = None;
        fs::write(
            out.join("route.json"),
            serde_json::to_vec_pretty(&crate::route::audit(&self.terrain)?)?,
        )?;
        let mut baseline = None::<Vec<u8>>;
        let mut metrics = serde_json::Map::new();
        let mut reference = Vec::<[f64; 3]>::new();
        let mut vegetation = serde_json::Map::new();
        vegetation.insert(
            "clearance".into(),
            crate::foliage::audit(&self.terrain, &row)?,
        );
        let mut meadow = Vec::new();
        let mut near = 0;
        let mut distant = None::<Vec<u8>>;
        let mut evidence = std::collections::BTreeMap::<&str, Vec<u8>>::new();
        let mut frames = Vec::new();
        for (i, name) in crate::village::NAMES.into_iter().enumerate() {
            frames.push((
                name,
                self.pose(i),
                match i {
                    5 => 18.,
                    6 => 22.,
                    _ => 14.,
                },
                0.,
            ));
        }
        frames.extend([
            ("stride", self.pose(5), 18., 0.37),
            ("sails", self.pose(1), 14., 0.94),
            ("evening", self.pose(4), 18.4, 0.),
            ("lamps", self.pose(4), 22., 0.),
            ("grass", self.pose(7), 14., 0.),
            ("unload", Camera::crossing(230.), 14., 0.),
            ("restored", self.pose(0), 14., 0.),
        ]);
        frames.extend([
            ("districts", crate::density::view(), 14., 0.),
            ("preview", Camera::default(), hour, 0.),
            ("overhead", Camera::overhead(), hour, 0.),
            ("street", Camera::street(), hour, 0.),
            (
                "morning",
                Camera::default(),
                if hour < 11. { 15. } else { 8. },
                0.,
            ),
            (
                "sunset",
                Camera::default(),
                if hour > 17. { 13. } else { 17.7 },
                0.,
            ),
            ("flow", Camera::default(), hour, 0.55),
            ("boundary_before", Camera::crossing(15.95), hour, 0.),
            ("boundary_after", Camera::crossing(16.05), hour, 0.),
            ("away", Camera::crossing(115.), hour, 0.),
            ("return", Camera::default(), hour, 0.),
            ("detail", Camera::detail(), hour, 0.),
            ("paint_0", Camera::default(), 12., 0.),
            ("paint_90", Camera::default(), 12., 0.),
            ("paint_180", Camera::default(), 12., 0.),
            ("paint_270", Camera::default(), 12., 0.),
            ("paint_far", Camera::default(), 12., 0.),
            ("paint_shift", Camera::default(), 12., 0.),
            ("bridge", crate::route::view(0), 14., 0.),
            ("approach", crate::route::view(1), 12., 0.),
            ("farm", crate::route::view(2), 15., 0.),
            ("alignment", crate::route::view(3), 13., 0.),
            ("variants", crate::cottage::camera(5, 5), 14., 0.),
            ("cottages", crate::cottage::camera(5, 4), 13., 0.),
            ("plots", crate::cottage::camera(5, 1), 12., 0.),
            ("porch", crate::cottage::camera(5, 2), 14., 0.),
            ("mounted", crate::cottage::camera(5, 3), 12., 0.),
            ("dusk", crate::cottage::camera(5, 0), 17.8, 0.),
            ("locked", crate::cottage::camera(5, 0), 14., 0.),
            ("rerolled", crate::cottage::camera(5, 0), 14., 0.),
            ("reloaded", crate::cottage::camera(5, 0), 14., 0.),
            ("garden", crate::cottage::camera(5, 7), 14., 0.),
            ("meadow", crate::cottage::camera(5, 6), 14., 0.),
            ("gust", crate::cottage::camera(5, 6), 14., 1.3),
            ("distance", crate::cottage::camera(5, 4), 14., 0.),
            ("calm", crate::cottage::camera(5, 6), 14., 0.),
            ("calm_later", crate::cottage::camera(5, 6), 14., 1.3),
        ]);
        let mut trial = crate::ford::Game::new(&self.terrain);
        let interaction = trial.benchmark(self, &targets[1].2, &targets[1].3)?;
        fs::write(
            out.join("interaction.json"),
            serde_json::to_vec_pretty(&interaction)?,
        )?;
        self.set_row(None, None);
        self.hud = None;
        let mut first = crate::ford::Game::new(&self.terrain);
        let first_names = [
            "expedition",
            "families",
            "arrival",
            "camp",
            "junction",
            "connected",
            "closed",
            "zoning",
            "works",
            "disruption",
            "market_day",
            "household_view",
            "growth",
        ];
        let mut vale = crate::ford::meadow::Meadow::new(&self.terrain);
        let timing = vale.benchmark(self, &targets[1].2, &targets[1].3)?;
        fs::write(
            out.join("alder-interaction.json"),
            serde_json::to_vec_pretty(&timing)?,
        )?;
        self.set_row(None, None);
        self.hud = None;
        let meadow_names = [
            "wilds",
            "blueprint",
            "neighborhood",
            "scale_view",
            "farmstead",
            "yards",
            "campus",
            "working_plan",
            "worker",
            "shopping",
            "freight",
            "closure",
            "supplied",
            "free_surface",
            "free_mine",
            "free_copperdeep",
            "free_boughs",
            "free_canopy",
            "free_loft",
            "lantern_day",
            "lantern_food",
            "lantern_night",
            "lantern_trade",
            "lantern_cargo",
            "lantern_utilities",
            "breach_castle",
            "breach_loft",
            "breach_party",
            "breach_defense",
            "breach_plan",
            "vale_overlook",
            "vale_finance",
            "vale_services",
            "vale_guild_preview",
            "vale_ambitions",
            "vale_society",
            "vale_banking",
            "vale_landmarks",
            "vale_legacy",
            "vale_diplomacy",
            "vale_seasons",
            "vale_crises",
            "vale_politics",
            "vale_objectives",
            "vale_peoples",
            "vale_magic",
            "vale_festival_rites",
            "vale_neighbors",
            "vale_allies",
            "vale_frontier",
            "vale_production",
            "vale_regional",
            "vale_enterprises",
            "vale_budgets",
            "vale_cycles",
            "vale_households",
            "vale_population",
            "vale_families",
            "vale_housing",
            "vale_careers",
            "vale_home",
            "vale_keys",
            "vale_roofcraft",
            "vale_landforms",
            "vale_survey",
            "vale_story",
            "vale_captions",
            "vale_tutorial",
            "vale_open_camera",
            "vale_open_focus",
            "vale_open_roster",
            "vale_open_journal",
            "vale_open_grove",
            "vale_open_hall",
            "vale_open_canopy",
            "vale_open_school",
            "vale_open_accounts",
            "vale_open_politics",
            "vale_open_skyball",
            "vale_homes_bright",
            "vale_homes_dim",
            "vale_choose_races",
            "vale_lesson",
            "vale_elf_market",
            "vale_dwarf_forge",
            "vale_farm_drag",
            "vale_civic_style",
            "vale_clinic",
            "vale_wait",
            "vale_signatures",
            "vale_clinic_bonus",
            "vale_visit",
            "vale_haven",
            "vale_copperroad",
            "vale_ruins",
            "vale_lives",
            "vale_freehand",
            "vale_advice",
            "vale_chapters",
            "vale_recap",
            "vale_owners",
            "vale_swaps",
            "vale_delivery",
            "vale_compare",
            "vale_profit",
            "vale_patrols",
            "vale_practice",
            "vale_relics",
            "vale_inside",
            "vale_descent",
            "vale_ascent",
            "vale_skyline",
            "vale_treetop",
            "vale_headframe",
            "vale_mine_lesson",
            "vale_canopy_lesson",
            "vale_budget",
            "vale_preview_tax",
            "vale_goals_guide",
            "vale_towns_guide",
            "vale_venues",
            "vale_skyball",
            "vale_drake",
            "vale_craft",
            "vale_rune",
            "vale_moonbow",
            "vale_graduate",
            "vale_open_vote_test",
            "vale_open_crossing",
            "vale_open_branch",
            "vale_open_health",
            "vale_open_arena_place",
            "vale_open_arena_done",
            "vale_open_next",
            "vale_open_revisit",
            "vale_waterfront",
            "vale_digs",
            "vale_grove",
            "vale_advisors",
            "vale_leases",
            "vale_wealth",
            "vale_justice",
            "vale_competition",
            "vale_hearings",
            "vale_alerts",
            "vale_campaign",
            "vale_ages",
            "vale_journals",
            "vale_wonders",
            "vale_lane",
            "vale_court",
            "vale_festival",
            "vale_neighbors_walk",
            "vale_neighbors_later",
            "vale_planting",
            "vale_quay",
            "vale_banks",
            "vale_capital",
            "vale_spires",
            "vale_mill",
            "vale_moonbridge",
            "vale_market",
            "vale_lanterns",
            "vale_plan",
            "vale_evening",
            "vale_dusk",
            "creator_quay",
            "vale_hill",
            "vale_walk00",
            "vale_walk01",
            "vale_walk02",
            "vale_walk03",
            "vale_walk04",
            "vale_walk05",
            "vale_walk06",
            "vale_walk07",
            "vale_walk08",
            "vale_walk09",
            "vale_walk10",
            "vale_walk11",
            "vale_walk12",
            "vale_walk13",
            "vale_walk14",
            "vale_walk15",
            "vale_walk16",
            "vale_walk17",
            "vale_walk18",
            "vale_walk19",
            "vale_return",
            "vale_heir",
            "vale_gables",
            "vale_faces",
            "vale_pasture",
            "vale_ride",
            "creator_rules",
            "creator_access",
            "creator_share",
            "history_family",
            "history_museum",
            "history_realms",
            "tier_surface",
            "tier_mine",
            "tier_upstairs",
            "tier_canopy",
            "tier_seam",
            "tier_crowd",
            "vale_community",
            "vale_stoneworks",
            "vale_woodcraft",
        ];
        for name in first_names.into_iter().chain(meadow_names) {
            frames.push((
                name,
                self.pose(0),
                match name {
                    "vale_return" => 19.6,
                    n if n.starts_with("vale_walk") || matches!(n, "vale_hill" | "vale_heir") => {
                        12.
                    }
                    "lantern_night" => 20.,
                    "vale_evening" | "vale_lanterns" | "vale_festival" | "vale_moonbridge" => 19.6,
                    "vale_dusk" => 19.2,
                    "vale_lane" | "vale_overlook" | "vale_market" | "vale_banks" | "vale_plan"
                    | "creator_quay" | "vale_gables" | "vale_faces" | "vale_pasture"
                    | "vale_ride" | "vale_court" | "vale_capital" | "vale_spires" | "vale_mill" => {
                        10.
                    }
                    _ => 8.,
                },
                0.,
            ));
        }
        frames.rotate_right(first_names.len() + meadow_names.len());
        for (name, mut pose, hour, time) in frames {
            let full = name.starts_with("vale_walk")
                || matches!(
                    name,
                    "vale_lane"
                        | "vale_dusk"
                        | "vale_market"
                        | "vale_lanterns"
                        | "creator_quay"
                        | "vale_gables"
                        | "vale_faces"
                        | "vale_pasture"
                        | "vale_ride"
                        | "vale_banks"
                        | "vale_hill"
                        | "vale_return"
                        | "vale_heir"
                        | "lantern_cargo"
                        | "free_copperdeep"
                        | "free_boughs"
                        | "vale_capital"
                        | "vale_spires"
                        | "vale_mill"
                        | "vale_moonbridge"
                        | "vale_court"
                        | "vale_festival"
                        | "vale_overlook"
                        | "vale_plan"
                        | "lane"
                        | "night"
                        | "walkers"
                        | "stride"
                        | "mill"
                        | "sails"
                );
            let (w, h, ref color, ref depth) = targets[if name == "vale_overlook" {
                2
            } else {
                usize::from(full)
            }];
            if name == "districts" {
                self.district_scene(4)
            } else if name == "preview" {
                self.set_row(None, None)
            }
            if name == "village" {
                self.set_row(None, None);
                self.hud = None;
            }
            if meadow_names.contains(&name) {
                if name == "wilds" {
                    self.set_row(None, None);
                    self.hud = None;
                }
                vale.capture(name);
                if name == "vale_overlook" {
                    let original = vale.camera;
                    let native = self.native_scene;
                    self.native_scene = true;
                    let mut samples = Vec::new();
                    for frame in 0..68 {
                        let start = Instant::now();
                        let t = frame as f32 / 67.;
                        vale.camera.yaw = original.yaw + t * 1.35;
                        vale.camera.pitch = original.pitch - t * 0.16;
                        vale.camera.radius = original.radius * (1. - 0.78 * t);
                        vale.render(self, w, h);
                        self.draw(color, depth, &vale.surface_camera(), 10., t);
                        self.device.poll(Maintain::Wait);
                        if frame >= 4 {
                            samples.push(start.elapsed().as_secs_f64() * 1000.);
                        }
                    }
                    let mut sorted = samples.clone();
                    sorted.sort_by(f64::total_cmp);
                    fs::write(
                        out.join("native-orbit.json"),
                        serde_json::to_vec_pretty(&serde_json::json!({
                          "width":w,"height":h,"synchronized_ms":samples,"median_ms":(sorted[31]+sorted[32])/2.,
                          "p95_ms":sorted[60],"max_ms":sorted[63],"mean_fps":64000./samples.iter().sum::<f64>()
                        }))?,
                    )?;
                    self.native_scene = native;
                    vale.camera = original;
                }
                vale.render(self, w, h);
                pose = vale.surface_camera();
            }
            if first_names.contains(&name) {
                first.capture(name);
                first.render(self, w, h);
                pose = first.camera;
                if name == "connected" && !first.town.connected()
                    || name == "closed" && first.town.connected()
                    || name == "disruption"
                        && !first
                            .town
                            .city
                            .shipment
                            .as_ref()
                            .is_some_and(|d| d.blocked && d.loaded)
                    || name == "market_day" && first.town.city.loads != 1
                    || name == "growth" && first.town.city.families.iter().any(|h| h.home.is_none())
                {
                    return Err("map access regression".into());
                }
            }
            self.plan = name == "planning";
            if name == "unload" {
                self.tiles.clear();
                self.recent.clear();
            }
            // Freeze plants for the independent water and lighting comparisons.
            self.actors_at = Some(if meadow_names.contains(&name) {
                vale.time()
            } else if matches!(name, "stride" | "sails") {
                time
            } else {
                0.
            });
            self.wind_time = Some(if matches!(name, "gust" | "calm_later") {
                1.3
            } else {
                0.
            });
            self.plants.wind = !name.starts_with("calm");
            if name == "variants" {
                self.set_row(Some(&crate::cottage::comparison(&row, 5)), None);
            }
            if name == "cottages" {
                self.set_row(Some(&row), None);
            }
            if name == "rerolled" {
                let prior = row.clone();
                row.plots[5].locked = true;
                row.plots[5].reroll();
                if prior.plots[5].anchors() != row.plots[5].anchors()
                    || prior.plots[5].footprint_cm != row.plots[5].footprint_cm
                    || prior
                        .plots
                        .iter()
                        .enumerate()
                        .any(|(i, h)| i != 5 && row.plots[i] != *h)
                {
                    return Err("structural anchor or neighbor moved".into());
                }
                row.save(out, 5)?;
                fs::write(
                    out.join("cottage-check.json"),
                    serde_json::to_vec_pretty(
                        &serde_json::json!({"before":prior.plots[5],"after":row.plots[5],"anchors_cm":row.plots[5].anchors(),"changed_anchors":0,"rejected_seeds":row.rejected,"fallback_count":row.fallback_count,"plots":12}),
                    )?,
                )?;
                self.set_row(Some(&row), None);
            }
            if name == "reloaded" {
                let restored = row.reload(out)?;
                if restored.row != row || restored.slot != 5 {
                    return Err("preset drift".into());
                }
                self.set_row(Some(&restored.row), None);
            }
            self.gallery = match name {
                "paint_0" => 1,
                "paint_90" => 2,
                "paint_180" => 3,
                "paint_270" => 4,
                "paint_far" => 5,
                "paint_shift" => 6,
                _ => 0,
            };
            let eye = pose
                .project(&self.terrain, w as f32 / h as f32, self.studio.is_some())
                .0;
            let mut times = vec![];
            for i in 0..if matches!(
                name,
                "preview" | "overhead" | "street" | "vale_overlook" | "vale_lane"
            ) {
                13
            } else {
                4
            } {
                let now = Instant::now();
                self.draw(
                    color,
                    depth,
                    &pose,
                    hour,
                    if meadow_names.contains(&name) {
                        vale.time()
                    } else if matches!(name, "stride" | "sails") {
                        0.
                    } else {
                        time
                    },
                );
                self.device.poll(Maintain::Wait);
                if i >= 3 {
                    times.push(now.elapsed().as_secs_f64() * 1000.)
                }
            }
            let origin_present = self.tiles.contains_key(&(0, 0));
            if self.studio.is_none() && self.tiles.len() != 25
                || (name == "away" && origin_present)
                || (name == "return" && !origin_present)
                || (name == "boundary_before" && scene::cell(eye) != (0, 0))
                || (name == "boundary_after" && scene::cell(eye) != (0, 1))
            {
                return Err(format!("streaming invariant failed at {name}").into());
            }
            let pixels = self.save_frame(color, out, name)?;
            if self.gallery > 0 {
                let mut averages = vec![];
                for col in 0..3 {
                    let mut total = [0u64; 3];
                    let mut low = 255;
                    let mut high = 0;
                    for y in 160..560 {
                        for x in 14 + col * 426..414 + col * 426 {
                            let offset = (y * 1280 + x) * 4;
                            for i in 0..3 {
                                total[i] += pixels[offset + i] as u64;
                            }
                            low = low.min(pixels[offset]);
                            high = high.max(pixels[offset]);
                        }
                    }
                    if high - low < 5 {
                        return Err(format!("flat swatch {col} in {name}").into());
                    }
                    averages.push(total.map(|v| v as f64 / 160000.));
                }
                if self.gallery == 1 {
                    reference = averages.clone();
                }
                if self.gallery <= 4 {
                    let drift = averages
                        .iter()
                        .flatten()
                        .zip(reference.iter().flatten())
                        .map(|(a, b)| (a - b).abs())
                        .fold(0.0, f64::max);
                    if drift > 2.0 {
                        return Err(format!("rotation color drift: {name} {drift}").into());
                    }
                    metrics.insert(format!("{name}_max_drift"), serde_json::json!(drift));
                }
                metrics.insert(format!("{name}_rgb"), serde_json::json!(averages));
                if self.gallery == 5 {
                    distant = Some(pixels.clone());
                }
                if self.gallery == 6 {
                    let diff = distant
                        .as_ref()
                        .unwrap()
                        .iter()
                        .zip(&pixels)
                        .map(|(a, b)| a.abs_diff(*b) as u64)
                        .sum::<u64>() as f64
                        / (w * h * 3) as f64;
                    metrics.insert("far_mean_abs_rgb".into(), serde_json::json!(diff));
                    if diff > 6. {
                        return Err(format!("excessive distant variation {diff}").into());
                    }
                }
            }
            if matches!(
                name,
                "meadow"
                    | "distance"
                    | "garden"
                    | "gust"
                    | "calm"
                    | "calm_later"
                    | "preview"
                    | "street"
                    | "overhead"
                    | "porch"
                    | "mounted"
            ) {
                vegetation.insert(name.into(), self.plants.report());
            }
            if name == "meadow" || name == "calm" {
                meadow = pixels.clone();
                near = self.plants.counts[..8].iter().sum::<u32>();
            }
            if name == "distance" {
                let n = self.plants.counts[..8].iter().sum::<u32>();
                if (self.terrain.vegetation.detail_m <= 26. && n >= near)
                    || self.plants.counts[8..].iter().sum::<u32>() == 0
                {
                    return Err("vegetation LOD did not change".into());
                }
            }
            if name == "gust" || name == "calm_later" {
                let changed = meadow
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(pixels.as_chunks::<4>().0)
                    .filter(|(a, b)| a != b)
                    .count();
                vegetation.insert(format!("{name}_changed_pixels"), serde_json::json!(changed));
                if (name == "gust" && self.terrain.vegetation.wind > 0.05 && changed < 100)
                    || (name == "calm_later" && changed > 0)
                {
                    return Err(format!("wind check failed at {name}").into());
                }
            }
            if name == "locked" {
                original = Some(pixels.clone());
            }
            if name == "rerolled" {
                if original.as_ref() == Some(&pixels) {
                    return Err("roof did not change".into());
                }
                rerolled = Some(pixels.clone());
            }
            if name == "reloaded" && rerolled.as_ref() != Some(&pixels) {
                return Err("image drift after reload".into());
            }
            if matches!(name, "walkers" | "mill" | "marked" | "planning" | "village") {
                evidence.insert(name, pixels.clone());
            }
            if name == "unload" && self.tiles.contains_key(&(-2, 0)) {
                return Err("village still resident".into());
            }
            if let Some(reference) = match name {
                "stride" => Some("walkers"),
                "sails" => Some("mill"),
                "evening" | "lamps" => Some("marked"),
                "grass" => Some("planning"),
                "restored" => Some("village"),
                _ => None,
            } {
                let changed = evidence[reference]
                    .iter()
                    .zip(&pixels)
                    .filter(|(a, b)| a.abs_diff(**b) > 3)
                    .count();
                if (name == "restored" && changed > 0) || (name != "restored" && changed < 100) {
                    return Err(format!("failed {name}: {changed}").into());
                }
                metrics.insert(format!("{name}_channels"), serde_json::json!(changed));
            }
            if let Some(base) = baseline.as_ref() {
                let diff = base
                    .iter()
                    .zip(&pixels)
                    .filter(|(a, b)| a.abs_diff(**b) > 3)
                    .count();
                metrics.insert(name.into(), serde_json::json!(diff));
                if (matches!(name, "morning" | "sunset") && diff < 10000)
                    || (name == "flow" && diff < 100)
                    || (name == "return" && diff > 0)
                {
                    return Err(format!(
                        "capture comparison failed: {name}, {diff} changed channels"
                    )
                    .into());
                }
            } else if name == "preview" {
                baseline = Some(pixels)
            }
            let info = self.adapter.get_info();
            let report = serde_json::json!({"studio":self.studio.is_some(),"paint_seed":self.terrain.materials.seed,"gallery":self.gallery,"origin_present":origin_present,"hour":hour,"water_seconds":time,"eye":eye.to_array(),"cell":scene::cell(eye),"resident":self.tiles.len(),"seed":seed,"adapter":info.name,"backend":format!("{:?}",info.backend),"type":format!("{:?}",info.device_type),"driver":info.driver_info,"limits":format!("{:?}",self.adapter.limits()),"viewport":[w,h],"warmup":3,"synchronized_frame_ms":times,"triangles":self.count/3});
            fs::write(
                out.join(if name == "preview" {
                    "graphics.json".to_string()
                } else {
                    format!("{name}.json")
                }),
                serde_json::to_vec_pretty(&report)?,
            )?;
        }
        fs::write(
            out.join("vegetation.json"),
            serde_json::to_vec_pretty(&vegetation)?,
        )?;
        fs::write(
            out.join("comparisons.json"),
            serde_json::to_vec_pretty(&metrics)?,
        )?;
        let residents =
            observer_content::cottage::Row::new(&self.terrain.cottage, &self.terrain.materials);
        let plots: Vec<_> = residents
            .plots
            .iter()
            .enumerate()
            .map(|(i, h)| serde_json::json!({"plot_id":i,"house":h,"anchors_cm":h.anchors()}))
            .collect();
        fs::write(
            out.join("identities.json"),
            serde_json::to_vec_pretty(
                &serde_json::json!({"plots":plots,"actor_ids":["field_hand","smith","sheep"],"wardrobe_seed":self.terrain.village.wardrobe_seed,"marked_plot":self.terrain.village.marker_plot}),
            )?,
        )?;
        self.hud = None;
        crate::survey::measure(self, out)?;
        crate::density::measure(self, out)?;
        Ok(())
    }
}

#[test]
fn native_hud_scene_budget() {
    assert_eq!(scene_size(3840, 2160), (2560, 1440));
    assert_eq!(scene_size(1920, 1080), (1920, 1080));
    assert_eq!(scene_size(1440, 2560), (1440, 2560));
}
