//! Command posts and facilities

use super::*;
use crate::utils::*;
use crate::utils::geography::*;
use serde::{Deserialize, Serialize};

/// A command post facility
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandPost {
    /// Unique identifier
    pub id: EntityId,
    /// Command post name
    pub name: String,
    /// Type of command post
    pub post_type: CommandPostType,
    /// Current location
    pub location: Coordinate,
    /// Operational status
    pub status: CommandPostStatus,
    /// Facilities available
    pub facilities: Vec<Facility>,
    /// Communication systems
    pub communication_systems: Vec<EntityId>,
    /// Computer systems
    pub computer_systems: Vec<EntityId>,
    /// Personnel capacity
    pub personnel_capacity: u32,
    /// Current personnel
    pub current_personnel: u32,
    /// Security level
    pub security_level: SecurityLevel,
    /// Survivability features
    pub survivability: SurvivabilityFeatures,
    /// Mobility characteristics
    pub mobility: MobilityCharacteristics,
}

impl CommandPost {
    /// Create a new command post
    pub fn new(name: &str, post_type: CommandPostType, location: Coordinate) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            post_type,
            location,
            status: CommandPostStatus::Operational,
            facilities: post_type.default_facilities(),
            communication_systems: Vec::new(),
            computer_systems: Vec::new(),
            personnel_capacity: post_type.default_capacity(),
            current_personnel: 0,
            security_level: SecurityLevel::Secret,
            survivability: SurvivabilityFeatures::default(),
            mobility: post_type.default_mobility(),
        }
    }

    /// Create a tactical operations center
    pub fn tactical_operations_center(name: &str, location: Coordinate) -> Self {
        Self::new(name, CommandPostType::TacticalOperationsCenter, location)
    }

    /// Create a main command post
    pub fn main_command_post(name: &str, location: Coordinate) -> Self {
        Self::new(name, CommandPostType::MainCommandPost, location)
    }

    /// Create a tactical command post
    pub fn tactical_command_post(name: &str, location: Coordinate) -> Self {
        Self::new(name, CommandPostType::TacticalCommandPost, location)
    }

    /// Add a facility
    pub fn add_facility(&mut self, facility: Facility) {
        self.facilities.push(facility);
    }

    /// Remove a facility
    pub fn remove_facility(&mut self, facility_type: &FacilityType) {
        self.facilities.retain(|f| &f.facility_type != facility_type);
    }

    /// Get facility by type
    pub fn get_facility(&self, facility_type: FacilityType) -> Option<&Facility> {
        self.facilities.iter().find(|f| f.facility_type == facility_type)
    }

    /// Check if command post is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, CommandPostStatus::Operational)
    }

    /// Check if command post is mobile
    pub fn is_mobile(&self) -> bool {
        self.mobility.is_mobile
    }

    /// Relocate the command post
    pub fn relocate(&mut self, new_location: Coordinate) -> Result<(), String> {
        if !self.is_mobile() {
            return Err("Command post is not mobile".to_string());
        }

        if self.status != CommandPostStatus::Operational {
            return Err("Command post must be operational to relocate".to_string());
        }

        self.location = new_location;
        Ok(())
    }

    /// Calculate setup time
    pub fn setup_time(&self) -> crate::utils::time::TimeDuration {
        match self.post_type {
            CommandPostType::TacticalCommandPost => crate::utils::time::TimeDuration::minutes(30),
            CommandPostType::TacticalOperationsCenter => crate::utils::time::TimeDuration::hours(2),
            CommandPostType::MainCommandPost => crate::utils::time::TimeDuration::hours(4),
            CommandPostType::AlternateCommandPost => crate::utils::time::TimeDuration::hours(1),
            CommandPostType::RearCommandPost => crate::utils::time::TimeDuration::hours(3),
            CommandPostType::ForwardCommandPost => crate::utils::time::TimeDuration::minutes(45),
            CommandPostType::JointOperationsCenter => crate::utils::time::TimeDuration::hours(6),
        }
    }

    /// Calculate teardown time
    pub fn teardown_time(&self) -> crate::utils::time::TimeDuration {
        // Teardown is typically faster than setup
        crate::utils::time::TimeDuration::from_chrono_duration(
            self.setup_time().to_chrono_duration() / 2
        )
    }

    /// Get personnel utilization rate
    pub fn personnel_utilization(&self) -> f64 {
        if self.personnel_capacity == 0 {
            0.0
        } else {
            self.current_personnel as f64 / self.personnel_capacity as f64
        }
    }

    /// Check if command post is overcrowded
    pub fn is_overcrowded(&self) -> bool {
        self.personnel_utilization() > 1.0
    }

    /// Add personnel
    pub fn add_personnel(&mut self, count: u32) -> Result<(), String> {
        let new_total = self.current_personnel + count;
        if new_total > self.personnel_capacity * 2 {
            return Err("Cannot exceed 200% capacity".to_string());
        }
        self.current_personnel = new_total;
        Ok(())
    }

    /// Remove personnel
    pub fn remove_personnel(&mut self, count: u32) {
        self.current_personnel = self.current_personnel.saturating_sub(count);
    }

    /// Update status
    pub fn update_status(&mut self, status: CommandPostStatus) {
        self.status = status;
    }

    /// Get effectiveness based on current conditions
    pub fn effectiveness(&self) -> EffectivenessRating {
        let mut effectiveness = 1.0;

        // Reduce effectiveness if overcrowded
        if self.is_overcrowded() {
            effectiveness *= 0.7;
        }

        // Reduce effectiveness if not operational
        if !self.is_operational() {
            effectiveness *= 0.3;
        }

        // Reduce effectiveness based on survivability threats
        if self.survivability.threat_level == ThreatLevel::High {
            effectiveness *= 0.8;
        }

        EffectivenessRating::new(effectiveness)
    }
}

