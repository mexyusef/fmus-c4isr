//! Computer Systems
//!
//! This module provides modeling of military computer systems and capabilities.

use crate::utils::*;
use serde::{Deserialize, Serialize};

/// Computer system placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputerSystem {
    pub id: EntityId,
    pub name: String,
    pub capabilities: Vec<ComputerCapability>,
    pub hardware: Hardware,
    pub software: Vec<Software>,
    pub interfaces: Vec<Interface>,
    pub security_features: Vec<SecurityFeature>,
}

impl ComputerSystem {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            capabilities: Vec::new(),
            hardware: Hardware::default(),
            software: Vec::new(),
            interfaces: Vec::new(),
            security_features: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ComputerCapability {
    DataProcessing(DataProcessingCapability),
    Visualization(VisualizationCapability),
    DecisionSupport(DecisionSupportCapability),
    SimulationAndModeling(SimulationCapability),
    DatabaseManagement(DatabaseCapability),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataProcessingCapability {
    pub processing_power: f64,
    pub memory_capacity: u64,
    pub storage_capacity: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VisualizationCapability {
    pub display_resolution: (u32, u32),
    pub color_depth: u32,
    pub refresh_rate: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionSupportCapability {
    pub algorithms: Vec<String>,
    pub data_sources: Vec<String>,
    pub response_time_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationCapability {
    pub simulation_types: Vec<String>,
    pub max_entities: u32,
    pub real_time_factor: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DatabaseCapability {
    pub database_types: Vec<String>,
    pub max_records: u64,
    pub query_performance: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hardware {
    pub processing_power: ProcessingPower,
    pub memory: Memory,
    pub storage: Storage,
    pub power_requirements: PowerRequirement,
    pub environmental_tolerances: EnvironmentalTolerance,
}

impl Default for Hardware {
    fn default() -> Self {
        Self {
            processing_power: ProcessingPower::default(),
            memory: Memory::default(),
            storage: Storage::default(),
            power_requirements: PowerRequirement::default(),
            environmental_tolerances: EnvironmentalTolerance::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessingPower {
    pub cpu_cores: u32,
    pub cpu_frequency_ghz: f64,
    pub gpu_cores: Option<u32>,
    pub flops: u64,
}

impl Default for ProcessingPower {
    fn default() -> Self {
        Self {
            cpu_cores: 8,
            cpu_frequency_ghz: 3.0,
            gpu_cores: None,
            flops: 1_000_000_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    pub ram_gb: u32,
    pub cache_mb: u32,
    pub memory_type: String,
}

impl Default for Memory {
    fn default() -> Self {
        Self {
            ram_gb: 32,
            cache_mb: 64,
            memory_type: "DDR4".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Storage {
    pub capacity_gb: u64,
    pub storage_type: String,
    pub read_speed_mbps: u32,
    pub write_speed_mbps: u32,
}

impl Default for Storage {
    fn default() -> Self {
        Self {
            capacity_gb: 1000,
            storage_type: "SSD".to_string(),
            read_speed_mbps: 500,
            write_speed_mbps: 400,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Software {
    pub name: String,
    pub version: String,
    pub capabilities: Vec<SoftwareCapability>,
    pub compatibility: Vec<SoftwareCompatibility>,
    pub security_level: SecurityLevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SoftwareCapability {
    OperatingSystem,
    Database,
    Simulation,
    Analysis,
    Visualization,
    Communication,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoftwareCompatibility {
    pub platform: String,
    pub version_range: String,
}

// Re-export from communication module
pub use crate::communication::{Interface, SecurityFeature};
