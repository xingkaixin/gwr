use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let svg_data = include_str!("assets/Gemini-logo-white-96x96.svg");

    let mut content = String::new();

    for size in [96, 48] {
        let alpha_map = render_alpha_map(svg_data, size);
        let array_name = format!("ALPHA_MAP_{}", size);
        content.push_str(&format!("pub const {}: &[f32] = &[\n", array_name));
        for (i, &value) in alpha_map.iter().enumerate() {
            if i % 12 == 0 {
                content.push_str("    ");
            }
            content.push_str(&format!("{:.6}", value));
            if i < alpha_map.len() - 1 {
                content.push_str(", ");
            }
            if i % 12 == 11 {
                content.push('\n');
            }
        }
        if alpha_map.len() % 12 != 0 {
            content.push('\n');
        }
        content.push_str("];\n\n");
    }

    let out_path = Path::new(&out_dir).join("logo_alpha.rs");
    fs::write(&out_path, content).unwrap();

    println!("cargo:rerun-if-changed=assets/Gemini-logo-white-96x96.svg");
}

fn render_alpha_map(svg_data: &str, size: u32) -> Vec<f32> {
    let opt = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg_data, &opt).expect("Failed to parse SVG");

    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("Failed to create pixmap");
    pixmap.fill(tiny_skia::Color::BLACK);

    let transform = tiny_skia::Transform::from_scale(
        size as f32 / tree.size().width() as f32,
        size as f32 / tree.size().height() as f32,
    );

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    let pixels = pixmap.pixels();
    let mut alpha_map = Vec::with_capacity((size * size) as usize);

    for pixel in pixels {
        let r = pixel.red();
        let g = pixel.green();
        let b = pixel.blue();
        let max_channel = r.max(g).max(b);
        alpha_map.push(max_channel as f32 / 255.0);
    }

    alpha_map
}