/// Types of command posts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandPostType {
    /// Tactical Command Post (TCP)
    TacticalCommandPost,
    /// Tactical Operations Center (TOC)
    TacticalOperationsCenter,
    /// Main Command Post (Main CP)
    MainCommandPost,
    /// Alternate Command Post (Alt CP)
    AlternateCommandPost,
    /// Rear Command Post (Rear CP)
    RearCommandPost,
    /// Forward Command Post (Fwd CP)
    ForwardCommandPost,
    /// Joint Operations Center (JOC)
    JointOperationsCenter,
}

impl CommandPostType {
    /// Get default facilities for this command post type
    pub fn default_facilities(&self) -> Vec<Facility> {
        match self {
            CommandPostType::TacticalCommandPost => vec![
                Facility::new(FacilityType::CommandCenter, "Tactical Command Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Comms Center"),
            ],
            CommandPostType::TacticalOperationsCenter => vec![
                Facility::new(FacilityType::CommandCenter, "Operations Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Communications"),
                Facility::new(FacilityType::IntelligenceCenter, "Intelligence"),
                Facility::new(FacilityType::PlanningCenter, "Planning"),
            ],
            CommandPostType::MainCommandPost => vec![
                Facility::new(FacilityType::CommandCenter, "Main Command Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Communications"),
                Facility::new(FacilityType::IntelligenceCenter, "Intelligence"),
                Facility::new(FacilityType::PlanningCenter, "Planning"),
                Facility::new(FacilityType::LogisticsCenter, "Logistics"),
                Facility::new(FacilityType::PersonnelCenter, "Personnel"),
            ],
            CommandPostType::AlternateCommandPost => vec![
                Facility::new(FacilityType::CommandCenter, "Alternate Command Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Communications"),
            ],
            CommandPostType::RearCommandPost => vec![
                Facility::new(FacilityType::LogisticsCenter, "Logistics"),
                Facility::new(FacilityType::PersonnelCenter, "Personnel"),
                Facility::new(FacilityType::CommunicationsCenter, "Communications"),
            ],
            CommandPostType::ForwardCommandPost => vec![
                Facility::new(FacilityType::CommandCenter, "Forward Command Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Forward Comms"),
            ],
            CommandPostType::JointOperationsCenter => vec![
                Facility::new(FacilityType::CommandCenter, "Joint Command Center"),
                Facility::new(FacilityType::CommunicationsCenter, "Joint Communications"),
                Facility::new(FacilityType::IntelligenceCenter, "Joint Intelligence"),
                Facility::new(FacilityType::PlanningCenter, "Joint Planning"),
                Facility::new(FacilityType::LogisticsCenter, "Joint Logistics"),
            ],
        }
    }

