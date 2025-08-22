/*!
Sensor and sensor fusion definitions.

This module contains types for representing sensor capabilities and fusion algorithms.
*/

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Capability to combine data from multiple sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorFusionCapability {
    /// Whether sensor fusion is enabled
    pub enabled: bool,
    
    /// Types of sensors that can be fused
    pub sources: Vec<SensorType>,
    
    /// Algorithm used for sensor fusion
    pub fusion_algorithm: FusionAlgorithm,
    
    /// Fusion behaviors for different scenarios
    pub behaviors: Vec<FusionBehavior>,
}

impl SensorFusionCapability {
    /// Create a new sensor fusion capability
    pub fn new(fusion_algorithm: FusionAlgorithm) -> Self {
        Self {
            enabled: true,
            sources: Vec::new(),
            fusion_algorithm,
            behaviors: Vec::new(),
        }
    }
    
    /// Add a sensor source
    pub fn add_source(mut self, sensor_type: SensorType) -> Self {
        self.sources.push(sensor_type);
        self
    }
    
    /// Add a fusion behavior
    pub fn add_behavior(mut self, behavior: FusionBehavior) -> Self {
        self.behaviors.push(behavior);
        self
    }
    
    /// Disable sensor fusion
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            sources: Vec::new(),
            fusion_algorithm: FusionAlgorithm::None,
            behaviors: Vec::new(),
        }
    }
}

/// Types of sensors
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SensorType {
    /// Radar sensor
    Radar,
    
    /// Infrared sensor
    Infrared,
    
    /// Visual/optical sensor
    Visual,
    
    /// GPS/GNSS sensor
    GPS,
    
    /// Inertial measurement unit
    IMU,
    
    /// Laser rangefinder
    Laser,
    
    /// Radio frequency sensor
    RadioFrequency,
    
    /// Magnetic sensor
    Magnetic,
    
    /// Acoustic sensor
    Acoustic,
    
    /// Custom sensor type
    Custom(String),
}

impl std::fmt::Display for SensorType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SensorType::Radar => write!(f, "Radar"),
            SensorType::Infrared => write!(f, "Infrared"),
            SensorType::Visual => write!(f, "Visual"),
            SensorType::GPS => write!(f, "GPS"),
            SensorType::IMU => write!(f, "IMU"),
            SensorType::Laser => write!(f, "Laser"),
            SensorType::RadioFrequency => write!(f, "Radio Frequency"),
            SensorType::Magnetic => write!(f, "Magnetic"),
            SensorType::Acoustic => write!(f, "Acoustic"),
            SensorType::Custom(name) => write!(f, "Custom: {}", name),
        }
    }
}

/// Sensor fusion algorithms
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FusionAlgorithm {
    /// No fusion
    None,
    
    /// Simple weighted average
    WeightedAverage,
    
    /// Kalman filter
    KalmanFilter,
    
    /// Extended Kalman filter
    ExtendedKalmanFilter,
    
    /// Unscented Kalman filter
    UnscentedKalmanFilter,
    
    /// Particle filter
    ParticleFilter,
    
    /// Bayesian fusion
    BayesianFusion,
    
    /// Dempster-Shafer theory
    DempsterShafer,
    
    /// Custom fusion algorithm
    Custom {
        name: String,
        parameters: HashMap<String, serde_json::Value>,
    },
}

impl std::fmt::Display for FusionAlgorithm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FusionAlgorithm::None => write!(f, "No Fusion"),
            FusionAlgorithm::WeightedAverage => write!(f, "Weighted Average"),
            FusionAlgorithm::KalmanFilter => write!(f, "Kalman Filter"),
            FusionAlgorithm::ExtendedKalmanFilter => write!(f, "Extended Kalman Filter"),
            FusionAlgorithm::UnscentedKalmanFilter => write!(f, "Unscented Kalman Filter"),
            FusionAlgorithm::ParticleFilter => write!(f, "Particle Filter"),
            FusionAlgorithm::BayesianFusion => write!(f, "Bayesian Fusion"),
            FusionAlgorithm::DempsterShafer => write!(f, "Dempster-Shafer"),
            FusionAlgorithm::Custom { name, .. } => write!(f, "Custom: {}", name),
        }
    }
}

/// Fusion behaviors for different scenarios
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FusionBehavior {
    /// When primary sensor is jammed, use secondary
    OverrideWhenJammed(SensorType, SensorType),
    
    /// Combine sensors with specific weights
    WeightedCombination(Vec<(SensorType, f64)>),
    
    /// Use best available sensor by priority
    BestAvailable(SensorPriority),
    
    /// Switch sensors based on environmental conditions
    EnvironmentalSwitching {
        conditions: Vec<EnvironmentalCondition>,
        sensor_mapping: HashMap<String, SensorType>,
    },
    
    /// Redundancy behavior - use multiple sensors for same measurement
    Redundancy {
        primary: SensorType,
        backups: Vec<SensorType>,
        failure_threshold: f64,
    },
    
    /// Custom fusion behavior
    Custom(String, HashMap<String, serde_json::Value>),
}

/// Sensor priority configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorPriority {
    /// Ordered list of sensors by priority (highest first)
    pub priority_order: Vec<SensorType>,
    
    /// Conditions under which priority changes
    pub conditional_priorities: Vec<ConditionalPriority>,
}

/// Conditional priority changes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConditionalPriority {
    /// Condition that triggers priority change
    pub condition: PriorityCondition,
    
    /// New priority order when condition is met
    pub new_priority_order: Vec<SensorType>,
}

/// Conditions that can trigger priority changes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PriorityCondition {
    /// Jamming detected on specific sensor
    JammingDetected(SensorType),
    
    /// Signal quality below threshold
    SignalQualityBelow(SensorType, f64),
    
    /// Environmental condition
    Environmental(EnvironmentalCondition),
    
    /// Range to target
    RangeToTarget { min: Option<f64>, max: Option<f64> },
    
    /// Time in flight
    TimeInFlight { min: Option<f64>, max: Option<f64> },
    
    /// Custom condition
    Custom(String, HashMap<String, serde_json::Value>),
}

/// Environmental conditions that affect sensor performance
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EnvironmentalCondition {
    /// Weather conditions
    Weather {
        condition: WeatherType,
        severity: WeatherSeverity,
    },
    
    /// Time of day
    TimeOfDay(TimeOfDay),
    
    /// Terrain type
    Terrain(TerrainType),
    
    /// Electronic warfare environment
    ElectronicWarfare {
        jamming_type: JammingType,
        intensity: JammingIntensity,
    },
    
    /// Atmospheric conditions
    Atmospheric {
        visibility: f64, // km
        humidity: f64,   // 0.0-1.0
        temperature: f64, // Celsius
    },
}

/// Weather types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherType {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Fog,
    Storm,
    Hail,
}

/// Weather severity levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherSeverity {
    Light,
    Moderate,
    Heavy,
    Severe,
}

/// Time of day categories
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeOfDay {
    Day,
    Night,
    Dawn,
    Dusk,
}

/// Terrain types
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainType {
    Open,
    Urban,
    Forest,
    Mountain,
    Desert,
    Water,
    Arctic,
    Jungle,
}

/// Types of jamming
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JammingType {
    GPS,
    Radar,
    Communication,
    Infrared,
    Broadband,
    Targeted,
}

/// Jamming intensity levels
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum JammingIntensity {
    Low,
    Medium,
    High,
    Extreme,
}
