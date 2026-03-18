// GlowTerm UI — window management, tabs, splits, status bar

pub use winit;

/// Default window configuration for GlowTerm.
pub struct WindowConfig {
    pub title: &'static str,
    pub width: f64,
    pub height: f64,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: "GlowTerm",
            width: 1280.0,
            height: 720.0,
        }
    }
}
