// scheme/palette.rs
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;
use std::collections::HashMap;

/// Represents a color palette with colors indexed by tone (0-99)
#[derive(Serialize)]
pub struct Palette {
    /// Map from tone value (0-99) to (HCT color, ARGB array, hex string)
    pallet: HashMap<u8, (Hct, [u8; 4], String)>,
}

impl Palette {
    /// Creates a new empty palette
    pub fn new() -> Self {
        Self {
            pallet: HashMap::new(),
        }
    }

    /// Adds a primary color palette with varying chroma at fixed hue
    pub fn add_primary(&mut self, hue: f64) {
        for i in 0..100 {
            // Chroma varies at specific tones for visual interest
            let chroma = match i % 100 {
                0 | 10 | 50 => 40.0, // Lower chroma at tones 0, 10, 50
                _ => 48.0,           // Higher chroma for other tones
            };

            // Create HCT color from hue, chroma, and tone
            let hct_color = Hct::from(hue, chroma, i as f64);
            // Convert to ARGB array [alpha, red, green, blue]
            let rgb_color = hct_color.to_int();
            // Format hex string (RRGGBB)
            let hex_color = format!(
                "#{:02X}{:02X}{:02X}",
                rgb_color[1],
                rgb_color[2],
                rgb_color[3] // Skip alpha channel
            );
            // Store in palette
            self.pallet.insert(i, (hct_color, rgb_color, hex_color));
        }
    }

    /// Adds a custom color palette with fixed hue and chroma across all tones
    pub fn add(&mut self, hue: f64, chroma: f64) {
        for i in 0..100 {
            // Create HCT color with constant hue and chroma
            let hct_color = Hct::from(hue, chroma, i as f64);
            let rgb_color = hct_color.to_int();
            let hex_color = format!(
                "#{:02X}{:02X}{:02X}",
                rgb_color[1], rgb_color[2], rgb_color[3]
            );
            self.pallet.insert(i, (hct_color, rgb_color, hex_color));
        }
    }

    /// Retrieves color data (HCT, ARGB, hex) for a specific tone
    pub fn get_from_tone(&self, tone: u8) -> Option<&(Hct, [u8; 4], String)> {
        self.pallet.get(&tone)
    }

    /// Retrieves only the hex string for a specific tone
    pub fn get_hex_from_tone(&self, tone: u8) -> Option<String> {
        self.pallet.get(&tone).map(|(_, _, hex)| hex.clone())
    }
}
