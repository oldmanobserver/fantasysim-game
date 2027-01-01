//! Interactive quality is separate from the fixed art-capture budget.
use super::*;

pub(super) fn scaled_size(w: u32, h: u32, scale: u32) -> (u32, u32) {
    let side = |n: u32| ((n * scale + 50) / 100).max(1);
    (side(w), side(h))
}

impl Gpu {
    pub(crate) fn quality(&mut self, scale: u32, detail: [u8; 12]) {
        self.scale = Some(scale.clamp(50, 100));
        let detail = detail.map(|v| v.min(3));
        if detail[..2] != self.detail[..2] {
            self.lighting = None;
        }
        self.detail = detail;
    }

    pub(crate) fn weather(&mut self, kind: &str) {
        self.weather = match kind {
            "Showers" => 0.24,
            "Heavy rain" => 0.72,
            "Storm" => 1.,
            "Snow" => -1.,
            _ => 0.,
        };
    }
}

#[test]
fn render_scale_rounds_independently_of_ui() {
    assert_eq!(scaled_size(3840, 2160, 75), (2880, 1620));
    assert_eq!(scaled_size(960, 540, 85), (816, 459));
    assert_eq!(scaled_size(1501, 901, 100), (1501, 901));
    assert_eq!(scaled_size(1, 1, 50), (1, 1));
}

