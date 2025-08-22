/*!
Inertial guidance system taxonomy.

This module contains detailed specifications for inertial guidance systems.
*/

use serde::{Serialize, Deserialize};
use crate::types::units::{AngularRate, Acceleration, Frequency};

/// Detailed inertial system specifications
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InertialSystemType {
    /// Ring Laser Gyroscope based system
    RingLaserGyro(RLGSpecification),
    
    /// Fiber Optic Gyroscope based system
    FiberOpticGyro(FOGSpecification),
    
    /// Mechanical gyroscope based system
    MechanicalGyro(MechanicalGyroSpecification),
    
    /// MEMS-based inertial system
    MEMS(MEMSSpecification),
    
    /// Hemispherical Resonator Gyroscope
    HemisphericalResonator(HRGSpecification),
    
    /// Custom inertial system
    Custom(String, std::collections::HashMap<String, serde_json::Value>),
}

/// Ring Laser Gyroscope specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RLGSpecification {
    /// Bias stability
    pub bias_stability: AngularRate,
    
    /// Random walk coefficient
    pub random_walk: f64, // deg/sqrt(hr)
    
    /// Scale factor stability
    pub scale_factor_stability: f64, // ppm
    
    /// Operating temperature range
    pub temperature_range: (f64, f64), // Celsius
    
    /// Shock tolerance
    pub shock_tolerance: Acceleration,
    
    /// Update rate
    pub update_rate: Frequency,
}

/// Fiber Optic Gyroscope specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FOGSpecification {
    /// Bias stability
    pub bias_stability: AngularRate,
    
    /// Random walk coefficient
    pub random_walk: f64, // deg/sqrt(hr)
    
    /// Scale factor stability
    pub scale_factor_stability: f64, // ppm
    
    /// Fiber length
    pub fiber_length: f64, // meters
    
    /// Operating wavelength
    pub wavelength: f64, // nanometers
    
    /// Update rate
    pub update_rate: Frequency,
}

/// Mechanical gyroscope specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MechanicalGyroSpecification {
    /// Bias stability
    pub bias_stability: AngularRate,
    
    /// Random walk coefficient
    pub random_walk: f64, // deg/sqrt(hr)
    
    /// Rotor speed
    pub rotor_speed: f64, // RPM
    
    /// Gimbal type
    pub gimbal_type: GimbalType,
    
    /// Update rate
    pub update_rate: Frequency,
}

/// MEMS inertial system specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MEMSSpecification {
    /// Gyroscope bias stability
    pub gyro_bias_stability: AngularRate,
    
    /// Accelerometer bias stability
    pub accel_bias_stability: Acceleration,
    
    /// Gyroscope noise density
    pub gyro_noise_density: f64, // deg/s/sqrt(Hz)
    
    /// Accelerometer noise density
    pub accel_noise_density: f64, // m/s²/sqrt(Hz)
    
    /// Operating temperature range
    pub temperature_range: (f64, f64), // Celsius
    
    /// Package size
    pub package_size: (f64, f64, f64), // mm (length, width, height)
    
    /// Power consumption
    pub power_consumption: f64, // mW
    
    /// Update rate
    pub update_rate: Frequency,
}

/// Hemispherical Resonator Gyroscope specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HRGSpecification {
    /// Bias stability
    pub bias_stability: AngularRate,
    
    /// Random walk coefficient
    pub random_walk: f64, // deg/sqrt(hr)
    
    /// Q factor of resonator
    pub q_factor: f64,
    
    /// Resonant frequency
    pub resonant_frequency: Frequency,
    
    /// Operating temperature range
    pub temperature_range: (f64, f64), // Celsius
    
    /// Update rate
    pub update_rate: Frequency,
}

/// Types of gimbal systems
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GimbalType {
    /// Single-axis gimbal
    SingleAxis,
    
    /// Two-axis gimbal
    TwoAxis,
    
    /// Three-axis gimbal
    ThreeAxis,
    
    /// Strapdown (no gimbal)
    Strapdown,
}

/// Inertial navigation system accuracy classes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum INSAccuracyClass {
    /// Navigation grade (< 0.01 deg/hr)
    Navigation,
    
    /// Tactical grade (0.1 - 10 deg/hr)
    Tactical,
    
    /// Commercial grade (10 - 100 deg/hr)
    Commercial,
    
    /// Consumer grade (> 100 deg/hr)
    Consumer,
}

/// Inertial system calibration methods
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CalibrationMethod {
    /// Factory calibration only
    Factory,
    
    /// In-field calibration
    InField {
        /// Calibration duration in seconds
        duration: f64,
        /// Required accuracy for calibration
        required_accuracy: AngularRate,
    },
    
    /// Continuous self-calibration
    Continuous {
        /// Calibration update interval in seconds
        update_interval: f64,
    },
    
    /// External reference calibration
    ExternalReference {
        /// Type of external reference
        reference_type: String,
        /// Calibration frequency
        frequency: f64, // Hz
    },
}

impl std::fmt::Display for InertialSystemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InertialSystemType::RingLaserGyro(_) => write!(f, "Ring Laser Gyroscope"),
            InertialSystemType::FiberOpticGyro(_) => write!(f, "Fiber Optic Gyroscope"),
            InertialSystemType::MechanicalGyro(_) => write!(f, "Mechanical Gyroscope"),
            InertialSystemType::MEMS(_) => write!(f, "MEMS Inertial System"),
            InertialSystemType::HemisphericalResonator(_) => write!(f, "Hemispherical Resonator Gyroscope"),
            InertialSystemType::Custom(name, _) => write!(f, "Custom: {}", name),
        }
    }
}

impl std::fmt::Display for INSAccuracyClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            INSAccuracyClass::Navigation => write!(f, "Navigation Grade"),
            INSAccuracyClass::Tactical => write!(f, "Tactical Grade"),
            INSAccuracyClass::Commercial => write!(f, "Commercial Grade"),
            INSAccuracyClass::Consumer => write!(f, "Consumer Grade"),
        }
    }
}
