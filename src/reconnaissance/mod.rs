//! Reconnaissance Systems
//!
//! This module provides modeling of military reconnaissance systems and capabilities.

use crate::utils::*;
use crate::surveillance::{Platform, Sensor};
use serde::{Deserialize, Serialize};

/// Reconnaissance system placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconnaissanceSystem {
    pub id: EntityId,
    pub name: String,
    pub capabilities: Vec<ReconnaissanceCapability>,
    pub platforms: Vec<Platform>,
    pub sensors: Vec<Sensor>,
    pub mission_profiles: Vec<MissionProfile>,
}

impl ReconnaissanceSystem {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            capabilities: Vec::new(),
            platforms: Vec::new(),
            sensors: Vec::new(),
            mission_profiles: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReconnaissanceCapability {
    CloseRecon(CloseReconCapability),
    StandoffRecon(StandoffReconCapability),
    DeepRecon(DeepReconCapability),
    SpecialRecon(SpecialReconCapability),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CloseReconCapability {
    pub range_km: f64,
    pub stealth_rating: f64,
    pub observation_time_hours: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StandoffReconCapability {
    pub standoff_distance_km: f64,
    pub sensor_resolution_m: f64,
    pub coverage_area_km2: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeepReconCapability {
    pub penetration_depth_km: f64,
    pub survivability_rating: f64,
    pub intelligence_value: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecialReconCapability {
    pub specialized_targets: Vec<String>,
    pub insertion_methods: Vec<String>,
    pub duration_days: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionProfile {
    pub name: String,
    pub mission_type: MissionType,
    pub duration: crate::utils::time::TimeDuration,
    pub risk_level: RiskLevel,
    pub intelligence_requirements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MissionType {
    RouteReconnaissance,
    AreaReconnaissance,
    ZoneReconnaissance,
    TargetReconnaissance,
    ForceReconnaissance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}
