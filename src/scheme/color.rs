// scheme/color.rs
use colored::Color;
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;

use super::palette::Palette;

#[derive(Serialize)]
pub struct ColorPair {
    pub base_color: Option<(RGB, String, Hct)>,
    pub text_color: Option<(RGB, String, Hct)>,
}

impl ColorPair {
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

// Тип RGB из внешней библиотеки
pub type RGB = material_color_utilities_rs::util::color::RGB;

// Helper function to parse hex color
fn parse_hex_color(hex: &str) -> Result<(u8, u8, u8), std::num::ParseIntError> {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16)?;
    let g = u8::from_str_radix(&hex[2..4], 16)?;
    let b = u8::from_str_radix(&hex[4..6], 16)?;
    Ok((r, g, b))
}

impl ColorPair {
    /// Вытаскивает (RGB, hex, Hct) из палитры по тону.
    pub fn from_palette(palette: &Palette, tone: f64) -> Self {
        let t = tone.round().clamp(0.0, 99.0) as u8;

        if let Some((hct, argb, hex)) = palette.get_from_tone(t) {
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            ColorPair::new(Some((rgb, hex.clone(), hct.clone())), None)
        } else {
            ColorPair::new(None, None)
        }
    }

    /// Создает пару цветов из двух тонов
    pub fn from_palette_pair(palette: &Palette, base_tone: f64, text_tone: f64) -> Self {
        let base_t = base_tone.round().clamp(0.0, 99.0) as u8;
        let text_t = text_tone.round().clamp(0.0, 99.0) as u8;

        let base = palette.get_from_tone(base_t);
        let text = palette.get_from_tone(text_t);

        let base_pair = base.map(|(hct, argb, hex)| {
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            (rgb, hex.clone(), hct.clone())
        });

        let text_pair = text.map(|(hct, argb, hex)| {
            let rgb = RGB::from([argb[1], argb[2], argb[3]]);
            (rgb, hex.clone(), hct.clone())
        });

        ColorPair::new(base_pair, text_pair)
    }

    /// Форматирует запись цвета для красивого вывода
    pub fn format_entry(&self, key: &str, color: Color) -> String {
        use colored::*;

        let value_str = match &self.base_color {
            Some((_, hex, _)) => hex.to_string(),
            None => "None".to_string(),
        };

        let colored_value = if let Some((_, hex, _)) = &self.base_color {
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
}
