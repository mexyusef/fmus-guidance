/*!
Basic usage example for fmus-guidance.

This example demonstrates how to use the guidance library to create and work with
guidance systems.
*/

use fmus_guidance::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("fmus-guidance Basic Usage Example");
    println!("=================================");
    
    // Initialize preset guidance systems
    initialize_presets()?;
    
    // Get a preset guidance system
    if let Some(amraam) = crate::guidance::get("AIM-120 AMRAAM") {
        println!("\nFound guidance system: {}", amraam);
        println!("  Manufacturer: {}", amraam.manufacturer());
        println!("  Origin: {}", amraam.origin());
        println!("  Type: {}", amraam.type_class());
        println!("  Stages: {}", amraam.profile().stage_count());
        println!("  CEP: {} meters", amraam.performance().accuracy.cep.as_meters());
        
        if let Some(hit_prob) = amraam.performance().accuracy.hit_probability {
            println!("  Hit Probability: {:.1}%", hit_prob * 100.0);
        }
        
        println!("  Platforms: {:?}", amraam.platforms());
    }
    
    // Create a custom guidance system using the builder
    println!("\nCreating custom guidance system...");
    
    let custom_system = GuidanceSystem::builder()
        .id(GuidanceId::new("custom-missile"))
        .name("Custom Advanced Missile")
        .manufacturer(Manufacturer::Lockheed)
        .origin(Country::USA)
        .type_class(GuidanceTypeClass::Missile)
        .profile(
            GuidanceProfile::new()
                .add_stage(
                    GuidanceStage::new(StageType::Launch)
                        .add_guidance_type(GuidanceType::Inertial(
                            InertialSystem::IMU(IMUSpecification {
                                gyro_bias: 0.005,
                                accel_bias: 0.0005,
                                update_rate: 200.0,
                                drift_rate: 0.005,
                            })
                        ))
                )
                .add_stage(
                    GuidanceStage::new(StageType::Terminal)
                        .add_guidance_type(GuidanceType::Radar(
                            RadarGuidance {
                                frequency_band: "Ka-band".to_string(),
                            }
                        ))
                )
        )
        .performance(
            PerformanceAttributes::new(
                Accuracy::new(Distance::meters(0.5))
                    .with_hit_probability(0.95)
            )
        )
        .add_platform("F-35")
        .build()?;
    
    println!("Created: {}", custom_system);
    
    // Register the custom system
    crate::registry::register(custom_system)?;
    
    // List all registered systems
    println!("\nAll registered guidance systems:");
    let registry = crate::registry::registry();
    for system in registry.list_all() {
        println!("  - {} ({})", system.name(), system.id());
    }
    
    println!("\nTotal systems registered: {}", registry.count());
    
    Ok(())
}
