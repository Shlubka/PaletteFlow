// scheme/color.rs
// use colored::Color;
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;

use super::palette::Palette;

/// Represents a pair of colors: a base color and a text color
#[derive(Serialize)]
pub struct ColorPair {
    /// Base color stored as (RGB value, hex string, HCT color)
    pub base_color: Option<(RGB, String, Hct)>,
    /// Text color stored as (RGB value, hex string, HCT color)
    pub text_color: Option<(RGB, String, Hct)>,
}

impl ColorPair {
    /// Creates a new ColorPair
    pub fn new(
        base_color: Option<(RGB, String, Hct)>,
        text_color: Option<(RGB, String, Hct)>,
    ) -> Self {
        ColorPair {
            base_color,
            text_color,
        }
    }
}

// RGB type from external library
pub type RGB = material_color_utilities_rs::util::color::RGB;

impl ColorPair {
    /// Extracts (RGB, hex, Hct) from palette by tone
    pub fn from_palette(palette: &Palette, tone: f64) -> Self {
        // Clamp and round tone to valid range [0, 99]
        let t = tone.round().clamp(0.0, 99.0) as u8;

        // Get color from palette at specified tone
        if let Some((hct, argb, hex)) = palette.get_from_tone(t) {
            // Convert ARGB to RGB (skip alpha channel)
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            ColorPair::new(Some((rgb, hex.clone(), *hct)), None)
        } else {
            ColorPair::new(None, None)
        }
    }

    /// Creates a color pair from two tones (base and text)
    pub fn from_palette_pair(palette: &Palette, base_tone: f64, text_tone: f64) -> Self {
        // Clamp and round both tones to valid range [0, 99]
        let base_t = base_tone.round().clamp(0.0, 99.0) as u8;
        let text_t = text_tone.round().clamp(0.0, 99.0) as u8;

        // Get colors from palette for both tones
        let base = palette.get_from_tone(base_t);
        let text = palette.get_from_tone(text_t);

        // Process base color
        let base_pair = base.map(|(hct, argb, hex)| {
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            (rgb, hex.clone(), *hct)
        });

        // Process text color
        let text_pair = text.map(|(hct, argb, hex)| {
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            (rgb, hex.clone(), *hct)
        });

        ColorPair::new(base_pair, text_pair)
    }
}
