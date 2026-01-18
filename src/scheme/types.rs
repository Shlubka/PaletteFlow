// scheme/types.rs
use serde::Serialize;
use std::str::FromStr;

/// Color scheme variants that define the overall look and feel of the theme
#[derive(Clone, Copy, Serialize, Debug)]
pub enum Variant {
    /// Tonal Spot: Uses a single hue with different tones and a secondary accent color
    TonalSpot,
    /// Monochrome: Black, white, and gray colors only
    Monochrome,
    /// Neutral: Low-chroma colors with subtle hue variations
    Neutral,
    /// Vibrant: High-chroma, saturated colors
    Vibrant,
    /// Content: Optimized for readability and content presentation
    Content,
    /// Fidelity: Maintains the original colors as much as possible
    Fidelity,
}

impl FromStr for Variant {
    type Err = String;

    /// Parses a string into a Variant enum
    /// Supports multiple string formats for each variant
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "tonalspot" | "tonal-spot" | "tonal_spot" | "t" => Ok(Variant::TonalSpot),
            "monochrome" | "mono" | "m" => Ok(Variant::Monochrome),
            "neutral" | "n" => Ok(Variant::Neutral),
            "vibrant" | "v" => Ok(Variant::Vibrant),
            "content" | "c" => Ok(Variant::Content),
            "fidelity" | "f" => Ok(Variant::Fidelity),
            _ => Err(format!(
                "Unknown variant '{}'. Available: tonalspot, monochrome, neutral, vibrant, content, fidelity",
                s
            )),
        }
    }
}

impl std::fmt::Display for Variant {
    /// Formats the variant as a string for display purposes
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Variant::TonalSpot => "tonalspot",
            Variant::Monochrome => "monochrome",
            Variant::Neutral => "neutral",
            Variant::Vibrant => "vibrant",
            Variant::Content => "content",
            Variant::Fidelity => "fidelity",
        };
        write!(f, "{}", name)
    }
}
