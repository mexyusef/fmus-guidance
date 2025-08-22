/*!
Manufacturer type for guidance system producers.

This module provides manufacturer definitions for tracking the producer of guidance systems.
*/

use std::fmt;
use serde::{Serialize, Deserialize};

/// Manufacturer of guidance systems
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Manufacturer {
    /// Raytheon Technologies
    Raytheon,
    /// Lockheed Martin
    LockheedMartin,
    /// Boeing Defense, Space & Security
    Boeing,
    /// Northrop Grumman
    NorthropGrumman,
    /// General Dynamics
    GeneralDynamics,
    /// BAE Systems
    BAESystems,
    /// MBDA Missile Systems
    MBDA,
    /// Rafael Advanced Defense Systems
    Rafael,
    /// Tactical Missiles Corporation JSC (KTRV)
    KTRV,
    /// NPO Mashinostroyeniya
    NPOMash,
    /// Almaz-Antey
    AlmazAntey,
    /// China Aerospace Science and Technology Corporation
    CASC,
    /// China Aerospace Science and Industry Corporation
    CASIC,
    /// Bharat Dynamics Limited
    BDL,
    /// Kongsberg Defence & Aerospace
    Kongsberg,
    /// Saab Group
    Saab,
    /// Diehl Defence
    Diehl,
    /// Thales Group
    Thales,
    /// Leonardo S.p.A.
    Leonardo,
    /// Israel Aerospace Industries
    IAI,
    /// Other manufacturer not specifically enumerated
    Other(String),
}

impl fmt::Display for Manufacturer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Manufacturer::Raytheon => write!(f, "Raytheon Technologies"),
            Manufacturer::LockheedMartin => write!(f, "Lockheed Martin"),
            Manufacturer::Boeing => write!(f, "Boeing Defense"),
            Manufacturer::NorthropGrumman => write!(f, "Northrop Grumman"),
            Manufacturer::GeneralDynamics => write!(f, "General Dynamics"),
            Manufacturer::BAESystems => write!(f, "BAE Systems"),
            Manufacturer::MBDA => write!(f, "MBDA Missile Systems"),
            Manufacturer::Rafael => write!(f, "Rafael Advanced Defense Systems"),
            Manufacturer::KTRV => write!(f, "Tactical Missiles Corporation"),
            Manufacturer::NPOMash => write!(f, "NPO Mashinostroyeniya"),
            Manufacturer::AlmazAntey => write!(f, "Almaz-Antey"),
            Manufacturer::CASC => write!(f, "China Aerospace Science and Technology Corporation"),
            Manufacturer::CASIC => write!(f, "China Aerospace Science and Industry Corporation"),
            Manufacturer::BDL => write!(f, "Bharat Dynamics Limited"),
            Manufacturer::Kongsberg => write!(f, "Kongsberg Defence & Aerospace"),
            Manufacturer::Saab => write!(f, "Saab Group"),
            Manufacturer::Diehl => write!(f, "Diehl Defence"),
            Manufacturer::Thales => write!(f, "Thales Group"),
            Manufacturer::Leonardo => write!(f, "Leonardo S.p.A."),
            Manufacturer::IAI => write!(f, "Israel Aerospace Industries"),
            Manufacturer::Other(name) => write!(f, "{}", name),
        }
    }
}

impl Manufacturer {
    /// Get the primary country of origin for this manufacturer
    pub fn primary_country(&self) -> crate::types::country::Country {
        use crate::types::country::Country;
        
        match self {
            Manufacturer::Raytheon => Country::USA,
            Manufacturer::LockheedMartin => Country::USA,
            Manufacturer::Boeing => Country::USA,
            Manufacturer::NorthropGrumman => Country::USA,
            Manufacturer::GeneralDynamics => Country::USA,
            Manufacturer::BAESystems => Country::UK,
            Manufacturer::MBDA => Country::EU,  // Multinational European
            Manufacturer::Rafael => Country::Israel,
            Manufacturer::KTRV => Country::Russia,
            Manufacturer::NPOMash => Country::Russia,
            Manufacturer::AlmazAntey => Country::Russia,
            Manufacturer::CASC => Country::China,
            Manufacturer::CASIC => Country::China,
            Manufacturer::BDL => Country::India,
            Manufacturer::Kongsberg => Country::Other("Norway".to_string()),
            Manufacturer::Saab => Country::Sweden,
            Manufacturer::Diehl => Country::Germany,
            Manufacturer::Thales => Country::France,
            Manufacturer::Leonardo => Country::Italy,
            Manufacturer::IAI => Country::Israel,
            Manufacturer::Other(_) => Country::Other("Unknown".to_string()),
        }
    }
    
    /// Get the code used to identify this manufacturer
    pub fn code(&self) -> &str {
        match self {
            Manufacturer::Raytheon => "RTX",
            Manufacturer::LockheedMartin => "LMT",
            Manufacturer::Boeing => "BOE",
            Manufacturer::NorthropGrumman => "NOC",
            Manufacturer::GeneralDynamics => "GD",
            Manufacturer::BAESystems => "BAE",
            Manufacturer::MBDA => "MBDA",
            Manufacturer::Rafael => "RFAEL",
            Manufacturer::KTRV => "KTRV",
            Manufacturer::NPOMash => "NPOM",
            Manufacturer::AlmazAntey => "ALMAZ",
            Manufacturer::CASC => "CASC",
            Manufacturer::CASIC => "CASIC",
            Manufacturer::BDL => "BDL",
            Manufacturer::Kongsberg => "KONG",
            Manufacturer::Saab => "SAAB",
            Manufacturer::Diehl => "DIEHL",
            Manufacturer::Thales => "THAL",
            Manufacturer::Leonardo => "LEON",
            Manufacturer::IAI => "IAI",
            Manufacturer::Other(_) => "OTHER",
        }
    }
    
    /// Create a Manufacturer from a code
    pub fn from_code(code: &str) -> Option<Self> {
        match code.to_uppercase().as_str() {
            "RTX" => Some(Manufacturer::Raytheon),
            "LMT" => Some(Manufacturer::LockheedMartin),
            "BOE" => Some(Manufacturer::Boeing),
            "NOC" => Some(Manufacturer::NorthropGrumman),
            "GD" => Some(Manufacturer::GeneralDynamics),
            "BAE" => Some(Manufacturer::BAESystems),
            "MBDA" => Some(Manufacturer::MBDA),
            "RFAEL" => Some(Manufacturer::Rafael),
            "KTRV" => Some(Manufacturer::KTRV),
            "NPOM" => Some(Manufacturer::NPOMash),
            "ALMAZ" => Some(Manufacturer::AlmazAntey),
            "CASC" => Some(Manufacturer::CASC),
            "CASIC" => Some(Manufacturer::CASIC),
            "BDL" => Some(Manufacturer::BDL),
            "KONG" => Some(Manufacturer::Kongsberg),
            "SAAB" => Some(Manufacturer::Saab),
            "DIEHL" => Some(Manufacturer::Diehl),
            "THAL" => Some(Manufacturer::Thales),
            "LEON" => Some(Manufacturer::Leonardo),
            "IAI" => Some(Manufacturer::IAI),
            _ => None,
        }
    }
} 