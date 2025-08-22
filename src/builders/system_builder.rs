/*!
Builder pattern for GuidanceSystem.

This module provides a fluent interface for constructing guidance systems.
*/

use crate::types::{
    guidance_system::GuidanceSystem,
    id::GuidanceId,
    manufacturer::Manufacturer,
    country::Country,
    guidance_type_class::GuidanceTypeClass,
    guidance_profile::GuidanceProfile,
    performance::PerformanceAttributes,
    sensor::SensorFusionCapability,
};
use crate::error::{GuidanceError, GuidanceResult};

/// Builder for constructing GuidanceSystem instances
#[derive(Debug, Default)]
pub struct GuidanceSystemBuilder {
    id: Option<GuidanceId>,
    name: Option<String>,
    manufacturer: Option<Manufacturer>,
    origin: Option<Country>,
    type_class: Option<GuidanceTypeClass>,
    profile: Option<GuidanceProfile>,
    performance: Option<PerformanceAttributes>,
    sensor_fusion: Option<SensorFusionCapability>,
    platforms: Vec<String>,
}

impl GuidanceSystemBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Set the guidance system ID
    pub fn id(mut self, id: GuidanceId) -> Self {
        self.id = Some(id);
        self
    }
    
    /// Set the guidance system name
    pub fn name<S: Into<String>>(mut self, name: S) -> Self {
        self.name = Some(name.into());
        self
    }
    
    /// Set the manufacturer
    pub fn manufacturer(mut self, manufacturer: Manufacturer) -> Self {
        self.manufacturer = Some(manufacturer);
        self
    }
    
    /// Set the country of origin
    pub fn origin(mut self, origin: Country) -> Self {
        self.origin = Some(origin);
        self
    }
    
    /// Set the type class
    pub fn type_class(mut self, type_class: GuidanceTypeClass) -> Self {
        self.type_class = Some(type_class);
        self
    }
    
    /// Set the guidance profile
    pub fn profile(mut self, profile: GuidanceProfile) -> Self {
        self.profile = Some(profile);
        self
    }
    
    /// Set the performance attributes
    pub fn performance(mut self, performance: PerformanceAttributes) -> Self {
        self.performance = Some(performance);
        self
    }
    
    /// Set the sensor fusion capability
    pub fn sensor_fusion(mut self, sensor_fusion: SensorFusionCapability) -> Self {
        self.sensor_fusion = Some(sensor_fusion);
        self
    }
    
    /// Add a platform that uses this guidance system
    pub fn add_platform<S: Into<String>>(mut self, platform_id: S) -> Self {
        self.platforms.push(platform_id.into());
        self
    }
    
    /// Build the GuidanceSystem
    pub fn build(self) -> GuidanceResult<GuidanceSystem> {
        let id = self.id.ok_or_else(|| {
            GuidanceError::ValidationError("ID is required".to_string())
        })?;
        
        let name = self.name.ok_or_else(|| {
            GuidanceError::ValidationError("Name is required".to_string())
        })?;
        
        let manufacturer = self.manufacturer.ok_or_else(|| {
            GuidanceError::ValidationError("Manufacturer is required".to_string())
        })?;
        
        let origin = self.origin.ok_or_else(|| {
            GuidanceError::ValidationError("Origin country is required".to_string())
        })?;
        
        let type_class = self.type_class.ok_or_else(|| {
            GuidanceError::ValidationError("Type class is required".to_string())
        })?;
        
        let profile = self.profile.ok_or_else(|| {
            GuidanceError::ValidationError("Guidance profile is required".to_string())
        })?;
        
        let performance = self.performance.ok_or_else(|| {
            GuidanceError::ValidationError("Performance attributes are required".to_string())
        })?;
        
        let mut system = GuidanceSystem::new(
            id,
            name,
            manufacturer,
            origin,
            type_class,
            profile,
            performance,
        );
        
        if let Some(sensor_fusion) = self.sensor_fusion {
            system = system.with_sensor_fusion(sensor_fusion);
        }
        
        for platform in self.platforms {
            system = system.add_platform(platform);
        }
        
        Ok(system)
    }
}

impl GuidanceSystem {
    /// Create a new builder for GuidanceSystem
    pub fn builder() -> GuidanceSystemBuilder {
        GuidanceSystemBuilder::new()
    }
}
