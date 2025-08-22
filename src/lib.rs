/*!
# fmus-guidance

A comprehensive Rust library for modeling, simulating, and prototyping guidance systems for various guided platforms.

This library serves as the "brain and eyes" of modern munitions, combining guidance algorithms,
sensor management, and decision-making systems for missiles, bombs, torpedoes, rockets,
drones, and guided artillery.

## Main Features

- Rich type system for modeling guidance technologies
- Multi-stage guidance profiles (launch, mid-course, terminal)
- Sensor fusion capabilities
- Performance modeling and simulation
- Presets library of common guidance systems
- Integration with other fmus-* modules

## Getting Started

```rust
use fmus_guidance::prelude::*;

// Get a preset guidance system
let amraam = guidance::get("aim-120");

// Access its properties
let terminal_range = amraam.terminal().range();
```
*/

// Re-exports for convenient access
pub mod guidance {
    //! Core guidance system functionality and registry
    
    pub use crate::registry::get;
    pub use crate::registry::registry;
    pub use crate::types::guidance_system::GuidanceSystem;
}

// Core modules
pub mod types;
pub mod taxonomy;
pub mod registry;
pub mod simulation;
pub mod analytics;
pub mod interop;
pub mod algorithms;
pub mod builders;
pub mod data;
pub mod error;

// Prelude module for easy imports
pub mod prelude;

// Version information
/// Current crate version
pub const VERSION: &str = env!("CARGO_PKG_VERSION"); 