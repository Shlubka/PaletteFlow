// scheme/palette.rs
use material_color_utilities_rs::htc::Hct;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct Palette {
    pallet: HashMap<u8, (Hct, [u8; 4], String)>,
}

impl Palette {
    pub fn new() -> Self {
        Self {
            pallet: HashMap::new(),
        }
    }

    pub fn add_primary(&mut self, hue: f64) {
        for i in 0..100 {
            let chroma = match i % 100 {
                0 | 10 | 50 => 40.0,
                _ => 48.0,
            };

            let hct_color = Hct::from(hue, chroma, i as f64);
            let rgb_color = hct_color.to_int();
            let hex_color = format!(
                "#{:02X}{:02X}{:02X}",
                rgb_color[1], rgb_color[2], rgb_color[3]
            );
            self.pallet.insert(i, (hct_color, rgb_color, hex_color));
        }
    }

    pub fn add(&mut self, hue: f64, chroma: f64) {
        for i in 0..100 {
            let hct_color = Hct::from(hue, chroma, i as f64);
            let rgb_color = hct_color.to_int();
            let hex_color = format!(
                "#{:02X}{:02X}{:02X}",
                rgb_color[1], rgb_color[2], rgb_color[3]
            );
            self.pallet.insert(i, (hct_color, rgb_color, hex_color));
        }
    }

    pub fn get_from_tone(&self, tone: u8) -> Option<&(Hct, [u8; 4], String)> {
        self.pallet.get(&tone)
    }

    pub fn get_hex_from_tone(&self, tone: u8) -> Option<String> {
        self.pallet.get(&tone).map(|(_, _, hex)| hex.clone())
    }
}
