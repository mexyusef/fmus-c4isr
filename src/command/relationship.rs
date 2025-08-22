//! Command relationships and unit definitions

use super::*;
use crate::communication::CommunicationChannel;
use crate::utils::*;
use serde::{Deserialize, Serialize};

/// A command relationship between units
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandRelationship {
    /// The unit in the relationship
    pub unit: Unit,
    /// Type of relationship
    pub relationship_type: RelationshipType,
    /// Communication channels for this relationship
    pub communication_channels: Vec<CommunicationChannel>,
    /// Effective start time
    pub effective_start: Option<chrono::DateTime<chrono::Utc>>,
    /// Effective end time
    pub effective_end: Option<chrono::DateTime<chrono::Utc>>,
    /// Relationship status
    pub status: RelationshipStatus,
}

impl CommandRelationship {
    /// Create a new command relationship
    pub fn new(unit: Unit, relationship_type: RelationshipType) -> Self {
        Self {
            unit,
            relationship_type,
            communication_channels: Vec::new(),
            effective_start: None,
            effective_end: None,
            status: RelationshipStatus::Active,
        }
    }

    /// Add a communication channel
    pub fn with_communication_channel(mut self, channel: CommunicationChannel) -> Self {
        self.communication_channels.push(channel);
        self
    }

    /// Set effective time period
    pub fn with_effective_period(
        mut self,
        start: chrono::DateTime<chrono::Utc>,
        end: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Self {
        self.effective_start = Some(start);
        self.effective_end = end;
        self
    }

    /// Check if relationship is currently effective
    pub fn is_effective(&self, at_time: chrono::DateTime<chrono::Utc>) -> bool {
        if self.status != RelationshipStatus::Active {
            return false;
        }

        if let Some(start) = self.effective_start {
            if at_time < start {
                return false;
            }
        }

        if let Some(end) = self.effective_end {
            if at_time > end {
                return false;
            }
        }

        true
    }

    /// Get command authority level for this relationship
    pub fn command_authority(&self) -> CommandAuthority {
        match self.relationship_type {
            RelationshipType::Organic => CommandAuthority::Command,
            RelationshipType::Attached => CommandAuthority::Command,
            RelationshipType::OPCON => CommandAuthority::OPCON,
            RelationshipType::TACON => CommandAuthority::TACON,
            RelationshipType::Supporting => CommandAuthority::Support,
            RelationshipType::Supported => CommandAuthority::Coordination,
        }
    }

    /// Check if this relationship allows tactical control
    pub fn allows_tactical_control(&self) -> bool {
        matches!(
            self.relationship_type,
            RelationshipType::Organic | RelationshipType::Attached | 
            RelationshipType::OPCON | RelationshipType::TACON
        )
    }

    /// Check if this relationship allows administrative control
    pub fn allows_administrative_control(&self) -> bool {
        matches!(
            self.relationship_type,
            RelationshipType::Organic | RelationshipType::Attached
        )
    }
}

/// Types of command relationships
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RelationshipType {
    /// Organic relationship - permanent assignment
    Organic,
    /// Attached - temporary assignment with full command authority
    Attached,
    /// Operational Control - command authority for specific operations
    OPCON,
    /// Tactical Control - command authority for specific tactical missions
    TACON,
    /// Supporting relationship
    Supporting,
    /// Supported relationship
    Supported,
}

impl std::fmt::Display for RelationshipType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationshipType::Organic => write!(f, "Organic"),
            RelationshipType::Attached => write!(f, "Attached"),
            RelationshipType::OPCON => write!(f, "OPCON"),
            RelationshipType::TACON => write!(f, "TACON"),
            RelationshipType::Supporting => write!(f, "Supporting"),
            RelationshipType::Supported => write!(f, "Supported"),
        }
    }
}

/// Status of a command relationship
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipStatus {
    /// Relationship is active
    Active,
    /// Relationship is suspended
    Suspended,
    /// Relationship is terminated
    Terminated,
    /// Relationship is pending activation
    Pending,
}

impl std::fmt::Display for RelationshipStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RelationshipStatus::Active => write!(f, "Active"),
            RelationshipStatus::Suspended => write!(f, "Suspended"),
            RelationshipStatus::Terminated => write!(f, "Terminated"),
            RelationshipStatus::Pending => write!(f, "Pending"),
        }
    }
}

