// scheme/surface_color.rs
use serde::Serialize;

use super::color::ColorPair;
use super::palette::Palette;
use super::utils::tone_with_contrast;

#[derive(Serialize)]
pub struct SurfaceColor {
    pub surface: ColorPair,
    pub surface_dim: ColorPair,
    pub surface_bright: ColorPair,
    pub surface_container: ColorPair,
    pub surface_container_lowest: ColorPair,
    pub surface_container_low: ColorPair,
    pub surface_container_high: ColorPair,
    pub surface_container_highest: ColorPair,
    pub outline: ColorPair,
    pub outline_variant: ColorPair,
}

pub struct SurfaceColorBuilder {
    surface: Option<ColorPair>,
    surface_dim: Option<ColorPair>,
    surface_bright: Option<ColorPair>,
    surface_container: Option<ColorPair>,
    surface_container_lowest: Option<ColorPair>,
    surface_container_low: Option<ColorPair>,
    surface_container_high: Option<ColorPair>,
    surface_container_highest: Option<ColorPair>,
    outline: Option<ColorPair>,
    outline_variant: Option<ColorPair>,
}

impl SurfaceColorBuilder {
    pub fn new() -> Self {
        SurfaceColorBuilder {
            surface: None,
            surface_dim: None,
            surface_bright: None,
            surface_container: None,
            surface_container_lowest: None,
            surface_container_low: None,
            surface_container_high: None,
            surface_container_highest: None,
            outline: None,
            outline_variant: None,
        }
    }

    pub fn build(
        self,
        neutral1: &Palette,
        neutral2: &Palette,
        is_dark: bool,
        contrast: f64,
    ) -> SurfaceColor {
        let (
            surface_t,
            surface_dim_t,
            surface_bright_t,
            surface_container_t,
            surface_container_lowest_t,
            surface_container_low_t,
            surface_container_high_t,
            surface_container_highest_t,
            outline_t,
            outline_variant_t,
            on_surface_t,
        ) = if is_dark {
            (
                6.0, 6.0, 24.0, 12.0, 4.0, 10.0, 17.0, 22.0, 60.0, 30.0, 90.0,
            )
        } else {
            (
                98.0, 87.0, 98.0, 94.0, 100.0, 96.0, 92.0, 90.0, 50.0, 80.0, 10.0,
            )
        };

        fn make_surface_pair(
            base_tone: f64,
            text_tone: f64,
            contrast: f64,
            neutral1: &Palette,
        ) -> ColorPair {
            let base_tone_c = tone_with_contrast(base_tone, contrast);
            let text_tone_c = tone_with_contrast(text_tone, contrast);
            ColorPair::from_palette_pair(neutral1, base_tone_c, text_tone_c)
        }

        fn make_outline_pair(base_tone: f64, contrast: f64, neutral2: &Palette) -> ColorPair {
            let base_tone_c = tone_with_contrast(base_tone, contrast);
            ColorPair::from_palette(neutral2, base_tone_c)
        }

        SurfaceColor {
            surface: self
                .surface
                .unwrap_or_else(|| make_surface_pair(surface_t, on_surface_t, contrast, neutral1)),
            surface_dim: self.surface_dim.unwrap_or_else(|| {
                make_surface_pair(surface_dim_t, on_surface_t, contrast, neutral1)
            }),
            surface_bright: self.surface_bright.unwrap_or_else(|| {
                make_surface_pair(surface_bright_t, on_surface_t, contrast, neutral1)
            }),
            surface_container: self.surface_container.unwrap_or_else(|| {
                make_surface_pair(surface_container_t, on_surface_t, contrast, neutral1)
            }),
            surface_container_lowest: self.surface_container_lowest.unwrap_or_else(|| {
                make_surface_pair(surface_container_lowest_t, on_surface_t, contrast, neutral1)
            }),
            surface_container_low: self.surface_container_low.unwrap_or_else(|| {
                make_surface_pair(surface_container_low_t, on_surface_t, contrast, neutral1)
            }),
            surface_container_high: self.surface_container_high.unwrap_or_else(|| {
                make_surface_pair(surface_container_high_t, on_surface_t, contrast, neutral1)
            }),
            surface_container_highest: self.surface_container_highest.unwrap_or_else(|| {
                make_surface_pair(
                    surface_container_highest_t,
                    on_surface_t,
                    contrast,
                    neutral1,
                )
            }),
            outline: self
                .outline
                .unwrap_or_else(|| make_outline_pair(outline_t, contrast, neutral2)),
            outline_variant: self
                .outline_variant
                .unwrap_or_else(|| make_outline_pair(outline_variant_t, contrast, neutral2)),
        }
    }
}
