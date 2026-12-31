use std::error::Error;
use winit::{
    platform::windows::WindowBuilderExtWindows,
    window::{Icon, WindowBuilder},
};

// The Steam host and development binaries need the same icons even when
// their executable resources differ from the standalone release.
fn pixels(size: u8) -> Result<Vec<u8>, Box<dyn Error>> {
    let file = include_bytes!("../observer.ico");
    let count = u16::from_le_bytes([file[4], file[5]]);
    let entry = file[6..]
        .as_chunks::<16>()
        .0
        .iter()
        .take(count.into())
        .find(|e| e[0] == size && e[1] == size)
        .ok_or("Missing Observer icon size")?;
    let len = u32::from_le_bytes(entry[8..12].try_into()?) as usize;
    let start = u32::from_le_bytes(entry[12..16].try_into()?) as usize;
    let frame = file
        .get(start..start + len)
        .ok_or("Invalid Observer icon offset")?;
    let mut reader = png::Decoder::new(frame).read_info()?;
    let mut data = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut data)?;
    if info.color_type != png::ColorType::Rgba
        || info.bit_depth != png::BitDepth::Eight
        || (info.width, info.height) != (size.into(), size.into())
    {
        return Err("Expected a square RGBA Observer icon".into());
    }
    Ok(data)
}

fn icon(size: u8) -> Result<Icon, Box<dyn Error>> {
    Ok(Icon::from_rgba(pixels(size)?, size.into(), size.into())?)
}

pub(super) fn configure(builder: WindowBuilder) -> Result<WindowBuilder, Box<dyn Error>> {
    Ok(builder
        .with_visible(false)
        .with_window_icon(Some(icon(32)?))
        .with_taskbar_icon(Some(icon(64)?)))
}

#[test]
fn shell_icons_have_visible_gold_and_dark_pixels() {
    for size in [16, 20, 24, 32, 40, 48, 64, 96, 128] {
        let image = pixels(size).unwrap();
        assert!(image
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] > 190 && p[1] > 110 && p[2] < 120 && p[3] > 200));
        assert!(image
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] < 50 && p[3] > 200));
        icon(size).unwrap();
    }
}
