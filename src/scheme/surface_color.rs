// scheme/surface_color.rs
use serde::Serialize;

use super::color::ColorPair;
use super::palette::Palette;
use super::utils::tone_with_contrast;

/// Represents surface colors used for backgrounds, containers, and outlines
/// These colors define the "canvas" on which content is displayed
#[derive(Serialize)]
pub struct SurfaceColor {
    /// Main surface color and its text color
    pub surface: ColorPair,
    /// Dimmed surface color (for subtle backgrounds)
    pub surface_dim: ColorPair,
    /// Bright surface color (for highlighted areas)
    pub surface_bright: ColorPair,
    /// Standard container surface color
    pub surface_container: ColorPair,
    /// Lowest elevation container (closest to base surface)
    pub surface_container_lowest: ColorPair,
    /// Low elevation container
    pub surface_container_low: ColorPair,
    /// High elevation container
    pub surface_container_high: ColorPair,
    /// Highest elevation container (most raised)
    pub surface_container_highest: ColorPair,
    /// Primary outline color for borders and dividers
    pub outline: ColorPair,
    /// Variant outline color for subtle borders
    pub outline_variant: ColorPair,
}

/// Builder for SurfaceColor that allows custom configuration or uses defaults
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
    /// Creates a new empty SurfaceColorBuilder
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

    /// Builds the SurfaceColor using provided palettes and theme settings
    ///
    /// # Arguments
    /// * `neutral1` - Primary neutral palette for surfaces
    /// * `neutral2` - Secondary neutral palette for outlines
    /// * `is_dark` - Whether the theme is dark mode
    /// * `contrast` - Contrast level (-1.0 to 1.0)
    pub fn build(
        self,
        neutral1: &Palette,
        neutral2: &Palette,
        is_dark: bool,
        contrast: f64,
    ) -> SurfaceColor {
        // Define tone values for dark and light modes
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
            // Dark mode tones (0 = black, 100 = white)
            (
                6.0,  // surface: very dark
                6.0,  // surface_dim: same as surface
                24.0, // surface_bright: slightly lighter
                12.0, // surface_container: dark container
                4.0,  // surface_container_lowest: almost black
                10.0, // surface_container_low: dark
                17.0, // surface_container_high: medium dark
                22.0, // surface_container_highest: lighter dark
                60.0, // outline: medium gray
                30.0, // outline_variant: dark gray
                90.0, // on_surface: light text
            )
        } else {
            // Light mode tones
            (
                98.0,  // surface: almost white
                87.0,  // surface_dim: light gray
                98.0,  // surface_bright: white
                94.0,  // surface_container: very light gray
                100.0, // surface_container_lowest: pure white
                96.0,  // surface_container_low: off-white
                92.0,  // surface_container_high: light gray
                90.0,  // surface_container_highest: medium light gray
                50.0,  // outline: medium gray
                80.0,  // outline_variant: light gray
                10.0,  // on_surface: dark text
            )
        };

        /// Helper function to create a surface color pair with contrast adjustment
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

        /// Helper function to create an outline color pair with contrast adjustment
        fn make_outline_pair(base_tone: f64, contrast: f64, neutral2: &Palette) -> ColorPair {
            let base_tone_c = tone_with_contrast(base_tone, contrast);
            ColorPair::from_palette(neutral2, base_tone_c)
        }

        // Build SurfaceColor, using custom values if provided or defaults otherwise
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
