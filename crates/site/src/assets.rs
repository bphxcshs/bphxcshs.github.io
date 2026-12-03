// Embedded static assets for inline delivery
// Paths are relative to this file (crates/site/src/assets.rs)

/// Main JavaScript (GSAP animations, scroll corridor, canvas ground, etc.)
pub const MAIN_JS: &str = include_str!("../../../public/main.js");

/// Main stylesheet (corridor walk, stations, intro, responsive, reduced-motion)
pub const STYLE_CSS: &str = include_str!("../../../public/style.css");

/// Returns (JS, CSS) tuple for convenience
pub fn get_assets() -> (&'static str, &'static str) {
    (MAIN_JS, STYLE_CSS)
}