    /// Get default personnel capacity
    pub fn default_capacity(&self) -> u32 {
        match self {
            CommandPostType::TacticalCommandPost => 20,
            CommandPostType::TacticalOperationsCenter => 50,
            CommandPostType::MainCommandPost => 100,
            CommandPostType::AlternateCommandPost => 30,
            CommandPostType::RearCommandPost => 40,
            CommandPostType::ForwardCommandPost => 15,
            CommandPostType::JointOperationsCenter => 150,
        }
    }

    /// Get default mobility characteristics
    pub fn default_mobility(&self) -> MobilityCharacteristics {
        match self {
            CommandPostType::TacticalCommandPost => MobilityCharacteristics {
                is_mobile: true,
                setup_time_minutes: 30,
                teardown_time_minutes: 15,
                movement_speed_kph: 50.0,
                range_km: 500.0,
            },
            CommandPostType::TacticalOperationsCenter => MobilityCharacteristics {
                is_mobile: true,
                setup_time_minutes: 120,
                teardown_time_minutes: 60,
                movement_speed_kph: 40.0,
                range_km: 400.0,
            },
            CommandPostType::MainCommandPost => MobilityCharacteristics {
                is_mobile: false,
                setup_time_minutes: 240,
                teardown_time_minutes: 120,
                movement_speed_kph: 0.0,
                range_km: 0.0,
            },
            CommandPostType::AlternateCommandPost => MobilityCharacteristics {
                is_mobile: true,
                setup_time_minutes: 60,
                teardown_time_minutes: 30,
                movement_speed_kph: 45.0,
                range_km: 450.0,
            },
            CommandPostType::RearCommandPost => MobilityCharacteristics {
                is_mobile: true,
                setup_time_minutes: 180,
                teardown_time_minutes: 90,
                movement_speed_kph: 35.0,
                range_km: 300.0,
            },
            CommandPostType::ForwardCommandPost => MobilityCharacteristics {
                is_mobile: true,
                setup_time_minutes: 45,
                teardown_time_minutes: 20,
                movement_speed_kph: 60.0,
                range_km: 600.0,
            },
            CommandPostType::JointOperationsCenter => MobilityCharacteristics {
                is_mobile: false,
                setup_time_minutes: 360,
                teardown_time_minutes: 180,
                movement_speed_kph: 0.0,
                range_km: 0.0,
            },
        }
    }
}

impl std::fmt::Display for CommandPostType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandPostType::TacticalCommandPost => write!(f, "Tactical Command Post"),
            CommandPostType::TacticalOperationsCenter => write!(f, "Tactical Operations Center"),
            CommandPostType::MainCommandPost => write!(f, "Main Command Post"),
            CommandPostType::AlternateCommandPost => write!(f, "Alternate Command Post"),
            CommandPostType::RearCommandPost => write!(f, "Rear Command Post"),
            CommandPostType::ForwardCommandPost => write!(f, "Forward Command Post"),
            CommandPostType::JointOperationsCenter => write!(f, "Joint Operations Center"),
        }
    }
}

/// Command post operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandPostStatus {
    /// Fully operational
    Operational,
    /// Setting up
    SettingUp,
    /// Tearing down
    TearingDown,
    /// Moving to new location
    Relocating,
    /// Under attack
    UnderAttack,
    /// Damaged but functional
    Damaged,
    /// Non-operational
    NonOperational,
    /// Destroyed
    Destroyed,
}

impl std::fmt::Display for CommandPostStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandPostStatus::Operational => write!(f, "Operational"),
            CommandPostStatus::SettingUp => write!(f, "Setting Up"),
            CommandPostStatus::TearingDown => write!(f, "Tearing Down"),
            CommandPostStatus::Relocating => write!(f, "Relocating"),
            CommandPostStatus::UnderAttack => write!(f, "Under Attack"),
            CommandPostStatus::Damaged => write!(f, "Damaged"),
            CommandPostStatus::NonOperational => write!(f, "Non-Operational"),
            CommandPostStatus::Destroyed => write!(f, "Destroyed"),
        }
    }
}

