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

/// Accumulator for color group statistics
#[derive(Clone, Copy, Default)]
struct Accumulator {
    count: u32,       // Number of colors in the group
    hue_sin_sum: f64, // Sum of hue sines for correct averaging of circular values
    hue_cos_sum: f64, // Sum of hue cosines
    chroma_sum: f64,  // Sum of chroma (saturation)
    tone_sum: f64,    // Sum of tone (brightness)
}

/// Constants for color histogram (binning)
const TONE_BINS: usize = 20; // Tone bins (0-100, step ~5)
const HUE_BINS: usize = 60; // Hue bins (0-360°, step 6°)
const CHROMA_BINS: usize = 15; // Chroma bins (0-~150, step ~10)
const MAX_CHROMA: f64 = 150.0; // Maximum chroma value in HCT

/// Structure for collecting color statistics using a histogram
struct Polka {
    pixels: u32, // Total number of pixels
    /// Three-dimensional array of accumulators: tone × hue × chroma
    buckets: [[[Accumulator; CHROMA_BINS]; HUE_BINS]; TONE_BINS],
}

impl Polka {
    /// Creates a new Polka structure
    fn new(pixels: u32) -> Self {
        Polka {
            pixels,
            buckets: [[[Accumulator::default(); CHROMA_BINS]; HUE_BINS]; TONE_BINS],
        }
    }

    /// Adds a color to the corresponding histogram cell
    fn add(&mut self, color: &Hct) {
        let tone = color.tone();
        let hue = color.hue();
        let chroma = color.chroma();

        // Calculate indices for each dimension
        let tone_idx = ((tone * TONE_BINS as f64 / 100.0) as usize).min(TONE_BINS - 1);
        let hue_idx = if hue >= 360.0 {
            0 // Special case for 360° value
        } else {
            ((hue * HUE_BINS as f64 / 360.0) as usize) % HUE_BINS
        };
        let chroma_idx = ((chroma * CHROMA_BINS as f64 / MAX_CHROMA) as usize).min(CHROMA_BINS - 1);

        // Get accumulator for this cell and update statistics
        let acc = &mut self.buckets[tone_idx][hue_idx][chroma_idx];
        let hue_rad = hue.to_radians(); // Convert degrees to radians for trigonometric functions

        acc.count += 1;
        acc.hue_sin_sum += hue_rad.sin();
        acc.hue_cos_sum += hue_rad.cos();
        acc.chroma_sum += chroma;
        acc.tone_sum += tone;
    }

    /// Converts histogram to sorted vector of colors with their weights
    fn to_vec(&self) -> Vec<(Hct, u32)> {
        let mut boxes = Vec::new();

        // Iterate over all histogram cells
        for tone_idx in 0..TONE_BINS {
            for hue_idx in 0..HUE_BINS {
                for chroma_idx in 0..CHROMA_BINS {
                    // Skip empty cells
                    if self.buckets[tone_idx][hue_idx][chroma_idx].count != 0 {
                        let acc = &self.buckets[tone_idx][hue_idx][chroma_idx];

                        // Calculate average hue using trigonometry
                        let avg_hue_rad = (acc.hue_sin_sum / acc.count as f64)
                            .atan2(acc.hue_cos_sum / acc.count as f64);
                        let avg_hue = (avg_hue_rad.to_degrees() + 360.0) % 360.0;

                        // Calculate average chroma and tone
                        let avg_chroma = acc.chroma_sum / acc.count as f64;
                        let avg_tone = acc.tone_sum / acc.count as f64;

                        // Create HCT color from average values and add to result
                        boxes.push((Hct::from(avg_hue, avg_chroma, avg_tone), acc.count));
                    }
                }
            }
        }
        // Sort by descending weight (pixel count)
        boxes.sort_unstable_by(|a, b| b.1.cmp(&a.1));

        boxes
    }

