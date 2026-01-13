use clap::Parser;
use colored::Colorize;
use image::{AnimationDecoder, codecs::gif::GifDecoder};
use image::{ImageBuffer, ImageReader, Rgba};
use material_color_utilities_rs::htc::Hct;
use serde_json::{from_str, to_string_pretty};
use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;
use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

use crate::scheme::Scheme;
mod scheme;

use crate::config::Config;
mod config;

use crate::processor::TemplateProcessor;
mod processor;

use crate::cli::Arguments;
use crate::cli::Command;
mod cli;

#[derive(Clone, Copy, Default)]
struct Accumulator {
    count: u32,
    hue_sin_sum: f64, // Сумма синусов оттенка для корректного усреднения
    hue_cos_sum: f64, // Сумма косинусов оттенка
    chroma_sum: f64,
    tone_sum: f64,
}

const TONE_BINS: usize = 20; // 0-100, шаг ~5
const HUE_BINS: usize = 60; // 0-360, шаг 6°
const CHROMA_BINS: usize = 15; // 0-~150, шаг ~10
const MAX_CHROMA: f64 = 150.0; // Максимальная хрома в HCT

struct Polka {
    pixels: u32,
    buckets: [[[Accumulator; CHROMA_BINS]; HUE_BINS]; TONE_BINS],
}

impl Polka {
    fn new(pixels: u32) -> Self {
        Polka {
            pixels,
            buckets: [[[Accumulator::default(); CHROMA_BINS]; HUE_BINS]; TONE_BINS],
        }
    }

    fn add(&mut self, color: &Hct) {
        let tone = color.tone();
        let hue = color.hue();
        let chroma = color.chroma();

        let tone_idx = ((tone * TONE_BINS as f64 / 100.0) as usize).min(TONE_BINS - 1);
        let hue_idx = if hue >= 360.0 {
            0
        } else {
            ((hue * HUE_BINS as f64 / 360.0) as usize) % HUE_BINS
        };
        let chroma_idx = ((chroma * CHROMA_BINS as f64 / MAX_CHROMA) as usize).min(CHROMA_BINS - 1);

        let acc = &mut self.buckets[tone_idx][hue_idx][chroma_idx];
        let hue_rad = hue.to_radians();

        acc.count += 1;
        acc.hue_sin_sum += hue_rad.sin();
        acc.hue_cos_sum += hue_rad.cos();
        acc.chroma_sum += chroma;
        acc.tone_sum += tone;
    }

    fn to_vec(&self) -> Vec<(Hct, u32)> {
        let mut boxes = Vec::new();

        for tone_idx in 0..TONE_BINS {
            for hue_idx in 0..HUE_BINS {
                for chroma_idx in 0..CHROMA_BINS {
                    if self.buckets[tone_idx][hue_idx][chroma_idx].count != 0 {
                        let acc = &self.buckets[tone_idx][hue_idx][chroma_idx];
                        let avg_hue_rad = (acc.hue_sin_sum / acc.count as f64)
                            .atan2(acc.hue_cos_sum / acc.count as f64);
                        let avg_hue = (avg_hue_rad.to_degrees() + 360.0) % 360.0;
                        let avg_chroma = acc.chroma_sum / acc.count as f64;
                        let avg_tone = acc.tone_sum / acc.count as f64;
                        boxes.push((Hct::from(avg_hue, avg_chroma, avg_tone), acc.count));
                    }
                }
            }
        }
        boxes.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        boxes
    }

    fn print_top_color(&self) {
        println!("\nДоминирующиe цветa:");
        println!("========================================");

        for (i, color) in self.to_vec().iter().enumerate() {
            let [a, r, g, b] = color.0.to_int();
            let colored_str =
                format!("{}. #{:02x}{:02x}{:02x} (A:{})", i + 1, r, g, b, a).truecolor(r, g, b);
            println!("{colored_str}");
            println!(
                "   Оттенок: {:.1}°, Хрома: {:.1}, Тон: {:.1}",
                color.0.hue(),
                color.0.chroma(),
                color.0.tone()
            );
            println!("Вес: {}", color.1);
            println!();
        }
    }
}

fn extract_hct_pixels(
    buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>,
) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let pixels: Vec<Hct> = buffer
        .pixels()
        .map(|p| Hct::from_int([p[3], p[0], p[1], p[2]]))
        .collect();
    Ok(pixels)
}

fn load_image(path: &str) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let img = ImageReader::open(path)?.decode()?;
    let rgba_img = img.to_rgba8();
    extract_hct_pixels(&rgba_img)
}

fn load_gif(path: &str) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let file = BufReader::new(File::open(path)?);
    let decoder = GifDecoder::new(file)?;
    let frames = decoder.into_frames();

    let binding = frames
        .collect_frames()? // Получаем все кадры как Vec<Frame>
        .into_iter()
        .next()
        .ok_or("cannot decode first frame")
        .unwrap();
    let first_frame = binding.buffer(); // Берем первый кадр

    extract_hct_pixels(first_frame)
}

