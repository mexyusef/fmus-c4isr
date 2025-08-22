//! Surveillance Systems
//!
//! This module provides modeling of military surveillance systems and capabilities.

use crate::utils::*;
use crate::utils::geography::*;
use serde::{Deserialize, Serialize};

/// Surveillance system placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveillanceSystem {
    pub id: EntityId,
    pub name: String,
    pub capabilities: Vec<SurveillanceCapability>,
    pub sensors: Vec<Sensor>,
    pub coverage: Coverage,
    pub platform: Option<Platform>,
}

impl SurveillanceSystem {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            capabilities: Vec::new(),
            sensors: Vec::new(),
            coverage: Coverage::default(),
            platform: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SurveillanceCapability {
    AreaSurveillance(AreaSurveillanceCapability),
    TargetTracking(TargetTrackingCapability),
    PerimeterMonitoring(PerimeterMonitoringCapability),
    ForceProtection(ForceProtectionCapability),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AreaSurveillanceCapability {
    pub coverage_area_km2: f64,
    pub resolution_meters: f64,
    pub update_rate_hz: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetTrackingCapability {
    pub max_targets: u32,
    pub tracking_accuracy_meters: f64,
    pub tracking_range_km: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerimeterMonitoringCapability {
    pub perimeter_length_km: f64,
    pub detection_probability: crate::utils::probability::Probability,
    pub false_alarm_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForceProtectionCapability {
    pub threat_detection_range_km: f64,
    pub response_time_seconds: u32,
    pub protection_radius_km: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sensor {
    pub id: EntityId,
    pub name: String,
    pub sensor_type: SensorType,
    pub detection_range: Range,
    pub resolution: Resolution,
    pub environmental_tolerances: EnvironmentalTolerance,
}

impl Sensor {
    pub fn new(name: &str, sensor_type: SensorType) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            sensor_type,
            detection_range: Range::default(),
            resolution: Resolution::default(),
            environmental_tolerances: EnvironmentalTolerance::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SensorType {
    Radar(RadarSensor),
    ElectroOptical(EOSensor),
    Infrared(IRSensor),
    Acoustic(AcousticSensor),
    SIGINT(SIGINTSensor),
    Chemical(ChemicalSensor),
    Biological(BiologicalSensor),
    Seismic(SeismicSensor),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadarSensor {
    pub frequency_ghz: f64,
    pub power_watts: f64,
    pub antenna_gain_db: f64,
    pub pulse_width_us: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EOSensor {
    pub wavelength_range_nm: (f64, f64),
    pub field_of_view_degrees: f64,
    pub resolution_pixels: (u32, u32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IRSensor {
    pub wavelength_range_um: (f64, f64),
    pub thermal_sensitivity_mk: f64,
    pub field_of_view_degrees: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticSensor {
    pub frequency_range_hz: (f64, f64),
    pub sensitivity_db: f64,
    pub directional: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SIGINTSensor {
    pub frequency_range_mhz: (f64, f64),
    pub bandwidth_mhz: f64,
    pub sensitivity_dbm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChemicalSensor {
    pub detectable_agents: Vec<String>,
    pub detection_threshold_ppm: f64,
    pub response_time_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiologicalSensor {
    pub detectable_agents: Vec<String>,
    pub detection_threshold: f64,
    pub analysis_time_minutes: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SeismicSensor {
    pub frequency_range_hz: (f64, f64),
    pub sensitivity_ms2: f64,
    pub detection_range_km: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Range {
    pub minimum_km: f64,
    pub maximum_km: f64,
    pub optimal_km: f64,
}

impl Default for Range {
    fn default() -> Self {
        Self {
            minimum_km: 1.0,
            maximum_km: 100.0,
            optimal_km: 50.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolution {
    pub spatial_meters: f64,
    pub temporal_seconds: f64,
    pub spectral_nm: Option<f64>,
}

impl Default for Resolution {
    fn default() -> Self {
        Self {
            spatial_meters: 1.0,
            temporal_seconds: 1.0,
            spectral_nm: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coverage {
    pub area: Area,
    pub altitude_range_m: (f64, f64),
    pub coverage_type: CoverageType,
}

impl Default for Coverage {
    fn default() -> Self {
        Self {
            area: Area::circle(
                "Default Coverage".to_string(),
                Coordinate::new(0.0, 0.0),
                crate::utils::units::Distance::kilometers(10.0),
            ),
            altitude_range_m: (0.0, 10000.0),
            coverage_type: CoverageType::Continuous,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CoverageType {
    Continuous,
    Periodic,
    OnDemand,
    Triggered,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Platform {
    pub id: EntityId,
    pub name: String,
    pub platform_type: PlatformType,
    pub mobility: PlatformMobility,
    pub location: Option<Coordinate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlatformType {
    Ground,
    Air,
    Naval,
    Space,
    Cyber,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformMobility {
    pub is_mobile: bool,
    pub max_speed_kph: f64,
    pub range_km: f64,
    pub endurance_hours: f64,
}
