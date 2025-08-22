//! Utility functions and common types

pub mod units;
pub mod geography;
pub mod probability;
pub mod time;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Unique identifier for C4ISR entities
pub type EntityId = Uuid;

/// Security classification levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SecurityLevel {
    /// Unclassified information
    Unclassified,
    /// For Official Use Only
    FOUO,
    /// Confidential classification
    Confidential,
    /// Secret classification
    Secret,
    /// Top Secret classification
    TopSecret,
    /// Special Access Program
    SAP,
}

impl Default for SecurityLevel {
    fn default() -> Self {
        SecurityLevel::Unclassified
    }
}

/// Effectiveness rating for capabilities and systems
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct EffectivenessRating(pub f64);

impl EffectivenessRating {
    /// Create a new effectiveness rating (0.0 to 1.0)
    pub fn new(value: f64) -> Self {
        Self(value.clamp(0.0, 1.0))
    }

    /// Get the raw value
    pub fn value(&self) -> f64 {
        self.0
    }

    /// Convert to percentage
    pub fn as_percentage(&self) -> f64 {
        self.0 * 100.0
    }
}

impl Default for EffectivenessRating {
    fn default() -> Self {
        Self(0.5)
    }
}

/// Environmental conditions that affect C4ISR systems
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Condition {
    /// Weather conditions
    Weather(WeatherCondition),
    /// Terrain type
    Terrain(TerrainType),
    /// Time of day
    TimeOfDay(TimeOfDay),
    /// Electronic warfare environment
    ElectronicWarfare(EWCondition),
    /// Threat level
    ThreatLevel(ThreatLevel),
}

/// Weather conditions
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeatherCondition {
    Clear,
    Cloudy,
    Rain,
    Snow,
    Fog,
    Storm,
}

/// Terrain types
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TerrainType {
    Urban,
    Forest,
    Desert,
    Mountain,
    Coastal,
    Arctic,
    Jungle,
    Plains,
}

/// Time of day categories
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TimeOfDay {
    Dawn,
    Day,
    Dusk,
    Night,
}

/// Electronic warfare conditions
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EWCondition {
    Benign,
    LowThreat,
    ModerateThreat,
    HighThreat,
    Severe,
}

/// Threat levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ThreatLevel {
    Low,
    Moderate,
    High,
    Critical,
}

/// Resource requirements for systems and operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResourceRequirement {
    /// Personnel required
    pub personnel: u32,
    /// Power requirements in watts
    pub power_watts: f64,
    /// Bandwidth requirements in bits per second
    pub bandwidth_bps: u64,
    /// Processing requirements in FLOPS
    pub processing_flops: u64,
    /// Storage requirements in bytes
    pub storage_bytes: u64,
    /// Additional custom requirements
    pub custom: HashMap<String, String>,
}

impl Default for ResourceRequirement {
    fn default() -> Self {
        Self {
            personnel: 0,
            power_watts: 0.0,
            bandwidth_bps: 0,
            processing_flops: 0,
            storage_bytes: 0,
            custom: HashMap::new(),
        }
    }
}

/// Power requirements for equipment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerRequirement {
    /// Operating power in watts
    pub operating_watts: f64,
    /// Standby power in watts
    pub standby_watts: f64,
    /// Peak power in watts
    pub peak_watts: f64,
    /// Battery life in hours
    pub battery_life_hours: Option<f64>,
}

impl Default for PowerRequirement {
    fn default() -> Self {
        Self {
            operating_watts: 100.0,
            standby_watts: 10.0,
            peak_watts: 150.0,
            battery_life_hours: Some(8.0),
        }
    }
}

/// Environmental tolerance specifications
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentalTolerance {
    /// Operating temperature range in Celsius
    pub temperature_range: (f64, f64),
    /// Humidity tolerance (0.0 to 1.0)
    pub humidity_tolerance: f64,
    /// Altitude tolerance in meters
    pub altitude_tolerance: f64,
    /// Shock tolerance in G-force
    pub shock_tolerance: f64,
    /// Vibration tolerance
    pub vibration_tolerance: f64,
    /// Water resistance rating
    pub water_resistance: WaterResistance,
}

impl Default for EnvironmentalTolerance {
    fn default() -> Self {
        Self {
            temperature_range: (-20.0, 60.0),
            humidity_tolerance: 0.95,
            altitude_tolerance: 3000.0,
            shock_tolerance: 10.0,
            vibration_tolerance: 5.0,
            water_resistance: WaterResistance::IPX4,
        }
    }
}

/// Water resistance ratings
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WaterResistance {
    None,
    IPX1,
    IPX2,
    IPX3,
    IPX4,
    IPX5,
    IPX6,
    IPX7,
    IPX8,
}

/// Form factor categories for equipment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FormFactor {
    Handheld,
    Portable,
    Manpack,
    Vehicular,
    Fixed,
    Airborne,
    Naval,
    Satellite,
}

/// Builder pattern helper trait
pub trait Builder<T> {
    /// Build the final object
    fn build(self) -> T;
}

/// Validation trait for objects
pub trait Validate {
    /// Validate the object and return any errors
    fn validate(&self) -> Result<(), crate::error::C4ISRError>;
}

/// Generate a new unique entity ID
pub fn new_entity_id() -> EntityId {
    Uuid::new_v4()
}
