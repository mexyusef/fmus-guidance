/*!
Guidance profile definitions.

This module contains types for representing complete guidance sequences across multiple stages.
*/

use serde::{Serialize, Deserialize};
use crate::types::guidance_stage::GuidanceStage;

/// Complete guidance sequence across multiple stages
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GuidanceProfile {
    /// Ordered sequence of guidance stages
    pub stages: Vec<GuidanceStage>,
    
    /// What to do if a stage fails
    pub fallback_behavior: FallbackBehavior,
}

impl GuidanceProfile {
    /// Create a new guidance profile
    pub fn new() -> Self {
        Self {
            stages: Vec::new(),
            fallback_behavior: FallbackBehavior::Abort,
        }
    }
    
    /// Add a stage to the guidance profile
    pub fn add_stage(mut self, stage: GuidanceStage) -> Self {
        self.stages.push(stage);
        self
    }
    
    /// Set the fallback behavior
    pub fn with_fallback_behavior(mut self, fallback_behavior: FallbackBehavior) -> Self {
        self.fallback_behavior = fallback_behavior;
        self
    }
    
    /// Get the stages in this profile
    pub fn stages(&self) -> &[GuidanceStage] {
        &self.stages
    }
    
    /// Get the fallback behavior
    pub fn fallback_behavior(&self) -> &FallbackBehavior {
        &self.fallback_behavior
    }
    
    /// Get a specific stage by index
    pub fn stage(&self, index: usize) -> Option<&GuidanceStage> {
        self.stages.get(index)
    }
    
    /// Get the number of stages
    pub fn stage_count(&self) -> usize {
        self.stages.len()
    }
    
    /// Check if the profile is empty
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }
}

impl Default for GuidanceProfile {
    fn default() -> Self {
        Self::new()
    }
}

/// Behavior when a guidance stage fails
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FallbackBehavior {
    /// Abort the mission
    Abort,
    
    /// Continue with next stage
    ContinueToNext,
    
    /// Retry current stage
    Retry {
        /// Maximum number of retries
        max_retries: u32,
        /// Delay between retries in milliseconds
        retry_delay_ms: u64,
    },
    
    /// Switch to backup guidance system
    SwitchToBackup {
        /// ID of backup guidance system
        backup_system_id: String,
    },
    
    /// Use degraded mode with reduced capabilities
    DegradedMode {
        /// Description of degraded capabilities
        description: String,
    },
    
    /// Custom fallback behavior
    Custom {
        /// Name of the custom behavior
        name: String,
        /// Parameters for the custom behavior
        parameters: std::collections::HashMap<String, serde_json::Value>,
    },
}

impl std::fmt::Display for FallbackBehavior {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FallbackBehavior::Abort => write!(f, "Abort mission"),
            FallbackBehavior::ContinueToNext => write!(f, "Continue to next stage"),
            FallbackBehavior::Retry { max_retries, retry_delay_ms } => {
                write!(f, "Retry up to {} times with {}ms delay", max_retries, retry_delay_ms)
            }
            FallbackBehavior::SwitchToBackup { backup_system_id } => {
                write!(f, "Switch to backup system: {}", backup_system_id)
            }
            FallbackBehavior::DegradedMode { description } => {
                write!(f, "Degraded mode: {}", description)
            }
            FallbackBehavior::Custom { name, .. } => {
                write!(f, "Custom behavior: {}", name)
            }
        }
    }
}

impl std::fmt::Display for GuidanceProfile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Guidance Profile with {} stages", self.stages.len())?;
        if !self.stages.is_empty() {
            write!(f, " (")?;
            for (i, stage) in self.stages.iter().enumerate() {
                if i > 0 {
                    write!(f, " → ")?;
                }
                write!(f, "{}", stage.stage_type())?;
            }
            write!(f, ")")?;
        }
        write!(f, ", Fallback: {}", self.fallback_behavior)
    }
}
