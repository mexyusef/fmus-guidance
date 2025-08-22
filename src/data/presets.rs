/*!
Preset guidance systems.

This module contains factory methods for creating common guidance systems.
*/

use crate::types::{
    guidance_system::GuidanceSystem,
    id::GuidanceId,
    manufacturer::Manufacturer,
    country::Country,
    guidance_type_class::GuidanceTypeClass,
    guidance_profile::GuidanceProfile,
    guidance_stage::{GuidanceStage, StageType},
    guidance_type::{GuidanceType, InertialSystem, IMUSpecification, RadarGuidance},
    performance::{PerformanceAttributes, Accuracy},
    units::Distance,
};
use crate::error::GuidanceResult;

/// Factory for creating preset guidance systems
pub struct PresetGuidanceSystems;

impl PresetGuidanceSystems {
    /// Create an AIM-120 AMRAAM guidance system
    pub fn amraam() -> GuidanceResult<GuidanceSystem> {
        let id = GuidanceId::new("aim-120-amraam");
        
        // Create guidance stages
        let launch_stage = GuidanceStage::new(StageType::Launch)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.01,      // deg/hr
                    accel_bias: 0.001,    // m/s²
                    update_rate: 100.0,   // Hz
                    drift_rate: 0.01,     // deg/hr
                })
            ));
        
        let midcourse_stage = GuidanceStage::new(StageType::MidCourse)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.01,
                    accel_bias: 0.001,
                    update_rate: 100.0,
                    drift_rate: 0.01,
                })
            ));
        
        let terminal_stage = GuidanceStage::new(StageType::Terminal)
            .add_guidance_type(GuidanceType::Radar(
                RadarGuidance {
                    frequency_band: "X-band".to_string(),
                }
            ));
        
        // Create guidance profile
        let profile = GuidanceProfile::new()
            .add_stage(launch_stage)
            .add_stage(midcourse_stage)
            .add_stage(terminal_stage);
        
        // Create performance attributes
        let accuracy = Accuracy::new(Distance::meters(1.0))
            .with_hit_probability(0.85);
        
        let performance = PerformanceAttributes::new(accuracy);
        
        // Build the guidance system
        GuidanceSystem::builder()
            .id(id)
            .name("AIM-120 AMRAAM")
            .manufacturer(Manufacturer::Raytheon)
            .origin(Country::USA)
            .type_class(GuidanceTypeClass::Missile)
            .profile(profile)
            .performance(performance)
            .add_platform("F-16")
            .add_platform("F-18")
            .add_platform("F-22")
            .add_platform("F-35")
            .build()
    }
    
    /// Create a JDAM guidance system
    pub fn jdam() -> GuidanceResult<GuidanceSystem> {
        let id = GuidanceId::new("jdam-gps-ins");
        
        // Create guidance stages
        let launch_stage = GuidanceStage::new(StageType::Launch)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.1,       // deg/hr
                    accel_bias: 0.01,     // m/s²
                    update_rate: 50.0,    // Hz
                    drift_rate: 0.1,      // deg/hr
                })
            ));
        
        let midcourse_stage = GuidanceStage::new(StageType::MidCourse)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.1,
                    accel_bias: 0.01,
                    update_rate: 50.0,
                    drift_rate: 0.1,
                })
            ));
        
        let terminal_stage = GuidanceStage::new(StageType::Terminal)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.1,
                    accel_bias: 0.01,
                    update_rate: 50.0,
                    drift_rate: 0.1,
                })
            ));
        
        // Create guidance profile
        let profile = GuidanceProfile::new()
            .add_stage(launch_stage)
            .add_stage(midcourse_stage)
            .add_stage(terminal_stage);
        
        // Create performance attributes
        let accuracy = Accuracy::new(Distance::meters(5.0))
            .with_hit_probability(0.95);
        
        let performance = PerformanceAttributes::new(accuracy);
        
        // Build the guidance system
        GuidanceSystem::builder()
            .id(id)
            .name("JDAM GPS/INS")
            .manufacturer(Manufacturer::Boeing)
            .origin(Country::USA)
            .type_class(GuidanceTypeClass::Bomb)
            .profile(profile)
            .performance(performance)
            .add_platform("F-16")
            .add_platform("F-18")
            .add_platform("B-1")
            .add_platform("B-2")
            .add_platform("B-52")
            .build()
    }
    
    /// Create a Paveway IV guidance system
    pub fn paveway_iv() -> GuidanceResult<GuidanceSystem> {
        let id = GuidanceId::new("paveway-iv");
        
        // Create guidance stages
        let launch_stage = GuidanceStage::new(StageType::Launch)
            .add_guidance_type(GuidanceType::Inertial(
                InertialSystem::IMU(IMUSpecification {
                    gyro_bias: 0.05,      // deg/hr
                    accel_bias: 0.005,    // m/s²
                    update_rate: 100.0,   // Hz
                    drift_rate: 0.05,     // deg/hr
                })
            ));
        
        let terminal_stage = GuidanceStage::new(StageType::Terminal)
            .add_guidance_type(GuidanceType::Laser(
                crate::types::guidance_type::LaserGuidance {
                    laser_type: "Semi-active laser".to_string(),
                }
            ));
        
        // Create guidance profile
        let profile = GuidanceProfile::new()
            .add_stage(launch_stage)
            .add_stage(terminal_stage);
        
        // Create performance attributes
        let accuracy = Accuracy::new(Distance::meters(3.0))
            .with_hit_probability(0.90);
        
        let performance = PerformanceAttributes::new(accuracy);
        
        // Build the guidance system
        GuidanceSystem::builder()
            .id(id)
            .name("Paveway IV")
            .manufacturer(Manufacturer::Raytheon)
            .origin(Country::UK)
            .type_class(GuidanceTypeClass::Bomb)
            .profile(profile)
            .performance(performance)
            .add_platform("Typhoon")
            .add_platform("Tornado")
            .add_platform("F-35")
            .build()
    }
}

/// Initialize the global registry with preset guidance systems
pub fn initialize_presets() -> GuidanceResult<()> {
    let registry = crate::registry::registry();
    
    // Register AMRAAM
    if let Ok(amraam) = PresetGuidanceSystems::amraam() {
        registry.register(amraam)?;
    }
    
    // Register JDAM
    if let Ok(jdam) = PresetGuidanceSystems::jdam() {
        registry.register(jdam)?;
    }
    
    // Register Paveway IV
    if let Ok(paveway) = PresetGuidanceSystems::paveway_iv() {
        registry.register(paveway)?;
    }
    
    Ok(())
}