/// A facility within a command post
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Facility {
    /// Facility type
    pub facility_type: FacilityType,
    /// Facility name
    pub name: String,
    /// Current status
    pub status: FacilityStatus,
    /// Personnel assigned
    pub personnel: u32,
    /// Equipment list
    pub equipment: Vec<String>,
    /// Space allocation in square meters
    pub space_sqm: f64,
}

impl Facility {
    /// Create a new facility
    pub fn new(facility_type: FacilityType, name: &str) -> Self {
        Self {
            facility_type,
            name: name.to_string(),
            status: FacilityStatus::Operational,
            personnel: facility_type.default_personnel(),
            equipment: facility_type.default_equipment(),
            space_sqm: facility_type.default_space(),
        }
    }

    /// Check if facility is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, FacilityStatus::Operational)
    }
}

/// Types of facilities in command posts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FacilityType {
    CommandCenter,
    CommunicationsCenter,
    IntelligenceCenter,
    PlanningCenter,
    LogisticsCenter,
    PersonnelCenter,
    MedicalCenter,
    SecurityCenter,
    MaintenanceCenter,
    BriefingRoom,
    RestArea,
    Storage,
}

impl FacilityType {
    /// Get default personnel for this facility type
    pub fn default_personnel(&self) -> u32 {
        match self {
            FacilityType::CommandCenter => 10,
            FacilityType::CommunicationsCenter => 8,
            FacilityType::IntelligenceCenter => 6,
            FacilityType::PlanningCenter => 8,
            FacilityType::LogisticsCenter => 5,
            FacilityType::PersonnelCenter => 4,
            FacilityType::MedicalCenter => 3,
            FacilityType::SecurityCenter => 6,
            FacilityType::MaintenanceCenter => 4,
            FacilityType::BriefingRoom => 0,
            FacilityType::RestArea => 0,
            FacilityType::Storage => 1,
        }
    }

    /// Get default equipment for this facility type
    pub fn default_equipment(&self) -> Vec<String> {
        match self {
            FacilityType::CommandCenter => vec![
                "Command displays".to_string(),
                "Situation maps".to_string(),
                "Communication equipment".to_string(),
            ],
            FacilityType::CommunicationsCenter => vec![
                "Radio systems".to_string(),
                "Satellite terminals".to_string(),
                "Network equipment".to_string(),
            ],
            FacilityType::IntelligenceCenter => vec![
                "Analysis workstations".to_string(),
                "Secure terminals".to_string(),
                "Display systems".to_string(),
            ],
            FacilityType::PlanningCenter => vec![
                "Planning software".to_string(),
                "Map displays".to_string(),
                "Collaboration tools".to_string(),
            ],
            FacilityType::LogisticsCenter => vec![
                "Logistics systems".to_string(),
                "Tracking equipment".to_string(),
                "Communication gear".to_string(),
            ],
            FacilityType::PersonnelCenter => vec![
                "Personnel systems".to_string(),
                "Medical records".to_string(),
                "Administrative tools".to_string(),
            ],
            FacilityType::MedicalCenter => vec![
                "Medical equipment".to_string(),
                "First aid supplies".to_string(),
                "Communication gear".to_string(),
            ],
            FacilityType::SecurityCenter => vec![
                "Security systems".to_string(),
                "Surveillance equipment".to_string(),
                "Access controls".to_string(),
            ],
            FacilityType::MaintenanceCenter => vec![
                "Maintenance tools".to_string(),
                "Spare parts".to_string(),
                "Test equipment".to_string(),
            ],
            FacilityType::BriefingRoom => vec![
                "Presentation equipment".to_string(),
                "Audio/visual systems".to_string(),
                "Seating".to_string(),
            ],
            FacilityType::RestArea => vec![
                "Sleeping facilities".to_string(),
                "Recreation equipment".to_string(),
                "Food service".to_string(),
            ],
            FacilityType::Storage => vec![
                "Storage containers".to_string(),
                "Inventory systems".to_string(),
                "Security locks".to_string(),
            ],
        }
    }