    /// Prints top colors with their parameters to console
    fn print_top_color(&self) {
        println!("\nDominant colors:");
        println!("========================================");

        for (i, color) in self.to_vec().iter().enumerate() {
            // Convert HCT to RGBA
            let [a, r, g, b] = color.0.to_int();

            // Create colored string for output
            let colored_str =
                format!("{}. #{:02x}{:02x}{:02x} (A:{})", i + 1, r, g, b, a).truecolor(r, g, b);
            println!("{colored_str}");

            // Print color parameters
            println!(
                "   Hue: {:.1}°, Chroma: {:.1}, Tone: {:.1}",
                color.0.hue(),
                color.0.chroma(),
                color.0.tone()
            );
            println!("Weight: {}", color.1);
            println!();
        }
    }
}

/// Extracts pixels from image buffer and converts them to HCT
fn extract_hct_pixels(
    buffer: &ImageBuffer<Rgba<u8>, Vec<u8>>,
) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let pixels: Vec<Hct> = buffer
        .pixels()
        .map(|p| Hct::from_int([p[3], p[0], p[1], p[2]])) // RGBA -> ARGB for HCT
        .collect();
    Ok(pixels)
}

/// Loads an image and extracts its pixels in HCT format
fn load_image(path: &str) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let img = ImageReader::open(path)?.decode()?;
    let rgba_img = img.to_rgba8(); // Convert to RGBA8
    extract_hct_pixels(&rgba_img)
}

/// Loads the first frame of a GIF and extracts its pixels in HCT format
fn load_gif(path: &str) -> Result<Vec<Hct>, Box<dyn std::error::Error>> {
    let file = BufReader::new(File::open(path)?);
    let decoder = GifDecoder::new(file)?;
    let frames = decoder.into_frames();

    // Get the first frame of the GIF
    let binding = frames
        .collect_frames()? // Collect all frames
        .into_iter()
        .next()
        .ok_or("cannot decode first frame")?; // Take the first frame

    let first_frame = binding.buffer(); // Get the buffer of the first frame
    extract_hct_pixels(first_frame)
}

/// Calculates MD5 hash of a file
fn calculate_md5_from_file(file_path: &str) -> Result<String, std::io::Error> {
    let content = std::fs::read(file_path)?;
    let digest = md5::compute(content);
    Ok(format!("{:x}", digest))
}

/// Loads pixels depending on command type (image or GIF)
fn load_pixels_from_command(cmd: &Command) -> Result<Vec<Hct>, Box<dyn Error>> {
    match cmd {
        Command::Img { path } => load_image(path),
        Command::Gif { path } => load_gif(path),
    }
}

/// Builds a Polka histogram from an array of pixels
fn build_polka(pixels: &[Hct]) -> Polka {
    let mut polka = Polka::new(pixels.len() as u32);
    for color in pixels.iter() {
        polka.add(color); // Add each color to the histogram
    }
    polka
}

/// Builds a color scheme based on the Polka histogram
fn build_scheme(polka: &Polka, contrast: f64, dark: bool) -> Result<Scheme, Box<dyn Error>> {
    Scheme::builder()
        .set_dark(dark) // Use dark theme
        .set_seed_color(polka.to_vec(), polka.pixels) // Set base colors from histogram
        .set_variant(scheme::Variant::TonalSpot) // Use TonalSpot variant
        .set_contrast_level(contrast)? // Set contrast level
        .build() // Build the scheme
}

/// Main processing function: loads image, builds scheme, and processes templates
fn process(args: Arguments, config: Config) -> Result<String, Box<dyn Error>> {
    // Load pixels from image
    let pixels = load_pixels_from_command(&args.command)?;
    // Build histogram
    let polka = build_polka(&pixels);
    // Build color scheme
    let scheme = build_scheme(
        &polka,
        args.contrast_lvl.unwrap_or(1.0),
        args.dark.unwrap_or(true),
    )?;

    // If --print flag is set, output information
    if args.print {
        polka.print_top_color();
        println!("{}", scheme.to_pretty_string());
    } else {
        // Otherwise process templates
        let processor = TemplateProcessor {
            config,
            color_scheme: scheme.to_hashmap_hex(), // Convert scheme to hashmap
        };
        processor.process()?;
    }

    // Return scheme as JSON string
    Ok(to_string_pretty(&scheme.to_hashmap_hex())?)
}

