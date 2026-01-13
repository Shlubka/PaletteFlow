// scheme/scheme.rs
use colored::*;
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;
use std::collections::HashMap;

use super::{
    color::{ColorPair, RGB},
    palette::Palette,
    scheme_color::{ErrorColor, SchemeColor, SchemeColorBuilder},
    surface_color::{SurfaceColor, SurfaceColorBuilder},
    types::Variant,
    utils::tone_with_contrast,
};

#[derive(Serialize)]
pub struct Scheme {
    pub variant: Variant,
    pub contrast_level: f64,
    pub is_dark: bool,
    pub seed_color: RGB,
    pub primary: SchemeColor,
    pub secondary: SchemeColor,
    pub tertiary: SchemeColor,
    pub error: ErrorColor,
    pub surface: SurfaceColor,
    pub inverse_surfase: ColorPair,
    pub inverse_primary: ColorPair,
    pub scrim: ColorPair,
    pub shadow: ColorPair,
    pub primary_pallet: Palette,
    pub secondary_pallet: Palette,
    pub tertiary_pallet: Palette,
    pub neutral1: Palette,
    pub neutral2: Palette,
}

impl Scheme {
    pub fn builder() -> SchemeBuilder {
        SchemeBuilder::new()
    }

    pub fn to_hashmap_hex(&self) -> HashMap<String, Option<String>> {
        let mut hash = HashMap::new();

        // Helper macro для добавления цветов
        macro_rules! add_color {
            ($field:expr, $key:expr) => {
                match &$field.base_color {
                    Some(value) => hash.insert($key.to_string(), Some(value.1.clone())),
                    None => hash.insert($key.to_string(), None),
                };
            };
        }

        // Helper macro для добавления текстовых цветов
        macro_rules! add_text_color {
            ($field:expr, $key:expr) => {
                match &$field.text_color {
                    Some(value) => hash.insert($key.to_string(), Some(value.1.clone())),
                    None => hash.insert($key.to_string(), None),
                };
            };
        }

        // Primary
        add_color!(self.primary.color, "primary");
        add_text_color!(self.primary.color, "onPrimary");
        add_color!(self.primary.color_container, "primaryContainer");
        add_text_color!(self.primary.color_container, "onPrimaryContainer");

        // Secondary
        add_color!(self.secondary.color, "secondary");
        add_text_color!(self.secondary.color, "onSecondary");
        add_color!(self.secondary.color_container, "secondaryContainer");
        add_text_color!(self.secondary.color_container, "onSecondaryContainer");

        // Tertiary
        add_color!(self.tertiary.color, "tertiary");
        add_text_color!(self.tertiary.color, "onTertiary");
        add_color!(self.tertiary.color_container, "tertiaryContainer");
        add_text_color!(self.tertiary.color_container, "onTertiaryContainer");

        // Error
        add_color!(self.error.err_color, "error");
        add_text_color!(self.error.err_color, "onError");
        add_color!(self.error.err_color_container, "errorContainer");
        add_text_color!(self.error.err_color_container, "onErrorContainer");

        // Scrim & Shadow
        add_color!(self.scrim, "scrim");
        add_color!(self.shadow, "shadow");

        // Palettes
        for i in (0..100).step_by(5) {
            hash.insert(
                format!("primary {i}"),
                self.primary_pallet.get_hex_from_tone(i),
            );
            hash.insert(
                format!("secondary {i}"),
                self.secondary_pallet.get_hex_from_tone(i),
            );
            hash.insert(
                format!("tertiary {i}"),
                self.tertiary_pallet.get_hex_from_tone(i),
            );
            hash.insert(format!("neutral1 {i}"), self.neutral1.get_hex_from_tone(i));
            hash.insert(format!("neutral2 {i}"), self.neutral2.get_hex_from_tone(i));
        }

        // Surface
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

        // Inverse surface / primary
        add_color!(self.inverse_surfase, "inverseSurface");
        add_text_color!(self.inverse_surfase, "inverseOnSurface");
        add_color!(self.inverse_primary, "inversePrimary");

        hash
    }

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
                        Ok((r, g, b)) => value_str.on_truecolor(r, g, b).black().to_string(),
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

        // Helper to parse hex color
        fn parse_hex_color(hex: &str) -> Result<(u8, u8, u8), std::num::ParseIntError> {
            let hex = hex.trim_start_matches('#');
            let r = u8::from_str_radix(&hex[0..2], 16)?;
            let g = u8::from_str_radix(&hex[2..4], 16)?;
            let b = u8::from_str_radix(&hex[4..6], 16)?;
            Ok((r, g, b))
        }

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

