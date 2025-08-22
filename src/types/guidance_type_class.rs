/*!
Guidance type classification by platform.

This module provides a classification system for guidance systems based on the
type of platform they're used in.
*/

use std::fmt;
use serde::{Serialize, Deserialize};

/// Classification of guidance system by platform type
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GuidanceTypeClass {
    /// Guidance for missile systems
    Missile,
    /// Guidance for bomb systems
    Bomb,
    /// Guidance for torpedo systems
    Torpedo,
    /// Guidance for artillery systems
    Artillery,
    /// Guidance for drone/UAV systems
    Drone,
    /// Guidance for rocket systems
    Rocket,
    /// Custom guidance system type
    Custom(String),
}

impl fmt::Display for GuidanceTypeClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GuidanceTypeClass::Missile => write!(f, "Missile Guidance"),
            GuidanceTypeClass::Bomb => write!(f, "Bomb Guidance"),
            GuidanceTypeClass::Torpedo => write!(f, "Torpedo Guidance"),
            GuidanceTypeClass::Artillery => write!(f, "Artillery Guidance"),
            GuidanceTypeClass::Drone => write!(f, "Drone Guidance"),
            GuidanceTypeClass::Rocket => write!(f, "Rocket Guidance"),
            GuidanceTypeClass::Custom(name) => write!(f, "{} Guidance", name),
        }
    }
}

impl GuidanceTypeClass {
    /// Get a code representing the guidance class
    pub fn code(&self) -> &str {
        match self {
            GuidanceTypeClass::Missile => "MISSILE",
            GuidanceTypeClass::Bomb => "BOMB",
            GuidanceTypeClass::Torpedo => "TORPEDO",
            GuidanceTypeClass::Artillery => "ARTILLERY",
            GuidanceTypeClass::Drone => "DRONE",
            GuidanceTypeClass::Rocket => "ROCKET",
            GuidanceTypeClass::Custom(_) => "CUSTOM",
        }
    }
    
    /// Create a GuidanceTypeClass from a code
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_uppercase().as_str() {
            "MISSILE" => Some(GuidanceTypeClass::Missile),
            "BOMB" => Some(GuidanceTypeClass::Bomb),
            "TORPEDO" => Some(GuidanceTypeClass::Torpedo),
            "ARTILLERY" => Some(GuidanceTypeClass::Artillery),
            "DRONE" => Some(GuidanceTypeClass::Drone),
            "ROCKET" => Some(GuidanceTypeClass::Rocket),
            _ => None,
        }
    }
    
    /// Get a description of typical environments where this guidance class is used
    pub fn typical_environment(&self) -> &str {
        match self {
            GuidanceTypeClass::Missile => "Air, Surface, or Submarine-launched, multi-environment",
            GuidanceTypeClass::Bomb => "Air-dropped, air-to-surface",
            GuidanceTypeClass::Torpedo => "Underwater, water-to-water or air-to-water",
            GuidanceTypeClass::Artillery => "Surface-fired, surface-to-surface",
            GuidanceTypeClass::Drone => "Self-propelled, typically air environment",
            GuidanceTypeClass::Rocket => "Rocket-propelled, typically surface-to-surface or surface-to-air",
            GuidanceTypeClass::Custom(_) => "Custom environment",
        }
    }
} 