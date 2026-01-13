// scheme/scheme_color.rs
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;

use super::color::{ColorPair, RGB};

#[derive(Serialize)]
pub struct SchemeColor {
    pub color: ColorPair,
    pub color_container: ColorPair,
}

impl SchemeColor {
    pub fn builder() -> SchemeColorBuilder {
        SchemeColorBuilder::new()
    }
}

pub struct SchemeColorBuilder {
    color: Option<ColorPair>,
    color_container: Option<ColorPair>,
}

impl SchemeColorBuilder {
    pub fn new() -> Self {
        SchemeColorBuilder {
            color: None,
            color_container: None,
        }
    }

    pub fn color(mut self, color: ColorPair) -> Self {
        self.color = Some(color);
        self
    }

    pub fn color_container(mut self, color_container: ColorPair) -> Self {
        self.color_container = Some(color_container);
        self
    }

    pub fn build(self) -> SchemeColor {
        SchemeColor {
            color: self.color.expect("color must be set"),
            color_container: self.color_container.expect("color_container must be set"),
        }
    }
}

#[derive(Serialize)]
pub struct ErrorColor {
    pub err_color: ColorPair,
    pub err_color_container: ColorPair,
}

impl ErrorColor {
    pub fn new(dark: bool) -> Self {
        let hue = 25.0;
        let chroma = 84.0;

        let (base_tone, text_tone, container_tone, text_container_tone) = if dark {
            (80.0, 20.0, 30.0, 90.0)
        } else {
            (40.0, 100.0, 90.0, 10.0)
        };

        // Используем стандартную палитру для ошибок
        let error_base_hct = Hct::from(hue, chroma, base_tone);
        let error_base_rgb: [u8; 3] = error_base_hct.to_int()[1..4].try_into().unwrap();
        let error_base_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_base_rgb[0], error_base_rgb[1], error_base_rgb[2]
        );

        let error_text_hct = Hct::from(hue, chroma, text_tone);
        let error_text_rgb: [u8; 3] = error_text_hct.to_int()[1..4].try_into().unwrap();
        let error_text_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_text_rgb[0], error_text_rgb[1], error_text_rgb[2]
        );

        let error_container_base_hct = Hct::from(hue, chroma, container_tone);
        let error_container_base_rgb: [u8; 3] =
            error_container_base_hct.to_int()[1..4].try_into().unwrap();
        let error_container_base_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_container_base_rgb[0], error_container_base_rgb[1], error_container_base_rgb[2]
        );

        let error_container_text_hct = Hct::from(hue, chroma, text_container_tone);
        let error_container_text_rgb: [u8; 3] =
            error_container_text_hct.to_int()[1..4].try_into().unwrap();
        let error_container_text_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_container_text_rgb[0], error_container_text_rgb[1], error_container_text_rgb[2]
        );

        let color_pair = ColorPair::new(
            Some((error_base_rgb.into(), error_base_hex, error_base_hct)),
            Some((error_text_rgb.into(), error_text_hex, error_text_hct)),
        );

        let container_pair = ColorPair::new(
            Some((
                error_container_base_rgb.into(),
                error_container_base_hex,
                error_container_base_hct,
            )),
            Some((
                error_container_text_rgb.into(),
                error_container_text_hex,
                error_container_text_hct,
            )),
        );

        ErrorColor {
            err_color: color_pair,
            err_color_container: container_pair,
        }
    }
}
