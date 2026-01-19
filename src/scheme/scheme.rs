// scheme/scheme.rs
use colored::*;
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;
use std::collections::HashMap;

use super::{
    color::{ColorPair, RGB},
    palette::Palette,
    scheme_color::{ErrorColor, SchemeColor},
    surface_color::{SurfaceColor, SurfaceColorBuilder},
    types::Variant,
    utils::tone_with_contrast,
};

/// Main color scheme structure containing all color definitions for a theme
#[derive(Serialize)]
pub struct Scheme {
    pub variant: Variant,           // Color scheme variant (e.g., TonalSpot)
    pub contrast_level: f64,        // Contrast level (-1.0 to 1.0)
    pub is_dark: bool,              // Whether this is a dark theme
    pub seed_color: RGB,            // Base seed color extracted from image
    pub primary: SchemeColor,       // Primary color scheme
    pub secondary: SchemeColor,     // Secondary color scheme
    pub tertiary: SchemeColor,      // Tertiary color scheme
    pub error: ErrorColor,          // Error color scheme
    pub surface: SurfaceColor,      // Surface colors (backgrounds, containers)
    pub inverse_surfase: ColorPair, // Inverse surface colors
    pub inverse_primary: ColorPair, // Inverse primary color
    pub scrim: ColorPair,           // Scrim color (overlay/semi-transparent)
    pub shadow: ColorPair,          // Shadow color
    pub primary_pallet: Palette,    // Complete primary palette (0-99 tones)
    pub secondary_pallet: Palette,  // Complete secondary palette
    pub tertiary_pallet: Palette,   // Complete tertiary palette
    pub neutral1: Palette,          // Neutral palette 1 (low chroma)
    pub neutral2: Palette,          // Neutral palette 2 (medium chroma)
}

impl Scheme {
    /// Creates a new SchemeBuilder for constructing color schemes
    pub fn builder() -> SchemeBuilder {
        SchemeBuilder::new()
    }

    /// Converts the color scheme to a HashMap of color names to hex values
    pub fn to_hashmap_hex(&self) -> HashMap<String, Option<String>> {
        let mut hash = HashMap::new();

        // Helper macro for adding base colors
        macro_rules! add_color {
            ($field:expr, $key:expr) => {
                match &$field.base_color {
                    Some(value) => hash.insert($key.to_string(), Some(value.1.clone())),
                    None => hash.insert($key.to_string(), None),
                };
            };
        }

        // Helper macro for adding text colors
        macro_rules! add_text_color {
            ($field:expr, $key:expr) => {
                match &$field.text_color {
                    Some(value) => hash.insert($key.to_string(), Some(value.1.clone())),
                    None => hash.insert($key.to_string(), None),
                };
            };
        }

        // Primary colors
        add_color!(self.primary.color, "primary");
        add_text_color!(self.primary.color, "onPrimary");
        add_color!(self.primary.color_container, "primaryContainer");
        add_text_color!(self.primary.color_container, "onPrimaryContainer");

        // Secondary colors
        add_color!(self.secondary.color, "secondary");
        add_text_color!(self.secondary.color, "onSecondary");
        add_color!(self.secondary.color_container, "secondaryContainer");
        add_text_color!(self.secondary.color_container, "onSecondaryContainer");

        // Tertiary colors
        add_color!(self.tertiary.color, "tertiary");
        add_text_color!(self.tertiary.color, "onTertiary");
        add_color!(self.tertiary.color_container, "tertiaryContainer");
        add_text_color!(self.tertiary.color_container, "onTertiaryContainer");

        // Error colors
        add_color!(self.error.err_color, "error");
        add_text_color!(self.error.err_color, "onError");
        add_color!(self.error.err_color_container, "errorContainer");
        add_text_color!(self.error.err_color_container, "onErrorContainer");

        // Scrim & Shadow colors
        add_color!(self.scrim, "scrim");
        add_color!(self.shadow, "shadow");

        // Palette colors (every 5 tones from 0 to 95)
        for i in (0..100).step_by(5) {
            hash.insert(
                format!("primary{i}"),
                self.primary_pallet.get_hex_from_tone(i),
            );
            hash.insert(
                format!("secondary{i}"),
                self.secondary_pallet.get_hex_from_tone(i),
            );
            hash.insert(
                format!("tertiary{i}"),
                self.tertiary_pallet.get_hex_from_tone(i),
            );
            hash.insert(format!("neutral1 {i}"), self.neutral1.get_hex_from_tone(i));
            hash.insert(format!("neutral2 {i}"), self.neutral2.get_hex_from_tone(i));
        }

        // Surface colors
        add_color!(self.surface.surface, "surface");
        add_text_color!(self.surface.surface, "onSurface");
        add_color!(self.surface.surface_dim, "surfaceDim");
        add_color!(self.surface.surface_bright, "surfaceBright");
        add_color!(
            self.surface.surface_container_lowest,
            "surfaceContainerLowest"
        );
        add_color!(self.surface.surface_container_low, "surfaceContainerLow");
        add_color!(self.surface.surface_container, "surfaceContainer");
        add_color!(self.surface.surface_container_high, "surfaceContainerHigh");
        add_color!(
            self.surface.surface_container_highest,
            "surfaceContainerHighest"
        );
        add_color!(self.surface.outline, "outline");
        add_color!(self.surface.outline_variant, "outlineVariant");

        // Inverse surface / primary colors
        add_color!(self.inverse_surfase, "inverseSurface");
        add_text_color!(self.inverse_surfase, "inverseOnSurface");
        add_color!(self.inverse_primary, "inversePrimary");

        hash
    }

