/*!
Guidance type definitions.

This module contains the various guidance technologies and their specifications.
*/

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Specific guidance technologies employed
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GuidanceType {
    /// Inertial guidance systems
    Inertial(InertialSystem),

    /// Satellite-aided navigation
    SatelliteBased(SatelliteSystem),

    /// Radar-based guidance
    Radar(RadarGuidance),

    /// Infrared guidance
    Infrared(InfraredGuidance),

    /// Visual guidance systems
    Visual(VisualGuidance),

    /// Command guidance (wire, radio)
    Command(CommandGuidance),

    /// Laser-based guidance
    Laser(LaserGuidance),

    /// Data link guidance
    DataLink(DataLinkGuidance),

    /// Complex guidance with multiple sensors
    MultiMode(Vec<GuidanceType>),

    /// Custom guidance type
    Custom(String, HashMap<String, serde_json::Value>),
}

/// Inertial guidance system types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InertialSystem {
    /// Inertial Measurement Unit
    IMU(IMUSpecification),
    /// Inertial Navigation System
    INS(INSSpecification),
    /// Custom inertial system
    Custom(String, HashMap<String, serde_json::Value>),
}

/// IMU specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IMUSpecification {
    /// Gyroscope bias
    pub gyro_bias: f64, // rad/s - simplified for now
    /// Accelerometer bias
    pub accel_bias: f64, // m/s² - simplified for now
    /// Update rate
    pub update_rate: f64, // Hz - simplified for now
    /// Drift rate
    pub drift_rate: f64, // rad/s - simplified for now
}

/// INS specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct INSSpecification {
    /// IMU component
    pub imu: IMUSpecification,
    /// Navigation accuracy
    pub navigation_accuracy: f64, // meters - simplified for now
    /// Alignment time
    pub alignment_time: f64, // seconds
}

/// Satellite navigation system types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SatelliteSystem {
    /// Global Positioning System
    GPS(GPSSpecification),
    /// GLONASS
    GLONASS(GLONASSSpecification),
    /// Galileo
    Galileo(GalileoSpecification),
    /// BeiDou
    BeiDou(BeiDouSpecification),
    /// QZSS
    QZSS(QZSSSpecification),
    /// NavIC
    NavIC(NavICSpecification),
    /// Multiple satellite systems
    Multi(Vec<SatelliteSystem>),
    /// Custom satellite system
    Custom(String, HashMap<String, serde_json::Value>),
}

/// GPS specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GPSSpecification {
    /// Military-grade encryption if available
    pub encryption: Option<EncryptionType>,
    /// Number of channels
    pub channels: u32,
    /// Resistance to jamming
    pub jamming_resistance: JamResistance,
    /// Position update frequency
    pub update_rate: f64, // Hz
}

/// Placeholder for other satellite system specifications
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GLONASSSpecification {
    pub channels: u32,
    pub update_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GalileoSpecification {
    pub channels: u32,
    pub update_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BeiDouSpecification {
    pub channels: u32,
    pub update_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QZSSSpecification {
    pub channels: u32,
    pub update_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavICSpecification {
    pub channels: u32,
    pub update_rate: f64,
}

/// Encryption types for satellite systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EncryptionType {
    /// No encryption
    None,
    /// Standard encryption
    Standard,
    /// Military-grade encryption
    Military,
    /// Custom encryption
    Custom(String),
}

/// Jamming resistance levels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JamResistance {
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

// Placeholder types for other guidance systems - will be expanded later
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadarGuidance {
    pub frequency_band: String, // Simplified for now
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfraredGuidance {
    pub sensor_type: String, // Simplified for now
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualGuidance {
    pub camera_type: String, // Simplified for now
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandGuidance {
    pub command_type: String, // Simplified for now
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaserGuidance {
    pub laser_type: String, // Simplified for now
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataLinkGuidance {
    pub link_type: String, // Simplified for now
}
