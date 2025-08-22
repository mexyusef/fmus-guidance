/*!
Units and measurement types.

This module provides strongly-typed physical quantities for use throughout the library.
*/

use std::fmt;
use std::ops::{Add, Sub, Mul, Div};
use serde::{Serialize, Deserialize};

/// Distance measurement (meters)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Distance(f64);

impl Distance {
    /// Create a new distance in meters
    pub fn meters(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new distance in kilometers
    pub fn kilometers(value: f64) -> Self {
        Self(value * 1000.0)
    }
    
    /// Create a new distance in feet
    pub fn feet(value: f64) -> Self {
        Self(value * 0.3048)
    }
    
    /// Create a new distance in nautical miles
    pub fn nautical_miles(value: f64) -> Self {
        Self(value * 1852.0)
    }
    
    /// Create a new distance in miles
    pub fn miles(value: f64) -> Self {
        Self(value * 1609.34)
    }
    
    /// Create a new distance in centimeters
    pub fn centimeters(value: f64) -> Self {
        Self(value * 0.01)
    }
    
    /// Create a new distance in millimeters
    pub fn millimeters(value: f64) -> Self {
        Self(value * 0.001)
    }
    
    /// Get the distance in meters
    pub fn as_meters(&self) -> f64 {
        self.0
    }

    /// Get the distance in kilometers
    pub fn as_kilometers(&self) -> f64 {
        self.0 / 1000.0
    }

    /// Get the distance in feet
    pub fn as_feet(&self) -> f64 {
        self.0 / 0.3048
    }

    /// Get the distance in nautical miles
    pub fn as_nautical_miles(&self) -> f64 {
        self.0 / 1852.0
    }

    /// Get the distance in miles
    pub fn as_miles(&self) -> f64 {
        self.0 / 1609.34
    }

    /// Get the distance in centimeters
    pub fn as_centimeters(&self) -> f64 {
        self.0 * 100.0
    }

    /// Get the distance in millimeters
    pub fn as_millimeters(&self) -> f64 {
        self.0 * 1000.0
    }
}

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} m", self.0)
    }
}

impl Add for Distance {
    type Output = Self;
    
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0)
    }
}

impl Sub for Distance {
    type Output = Self;
    
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0)
    }
}

impl Mul<f64> for Distance {
    type Output = Self;
    
    fn mul(self, scalar: f64) -> Self {
        Self(self.0 * scalar)
    }
}

impl Div<f64> for Distance {
    type Output = Self;
    
    fn div(self, scalar: f64) -> Self {
        Self(self.0 / scalar)
    }
}

/// Angle measurement (radians)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Angle(f64);

impl Angle {
    /// Create a new angle in radians
    pub fn radians(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new angle in degrees
    pub fn degrees(value: f64) -> Self {
        Self(value * std::f64::consts::PI / 180.0)
    }
    
    /// Get the angle in radians
    pub fn as_radians(&self) -> f64 {
        self.0
    }

    /// Get the angle in degrees
    pub fn as_degrees(&self) -> f64 {
        self.0 * 180.0 / std::f64::consts::PI
    }
}

impl fmt::Display for Angle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}°", self.as_degrees())
    }
}

/// Power measurement (watts)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Power(f64);

impl Power {
    /// Create a new power in watts
    pub fn watts(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new power in kilowatts
    pub fn kilowatts(value: f64) -> Self {
        Self(value * 1000.0)
    }
    
    /// Create a new power in megawatts
    pub fn megawatts(value: f64) -> Self {
        Self(value * 1_000_000.0)
    }
    
    /// Get the power in watts
    pub fn as_watts(&self) -> f64 {
        self.0
    }

    /// Get the power in kilowatts
    pub fn as_kilowatts(&self) -> f64 {
        self.0 / 1000.0
    }

    /// Get the power in megawatts
    pub fn as_megawatts(&self) -> f64 {
        self.0 / 1_000_000.0
    }
}

impl fmt::Display for Power {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} W", self.0)
    }
}

/// Frequency measurement (hertz)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Frequency(f64);

impl Frequency {
    /// Create a new frequency in hertz
    pub fn hertz(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new frequency in kilohertz
    pub fn kilohertz(value: f64) -> Self {
        Self(value * 1000.0)
    }
    
    /// Create a new frequency in megahertz
    pub fn megahertz(value: f64) -> Self {
        Self(value * 1_000_000.0)
    }
    
    /// Create a new frequency in gigahertz
    pub fn gigahertz(value: f64) -> Self {
        Self(value * 1_000_000_000.0)
    }
    
    /// Get the frequency in hertz
    pub fn as_hertz(&self) -> f64 {
        self.0
    }

    /// Get the frequency in kilohertz
    pub fn as_kilohertz(&self) -> f64 {
        self.0 / 1000.0
    }

    /// Get the frequency in megahertz
    pub fn as_megahertz(&self) -> f64 {
        self.0 / 1_000_000.0
    }

    /// Get the frequency in gigahertz
    pub fn as_gigahertz(&self) -> f64 {
        self.0 / 1_000_000_000.0
    }
}

impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} Hz", self.0)
    }
}

/// Angular rate measurement (radians per second)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct AngularRate(f64);

impl AngularRate {
    /// Create a new angular rate in radians per second
    pub fn radians_per_second(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new angular rate in degrees per second
    pub fn degrees_per_second(value: f64) -> Self {
        Self(value * std::f64::consts::PI / 180.0)
    }
    
    /// Get the angular rate in radians per second
    pub fn as_radians_per_second(&self) -> f64 {
        self.0
    }

    /// Get the angular rate in degrees per second
    pub fn as_degrees_per_second(&self) -> f64 {
        self.0 * 180.0 / std::f64::consts::PI
    }
}

impl fmt::Display for AngularRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} rad/s", self.0)
    }
}

/// Acceleration measurement (meters per second squared)
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Acceleration(f64);

impl Acceleration {
    /// Create a new acceleration in meters per second squared
    pub fn meters_per_second_squared(value: f64) -> Self {
        Self(value)
    }
    
    /// Create a new acceleration in g-force (9.81 m/s²)
    pub fn g_force(value: f64) -> Self {
        Self(value * 9.81)
    }
    
    /// Get the acceleration in meters per second squared
    pub fn as_meters_per_second_squared(&self) -> f64 {
        self.0
    }

    /// Get the acceleration in g-force
    pub fn as_g_force(&self) -> f64 {
        self.0 / 9.81
    }
}

impl fmt::Display for Acceleration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} m/s²", self.0)
    }
} 