use image::RgbaImage;

use crate::logo_alpha::{ALPHA_MAP_48, ALPHA_MAP_96};

const ALPHA_THRESHOLD: f32 = 0.002;
const MAX_ALPHA: f32 = 0.99;
const LOGO_VALUE: f32 = 255.0;

pub struct Config {
    pub size: u32,
    pub margin_right: u32,
    pub margin_bottom: u32,
}

pub fn get_config(width: u32, height: u32) -> Config {
    if width > 1024 && height > 1024 {
        Config {
            size: 96,
            margin_right: 64,
            margin_bottom: 64,
        }
    } else {
        Config {
            size: 48,
            margin_right: 32,
            margin_bottom: 32,
        }
    }
}

pub fn remove_watermark(img: &mut RgbaImage) {
    let (width, height) = img.dimensions();
    let config = get_config(width, height);

    let alpha_map = match config.size {
        96 => ALPHA_MAP_96,
        48 => ALPHA_MAP_48,
        _ => unreachable!(),
    };

    let start_x = width - config.size - config.margin_right;
    let start_y = height - config.size - config.margin_bottom;

    for dy in 0..config.size {
        for dx in 0..config.size {
            let alpha = alpha_map[(dy * config.size + dx) as usize];
            if alpha < ALPHA_THRESHOLD {
                continue;
            }
            let alpha = alpha.min(MAX_ALPHA);
            let one_minus_alpha = 1.0 - alpha;

            let pixel = img.get_pixel_mut(start_x + dx, start_y + dy);
            for c in 0..3 {
                let watermarked = pixel[c] as f32;
                let original = (watermarked - alpha * LOGO_VALUE) / one_minus_alpha;
                pixel[c] = original.clamp(0.0, 255.0).round() as u8;
            }
        }
    }
}
