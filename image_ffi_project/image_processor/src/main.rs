use std::fs;
use std::path::PathBuf;

use clap::Parser;
use image::RgbaImage;
use image_processor::error::ImageProcessorError;
use image_processor::plugin_loader::{default_plugin_path, Plugin};

#[derive(Debug, Parser)]
#[command(name = "image_processor")]
#[command(about = "Apply dynamic image processing plugins to PNG files")]
#[command(arg_required_else_help = true)]
struct Cli {
    /// Путь к исходному PNG-изображению
    #[arg(long)]
    input: PathBuf,

    /// Путь, куда будет сохранено обработанное PNG-изображение
    #[arg(long)]
    output: PathBuf,

    /// Имя плагина без расширения (например: invert)
    #[arg(long)]
    plugin: String,

    /// Путь к текстовому файлу с параметрами плагина
    #[arg(long)]
    params: PathBuf,

    /// Директория со скомпилированными библиотеками плагинов
    #[arg(long, default_value = "target/debug")]
    plugin_path: PathBuf,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), ImageProcessorError> {
    let cli = Cli::parse();
    ensure_exists(&cli.input)?;
    ensure_exists(&cli.params)?;

    let params = fs::read_to_string(&cli.params)?;

    let rgba = image::open(&cli.input)?.to_rgba8();
    let (width, height) = rgba.dimensions();
    let mut raw = rgba.into_raw();

    let plugin_dir = if cli.plugin_path.as_os_str().is_empty() {
        default_plugin_path()
    } else {
        cli.plugin_path
    };
    let plugin = Plugin::load(&plugin_dir, &cli.plugin)?;
    plugin.process(&mut raw, width, height, &params)?;

    let output_image = RgbaImage::from_raw(width, height, raw)
        .ok_or(ImageProcessorError::InvalidImageBuffer)?;
    output_image.save(&cli.output)?;
    Ok(())
}

fn ensure_exists(path: &std::path::Path) -> Result<(), ImageProcessorError> {
    if path.exists() {
        Ok(())
    } else {
        Err(ImageProcessorError::MissingPath(path.display().to_string()))
    }
}
