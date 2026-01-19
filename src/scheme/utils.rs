// scheme/utils.rs
pub fn tone_with_contrast(tone: f64, contrast: f64) -> f64 {
    let expanded = 50.0 + (tone - 50.0) * (1.0 + contrast);
    expanded.clamp(5.0, 95.0)
}

// macro_rules! hashmap {
//     ($($key:expr => $value:expr),* $(,)?) => {{
//         let mut map = std::collections::HashMap::new();
//         $(map.insert($key.to_string(), $value);)*
//         map
//         }};
// }
//
// macro_rules! hashmap_any {
//     ($($key:expr => $value:expr),* $(,)?) => {{
//         let mut map = std::collections::HashMap::new();
//         $(map.insert($key, $value);)*
//         map
//         }};
// }