/// A military unit
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Unit {
    /// Unique identifier
    pub id: EntityId,
    /// Unit designation
    pub designation: String,
    /// Unit type
    pub unit_type: UnitType,
    /// Echelon level
    pub echelon: EchelonLevel,
    /// Parent unit
    pub parent_unit: Option<EntityId>,
    /// Subordinate units
    pub subordinate_units: Vec<EntityId>,
    /// Current location
    pub location: Option<crate::utils::geography::Coordinate>,
    /// Personnel strength
    pub personnel_strength: PersonnelStrength,
    /// Equipment status
    pub equipment_status: EquipmentStatus,
    /// Readiness level
    pub readiness_level: ReadinessLevel,
    /// Current mission
    pub current_mission: Option<String>,
    /// Unit status
    pub status: UnitStatus,
}

impl Unit {
    /// Create a new unit
    pub fn new(designation: &str, unit_type: UnitType, echelon: EchelonLevel) -> Self {
        Self {
            id: new_entity_id(),
            designation: designation.to_string(),
            unit_type,
            echelon,
            parent_unit: None,
            subordinate_units: Vec::new(),
            location: None,
            personnel_strength: PersonnelStrength::default(),
            equipment_status: EquipmentStatus::default(),
            readiness_level: ReadinessLevel::C2,
            current_mission: None,
            status: UnitStatus::Available,
        }
    }

    /// Create an infantry battalion
    pub fn infantry_battalion(designation: &str) -> Self {
        Self::new(designation, UnitType::Infantry, EchelonLevel::Battalion)
    }

    /// Create an armor company
    pub fn armor_company(designation: &str) -> Self {
        Self::new(designation, UnitType::Armor, EchelonLevel::Company)
    }

    /// Create an artillery battery
    pub fn artillery_battery(designation: &str) -> Self {
        Self::new(designation, UnitType::Artillery, EchelonLevel::Company)
    }

    /// Set location
    pub fn with_location(mut self, location: crate::utils::geography::Coordinate) -> Self {
        self.location = Some(location);
        self
    }

    /// Set parent unit
    pub fn with_parent(mut self, parent_id: EntityId) -> Self {
        self.parent_unit = Some(parent_id);
        self
    }

    /// Add subordinate unit
    pub fn add_subordinate(&mut self, subordinate_id: EntityId) {
        if !self.subordinate_units.contains(&subordinate_id) {
            self.subordinate_units.push(subordinate_id);
        }
    }

    /// Remove subordinate unit
    pub fn remove_subordinate(&mut self, subordinate_id: &EntityId) {
        self.subordinate_units.retain(|id| id != subordinate_id);
    }

    /// Update personnel strength
    pub fn update_personnel_strength(&mut self, strength: PersonnelStrength) {
        self.personnel_strength = strength;
        self.update_readiness_level();
    }

    /// Update equipment status
    pub fn update_equipment_status(&mut self, status: EquipmentStatus) {
        self.equipment_status = status;
        self.update_readiness_level();
    }

    /// Calculate and update readiness level based on personnel and equipment
    fn update_readiness_level(&mut self) {
        let personnel_rate = self.personnel_strength.effective_rate();
        let equipment_rate = self.equipment_status.operational_rate();
        
        let overall_rate = (personnel_rate + equipment_rate) / 2.0;
        
        self.readiness_level = if overall_rate >= 0.9 {
            ReadinessLevel::C1
        } else if overall_rate >= 0.75 {
            ReadinessLevel::C2
        } else if overall_rate >= 0.6 {
            ReadinessLevel::C3
        } else {
            ReadinessLevel::C4
        };
    }

    /// Check if unit is combat ready
    pub fn is_combat_ready(&self) -> bool {
        matches!(self.readiness_level, ReadinessLevel::C1 | ReadinessLevel::C2)
            && matches!(self.status, UnitStatus::Available | UnitStatus::Engaged)
    }

    /// Get unit size estimate
    pub fn estimated_size(&self) -> u32 {
        self.echelon.typical_size()
    }
}

/// Types of military units
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitType {
    Infantry,
    Armor,
    Artillery,
    Aviation,
    Engineer,
    Signal,
    Military_Police,
    Medical,
    Logistics,
    Intelligence,
    Special_Forces,
    Air_Defense,
    Chemical,
    Cyber,
    Space,
    Headquarters,
}