fn calculate_md5_from_file(file_path: &str) -> Result<String, std::io::Error> {
    let content = std::fs::read(file_path)?;
    let digest = md5::compute(content);
    Ok(format!("{:x}", digest))
}

fn process(args: Arguments, config: Config) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let hct_pixels = match args.command {
        Command::Img { path } => {
            println!("Processing image: {}", path);
            load_image(&path)
        }
        Command::Gif { path } => {
            println!("Processing GIF: {}", path);
            load_gif(&path)
        }
    }?;

    let contrast_lvl = args.contrast_lvl.unwrap_or(1.0);
    let mut polka = Polka::new(hct_pixels.len() as u32);

    for pixel in &hct_pixels {
        polka.add(pixel);
    }

    let shema = Scheme::builder()
        .set_variant(scheme::Variant::TonalSpot)
        .set_contrast_level(contrast_lvl)?
        .set_dark(true)
        .set_seed_color(polka.to_vec(), polka.pixels)
        .build()?;

    let processor = TemplateProcessor {
        config,
        color_scheme: shema.to_hashmap_hex(),
    };

    if args.print {
        polka.print_top_color();
        let pretty_hex = shema.to_pretty_string();
        println!("{}", pretty_hex);
        return Ok(None);
    }

    processor.process()?;
    Ok(Some(to_string_pretty(&shema.to_hashmap_hex())?))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Arguments::parse();
    let config = load_config(args.config.as_deref())?;

    config.print_config();

    let hash_path = match &args.command {
        Command::Img { path } | Command::Gif { path } => path,
    };

    let img_hash = calculate_md5_from_file(hash_path)?;
    let cache_dir = cache_dir_for_hash(&img_hash)?;
    let cache_path = cache_dir.join("scheme.json");

    handle_flow(args, config, cache_dir, cache_path)
}

/// Загрузка конфига: либо по пути из аргументов, либо из ~/.config/config.toml
fn load_config(path: Option<&str>) -> Result<Config, Box<dyn Error>> {
    let config_path = if let Some(path) = path {
        PathBuf::from_str(path)?
    } else {
        dirs::home_dir()
            .ok_or_else(|| "cannot detect home dir".to_string())?
            .join(".config")
            .join("config.toml")
    };

    let config_content = fs::read_to_string(config_path)?;
    Ok(toml::from_str(&config_content)?)
}

/// Директория кэша для конкретного хеша изображения.
fn cache_dir_for_hash(hash: &str) -> Result<PathBuf, Box<dyn Error>> {
    let home = dirs::home_dir().ok_or_else(|| "cannot detect home dir".to_string())?;
    Ok(home.join(".cache").join("themebuilder").join(hash))
}

/// Основной разбор сценариев: -p, -u, либо обычный режим с кэшем.
fn handle_flow(
    args: Arguments,
    config: Config,
    cache_dir: PathBuf,
    cache_path: PathBuf,
) -> Result<(), Box<dyn Error>> {
    // -p (print): всегда обрабатываем и выводим, кэш не трогаем
    if args.print {
        println!("Processing image for preview (not using cache)...");
        // process вернёт None при args.print = true, это нас устраивает
        process(args, config)?;
        return Ok(());
    }

    // -u (update): всегда обрабатываем и обновляем кэш
    if args.update {
        println!("Processing image and updating cache...");
        if let Some(scheme) = process(args, config)? {
            write_cache(&cache_dir, &cache_path, &scheme)?;
            println!("Cache updated successfully!");
        }
        return Ok(());
    }

    // Обычный режим: сначала пробуем кэш, иначе считаем и создаём кэш
    if cache_path.exists() {
        println!("Using cached scheme...");
        use_cached_scheme(config, &cache_path)?;
    } else {
        println!("No cache found, processing image and creating cache...");
        if let Some(scheme) = process(args, config)? {
            write_cache(&cache_dir, &cache_path, &scheme)?;
            println!("Cache created successfully!");
        }
    }

    Ok(())
}

/// Запись схемы в кэш.
fn write_cache(cache_dir: &Path, cache_path: &Path, scheme: &str) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(cache_dir)?;
    fs::write(cache_path, scheme)?;
    Ok(())
}

/// Использование уже сохранённой схемы из кэша.
fn use_cached_scheme(config: Config, cache_path: &Path) -> Result<(), Box<dyn Error>> {
    let scheme_content = fs::read_to_string(cache_path)?;
    let scheme_hashmap = from_str(&scheme_content)?;
    let processor = TemplateProcessor {
        config,
        color_scheme: scheme_hashmap,
    };
    processor.process()?;
    Ok(())
}
