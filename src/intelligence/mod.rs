//! Intelligence Systems
//!
//! This module provides modeling of military intelligence systems and capabilities.

use crate::utils::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Intelligence system placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelligenceSystem {
    pub id: EntityId,
    pub name: String,
    pub capabilities: Vec<IntelligenceCapability>,
    pub collection_methods: Vec<CollectionMethod>,
    pub processing_capabilities: Vec<ProcessingCapability>,
    pub dissemination_methods: Vec<DisseminationMethod>,
}

impl IntelligenceSystem {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            capabilities: Vec::new(),
            collection_methods: Vec::new(),
            processing_capabilities: Vec::new(),
            dissemination_methods: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IntelligenceCapability {
    HUMINT(HUMINTCapability),
    SIGINT(SIGINTCapability),
    IMINT(IMINTCapability),
    MASINT(MASINTCapability),
    OSINT(OSINTCapability),
    GEOINT(GEOINTCapability),
    CYBINT(CYBINTCapability),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HUMINTCapability {
    pub agent_networks: u32,
    pub coverage_areas: Vec<String>,
    pub collection_types: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SIGINTCapability {
    pub frequency_ranges: Vec<String>,
    pub signal_types: Vec<String>,
    pub processing_power: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IMINTCapability {
    pub sensor_types: Vec<String>,
    pub resolution_meters: f64,
    pub coverage_area_km2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MASINTCapability {
    pub measurement_types: Vec<String>,
    pub sensor_sensitivity: f64,
    pub analysis_algorithms: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OSINTCapability {
    pub source_types: Vec<String>,
    pub languages: Vec<String>,
    pub automation_level: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GEOINTCapability {
    pub mapping_accuracy: f64,
    pub terrain_analysis: bool,
    pub change_detection: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CYBINTCapability {
    pub network_monitoring: bool,
    pub malware_analysis: bool,
    pub threat_hunting: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CollectionMethod {
    pub name: String,
    pub method_type: CollectionMethodType,
    pub effectiveness: HashMap<Condition, EffectivenessRating>,
    pub resource_requirements: ResourceRequirement,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CollectionMethodType {
    HumanAgent,
    Sensor,
    RemoteSensing,
    CyberCollection,
    OpenSourceCollection,
    SignalInterception,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProcessingCapability {
    pub name: String,
    pub processing_type: ProcessingType,
    pub throughput: f64,
    pub accuracy: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProcessingType {
    AutomaticAnalysis,
    ManualAnalysis,
    MachineLearning,
    PatternRecognition,
    DataFusion,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisseminationMethod {
    pub name: String,
    pub method_type: DisseminationMethodType,
    pub security_level: SecurityLevel,
    pub delivery_time: crate::utils::time::TimeDuration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DisseminationMethodType {
    Report,
    Brief,
    Database,
    RealTime,
    OnDemand,
}