impl std::fmt::Display for UnitType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnitType::Infantry => write!(f, "Infantry"),
            UnitType::Armor => write!(f, "Armor"),
            UnitType::Artillery => write!(f, "Artillery"),
            UnitType::Aviation => write!(f, "Aviation"),
            UnitType::Engineer => write!(f, "Engineer"),
            UnitType::Signal => write!(f, "Signal"),
            UnitType::Military_Police => write!(f, "Military Police"),
            UnitType::Medical => write!(f, "Medical"),
            UnitType::Logistics => write!(f, "Logistics"),
            UnitType::Intelligence => write!(f, "Intelligence"),
            UnitType::Special_Forces => write!(f, "Special Forces"),
            UnitType::Air_Defense => write!(f, "Air Defense"),
            UnitType::Chemical => write!(f, "Chemical"),
            UnitType::Cyber => write!(f, "Cyber"),
            UnitType::Space => write!(f, "Space"),
            UnitType::Headquarters => write!(f, "Headquarters"),
        }
    }
}

/// Personnel strength information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersonnelStrength {
    /// Authorized strength
    pub authorized: u32,
    /// Assigned strength
    pub assigned: u32,
    /// Present for duty
    pub present: u32,
    /// Available for operations
    pub available: u32,
}

impl PersonnelStrength {
    /// Create new personnel strength
    pub fn new(authorized: u32, assigned: u32, present: u32, available: u32) -> Self {
        Self {
            authorized,
            assigned,
            present,
            available,
        }
    }

    /// Get effective rate (available/authorized)
    pub fn effective_rate(&self) -> f64 {
        if self.authorized == 0 {
            0.0
        } else {
            self.available as f64 / self.authorized as f64
        }
    }

    /// Get fill rate (assigned/authorized)
    pub fn fill_rate(&self) -> f64 {
        if self.authorized == 0 {
            0.0
        } else {
            self.assigned as f64 / self.authorized as f64
        }
    }
}

impl Default for PersonnelStrength {
    fn default() -> Self {
        Self {
            authorized: 100,
            assigned: 95,
            present: 90,
            available: 85,
        }
    }
}

/// Equipment status information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EquipmentStatus {
    /// Total equipment items
    pub total: u32,
    /// Operational equipment
    pub operational: u32,
    /// Equipment under maintenance
    pub maintenance: u32,
    /// Non-operational equipment
    pub non_operational: u32,
}

impl EquipmentStatus {
    /// Create new equipment status
    pub fn new(total: u32, operational: u32, maintenance: u32, non_operational: u32) -> Self {
        Self {
            total,
            operational,
            maintenance,
            non_operational,
        }
    }

    /// Get operational rate
    pub fn operational_rate(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.operational as f64 / self.total as f64
        }
    }

    /// Get maintenance rate
    pub fn maintenance_rate(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.maintenance as f64 / self.total as f64
        }
    }
}

impl Default for EquipmentStatus {
    fn default() -> Self {
        Self {
            total: 50,
            operational: 45,
            maintenance: 3,
            non_operational: 2,
        }
    }
}

/// Unit readiness levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ReadinessLevel {
    /// Fully ready (90%+ personnel and equipment)
    C1,
    /// Substantially ready (75-89%)
    C2,
    /// Marginally ready (60-74%)
    C3,
    /// Not ready (<60%)
    C4,
}

impl std::fmt::Display for ReadinessLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadinessLevel::C1 => write!(f, "C1 (Fully Ready)"),
            ReadinessLevel::C2 => write!(f, "C2 (Substantially Ready)"),
            ReadinessLevel::C3 => write!(f, "C3 (Marginally Ready)"),
            ReadinessLevel::C4 => write!(f, "C4 (Not Ready)"),
        }
    }
}

/// Unit operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitStatus {
    /// Available for operations
    Available,
    /// Currently engaged in operations
    Engaged,
    /// Reconstituting after operations
    Reconstituting,
    /// Under maintenance
    Maintenance,
    /// Destroyed or combat ineffective
    Destroyed,
    /// Reserve status
    Reserve,
}

impl std::fmt::Display for UnitStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnitStatus::Available => write!(f, "Available"),
            UnitStatus::Engaged => write!(f, "Engaged"),
            UnitStatus::Reconstituting => write!(f, "Reconstituting"),
            UnitStatus::Maintenance => write!(f, "Maintenance"),
            UnitStatus::Destroyed => write!(f, "Destroyed"),
            UnitStatus::Reserve => write!(f, "Reserve"),
        }
    }
}
