// scheme/scheme_color.rs
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;

use super::color::ColorPair;

/// Represents a color scheme for a specific color role (e.g., primary, secondary)
/// Contains both the main color and its container variant
#[derive(Serialize)]
pub struct SchemeColor {
    /// The main color and its corresponding text color
    pub color: ColorPair,
    /// The container color and its corresponding text color
    pub color_container: ColorPair,
}

impl SchemeColor {
    /// Creates a new SchemeColorBuilder for constructing SchemeColor instances
    pub fn builder() -> SchemeColorBuilder {
        SchemeColorBuilder::new()
    }
}

/// Builder for SchemeColor to ensure all required fields are set
pub struct SchemeColorBuilder {
    color: Option<ColorPair>,
    color_container: Option<ColorPair>,
}

impl SchemeColorBuilder {
    /// Creates a new empty SchemeColorBuilder
    pub fn new() -> Self {
        SchemeColorBuilder {
            color: None,
            color_container: None,
        }
    }

    /// Sets the main color pair
    pub fn color(mut self, color: ColorPair) -> Self {
        self.color = Some(color);
        self
    }

    /// Sets the container color pair
    pub fn color_container(mut self, color_container: ColorPair) -> Self {
        self.color_container = Some(color_container);
        self
    }

    /// Builds the SchemeColor, ensuring all required fields are set
    pub fn build(self) -> SchemeColor {
        SchemeColor {
            color: self.color.expect("color must be set"),
            color_container: self.color_container.expect("color_container must be set"),
        }
    }
}

/// Error color scheme with predefined hue and chroma
/// Error colors are typically red/orange to indicate problems or warnings
#[derive(Serialize)]
pub struct ErrorColor {
    /// Error color and its text color
    pub err_color: ColorPair,
    /// Error container color and its text color
    pub err_color_container: ColorPair,
}

impl ErrorColor {
    /// Creates a new ErrorColor scheme based on dark/light mode
    pub fn new(dark: bool) -> Self {
        let hue = 25.0; // Orange-red hue for error colors
        let chroma = 84.0; // High chroma for visibility

        // Define tone mappings for dark and light modes
        let (base_tone, text_tone, container_tone, text_container_tone) = if dark {
            (80.0, 20.0, 30.0, 90.0) // Dark mode tones
        } else {
            (40.0, 100.0, 90.0, 10.0) // Light mode tones
        };

        // Create base error color
        let error_base_hct = Hct::from(hue, chroma, base_tone);
        let error_base_rgb: [u8; 3] = error_base_hct.to_int()[1..4].try_into().unwrap();
        let error_base_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_base_rgb[0], error_base_rgb[1], error_base_rgb[2]
        );

        // Create text color for base error
        let error_text_hct = Hct::from(hue, chroma, text_tone);
        let error_text_rgb: [u8; 3] = error_text_hct.to_int()[1..4].try_into().unwrap();
        let error_text_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_text_rgb[0], error_text_rgb[1], error_text_rgb[2]
        );

        // Create error container color
        let error_container_base_hct = Hct::from(hue, chroma, container_tone);
        let error_container_base_rgb: [u8; 3] =
            error_container_base_hct.to_int()[1..4].try_into().unwrap();
        let error_container_base_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_container_base_rgb[0], error_container_base_rgb[1], error_container_base_rgb[2]
        );

        // Create text color for error container
        let error_container_text_hct = Hct::from(hue, chroma, text_container_tone);
        let error_container_text_rgb: [u8; 3] =
            error_container_text_hct.to_int()[1..4].try_into().unwrap();
        let error_container_text_hex = format!(
            "#{:02x}{:02x}{:02x}",
            error_container_text_rgb[0], error_container_text_rgb[1], error_container_text_rgb[2]
        );

        // Create color pairs
        let color_pair = ColorPair::new(
            Some((error_base_rgb, error_base_hex, error_base_hct)),
            Some((error_text_rgb, error_text_hex, error_text_hct)),
        );

        let container_pair = ColorPair::new(
            Some((
                error_container_base_rgb,
                error_container_base_hex,
                error_container_base_hct,
            )),
            Some((
                error_container_text_rgb,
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
