/*!
Seeker attributes for guidance systems.

This module defines types for representing the seeker capabilities of guidance systems.
*/

use std::fmt;
use serde::{Serialize, Deserialize};
use crate::types::units::{Angle, Distance};

/// Type of seeker used in a guidance system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SeekerType {
    /// Active radar seeker (emits and receives radar signals)
    ActiveRadar,
    /// Semi-active radar seeker (receives radar signals emitted by another source)
    SemiActiveRadar,
    /// Passive radar seeker (only receives, doesn't emit)
    PassiveRadar,
    /// Standard infrared seeker
    Infrared,
    /// Advanced imaging infrared seeker
    ImagingIR,
    /// Dual-band infrared seeker
    DualBandIR,
    /// Television camera-based seeker
    TV,
    /// Electro-optical seeker
    ElectroOptical,
    /// Laser-guided seeker
    Laser,
    /// Dual-mode seeker combining multiple technologies
    DualMode(Vec<SeekerType>),
    /// Triple-mode seeker combining multiple technologies
    TripleMode(Vec<SeekerType>),
    /// Custom seeker type
    Custom(String),
}

impl fmt::Display for SeekerType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SeekerType::ActiveRadar => write!(f, "Active Radar"),
            SeekerType::SemiActiveRadar => write!(f, "Semi-Active Radar"),
            SeekerType::PassiveRadar => write!(f, "Passive Radar"),
            SeekerType::Infrared => write!(f, "Infrared"),
            SeekerType::ImagingIR => write!(f, "Imaging Infrared"),
            SeekerType::DualBandIR => write!(f, "Dual-Band Infrared"),
            SeekerType::TV => write!(f, "Television"),
            SeekerType::ElectroOptical => write!(f, "Electro-Optical"),
            SeekerType::Laser => write!(f, "Laser"),
            SeekerType::DualMode(types) => {
                write!(f, "Dual-Mode (")?;
                for (i, t) in types.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", t)?;
                }
                write!(f, ")")
            },
            SeekerType::TripleMode(types) => {
                write!(f, "Triple-Mode (")?;
                for (i, t) in types.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", t)?;
                }
                write!(f, ")")
            },
            SeekerType::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// Pattern used by a seeker to scan for targets
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScanPattern {
    /// Circular scanning pattern
    Circular,
    /// Spiral scanning pattern
    Spiral,
    /// Raster scanning pattern (horizontal lines)
    Raster,
    /// Conical scanning pattern
    Conical,
    /// Palmer scanning pattern (combination of circular and conical)
    Palmer,
    /// Electronic scanning (phased array)
    Electronic,
    /// Fixed - no scanning
    Fixed,
    /// Custom scanning pattern
    Custom(String),
}

impl fmt::Display for ScanPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScanPattern::Circular => write!(f, "Circular Scan"),
            ScanPattern::Spiral => write!(f, "Spiral Scan"),
            ScanPattern::Raster => write!(f, "Raster Scan"),
            ScanPattern::Conical => write!(f, "Conical Scan"),
            ScanPattern::Palmer => write!(f, "Palmer Scan"),
            ScanPattern::Electronic => write!(f, "Electronic Scan"),
            ScanPattern::Fixed => write!(f, "Fixed (No Scan)"),
            ScanPattern::Custom(name) => write!(f, "{}", name),
        }
    }
}

/// Level of resistance to jamming
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JamResistance {
    /// Very low resistance to jamming
    VeryLow,
    /// Low resistance to jamming
    Low,
    /// Medium resistance to jamming
    Medium,
    /// High resistance to jamming
    High,
    /// Very high resistance to jamming
    VeryHigh,
}

impl fmt::Display for JamResistance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JamResistance::VeryLow => write!(f, "Very Low"),
            JamResistance::Low => write!(f, "Low"),
            JamResistance::Medium => write!(f, "Medium"),
            JamResistance::High => write!(f, "High"),
            JamResistance::VeryHigh => write!(f, "Very High"),
        }
    }
}

/// Capability to reacquire targets after losing lock
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReacquisitionCapability {
    /// Whether the seeker can reacquire targets
    pub enabled: bool,
    /// Maximum time the seeker can go without lock before giving up
    pub max_time_without_lock: Option<std::time::Duration>,
    /// Maximum distance the target can move while lock is lost
    pub max_distance_movement: Option<Distance>,
    /// Field of view used during reacquisition attempts
    pub reacquisition_fov: Option<Angle>,
}

impl ReacquisitionCapability {
    /// Create a new reacquisition capability with default settings
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            max_time_without_lock: None,
            max_distance_movement: None,
            reacquisition_fov: None,
        }
    }
    
    /// Create a reacquisition capability with all parameters
    pub fn with_params(
        enabled: bool,
        max_time_seconds: Option<f64>,
        max_distance_meters: Option<f64>,
        reacquisition_fov_degrees: Option<f64>,
    ) -> Self {
        Self {
            enabled,
            max_time_without_lock: max_time_seconds.map(|s| std::time::Duration::from_secs_f64(s)),
            max_distance_movement: max_distance_meters.map(Distance::meters),
            reacquisition_fov: reacquisition_fov_degrees.map(Angle::degrees),
        }
    }
}

/// Seeker attributes and capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeekerAttributes {
    /// Type of seeker
    pub seeker_type: SeekerType,

    /// Field of view
    pub fov: Angle,

    /// Maximum detection range
    pub range: Distance,

    /// Minimum resolvable feature size
    pub resolution: Option<Distance>,

    /// Scan pattern used by the seeker
    pub scan_pattern: Option<ScanPattern>,

    /// Resistance to jamming
    pub anti_jam_capability: JamResistance,

    /// Capability to reacquire targets
    pub reacquisition_capability: Option<ReacquisitionCapability>,
}

impl SeekerAttributes {
    /// Create new seeker attributes
    pub fn new(seeker_type: SeekerType, fov: Angle, range: Distance) -> Self {
        Self {
            seeker_type,
            fov,
            range,
            resolution: None,
            scan_pattern: None,
            anti_jam_capability: JamResistance::Medium,
            reacquisition_capability: None,
        }
    }

    /// Set resolution
    pub fn with_resolution(mut self, resolution: Distance) -> Self {
        self.resolution = Some(resolution);
        self
    }

    /// Set scan pattern
    pub fn with_scan_pattern(mut self, scan_pattern: ScanPattern) -> Self {
        self.scan_pattern = Some(scan_pattern);
        self
    }

    /// Set anti-jam capability
    pub fn with_anti_jam_capability(mut self, capability: JamResistance) -> Self {
        self.anti_jam_capability = capability;
        self
    }

    /// Set reacquisition capability
    pub fn with_reacquisition_capability(mut self, capability: ReacquisitionCapability) -> Self {
        self.reacquisition_capability = Some(capability);
        self
    }
}