    /// Creates a formatted, colored string representation of the color scheme
    /// Creates a formatted, colored string representation of the color scheme
    pub fn to_pretty_string(&self) -> String {
        let hash = self.to_hashmap_hex();
        let mut output = String::new();

        // Helper function to format color entry
        fn format_entry(key: &str, value: &Option<String>, color: Color) -> String {
            let value_str = match value {
                Some(hex) => hex.to_string(),
                None => "None".to_string(),
            };

            // Try to color the value with the actual color if it's a valid hex
            let colored_value = if let Some(hex) = value {
                if hex.len() >= 6 {
                    match parse_hex_color(hex) {
                        Ok((r, g, b)) => {
                            // Use white or black text depending on color brightness
                            let brightness =
                                (r as f32 * 0.299 + g as f32 * 0.587 + b as f32 * 0.114) / 255.0;
                            if brightness > 0.5 {
                                value_str.on_truecolor(r, g, b).black().to_string()
                            } else {
                                value_str.on_truecolor(r, g, b).white().to_string()
                            }
                        }
                        Err(_) => value_str.normal().to_string(),
                    }
                } else {
                    value_str.normal().to_string()
                }
            } else {
                value_str.normal().to_string()
            };

            format!("  {}: {}\n", key.color(color).bold(), colored_value)
        }

        // Helper to parse hex color string into RGB components
        fn parse_hex_color(hex: &str) -> Result<(u8, u8, u8), Box<dyn std::error::Error>> {
            let hex = hex.trim_start_matches('#');
            if hex.len() < 6 {
                return Err("wrong hex format".into());
            }
            let r = u8::from_str_radix(&hex[0..2], 16)?;
            let g = u8::from_str_radix(&hex[2..4], 16)?;
            let b = u8::from_str_radix(&hex[4..6], 16)?;
            Ok((r, g, b))
        }

        // Header with scheme info
        output.push_str(&format!(
            "{}: {}\n",
            "Color Scheme".cyan().bold().underline(),
            self.variant
        ));
        output.push_str(&format!(
            "{}: {}\n",
            "Mode".cyan().bold(),
            if self.is_dark { "Dark" } else { "Light" }
        ));
        output.push_str(&format!(
            "{}: {:.2}\n",
            "Contrast".cyan().bold(),
            self.contrast_level
        ));
        output.push_str(&format!(
            "{}: #{:02x}{:02x}{:02x}\n\n",
            "Seed Color".cyan().bold(),
            self.seed_color[0],
            self.seed_color[1],
            self.seed_color[2]
        ));

        // Primary section
        output.push_str(&format!(
            "{}\n",
            "Primary Colors:".green().bold().underline()
        ));
        output.push_str(&format_entry("primary", &hash["primary"], Color::Green));
        output.push_str(&format_entry("onPrimary", &hash["onPrimary"], Color::Green));
        output.push_str(&format_entry(
            "primaryContainer",
            &hash["primaryContainer"],
            Color::Green,
        ));
        output.push_str(&format_entry(
            "onPrimaryContainer",
            &hash["onPrimaryContainer"],
            Color::Green,
        ));
        output.push('\n');

        // Secondary section
        output.push_str(&format!(
            "{}\n",
            "Secondary Colors:".blue().bold().underline()
        ));
        output.push_str(&format_entry("secondary", &hash["secondary"], Color::Blue));
        output.push_str(&format_entry(
            "onSecondary",
            &hash["onSecondary"],
            Color::Blue,
        ));
        output.push_str(&format_entry(
            "secondaryContainer",
            &hash["secondaryContainer"],
            Color::Blue,
        ));
        output.push_str(&format_entry(
            "onSecondaryContainer",
            &hash["onSecondaryContainer"],
            Color::Blue,
        ));
        output.push('\n');

        // Tertiary section
        output.push_str(&format!(
            "{}\n",
            "Tertiary Colors:".magenta().bold().underline()
        ));
        output.push_str(&format_entry("tertiary", &hash["tertiary"], Color::Magenta));
        output.push_str(&format_entry(
            "onTertiary",
            &hash["onTertiary"],
            Color::Magenta,
        ));
        output.push_str(&format_entry(
            "tertiaryContainer",
            &hash["tertiaryContainer"],
            Color::Magenta,
        ));
        output.push_str(&format_entry(
            "onTertiaryContainer",
            &hash["onTertiaryContainer"],
            Color::Magenta,
        ));
        output.push('\n');

        // Error section
        output.push_str(&format!("{}\n", "Error Colors:".red().bold().underline()));
        output.push_str(&format_entry("error", &hash["error"], Color::Red));
        output.push_str(&format_entry("onError", &hash["onError"], Color::Red));
        output.push_str(&format_entry(
            "errorContainer",
            &hash["errorContainer"],
            Color::Red,
        ));
        output.push_str(&format_entry(
            "onErrorContainer",
            &hash["onErrorContainer"],
            Color::Red,
        ));
        output.push('\n');

        // Surface section
        output.push_str(&format!(
            "{}\n",
            "Surface Colors:".yellow().bold().underline()
        ));
        output.push_str(&format_entry("surface", &hash["surface"], Color::Yellow));
        output.push_str(&format_entry(
            "onSurface",
            &hash["onSurface"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceDim",
            &hash["surfaceDim"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceBright",
            &hash["surfaceBright"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceContainerLowest",
            &hash["surfaceContainerLowest"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceContainerLow",
            &hash["surfaceContainerLow"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceContainer",
            &hash["surfaceContainer"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceContainerHigh",
            &hash["surfaceContainerHigh"],
            Color::Yellow,
        ));
        output.push_str(&format_entry(
            "surfaceContainerHighest",
            &hash["surfaceContainerHighest"],
            Color::Yellow,
        ));
        output.push_str(&format_entry("outline", &hash["outline"], Color::Yellow));
        output.push_str(&format_entry(
            "outlineVariant",
            &hash["outlineVariant"],
            Color::Yellow,
        ));
        output.push('\n');

        // Inverse section
        output.push_str(&format!(
            "{}\n",
            "Inverse Colors:".cyan().bold().underline()
        ));
        output.push_str(&format_entry(
            "inverseSurface",
            &hash["inverseSurface"],
            Color::Cyan,
        ));
        output.push_str(&format_entry(
            "inverseOnSurface",
            &hash["inverseOnSurface"],
            Color::Cyan,
        ));
        output.push_str(&format_entry(
            "inversePrimary",
            &hash["inversePrimary"],
            Color::Cyan,
        ));
        output.push('\n');

        // Scrim & Shadow section
        output.push_str(&format!(
            "{}\n",
            "Scrim & Shadow Colors:".white().bold().underline()
        ));
        output.push_str(&format_entry("scrim", &hash["scrim"], Color::White));
        output.push_str(&format_entry("shadow", &hash["shadow"], Color::White));
        output.push('\n');

        // Palette sections (every 10 tones for better readability)
        output.push_str(&format!(
            "{}\n",
            "Primary Palette:".green().bold().underline()
        ));
        for i in (0..100).step_by(10) {
            let key = format!("primary {}", i);
            if let Some(value) = hash.get(&key) {
                output.push_str(&format_entry(&key, value, Color::Green));
            }
        }
        output.push('\n');

        output.push_str(&format!(
            "{}\n",
            "Secondary Palette:".blue().bold().underline()
        ));
        for i in (0..100).step_by(10) {
            let key = format!("secondary {}", i);
            if let Some(value) = hash.get(&key) {
                output.push_str(&format_entry(&key, value, Color::Blue));
            }
        }
        output.push('\n');

        output.push_str(&format!(
            "{}\n",
            "Tertiary Palette:".magenta().bold().underline()
        ));
        for i in (0..100).step_by(10) {
            let key = format!("tertiary {}", i);
            if let Some(value) = hash.get(&key) {
                output.push_str(&format_entry(&key, value, Color::Magenta));
            }
        }
        output.push('\n');

        output.push_str(&format!(
            "{}\n",
            "Neutral 1 Palette:".white().bold().underline()
        ));
        for i in (0..100).step_by(10) {
            let key = format!("neutral1 {}", i);
            if let Some(value) = hash.get(&key) {
                output.push_str(&format_entry(&key, value, Color::White));
            }
        }
        output.push('\n');

        output.push_str(&format!(
            "{}\n",
            "Neutral 2 Palette:".white().bold().underline()
        ));
        for i in (0..100).step_by(10) {
            let key = format!("neutral2 {}", i);
            if let Some(value) = hash.get(&key) {
                output.push_str(&format_entry(&key, value, Color::White));
            }
        }

        output
    }
}

/// Builder pattern for constructing Scheme instances step by step
pub struct SchemeBuilder {
    variant: Option<Variant>,    // Color scheme variant
    contrast_level: Option<f64>, // Contrast level (-1.0 to 1.0)
    is_dark: Option<bool>,       // Dark/light mode
    seed_color: Option<Hct>,     // Seed HCT color
    primary_pallet: Palette,     // Primary color palette
    secondary_pallet: Palette,   // Secondary color palette
    tertiary_pallet: Palette,    // Tertiary color palette
    neutral1: Palette,           // Neutral palette 1
    neutral2: Palette,           // Neutral palette 2
}

impl SchemeBuilder {
    /// Creates a new SchemeBuilder with empty palettes
    pub fn new() -> Self {
        Self {
            variant: None,
            contrast_level: None,
            is_dark: None,
            seed_color: None,
            primary_pallet: Palette::new(),
            secondary_pallet: Palette::new(),
            tertiary_pallet: Palette::new(),
            neutral1: Palette::new(),
            neutral2: Palette::new(),
        }
    }

    /// Sets the color scheme variant
    pub fn set_variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self
    }

    /// Sets the contrast level with validation (-1.0 to 1.0)
    pub fn set_contrast_level(
        mut self,
        contrast_level: f64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        if !(-1.0..=1.0).contains(&contrast_level) {
            return Err("wrong contrast_level".into());
        }
        self.contrast_level = Some(contrast_level);
        Ok(self)
    }

    /// Sets whether the scheme is dark or light
    pub fn set_dark(mut self, dark: bool) -> Self {
        self.is_dark = Some(dark);
        self
    }

    /// Sets the seed color by analyzing and scoring a list of colors from an image
    pub fn set_seed_color(mut self, colors: Vec<(Hct, u32)>, num: u32) -> Self {
        let mut truecolor = Vec::new();

        // Score each color based on chroma, frequency, and tone
        for color in colors {
            // Skip low-chroma colors (greys)
            if color.0.chroma() < 5.0 {
                continue;
            }

            let mut tone_penalty = 0.0;
            let tone = color.0.tone();

            // Apply tone-based penalties (middle tones are preferred)
            if tone < 20.0 {
                tone_penalty += 0.01;
            } else if tone < 45.0 {
                tone_penalty += 0.2 + (tone - 20.0) * (0.5 / 25.0);
            } else if tone < 70.0 {
                tone_penalty += 1.0
            } else if tone < 85.0 {
                tone_penalty += 1.0 - (tone - 70.0) * (0.8 / 15.0)
            } else {
                tone_penalty += 0.01
            }

            // Calculate priority score: chroma² × frequency × tone_penalty
            let priority = (color.0.chroma() * color.0.chroma())
                * (color.1 as f64 / num as f64)
                * tone_penalty;

            truecolor.push((color.0, priority));
        }

        // Select the highest-priority color as seed
        self.seed_color = truecolor
            .into_iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(hct, _)| hct);
        self
    }

    /// Builds the final Scheme with all calculated colors
    pub fn build(mut self) -> Result<Scheme, Box<dyn std::error::Error>> {
        // Validate required fields are set
        let is_dark = self.is_dark.ok_or("is_dark not set")?;
        let contrast = self.contrast_level.ok_or("contrast_level not set")?;
        let variant = self.variant.ok_or("variant not set")?;
        let seed_hct = self.seed_color.as_ref().ok_or("seed_color not set")?;
        let hue = seed_hct.hue();

        // Initialize palettes with calculated hues
        self.primary_pallet.add_primary(hue);
        self.secondary_pallet.add(hue, 16.0);
        self.tertiary_pallet.add(hue + 60.0, 32.0);
        self.neutral1.add(hue, 4.0);
        self.neutral2.add(hue, 8.0);

        // Calculate main color groups
        let primary = self.calculate_colors(&self.primary_pallet, is_dark, contrast);
        let secondary = self.calculate_colors(&self.secondary_pallet, is_dark, contrast);
        let tertiary = self.calculate_colors(&self.tertiary_pallet, is_dark, contrast);

        // Calculate surface and effect colors
        let surface = self.create_surface(is_dark, contrast);
        let inverse_surface = self.create_inverse_surface(is_dark, contrast);
        let inverse_primary = self.create_inverse_primary(is_dark, contrast);
        let scrim = self.create_scrim();
        let shadow = self.create_shadow();

        Ok(Scheme {
            variant,
            contrast_level: contrast,
            is_dark,
            seed_color: seed_hct.to_int()[1..4].try_into().unwrap(), // Extract RGB from ARGB
            primary,
            secondary,
            tertiary,
            error: ErrorColor::new(is_dark),
            surface,
            inverse_surfase: inverse_surface,
            inverse_primary,
            scrim,
            shadow,
            primary_pallet: self.primary_pallet,
            secondary_pallet: self.secondary_pallet,
            tertiary_pallet: self.tertiary_pallet,
            neutral1: self.neutral1,
            neutral2: self.neutral2,
        })
    }

    /// Creates surface colors using the neutral palettes
    fn create_surface(&self, dark: bool, contrast: f64) -> SurfaceColor {
        SurfaceColorBuilder::new().build(&self.neutral1, &self.neutral2, dark, contrast)
    }

    /// Creates inverse surface colors (for dark/light mode switching)
    fn create_inverse_surface(&self, dark: bool, contrast: f64) -> ColorPair {
        let (base_t, text_t) = if dark { (90.0, 20.0) } else { (20.0, 95.0) };
        ColorPair::from_palette_pair(
            &self.neutral1,
            tone_with_contrast(base_t, contrast),
            tone_with_contrast(text_t, contrast),
        )
    }

    /// Creates inverse primary color (for accessibility)
    fn create_inverse_primary(&self, dark: bool, contrast: f64) -> ColorPair {
        let base_t = if dark { 40.0 } else { 80.0 };
        ColorPair::from_palette(&self.primary_pallet, tone_with_contrast(base_t, contrast))
    }

    /// Creates scrim color (semi-transparent overlay)
    fn create_scrim(&self) -> ColorPair {
        ColorPair::from_palette(&self.neutral1, 0.0)
    }

    /// Creates shadow color
    fn create_shadow(&self) -> ColorPair {
        ColorPair::from_palette(&self.neutral1, 0.0)
    }

    /// Calculates primary/secondary/tertiary color pairs for a palette
    fn calculate_colors(&self, palette: &Palette, dark: bool, contrast: f64) -> SchemeColor {
        // Define tone mappings for dark and light modes
        let (base_t, on_base_t, container_t, on_container_t) = if dark {
            (80.0, 20.0, 30.0, 90.0)
        } else {
            (40.0, 100.0, 90.0, 10.0)
        };

        // Create color pairs with contrast adjustment
        let color_pair = ColorPair::from_palette_pair(
            palette,
            tone_with_contrast(base_t, contrast),
            tone_with_contrast(on_base_t, contrast),
        );

        let container_pair = ColorPair::from_palette_pair(
            palette,
            tone_with_contrast(container_t, contrast),
            tone_with_contrast(on_container_t, contrast),
        );

        SchemeColor::builder()
            .color(color_pair)
            .color_container(container_pair)
            .build()
    }
}