#[test]
#[ignore = "Offscreen GPU check. No window or playback device."]
fn quality_offscreen() {
    let terrain: Terrain=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut vale = crate::ford::meadow::Meadow::new(&terrain);
    let instance = Instance::default();
    let mut gpu = pollster::block_on(Gpu::new(&instance, None, terrain)).unwrap();
    for (q, scale, w, h, weather) in [
        (0, 50, 960, 540, "Showers"),
        (1, 67, 1920, 1080, "Storm"),
        (2, 85, 1280, 720, "Snow"),
        (3, 100, 3840, 2160, "Heavy rain"),
    ] {
        let target = gpu.texture(w, h, false);
        let depth = gpu.texture(w, h, true);
        vale.visual_detail([q; 12]);
        vale.render(&mut gpu, w, h);
        gpu.weather(weather);
        gpu.quality(scale, [q; 12]);
        // A one-pixel red rail against blue cannot survive lower-resolution
        // rasterization and interpolation. Check the native result directly.
        let mut strip = Vec::new();
        for (left, right, red) in [(0., 1., true), (1., 3., false)] {
            for (x, y) in [
                (left, 0.),
                (left, 3.),
                (right, 3.),
                (right, 3.),
                (right, 0.),
                (left, 0.),
            ] {
                let r = f32::from(red);
                strip.push([
                    2. * x / w as f32 - 1.,
                    1. - 2. * y / h as f32,
                    0.,
                    -4. - r,
                    0.,
                    1. - r,
                ]);
            }
        }
        gpu.overlay(&strip);
        gpu.draw(&target, &depth, &vale.surface_camera(), 12., 1.);
        let pixels = gpu.device.create_buffer(&BufferDescriptor {
            label: None,
            size: 8,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            ImageCopyBuffer {
                buffer: &pixels,
                layout: ImageDataLayout::default(),
            },
            Extent3d {
                width: 2,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit(Some(encoder.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        pixels
            .slice(..)
            .map_async(MapMode::Read, move |result| tx.send(result).unwrap());
        gpu.device.poll(Maintain::Wait);
        rx.recv().unwrap().unwrap();
        assert_eq!(
            &*pixels.slice(..).get_mapped_range(),
            &[255, 0, 0, 255, 0, 0, 255, 255]
        );
        let scene = &gpu.scaled.as_ref().unwrap().color;
        assert_eq!((scene.width(), scene.height()), scaled_size(w, h, scale));
        assert_eq!((target.width(), target.height()), (w, h));
    }
}

#[test]
#[ignore = "Offscreen settings review. No desktop or sound device."]
fn settings_offscreen() -> Result<(), Box<dyn std::error::Error>> {
    let terrain_json = r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#;
    let terrain: Terrain = serde_json::from_str(terrain_json)?;
    let mut vale = crate::ford::meadow::Meadow::new(&terrain);
    vale.capture("vale_home");
    let mut gpu = pollster::block_on(Gpu::new(&Instance::default(), None, terrain))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/settings-review");
    std::fs::create_dir_all(&out)?;
    let (w, h) = (1280, 720);
    let color = gpu.texture(w, h, false);
    let depth = gpu.texture(w, h, true);
    for name in (0..6).map(|i| i.to_string()).chain([
        "vale_trades_early".into(),
        "vale_trades_growth".into(),
        "vale_trades_closed".into(),
        "vale_trades_reuse".into(),
        "vale_block_before".into(),
        "vale_block_renewed".into(),
        "vale_block_worn".into(),
        "vale_block_vacant".into(),
        "vale_block_refit".into(),
        "vale_property".into(),
        "vale_housing_market".into(),
        "vale_road_choice".into(),
        "vale_road_practice".into(),
        "north_freight".into(),
        "freight_map".into(),
        "copper_exit".into(),
        "connected_atlas".into(),
        "connected_orders".into(),
        "vale_bounty".into(),
        "vale_cave".into(),
        "vale_guild".into(),
        "vale_associations".into(),
        "connected_cabinet".into(),
        "connected_security".into(),
        "connected_muster".into(),
        "connected_peace".into(),
        "connected_allies".into(),
        "connected_government".into(),
        "connected_prosperity".into(),
        "lf_council".into(),
        "lf_planning".into(),
        "lf_village".into(),
        "neighbor_haven".into(),
        "neighbor_copperdeep".into(),
    ]) {
        if let Ok(tab) = name.parse() {
            vale.review_options(tab);
        } else {
            vale = crate::ford::meadow::Meadow::new(&serde_json::from_str(terrain_json)?);
            vale.capture(&name);
        }
        vale.render(&mut gpu, w, h);
        gpu.draw(&color, &depth, &vale.surface_camera(), 12., 1.);
        let buf = gpu.device.create_buffer(&BufferDescriptor {
            label: None,
            size: (w * h * 4) as u64,
            usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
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
        gpu.queue.submit(Some(enc.finish()));
        let (tx, rx) = std::sync::mpsc::channel();
        buf.slice(..).map_async(MapMode::Read, move |v| {
            let _ = tx.send(v);
        });
        gpu.device.poll(Maintain::Wait);
        rx.recv()??;
        let data = buf.slice(..).get_mapped_range();
        let path = out.join(format!("{name}.png"));
        let mut png = png::Encoder::new(std::fs::File::create(path)?, w, h);
        png.set_color(png::ColorType::Rgba);
        {
            let mut writer = png.write_header()?;
            writer.write_image_data(&data)?;
            writer.finish()?;
        }
    }
    Ok(())
}

#[test]
#[ignore = "GPU pixel comparison with culling disabled"]
fn visibility_offscreen() -> Result<(), Box<dyn std::error::Error>> {
    let terrain: Terrain = serde_json::from_str(
        r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
    )?;
    let mut gpu = pollster::block_on(Gpu::new(
        &Instance::default(),
        None,
        serde_json::from_str(
            r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#,
        )?,
    ))?;
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/visibility-review");
    std::fs::create_dir_all(&out)?;
    for (name, w, h) in [
        ("vale_home", 1920, 1080),
        ("copper_exit", 2560, 1440),
        ("vale_faces", 3840, 2160),
    ] {
        let mut vale = crate::ford::meadow::Meadow::new(&terrain);
        vale.capture(name);
        gpu.quality(100, [2; 12]);
        vale.render(&mut gpu, w, h);
        let color = gpu.texture(w, h, false);
        let depth = gpu.texture(w, h, true);
        let camera = vale.surface_camera();
        gpu.draw(&color, &depth, &camera, 12., 1.);
        let actual = gpu.save_frame(&color, &out, name)?;
        gpu.plain_blocks = true;
        gpu.buildings = Default::default();
        vale.refresh();
        vale.render(&mut gpu, w, h);
        let board_surface = gpu.board_surface;
        gpu.board_surface = gpu.studio.as_ref().map_or(0, |b| b.1);
        let bounds = std::mem::take(&mut gpu.bounds);
        gpu.bounds = std::array::from_fn(|i| bounds[i].iter().map(|_| None).collect());
        gpu.draw(&color, &depth, &camera, 12., 1.);
        let expected = gpu.save_frame(&color, &out, &format!("{name}_all"))?;
        gpu.bounds = bounds;
        gpu.board_surface = board_surface;
        gpu.plain_blocks = false;
        gpu.buildings = Default::default();
        let changed = actual.iter().zip(&expected).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 0, "{name} at {w}x{h}");
    }
    Ok(())
}
