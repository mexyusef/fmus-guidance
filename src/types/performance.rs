/*!
Performance attribute definitions.

This module contains types for representing performance characteristics of guidance systems.
*/

use serde::{Serialize, Deserialize};
use crate::types::{
    units::Distance,
    seeker::{SeekerAttributes, JamResistance},
};

/// Performance characteristics of a guidance system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerformanceAttributes {
    /// Accuracy characteristics
    pub accuracy: Accuracy,
    
    /// Seeker attributes (optional)
    pub seeker: Option<SeekerAttributes>,
    
    /// Maneuverability characteristics (optional)
    pub maneuverability: Option<Maneuverability>,
    
    /// Range capability (optional)
    pub range_capability: Option<RangeCapability>,
    
    /// Resistance to countermeasures
    pub countermeasure_resistance: Vec<CountermeasureResistance>,
    
    /// Environmental tolerance
    pub environmental_tolerance: EnvironmentalTolerance,
}

impl PerformanceAttributes {
    /// Create new performance attributes with basic accuracy
    pub fn new(accuracy: Accuracy) -> Self {
        Self {
            accuracy,
            seeker: None,
            maneuverability: None,
            range_capability: None,
            countermeasure_resistance: Vec::new(),
            environmental_tolerance: EnvironmentalTolerance::default(),
        }
    }
    
    /// Set seeker attributes
    pub fn with_seeker(mut self, seeker: SeekerAttributes) -> Self {
        self.seeker = Some(seeker);
        self
    }
    
    /// Set maneuverability
    pub fn with_maneuverability(mut self, maneuverability: Maneuverability) -> Self {
        self.maneuverability = Some(maneuverability);
        self
    }
    
    /// Set range capability
    pub fn with_range_capability(mut self, range_capability: RangeCapability) -> Self {
        self.range_capability = Some(range_capability);
        self
    }
    
    /// Add countermeasure resistance
    pub fn add_countermeasure_resistance(mut self, resistance: CountermeasureResistance) -> Self {
        self.countermeasure_resistance.push(resistance);
        self
    }
    
    /// Set environmental tolerance
    pub fn with_environmental_tolerance(mut self, tolerance: EnvironmentalTolerance) -> Self {
        self.environmental_tolerance = tolerance;
        self
    }
}

/// Accuracy characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Accuracy {
    /// Circular Error Probable
    pub cep: Distance,
    
    /// Probability of hit (0.0-1.0)
    pub hit_probability: Option<f64>,
    
    /// Range to CEP mapping
    pub accuracy_by_range: Option<Vec<(Distance, Distance)>>,
}

impl Accuracy {
    /// Create new accuracy with CEP
    pub fn new(cep: Distance) -> Self {
        Self {
            cep,
            hit_probability: None,
            accuracy_by_range: None,
        }
    }
    
    /// Set hit probability
    pub fn with_hit_probability(mut self, probability: f64) -> Self {
        self.hit_probability = Some(probability.clamp(0.0, 1.0));
        self
    }
    
    /// Set accuracy by range mapping
    pub fn with_accuracy_by_range(mut self, mapping: Vec<(Distance, Distance)>) -> Self {
        self.accuracy_by_range = Some(mapping);
        self
    }
}

/// Maneuverability characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Maneuverability {
    /// Maximum G-force capability
    pub max_g_force: f64,
    
    /// Maximum turn rate
    pub max_turn_rate: f64, // rad/s
    
    /// Response time to command
    pub response_time: f64, // seconds
    
    /// Minimum turn radius
    pub min_turn_radius: Distance,
}

impl Maneuverability {
    /// Create new maneuverability characteristics
    pub fn new(max_g_force: f64, max_turn_rate: f64, response_time: f64, min_turn_radius: Distance) -> Self {
        Self {
            max_g_force,
            max_turn_rate,
            response_time,
            min_turn_radius,
        }
    }
}

/// Range capability characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangeCapability {
    /// Minimum effective range
    pub min_range: Distance,
    
    /// Maximum effective range
    pub max_range: Distance,
    
    /// Optimal engagement range
    pub optimal_range: Option<Distance>,
    
    /// Range at which accuracy degrades significantly
    pub accuracy_degradation_range: Option<Distance>,
}

impl RangeCapability {
    /// Create new range capability
    pub fn new(min_range: Distance, max_range: Distance) -> Self {
        Self {
            min_range,
            max_range,
            optimal_range: None,
            accuracy_degradation_range: None,
        }
    }
    
    /// Set optimal range
    pub fn with_optimal_range(mut self, optimal_range: Distance) -> Self {
        self.optimal_range = Some(optimal_range);
        self
    }
    
    /// Set accuracy degradation range
    pub fn with_accuracy_degradation_range(mut self, degradation_range: Distance) -> Self {
        self.accuracy_degradation_range = Some(degradation_range);
        self
    }
}

/// Resistance to specific countermeasures
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CountermeasureResistance {
    /// Type of countermeasure
    pub countermeasure_type: CountermeasureType,
    
    /// Level of resistance
    pub resistance_level: JamResistance,
    
    /// Effectiveness reduction when countermeasure is present (0.0-1.0)
    pub effectiveness_reduction: f64,
}

/// Types of countermeasures
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CountermeasureType {
    /// Chaff (radar countermeasure)
    Chaff,
    
    /// Flares (infrared countermeasure)
    Flares,
    
    /// Electronic jamming
    ElectronicJamming,
    
    /// GPS spoofing
    GPSSpoofing,
    
    /// Laser dazzling
    LaserDazzling,
    
    /// Smoke screens
    SmokeScreen,
    
    /// Decoy targets
    Decoys,
    
    /// Custom countermeasure
    Custom(String),
}

/// Environmental tolerance characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentalTolerance {
    /// Temperature range (Celsius)
    pub temperature_range: (f64, f64),
    
    /// Humidity tolerance (0.0-1.0)
    pub humidity_tolerance: f64,
    
    /// Wind speed tolerance (m/s)
    pub wind_speed_tolerance: f64,
    
    /// Precipitation tolerance
    pub precipitation_tolerance: PrecipitationTolerance,
    
    /// Altitude range (meters)
    pub altitude_range: (f64, f64),
    
    /// Vibration tolerance
    pub vibration_tolerance: VibrationTolerance,
}

impl Default for EnvironmentalTolerance {
    fn default() -> Self {
        Self {
            temperature_range: (-40.0, 85.0), // Standard military range
            humidity_tolerance: 0.95,
            wind_speed_tolerance: 25.0, // m/s
            precipitation_tolerance: PrecipitationTolerance::Light,
            altitude_range: (0.0, 15000.0), // Sea level to 15km
            vibration_tolerance: VibrationTolerance::Standard,
        }
    }
}

/// Precipitation tolerance levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrecipitationTolerance {
    /// No precipitation tolerance
    None,
    /// Light precipitation (drizzle, light snow)
    Light,
    /// Moderate precipitation (rain, snow)
    Moderate,
    /// Heavy precipitation (heavy rain, blizzard)
    Heavy,
    /// All weather conditions
    AllWeather,
}

/// Vibration tolerance levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VibrationTolerance {
    /// Low vibration tolerance
    Low,
    /// Standard vibration tolerance
    Standard,
    /// High vibration tolerance
    High,
    /// Extreme vibration tolerance
    Extreme,
}
