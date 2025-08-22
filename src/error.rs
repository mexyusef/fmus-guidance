/*!
Error types for the fmus-guidance library.

This module defines custom error types used throughout the library.
*/

use thiserror::Error;

/// The main error type for the guidance library
#[derive(Error, Debug)]
pub enum GuidanceError {
    /// Error when a guidance system is not found in the registry
    #[error("Guidance system not found: {0}")]
    GuidanceSystemNotFound(String),

    /// Error when a guidance stage is invalid or incompatible
    #[error("Invalid guidance stage: {0}")]
    InvalidGuidanceStage(String),

    /// Error when sensor fusion configuration is invalid
    #[error("Invalid sensor fusion: {0}")]
    InvalidSensorFusion(String),

    /// Error when simulation parameters are invalid
    #[error("Invalid simulation parameters: {0}")]
    InvalidSimulationParameters(String),

    /// Error when guidance system configuration is invalid
    #[error("Invalid guidance system configuration: {0}")]
    InvalidGuidanceSystemConfiguration(String),
    
    /// Error during serialization or deserialization
    #[error("Serialization error: {0}")]
    SerializationError(String),
    
    /// Error during registry operations
    #[error("Registry error: {0}")]
    RegistryError(String),
    
    /// Error during interoperation with other modules
    #[error("Interop error: {0}")]
    InteropError(String),
    
    /// Validation error during builder operations
    #[error("Validation error: {0}")]
    ValidationError(String),
    
    /// Generic error for other scenarios
    #[error("Guidance error: {0}")]
    Other(String),
}

/// Result type used throughout the guidance library
pub type GuidanceResult<T> = Result<T, GuidanceError>;

/// Error type for import/export operations with other fmus-* modules
#[derive(Error, Debug)]
pub enum ImportError {
    /// Error when a platform is incompatible with a guidance system
    #[error("Incompatible platform: {0}")]
    IncompatiblePlatform(String),
    
    /// Error when required data is missing from the import source
    #[error("Missing data: {0}")]
    MissingData(String),
    
    /// Error when the format of imported data is invalid
    #[error("Invalid format: {0}")]
    InvalidFormat(String),
    
    /// Generic error for other import/export scenarios
    #[error("Import error: {0}")]
    Other(String),
}

/// Error type for simulation operations
#[derive(Error, Debug)]
pub enum SimulationError {
    /// Error when simulation parameters are invalid
    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),
    
    /// Error when simulation fails to converge
    #[error("Convergence failure: {0}")]
    ConvergenceFailure(String),
    
    /// Error when numerical computation fails
    #[error("Numerical error: {0}")]
    NumericalError(String),
    
    /// Error when environment model is invalid
    #[error("Invalid environment: {0}")]
    InvalidEnvironment(String),
    
    /// Generic error for other simulation scenarios
    #[error("Simulation error: {0}")]
    Other(String),
}

/// Convert SimulationError to GuidanceError
impl From<SimulationError> for GuidanceError {
    fn from(err: SimulationError) -> Self {
        GuidanceError::InvalidSimulationParameters(err.to_string())
    }
}

/// Convert ImportError to GuidanceError
impl From<ImportError> for GuidanceError {
    fn from(err: ImportError) -> Self {
        GuidanceError::InteropError(err.to_string())
    }
}

/// Convert serde_json errors to GuidanceError
impl From<serde_json::Error> for GuidanceError {
    fn from(err: serde_json::Error) -> Self {
        GuidanceError::SerializationError(err.to_string())
    }
} 