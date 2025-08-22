/*!
Data module for guidance systems.

This module contains preset guidance systems and default configurations.
*/

pub mod presets;

// Re-exports
pub use presets::{PresetGuidanceSystems, initialize_presets};
