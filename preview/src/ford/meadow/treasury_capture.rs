use super::*;
#[test]
#[ignore = "Requires a local wgpu adapter. Writes review PNGs into target."]
fn treasury_capture() -> Result<(), Box<dyn std::error::Error>> {
    use wgpu::*;
    let terrain = observer_content::read_terrain(
        &include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../fantasysim-items/fixtures/observer/v1/terrain.json"
        ))[..],
    )?;
    let mut g = Meadow::new(&terrain);
    let mut gpu = pollster::block_on(Gpu::new(&Instance::default(), None, terrain))?;
    g.capture("vale_finance");
    let before = g.city.world.clone();
    let out = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/treasury");
    std::fs::create_dir_all(&out)?;
    for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let color = gpu.texture(w, h, false);
        let depth = gpu.texture(w, h, true);
        for page in [0, 4, 6, 7, 10, 14, 30] {
            g.act(Button::BudgetPage(page));
            g.hud = true;
            g.render(&mut gpu, w, h);
            gpu.draw(&color, &depth, &g.surface_camera(), 10., g.time());
            let buf = gpu.device.create_buffer(&BufferDescriptor {
                label: None,
                size: u64::from(w * h * 4),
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
            let mut png = png::Encoder::new(
                std::fs::File::create(out.join(format!("page-{page}-{w}.png")))?,
                w,
                h,
            );
            png.set_color(png::ColorType::Rgba);
            png.write_header()?.write_image_data(&data)?;
            assert!(g.city.world == before);
        }
    }
    Ok(())
}
