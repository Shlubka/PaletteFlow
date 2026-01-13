// scheme/mod.rs
pub mod color;
pub mod palette;
pub mod scheme;
pub mod scheme_color;
pub mod surface_color;
pub mod types;
pub mod utils;

// Re-exports
pub use color::ColorPair;
pub use palette::Palette;
pub use scheme::{Scheme, SchemeBuilder};
pub use scheme_color::{ErrorColor, SchemeColor, SchemeColorBuilder};
pub use surface_color::{SurfaceColor, SurfaceColorBuilder};
pub use types::Variant;
pub use utils::tone_with_contrast;
