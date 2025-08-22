/*!
Prelude module that re-exports commonly used items.

This module is intended to be glob-imported (`use fmus_guidance::prelude::*`) to
bring the most commonly used types and functions into scope.
*/

// Core guidance functionality
pub use crate::guidance;
pub use crate::types::guidance_system::GuidanceSystem;
pub use crate::types::guidance_type::GuidanceType;
pub use crate::types::guidance_stage::{GuidanceStage, StageType};
pub use crate::types::guidance_profile::GuidanceProfile;
pub use crate::types::guidance_type_class::GuidanceTypeClass;

// Performance and attributes
pub use crate::types::performance::{
    PerformanceAttributes, Accuracy, Maneuverability,
    RangeCapability, CountermeasureResistance, EnvironmentalTolerance
};
pub use crate::types::sensor::{SensorType, SensorFusionCapability, FusionAlgorithm, FusionBehavior};
pub use crate::types::seeker::{SeekerType, SeekerAttributes, ScanPattern, JamResistance, ReacquisitionCapability};

// Units and measurements
pub use crate::types::units::{Distance, Angle, Power, Frequency, AngularRate, Acceleration};

// Guidance types from types module (not taxonomy yet)
pub use crate::types::guidance_type::{
    InertialSystem, IMUSpecification, INSSpecification,
    SatelliteSystem, GPSSpecification, GLONASSSpecification,
    GalileoSpecification, EncryptionType,
    RadarGuidance, InfraredGuidance, VisualGuidance,
    CommandGuidance, LaserGuidance, DataLinkGuidance
};

// Taxonomy types (advanced specifications)
pub use crate::taxonomy::inertial::InertialSystemType;

// Builders
pub use crate::builders::GuidanceSystemBuilder;

// Data and presets
pub use crate::data::{PresetGuidanceSystems, initialize_presets};

// Common types used throughout
pub use crate::types::id::{GuidanceId, PlatformId};
pub use crate::types::manufacturer::Manufacturer;
pub use crate::types::country::Country;

// Re-export nalgebra's Vector3 for position and velocity if simulation feature is enabled
#[cfg(feature = "simulation")]
pub use nalgebra::Vector3; 