    /// Get default space requirement in square meters
    pub fn default_space(&self) -> f64 {
        match self {
            FacilityType::CommandCenter => 100.0,
            FacilityType::CommunicationsCenter => 80.0,
            FacilityType::IntelligenceCenter => 60.0,
            FacilityType::PlanningCenter => 80.0,
            FacilityType::LogisticsCenter => 50.0,
            FacilityType::PersonnelCenter => 40.0,
            FacilityType::MedicalCenter => 30.0,
            FacilityType::SecurityCenter => 40.0,
            FacilityType::MaintenanceCenter => 60.0,
            FacilityType::BriefingRoom => 50.0,
            FacilityType::RestArea => 120.0,
            FacilityType::Storage => 40.0,
        }
    }
}

impl std::fmt::Display for FacilityType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FacilityType::CommandCenter => write!(f, "Command Center"),
            FacilityType::CommunicationsCenter => write!(f, "Communications Center"),
            FacilityType::IntelligenceCenter => write!(f, "Intelligence Center"),
            FacilityType::PlanningCenter => write!(f, "Planning Center"),
            FacilityType::LogisticsCenter => write!(f, "Logistics Center"),
            FacilityType::PersonnelCenter => write!(f, "Personnel Center"),
            FacilityType::MedicalCenter => write!(f, "Medical Center"),
            FacilityType::SecurityCenter => write!(f, "Security Center"),
            FacilityType::MaintenanceCenter => write!(f, "Maintenance Center"),
            FacilityType::BriefingRoom => write!(f, "Briefing Room"),
            FacilityType::RestArea => write!(f, "Rest Area"),
            FacilityType::Storage => write!(f, "Storage"),
        }
    }
}

/// Facility operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FacilityStatus {
    Operational,
    Degraded,
    NonOperational,
    UnderMaintenance,
    Destroyed,
}

impl std::fmt::Display for FacilityStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FacilityStatus::Operational => write!(f, "Operational"),
            FacilityStatus::Degraded => write!(f, "Degraded"),
            FacilityStatus::NonOperational => write!(f, "Non-Operational"),
            FacilityStatus::UnderMaintenance => write!(f, "Under Maintenance"),
            FacilityStatus::Destroyed => write!(f, "Destroyed"),
        }
    }
}

/// Survivability features of a command post
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurvivabilityFeatures {
    /// Hardening level
    pub hardening_level: HardeningLevel,
    /// Camouflage and concealment
    pub camouflage: bool,
    /// Electronic countermeasures
    pub electronic_countermeasures: bool,
    /// Physical security measures
    pub physical_security: Vec<String>,
    /// Current threat level
    pub threat_level: ThreatLevel,
    /// Backup power systems
    pub backup_power: bool,
    /// Redundant communications
    pub redundant_communications: bool,
}

impl Default for SurvivabilityFeatures {
    fn default() -> Self {
        Self {
            hardening_level: HardeningLevel::Standard,
            camouflage: true,
            electronic_countermeasures: false,
            physical_security: vec!["Perimeter guards".to_string(), "Access control".to_string()],
            threat_level: ThreatLevel::Low,
            backup_power: true,
            redundant_communications: true,
        }
    }
}

/// Hardening levels for command posts
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HardeningLevel {
    None,
    Light,
    Standard,
    Heavy,
    Bunker,
}

impl std::fmt::Display for HardeningLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HardeningLevel::None => write!(f, "None"),
            HardeningLevel::Light => write!(f, "Light"),
            HardeningLevel::Standard => write!(f, "Standard"),
            HardeningLevel::Heavy => write!(f, "Heavy"),
            HardeningLevel::Bunker => write!(f, "Bunker"),
        }
    }
}

/// Mobility characteristics of a command post
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MobilityCharacteristics {
    /// Whether the command post is mobile
    pub is_mobile: bool,
    /// Setup time in minutes
    pub setup_time_minutes: u32,
    /// Teardown time in minutes
    pub teardown_time_minutes: u32,
    /// Movement speed in km/h
    pub movement_speed_kph: f64,
    /// Operational range in km
    pub range_km: f64,
}
