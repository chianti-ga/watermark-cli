use image::{Rgba, RgbaImage};
use std::fs;
use std::path::{Path, PathBuf};

pub fn collect_image_files(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path: PathBuf = entry.path();
            if path.is_dir() {
                files.extend(collect_image_files(&path));
            } else if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
                if ["jpg", "jpeg", "png", "webp", "pdf"]
                    .contains(&extension.to_lowercase().as_str())
                {
                    files.push(path);
                }
            }
        }
    }
    files
}
pub fn warp_rows(src: &RgbaImage, amplitude: f32, wavelength: f32, phase: f32) -> RgbaImage {
    let (width, height) = src.dimensions();
    let mut dst = RgbaImage::from_pixel(width, height, Rgba([0, 0, 0, 0]));

    for x in 0..width {
        let offset = amplitude * (std::f32::consts::TAU * x as f32 / wavelength + phase).sin();

        for y in 0..height {
            let src_y = (y as f32 - offset).round() as i32;
            if (0..height as i32).contains(&src_y) {
                dst.put_pixel(x, y, *src.get_pixel(x, src_y as u32));
            }
        }
    }

    dst
}
