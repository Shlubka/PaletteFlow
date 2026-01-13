// scheme/types.rs
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
pub enum Variant {
    TonalSpot,
    // Monochrome,
    // Neutral,
    // Vibrant,
    // Content,
    // Fidelity,
}
