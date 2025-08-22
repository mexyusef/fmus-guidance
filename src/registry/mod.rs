/*!
Guidance system registry module.

This module provides storage and retrieval capabilities for guidance systems.
*/

use std::collections::HashMap;
use crate::types::{guidance_system::GuidanceSystem, id::GuidanceId};
use crate::error::{GuidanceError, GuidanceResult};

/// Registry for storing and retrieving guidance systems
#[derive(Debug, Clone, Default)]
pub struct GuidanceRegistry {
    systems: HashMap<GuidanceId, GuidanceSystem>,
    name_to_id: HashMap<String, GuidanceId>,
}

impl GuidanceRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self {
            systems: HashMap::new(),
            name_to_id: HashMap::new(),
        }
    }
    
    /// Register a guidance system
    pub fn register(&mut self, system: GuidanceSystem) -> GuidanceResult<()> {
        let id = system.id().clone();
        let name = system.name().to_string();
        
        // Check if ID already exists
        if self.systems.contains_key(&id) {
            return Err(GuidanceError::RegistryError(
                format!("Guidance system with ID {} already exists", id)
            ));
        }
        
        // Check if name already exists
        if self.name_to_id.contains_key(&name) {
            return Err(GuidanceError::RegistryError(
                format!("Guidance system with name '{}' already exists", name)
            ));
        }
        
        self.name_to_id.insert(name, id.clone());
        self.systems.insert(id, system);
        
        Ok(())
    }
    
    /// Get a guidance system by ID
    pub fn get_by_id(&self, id: &GuidanceId) -> Option<&GuidanceSystem> {
        self.systems.get(id)
    }
    
    /// Get a guidance system by name
    pub fn get_by_name(&self, name: &str) -> Option<&GuidanceSystem> {
        self.name_to_id.get(name)
            .and_then(|id| self.systems.get(id))
    }
    
    /// List all registered guidance systems
    pub fn list_all(&self) -> Vec<&GuidanceSystem> {
        self.systems.values().collect()
    }
    
    /// Get the number of registered systems
    pub fn count(&self) -> usize {
        self.systems.len()
    }
    
    /// Check if a system is registered by ID
    pub fn contains_id(&self, id: &GuidanceId) -> bool {
        self.systems.contains_key(id)
    }
    
    /// Check if a system is registered by name
    pub fn contains_name(&self, name: &str) -> bool {
        self.name_to_id.contains_key(name)
    }
    
    /// Remove a system by ID
    pub fn remove_by_id(&mut self, id: &GuidanceId) -> Option<GuidanceSystem> {
        if let Some(system) = self.systems.remove(id) {
            self.name_to_id.remove(system.name());
            Some(system)
        } else {
            None
        }
    }
    
    /// Remove a system by name
    pub fn remove_by_name(&mut self, name: &str) -> Option<GuidanceSystem> {
        if let Some(id) = self.name_to_id.remove(name) {
            self.systems.remove(&id)
        } else {
            None
        }
    }
    
    /// Clear all systems from the registry
    pub fn clear(&mut self) {
        self.systems.clear();
        self.name_to_id.clear();
    }
}

/// Global registry instance
static mut GLOBAL_REGISTRY: Option<GuidanceRegistry> = None;
static mut REGISTRY_INITIALIZED: bool = false;

/// Get the global guidance registry
pub fn registry() -> &'static mut GuidanceRegistry {
    unsafe {
        if !REGISTRY_INITIALIZED {
            GLOBAL_REGISTRY = Some(GuidanceRegistry::new());
            REGISTRY_INITIALIZED = true;
        }
        GLOBAL_REGISTRY.as_mut().unwrap()
    }
}

/// Get a guidance system by name from the global registry
pub fn get(name: &str) -> Option<&GuidanceSystem> {
    registry().get_by_name(name)
}

/// Register a guidance system in the global registry
pub fn register(system: GuidanceSystem) -> GuidanceResult<()> {
    registry().register(system)
}
