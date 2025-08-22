/*!
Country type for guidance system origins.

This module provides country definitions for tracking the origin of guidance systems.
*/

use std::fmt;
use serde::{Serialize, Deserialize};

/// Country representing the origin of a guidance system
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Country {
    /// United States of America
    USA,
    /// Russian Federation
    Russia,
    /// People's Republic of China
    China,
    /// United Kingdom
    UK,
    /// France
    France,
    /// Germany
    Germany,
    /// Israel
    Israel,
    /// India
    India,
    /// Japan
    Japan,
    /// South Korea
    SouthKorea,
    /// Italy
    Italy,
    /// Sweden
    Sweden,
    /// European Union (joint projects)
    EU,
    /// North Atlantic Treaty Organization (joint projects)
    NATO,
    /// Other country not specifically enumerated
    Other(String),
}

impl fmt::Display for Country {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Country::USA => write!(f, "United States"),
            Country::Russia => write!(f, "Russia"),
            Country::China => write!(f, "China"),
            Country::UK => write!(f, "United Kingdom"),
            Country::France => write!(f, "France"),
            Country::Germany => write!(f, "Germany"),
            Country::Israel => write!(f, "Israel"),
            Country::India => write!(f, "India"),
            Country::Japan => write!(f, "Japan"),
            Country::SouthKorea => write!(f, "South Korea"),
            Country::Italy => write!(f, "Italy"),
            Country::Sweden => write!(f, "Sweden"),
            Country::EU => write!(f, "European Union"),
            Country::NATO => write!(f, "NATO"),
            Country::Other(name) => write!(f, "{}", name),
        }
    }
}

impl Country {
    /// Get ISO 3166-1 alpha-2 country code
    pub fn code(&self) -> &str {
        match self {
            Country::USA => "US",
            Country::Russia => "RU",
            Country::China => "CN",
            Country::UK => "GB",
            Country::France => "FR",
            Country::Germany => "DE",
            Country::Israel => "IL",
            Country::India => "IN",
            Country::Japan => "JP",
            Country::SouthKorea => "KR",
            Country::Italy => "IT",
            Country::Sweden => "SE",
            Country::EU => "EU",
            Country::NATO => "XN", // Not a real ISO code, but used for NATO
            Country::Other(_) => "XX",
        }
    }
    
    /// Create a Country from an ISO 3166-1 alpha-2 country code
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_uppercase().as_str() {
            "US" => Some(Country::USA),
            "RU" => Some(Country::Russia),
            "CN" => Some(Country::China),
            "GB" => Some(Country::UK),
            "FR" => Some(Country::France),
            "DE" => Some(Country::Germany),
            "IL" => Some(Country::Israel),
            "IN" => Some(Country::India),
            "JP" => Some(Country::Japan),
            "KR" => Some(Country::SouthKorea),
            "IT" => Some(Country::Italy),
            "SE" => Some(Country::Sweden),
            "EU" => Some(Country::EU),
            "XN" => Some(Country::NATO),
            _ => None,
        }
    }
} 