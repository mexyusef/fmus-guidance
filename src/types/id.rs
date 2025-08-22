/*!
ID types for guidance systems and platforms.

This module provides unique identifier types for various entities in the system.
*/

use std::fmt;
use std::str::FromStr;
use serde::{Serialize, Deserialize};
use uuid::Uuid;

/// Unique identifier for a guidance system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GuidanceId(String);

impl GuidanceId {
    /// Create a new GuidanceId with the given code
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }
    
    /// Create a random GuidanceId
    pub fn random() -> Self {
        Self(Uuid::new_v4().to_string())
    }
    
    /// Get the raw string value of the ID
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GuidanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for GuidanceId {
    type Err = std::convert::Infallible;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

impl From<String> for GuidanceId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for GuidanceId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
}

/// Unique identifier for a platform that can use a guidance system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlatformId(String);

impl PlatformId {
    /// Create a new PlatformId with the given code
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }
    
    /// Create a random PlatformId
    pub fn random() -> Self {
        Self(Uuid::new_v4().to_string())
    }
    
    /// Get the raw string value of the ID
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PlatformId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl FromStr for PlatformId {
    type Err = std::convert::Infallible;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

impl From<String> for PlatformId {
    fn from(s: String) -> Self {
        Self(s)
    }
}

impl From<&str> for PlatformId {
    fn from(s: &str) -> Self {
        Self(s.to_string())
    }
} 