// scheme/utils.rs
pub fn tone_with_contrast(tone: f64, contrast: f64) -> f64 {
    let expanded = 50.0 + (tone - 50.0) * (1.0 + contrast);
    expanded.clamp(5.0, 95.0)
}