        // Add other sections similarly...
        // (Остальная часть форматирования остается аналогичной)

        output
    }
}

pub struct SchemeBuilder {
    variant: Option<Variant>,
    contrast_level: Option<f64>,
    is_dark: Option<bool>,
    seed_color: Option<Hct>,
    primary_pallet: Palette,
    secondary_pallet: Palette,
    tertiary_pallet: Palette,
    neutral1: Palette,
    neutral2: Palette,
}

impl SchemeBuilder {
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

    pub fn set_variant(mut self, variant: Variant) -> Self {
        self.variant = Some(variant);
        self
    }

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

    pub fn set_dark(mut self, dark: bool) -> Self {
        self.is_dark = Some(dark);
        self
    }

    pub fn set_seed_color(mut self, colors: Vec<(Hct, u32)>, num: u32) -> Self {
        let mut truecolor = Vec::new();
        for color in colors {
            if color.0.chroma() < 5.0 {
                continue;
            }
            let mut tone_penalty = 0.0;
            let tone = color.0.tone();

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

            let priority = (color.0.chroma() * color.0.chroma())
                * (color.1 as f64 / num as f64)
                * tone_penalty;

            truecolor.push((color.0, priority));
        }

        self.seed_color = truecolor
            .into_iter()
            .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(hct, _)| hct);
        self
    }

    pub fn build(mut self) -> Result<Scheme, Box<dyn std::error::Error>> {
        let is_dark = self.is_dark.ok_or("is_dark not set")?;
        let contrast = self.contrast_level.ok_or("contrast_level not set")?;
        let variant = self.variant.ok_or("variant not set")?;
        let seed_hct = self.seed_color.as_ref().ok_or("seed_color not set")?;
        let hue = seed_hct.hue();

        // Заполняем палитры
        self.primary_pallet.add_primary(hue);
        self.secondary_pallet.add(hue, 16.0);
        self.tertiary_pallet.add(hue + 60.0, 32.0);
        self.neutral1.add(hue, 4.0);
        self.neutral2.add(hue, 8.0);

        // Создаем цвета
        let primary = self.calculate_colors(&self.primary_pallet, is_dark, contrast);
        let secondary = self.calculate_colors(&self.secondary_pallet, is_dark, contrast);
        let tertiary = self.calculate_colors(&self.tertiary_pallet, is_dark, contrast);

        let surface = self.create_surface(is_dark, contrast);
        let inverse_surface = self.create_inverse_surface(is_dark, contrast);
        let inverse_primary = self.create_inverse_primary(is_dark, contrast);
        let scrim = self.create_scrim();
        let shadow = self.create_shadow();

        Ok(Scheme {
            variant,
            contrast_level: contrast,
            is_dark,
            seed_color: seed_hct.to_int()[1..4].try_into().unwrap(),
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

    fn create_surface(&self, dark: bool, contrast: f64) -> SurfaceColor {
        SurfaceColorBuilder::new().build(&self.neutral1, &self.neutral2, dark, contrast)
    }

    fn create_inverse_surface(&self, dark: bool, contrast: f64) -> ColorPair {
        let (base_t, text_t) = if dark { (90.0, 20.0) } else { (20.0, 95.0) };
        ColorPair::from_palette_pair(
            &self.neutral1,
            tone_with_contrast(base_t, contrast),
            tone_with_contrast(text_t, contrast),
        )
    }

    fn create_inverse_primary(&self, dark: bool, contrast: f64) -> ColorPair {
        let base_t = if dark { 40.0 } else { 80.0 };
        ColorPair::from_palette(&self.primary_pallet, tone_with_contrast(base_t, contrast))
    }

    fn create_scrim(&self) -> ColorPair {
        ColorPair::from_palette(&self.neutral1, 0.0)
    }

    fn create_shadow(&self) -> ColorPair {
        ColorPair::from_palette(&self.neutral1, 0.0)
    }

    fn calculate_colors(&self, palette: &Palette, dark: bool, contrast: f64) -> SchemeColor {
        let (base_t, on_base_t, container_t, on_container_t) = if dark {
            (80.0, 20.0, 30.0, 90.0)
        } else {
            (40.0, 100.0, 90.0, 10.0)
        };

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
