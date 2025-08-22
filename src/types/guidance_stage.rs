/*!
Guidance stage definitions.

This module contains types for representing phases of guidance with specific characteristics.
*/

use serde::{Serialize, Deserialize};
use std::time::Duration;
use crate::types::guidance_type::GuidanceType;

/// Represents a phase of guidance with specific characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuidanceStage {
    /// Type of stage
    pub stage_type: StageType,
    
    /// Guidance technologies used in this stage
    pub guidance_types: Vec<GuidanceType>,
    
    /// Estimated or fixed duration of this stage
    pub duration: Option<Duration>,
    
    /// Operational constraints for this stage
    pub constraints: Vec<Constraint>,
}

impl GuidanceStage {
    /// Create a new guidance stage
    pub fn new(stage_type: StageType) -> Self {
        Self {
            stage_type,
            guidance_types: Vec::new(),
            duration: None,
            constraints: Vec::new(),
        }
    }
    
    /// Add a guidance type to this stage
    pub fn add_guidance_type(mut self, guidance_type: GuidanceType) -> Self {
        self.guidance_types.push(guidance_type);
        self
    }
    
    /// Set the duration for this stage
    pub fn with_duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }
    
    /// Add a constraint to this stage
    pub fn add_constraint(mut self, constraint: Constraint) -> Self {
        self.constraints.push(constraint);
        self
    }
    
    /// Get the stage type
    pub fn stage_type(&self) -> &StageType {
        &self.stage_type
    }
    
    /// Get the guidance types used in this stage
    pub fn guidance_types(&self) -> &[GuidanceType] {
        &self.guidance_types
    }
    
    /// Get the duration of this stage
    pub fn duration(&self) -> Option<&Duration> {
        self.duration.as_ref()
    }
    
    /// Get the constraints for this stage
    pub fn constraints(&self) -> &[Constraint] {
        &self.constraints
    }
}

/// Types of guidance stages
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StageType {
    /// Initial guidance phase
    Launch,
    /// Navigation to target area
    MidCourse,
    /// Final approach to target
    Terminal,
    /// Custom stage type
    Custom(String),
}

impl std::fmt::Display for StageType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StageType::Launch => write!(f, "Launch"),
            StageType::MidCourse => write!(f, "Mid-Course"),
            StageType::Terminal => write!(f, "Terminal"),
            StageType::Custom(name) => write!(f, "Custom: {}", name),
        }
    }
}

/// Operational constraints for guidance stages
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Constraint {
    /// Maximum range constraint
    MaxRange(f64), // meters
    
    /// Minimum range constraint
    MinRange(f64), // meters
    
    /// Maximum altitude constraint
    MaxAltitude(f64), // meters
    
    /// Minimum altitude constraint
    MinAltitude(f64), // meters
    
    /// Maximum speed constraint
    MaxSpeed(f64), // m/s
    
    /// Minimum speed constraint
    MinSpeed(f64), // m/s
    
    /// Maximum acceleration constraint
    MaxAcceleration(f64), // m/s²
    
    /// Environmental constraint
    Environmental(EnvironmentalConstraint),
    
    /// Target type constraint
    TargetType(TargetTypeConstraint),
    
    /// Custom constraint
    Custom(String, serde_json::Value),
}

/// Environmental constraints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EnvironmentalConstraint {
    /// Weather conditions
    Weather(WeatherCondition),
    
    /// Terrain type
    Terrain(TerrainType),
    
    /// Time of day
    TimeOfDay(TimeOfDayConstraint),
    
    /// Electronic warfare environment
    ElectronicWarfare(EWConstraint),
}

/// Weather conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WeatherCondition {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Fog,
    Storm,
}

/// Terrain types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TerrainType {
    Open,
    Urban,
    Forest,
    Mountain,
    Desert,
    Water,
}

/// Time of day constraints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TimeOfDayConstraint {
    Day,
    Night,
    Dawn,
    Dusk,
    Any,
}

/// Electronic warfare constraints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EWConstraint {
    NoJamming,
    LightJamming,
    HeavyJamming,
    GPSSpoofing,
    RadarJamming,
}

/// Target type constraints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TargetTypeConstraint {
    /// Fixed targets
    Fixed,
    /// Moving targets
    Moving,
    /// Aerial targets
    Aerial,
    /// Ground targets
    Ground,
    /// Naval targets
    Naval,
    /// Specific target signature requirements
    SignatureRequirement(f64), // RCS in m²
}

impl std::fmt::Display for Constraint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Constraint::MaxRange(range) => write!(f, "Max Range: {} m", range),
            Constraint::MinRange(range) => write!(f, "Min Range: {} m", range),
            Constraint::MaxAltitude(alt) => write!(f, "Max Altitude: {} m", alt),
            Constraint::MinAltitude(alt) => write!(f, "Min Altitude: {} m", alt),
            Constraint::MaxSpeed(speed) => write!(f, "Max Speed: {} m/s", speed),
            Constraint::MinSpeed(speed) => write!(f, "Min Speed: {} m/s", speed),
            Constraint::MaxAcceleration(accel) => write!(f, "Max Acceleration: {} m/s²", accel),
            Constraint::Environmental(env) => write!(f, "Environmental: {:?}", env),
            Constraint::TargetType(target) => write!(f, "Target Type: {:?}", target),
            Constraint::Custom(name, _) => write!(f, "Custom: {}", name),
        }
    }
}
