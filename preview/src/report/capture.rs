use crate::gpu::Gpu;
use image::{codecs::jpeg::JpegEncoder, RgbImage};
use wgpu::*;

pub struct Screenshot {
    pub preview: egui::ColorImage,
    pub jpeg: Vec<u8>,
}

// Read only the game's own render target, before the feedback dialog is drawn.
pub fn read(gpu: &Gpu, source: &Texture) -> Option<Screenshot> {
    let (width, height) = (source.width(), source.height());
    let bgra = match source.format() {
        TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb => true,
        TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb => false,
        _ => return None,
    };
    let stride = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let size = u64::from(stride) * u64::from(height);
    if size > gpu.device.limits().max_buffer_size.min(128 << 20) {
        return None;
    }
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("Feedback screenshot"),
        size,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        source.as_image_copy(),
        ImageCopyBuffer {
            buffer: &buffer,
            layout: ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        source.size(),
    );
    gpu.queue.submit(Some(encoder.finish()));
    let (tx, rx) = std::sync::mpsc::channel();
    buffer.slice(..).map_async(MapMode::Read, move |result| {
        let _ = tx.send(result);
    });
    gpu.device.poll(Maintain::Wait);
    rx.recv().ok()?.ok()?;
    let data = buffer.slice(..).get_mapped_range();
    let image = unpack(&data, width, height, stride as usize, bgra);
    drop(data);
    encode(image)
}

fn unpack(data: &[u8], width: u32, height: u32, stride: usize, bgra: bool) -> RgbImage {
    let mut image = RgbImage::new(width, height);
    for (row, raw) in image.rows_mut().zip(data.chunks_exact(stride)) {
        for (pixel, p) in row.zip(raw.as_chunks::<4>().0) {
            pixel.0 = if bgra {
                [p[2], p[1], p[0]]
            } else {
                [p[0], p[1], p[2]]
            };
        }
    }
    image
}

fn encode(mut image: RgbImage) -> Option<Screenshot> {
    if image.width().max(image.height()) > 1920 {
        image = image::DynamicImage::ImageRgb8(image)
            .thumbnail(1920, 1920)
            .into_rgb8();
    }
    for quality in [84, 65, 45] {
        let mut jpeg = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg, quality)
            .encode_image(&image)
            .ok()?;
        if jpeg.len() <= 2 * 1024 * 1024 {
            let preview = egui::ColorImage::from_rgb(
                [image.width() as usize, image.height() as usize],
                image.as_raw(),
            );
            return Some(Screenshot { preview, jpeg });
        }
    }
    None
}

#[test]
fn capture_removes_padding_and_converts_bgra() {
    let im = unpack(
        &[1, 2, 3, 255, 0, 0, 0, 0, 4, 5, 6, 255, 0, 0, 0, 0],
        1,
        2,
        8,
        true,
    );
    assert_eq!(im.as_raw(), &[3, 2, 1, 6, 5, 4]);
    let shot = encode(im).unwrap();
    assert_eq!(shot.preview.size, [1, 2]);
    assert_eq!(image::load_from_memory(&shot.jpeg).unwrap().height(), 2);
}
