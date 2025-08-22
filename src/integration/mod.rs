//! Integration and Interoperability Systems
//!
//! This module provides modeling of system integration and interoperability capabilities.

use crate::utils::*;
use crate::communication::{Interface, DataFormat};
use serde::{Deserialize, Serialize};

/// Integration system placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntegrationSystem {
    pub id: EntityId,
    pub name: String,
    pub capabilities: Vec<IntegrationCapability>,
    pub interfaces: Vec<Interface>,
    pub data_standards: Vec<DataStandard>,
    pub translation_services: Vec<TranslationService>,
}

impl IntegrationSystem {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            capabilities: Vec::new(),
            interfaces: Vec::new(),
            data_standards: Vec::new(),
            translation_services: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IntegrationCapability {
    DataFusion(DataFusionCapability),
    CommonOperatingPicture(COPCapability),
    CrossDomainSolution(CrossDomainCapability),
    SystemOfSystems(SystemOfSystemsCapability),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataFusionCapability {
    pub fusion_algorithms: Vec<String>,
    pub data_sources: u32,
    pub processing_latency_ms: u32,
    pub confidence_calculation: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct COPCapability {
    pub update_frequency_hz: f64,
    pub data_layers: Vec<String>,
    pub user_capacity: u32,
    pub real_time_updates: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CrossDomainCapability {
    pub security_levels: Vec<SecurityLevel>,
    pub data_filtering: bool,
    pub audit_logging: bool,
    pub throughput_mbps: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemOfSystemsCapability {
    pub connected_systems: u32,
    pub orchestration: bool,
    pub fault_tolerance: bool,
    pub scalability_factor: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataStandard {
    pub name: String,
    pub version: String,
    pub format: DataFormat,
    pub schema_url: Option<String>,
    pub compliance_level: ComplianceLevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ComplianceLevel {
    Full,
    Partial,
    Minimal,
    NonCompliant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranslationService {
    pub name: String,
    pub source_format: DataFormat,
    pub target_format: DataFormat,
    pub translation_accuracy: f64,
    pub processing_time_ms: u32,
}
