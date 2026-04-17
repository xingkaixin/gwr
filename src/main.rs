use clap::Parser;
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

mod logo_alpha;
mod watermark;

#[derive(Parser)]
#[command(name = "gwr", about = "Gemini Watermark Remover")]
struct Args {
    #[arg(required = true, help = "Files, directories, or glob patterns")]
    paths: Vec<String>,

    #[arg(long, help = "Overwrite existing output files")]
    overwrite: bool,
}

fn main() {
    let args = Args::parse();

    let files = collect_files(&args.paths);
    if files.is_empty() {
        eprintln!("No image files found.");
        std::process::exit(1);
    }

    for path in files {
        match process_file(&path, args.overwrite) {
            Ok(output) => {
                println!("✓ {} → {}", path.display(), output.display());
            }
            Err(e) => {
                eprintln!("✗ {} ({})", path.display(), e);
            }
        }
    }
}

fn collect_files(patterns: &[String]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut seen = HashSet::new();

    for pattern in patterns {
        let paths = expand_pattern(pattern);
        for path in paths {
            let canonical = match fs::canonicalize(&path) {
                Ok(p) => p,
                Err(_) => continue,
            };
            if !seen.insert(canonical) {
                continue;
            }
            files.push(path);
        }
    }

    files
}

fn expand_pattern(pattern: &str) -> Vec<PathBuf> {
    let path = Path::new(pattern);

    if path.is_dir() {
        let mut files = Vec::new();
        collect_images_recursive(path, &mut files);
        return files;
    }

    if path.is_file() {
        return vec![path.to_path_buf()];
    }

    if pattern.contains('*') || pattern.contains('?') {
        match glob::glob(pattern) {
            Ok(entries) => {
                let mut files = Vec::new();
                for entry in entries {
                    if let Ok(entry_path) = entry {
                        if entry_path.is_file() && is_supported_image(&entry_path) {
                            files.push(entry_path);
                        }
                    }
                }
                if !files.is_empty() {
                    return files;
                }
            }
            Err(_) => {}
        }
    }

    eprintln!("✗ {} (path does not exist or is not a supported image)", pattern);
    Vec::new()
}

fn collect_images_recursive(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };

    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if path.is_dir() {
            collect_images_recursive(&path, files);
        } else if path.is_file() && is_supported_image(&path) {
            files.push(path);
        }
    }
}

fn is_supported_image(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(OsStr::to_str)
            .map(|e| e.to_lowercase())
            .as_deref(),
        Some("png") | Some("jpg") | Some("jpeg") | Some("webp") | Some("bmp") | Some("tiff")
    )
}

fn process_file(path: &Path, overwrite: bool) -> Result<PathBuf, String> {
    if !is_supported_image(path) {
        return Err("unsupported image format".to_string());
    }

    let img = image::open(path).map_err(|e| format!("unable to open image: {}", e))?;

    let mut rgba = img.to_rgba8();
    watermark::remove_watermark(&mut rgba);

    let output_path = generate_output_path(path)?;

    if output_path.exists() && !overwrite {
        return Err("output file already exists, use --overwrite to force".to_string());
    }

    let format = image::ImageFormat::from_path(path).unwrap_or(image::ImageFormat::Png);

    rgba.save_with_format(&output_path, format)
        .map_err(|e| format!("save failed: {}", e))?;

    Ok(output_path)
}

fn generate_output_path(path: &Path) -> Result<PathBuf, String> {
    let stem = path
        .file_stem()
        .ok_or_else(|| "invalid file name".to_string())?
        .to_string_lossy();
    let ext = path
        .extension()
        .and_then(OsStr::to_str)
        .unwrap_or("png");

    let parent = path.parent().unwrap_or(Path::new("."));
    let new_name = format!("{}_gwr.{}", stem, ext);
    Ok(parent.join(new_name))
}
