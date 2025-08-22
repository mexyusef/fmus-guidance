/*!
Core guidance system type definitions.

This module contains the main GuidanceSystem type and related structures.
*/

use serde::{Serialize, Deserialize};
use crate::types::{
    id::GuidanceId,
    manufacturer::Manufacturer,
    country::Country,
    guidance_type_class::GuidanceTypeClass,
    guidance_profile::GuidanceProfile,
    performance::PerformanceAttributes,
    sensor::SensorFusionCapability,
};

/// High-level representation of a complete guidance system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuidanceSystem {
    /// Unique identifier for this guidance system
    pub id: GuidanceId,
    
    /// Human-readable name
    pub name: String,
    
    /// Manufacturer of the guidance system
    pub manufacturer: Manufacturer,
    
    /// Country of origin
    pub origin: Country,
    
    /// Classification of guidance system by platform
    pub type_class: GuidanceTypeClass,
    
    /// Complete guidance sequence across multiple stages
    pub profile: GuidanceProfile,
    
    /// Performance characteristics
    pub performance: PerformanceAttributes,
    
    /// Optional sensor fusion capability
    pub sensor_fusion: Option<SensorFusionCapability>,
    
    /// Systems this guidance package is used in
    pub platforms: Vec<String>, // Platform IDs - simplified for now
}

impl GuidanceSystem {
    /// Create a new guidance system
    pub fn new(
        id: GuidanceId,
        name: String,
        manufacturer: Manufacturer,
        origin: Country,
        type_class: GuidanceTypeClass,
        profile: GuidanceProfile,
        performance: PerformanceAttributes,
    ) -> Self {
        Self {
            id,
            name,
            manufacturer,
            origin,
            type_class,
            profile,
            performance,
            sensor_fusion: None,
            platforms: Vec::new(),
        }
    }
    
    /// Get the guidance system ID
    pub fn id(&self) -> &GuidanceId {
        &self.id
    }
    
    /// Get the guidance system name
    pub fn name(&self) -> &str {
        &self.name
    }
    
    /// Get the manufacturer
    pub fn manufacturer(&self) -> &Manufacturer {
        &self.manufacturer
    }
    
    /// Get the country of origin
    pub fn origin(&self) -> &Country {
        &self.origin
    }
    
    /// Get the type class
    pub fn type_class(&self) -> &GuidanceTypeClass {
        &self.type_class
    }
    
    /// Get the guidance profile
    pub fn profile(&self) -> &GuidanceProfile {
        &self.profile
    }
    
    /// Get the performance attributes
    pub fn performance(&self) -> &PerformanceAttributes {
        &self.performance
    }
    
    /// Get the sensor fusion capability
    pub fn sensor_fusion(&self) -> Option<&SensorFusionCapability> {
        self.sensor_fusion.as_ref()
    }
    
    /// Get the platforms this guidance system is used in
    pub fn platforms(&self) -> &[String] {
        &self.platforms
    }
    
    /// Set sensor fusion capability
    pub fn with_sensor_fusion(mut self, sensor_fusion: SensorFusionCapability) -> Self {
        self.sensor_fusion = Some(sensor_fusion);
        self
    }
    
    /// Add a platform that uses this guidance system
    pub fn add_platform(mut self, platform_id: String) -> Self {
        self.platforms.push(platform_id);
        self
    }
}

impl std::fmt::Display for GuidanceSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({}) - {} {} guidance system",
            self.name,
            self.id,
            self.origin,
            self.type_class
        )
    }
}