/// Loads configuration from file
fn load_config(path: Option<&str>) -> Result<Config, Box<dyn Error>> {
    // Determine config file path
    let config_path = if let Some(path) = path {
        PathBuf::from_str(path)?
    } else {
        // Use default path: ~/.config/config.toml
        dirs::home_dir()
            .ok_or_else(|| "cannot detect home dir".to_string())?
            .join(".config")
            .join("config.toml")
    };

    // Read and parse config file
    let config_content = fs::read_to_string(config_path).expect("cannot load config");
    Ok(toml::from_str(&config_content)?)
}

/// Creates cache directory path for a specific image hash
fn cache_dir_for_hash(hash: &str) -> Result<PathBuf, Box<dyn Error>> {
    let home = dirs::home_dir().ok_or_else(|| "cannot detect home dir".to_string())?;
    Ok(home.join(".cache").join("themebuilder").join(hash))
}

/// Main logic for handling scenarios: cache usage, updates, previews
fn handle_flow(
    args: Arguments,
    config: Config,
    cache_dir: PathBuf,
    cache_path: PathBuf,
) -> Result<(), Box<dyn Error>> {
    // Preview mode: always process and output, don't use cache
    if args.print {
        println!("Processing image for preview (not using cache)...");
        process(args, config)?;
        return Ok(());
    }

    // Update mode: always process and update cache
    if args.update {
        println!("Processing image and updating cache...");
        if let Ok(scheme) = process(args, config) {
            write_cache(&cache_dir, &cache_path, &scheme)?;
            println!("Cache updated successfully!");
        }
        return Ok(());
    }

    // Normal mode: try cache first, otherwise calculate and create cache
    if cache_path.exists() {
        println!("Using cached scheme...");
        use_cached_scheme(config, &cache_path)?;
    } else {
        println!("No cache found, processing image and creating cache...");
        if let Ok(scheme) = process(args, config) {
            write_cache(&cache_dir, &cache_path, &scheme)?;
            println!("Cache created successfully!");
        }
    }

    Ok(())
}

/// Writes scheme to cache
fn write_cache(cache_dir: &Path, cache_path: &Path, scheme: &str) -> Result<(), Box<dyn Error>> {
    // Create cache directory if it doesn't exist
    fs::create_dir_all(cache_dir)?;
    // Write scheme to file
    fs::write(cache_path, scheme)?;
    Ok(())
}

/// Uses saved scheme from cache
fn use_cached_scheme(config: Config, cache_path: &Path) -> Result<(), Box<dyn Error>> {
    // Read scheme from cache
    let scheme_content = fs::read_to_string(cache_path)?;
    // Parse JSON scheme
    let scheme_hashmap = from_str(&scheme_content)?;

    // Process templates with cached scheme
    let processor = TemplateProcessor {
        config,
        color_scheme: scheme_hashmap,
    };
    processor.process()?;
    Ok(())
}

/// Main application function
fn main() -> Result<(), Box<dyn Error>> {
    // Parse command line arguments
    let args = Arguments::parse();
    // Load configuration
    let config = load_config(args.config.as_deref())?;

    // Get path to image file
    let hash_path = match &args.command {
        Command::Img { path } | Command::Gif { path } => path,
    };

    // Calculate image hash for caching
    let img_hash = calculate_md5_from_file(hash_path)?;
    let cache_dir = cache_dir_for_hash(&img_hash)?;
    let cache_path = cache_dir.join("scheme.json");

    // Run main processing flow
    handle_flow(args, config, cache_dir, cache_path)
}
