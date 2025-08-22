//! Command and Control Systems
//!
//! This module provides comprehensive modeling of military command and control systems,
//! including command structures, relationships, decision cycles, and command posts.

pub mod system;
pub mod structure;
pub mod relationship;
pub mod post;
pub mod decision;

pub use system::*;
pub use structure::*;
pub use relationship::*;
pub use post::*;
pub use decision::*;

use crate::utils::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Core trait for command capabilities
pub trait CommandCapable {
    /// Get command capabilities
    fn command_capabilities(&self) -> &[CommandCapability];
    
    /// Check if has specific capability
    fn has_capability(&self, capability: &CommandCapability) -> bool {
        self.command_capabilities().contains(capability)
    }
    
    /// Get echelon level
    fn echelon_level(&self) -> EchelonLevel;
    
    /// Get command authority
    fn command_authority(&self) -> CommandAuthority;
}

/// Command capabilities available to C4ISR systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CommandCapability {
    /// Battle management capabilities
    BattleManagement(BattleManagementCapability),
    /// Mission planning capabilities
    MissionPlanning(MissionPlanningCapability),
    /// Force tracking capabilities
    ForceTracking(ForceTrackingCapability),
    /// Decision support capabilities
    DecisionSupport(DecisionSupportCapability),
    /// Order dissemination capabilities
    OrderDissemination(OrderDisseminationCapability),
}

impl CommandCapability {
    /// Create a battle management capability
    pub fn battle_management() -> Self {
        CommandCapability::BattleManagement(BattleManagementCapability::default())
    }
    
    /// Create a mission planning capability
    pub fn mission_planning() -> Self {
        CommandCapability::MissionPlanning(MissionPlanningCapability::default())
    }
    
    /// Create a force tracking capability
    pub fn force_tracking() -> Self {
        CommandCapability::ForceTracking(ForceTrackingCapability::default())
    }
    
    /// Create a decision support capability
    pub fn decision_support() -> Self {
        CommandCapability::DecisionSupport(DecisionSupportCapability::default())
    }
    
    /// Create an order dissemination capability
    pub fn order_dissemination() -> Self {
        CommandCapability::OrderDissemination(OrderDisseminationCapability::default())
    }
}

/// Battle management capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BattleManagementCapability {
    /// Features available
    pub features: Vec<BattleManagementFeature>,
    /// Effectiveness rating
    pub effectiveness: EffectivenessRating,
    /// Maximum units that can be managed
    pub max_units: u32,
}

impl Default for BattleManagementCapability {
    fn default() -> Self {
        Self {
            features: vec![
                BattleManagementFeature::UnitTracking,
                BattleManagementFeature::TaskOrganization,
            ],
            effectiveness: EffectivenessRating::default(),
            max_units: 100,
        }
    }
}

/// Battle management features
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BattleManagementFeature {
    UnitTracking,
    TaskOrganization,
    ResourceAllocation,
    ThreatAssessment,
    TargetManagement,
    FireSupport,
    AirDefense,
    LogisticsTracking,
}

/// Mission planning capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionPlanningCapability {
    /// Planning methods supported
    pub methods: Vec<PlanningMethod>,
    /// Effectiveness rating
    pub effectiveness: EffectivenessRating,
    /// Planning horizon in hours
    pub planning_horizon_hours: u32,
}

impl Default for MissionPlanningCapability {
    fn default() -> Self {
        Self {
            methods: vec![
                PlanningMethod::MDMP,
                PlanningMethod::RapidDecisionSync,
            ],
            effectiveness: EffectivenessRating::default(),
            planning_horizon_hours: 72,
        }
    }
}

/// Planning methods
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlanningMethod {
    /// Military Decision Making Process
    MDMP,
    /// Rapid Decision Synchronization Process
    RapidDecisionSync,
    /// Deliberate Planning
    DeliberatePlanning,
    /// Crisis Action Planning
    CrisisActionPlanning,
    /// Adaptive Planning
    AdaptivePlanning,
}

/// Force tracking capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ForceTrackingCapability {
    /// Tracking methods
    pub methods: Vec<TrackingMethod>,
    /// Update frequency in seconds
    pub update_frequency_seconds: u32,
    /// Accuracy in meters
    pub accuracy_meters: f64,
    /// Maximum tracked entities
    pub max_entities: u32,
}

impl Default for ForceTrackingCapability {
    fn default() -> Self {
        Self {
            methods: vec![
                TrackingMethod::GPS,
                TrackingMethod::BlueForceTracker,
            ],
            update_frequency_seconds: 30,
            accuracy_meters: 10.0,
            max_entities: 1000,
        }
    }
}

/// Force tracking methods
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackingMethod {
    GPS,
    BlueForceTracker,
    RadioDirection,
    VisualSighting,
    SensorFusion,
}

/// Decision support capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionSupportCapability {
    /// Support tools available
    pub tools: Vec<DecisionSupportTool>,
    /// Analysis capabilities
    pub analysis_capabilities: Vec<AnalysisCapability>,
    /// Response time in seconds
    pub response_time_seconds: u32,
}

impl Default for DecisionSupportCapability {
    fn default() -> Self {
        Self {
            tools: vec![
                DecisionSupportTool::CourseOfActionAnalysis,
                DecisionSupportTool::Wargaming,
            ],
            analysis_capabilities: vec![
                AnalysisCapability::ThreatAssessment,
                AnalysisCapability::RiskAnalysis,
            ],
            response_time_seconds: 300,
        }
    }
}

/// Decision support tools
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DecisionSupportTool {
    CourseOfActionAnalysis,
    Wargaming,
    SimulationModeling,
    StatisticalAnalysis,
    ExpertSystems,
    ArtificialIntelligence,
}

/// Analysis capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AnalysisCapability {
    ThreatAssessment,
    RiskAnalysis,
    CapabilityAssessment,
    EffectivenessAnalysis,
    ResourceAnalysis,
    TimelineAnalysis,
}

/// Order dissemination capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderDisseminationCapability {
    /// Dissemination methods
    pub methods: Vec<DisseminationMethod>,
    /// Maximum recipients
    pub max_recipients: u32,
    /// Delivery time in seconds
    pub delivery_time_seconds: u32,
    /// Confirmation required
    pub confirmation_required: bool,
}

impl Default for OrderDisseminationCapability {
    fn default() -> Self {
        Self {
            methods: vec![
                DisseminationMethod::DigitalMessage,
                DisseminationMethod::Voice,
            ],
            max_recipients: 50,
            delivery_time_seconds: 60,
            confirmation_required: true,
        }
    }
}

/// Order dissemination methods
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DisseminationMethod {
    DigitalMessage,
    Voice,
    HardCopy,
    SecureEmail,
    TacticalChat,
    Briefing,
}

/// Military echelon levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EchelonLevel {
    FireTeam,
    Squad,
    Platoon,
    Company,
    Battalion,
    Brigade,
    Division,
    Corps,
    Army,
    ArmyGroup,
    Theater,
    Strategic,
}

impl EchelonLevel {
    /// Get typical unit size for this echelon
    pub fn typical_size(&self) -> u32 {
        match self {
            EchelonLevel::FireTeam => 4,
            EchelonLevel::Squad => 12,
            EchelonLevel::Platoon => 40,
            EchelonLevel::Company => 150,
            EchelonLevel::Battalion => 600,
            EchelonLevel::Brigade => 3000,
            EchelonLevel::Division => 15000,
            EchelonLevel::Corps => 60000,
            EchelonLevel::Army => 200000,
            EchelonLevel::ArmyGroup => 500000,
            EchelonLevel::Theater => 1000000,
            EchelonLevel::Strategic => 2000000,
        }
    }
    
    /// Get parent echelon level
    pub fn parent(&self) -> Option<EchelonLevel> {
        match self {
            EchelonLevel::FireTeam => Some(EchelonLevel::Squad),
            EchelonLevel::Squad => Some(EchelonLevel::Platoon),
            EchelonLevel::Platoon => Some(EchelonLevel::Company),
            EchelonLevel::Company => Some(EchelonLevel::Battalion),
            EchelonLevel::Battalion => Some(EchelonLevel::Brigade),
            EchelonLevel::Brigade => Some(EchelonLevel::Division),
            EchelonLevel::Division => Some(EchelonLevel::Corps),
            EchelonLevel::Corps => Some(EchelonLevel::Army),
            EchelonLevel::Army => Some(EchelonLevel::ArmyGroup),
            EchelonLevel::ArmyGroup => Some(EchelonLevel::Theater),
            EchelonLevel::Theater => Some(EchelonLevel::Strategic),
            EchelonLevel::Strategic => None,
        }
    }
}

impl std::fmt::Display for EchelonLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EchelonLevel::FireTeam => write!(f, "Fire Team"),
            EchelonLevel::Squad => write!(f, "Squad"),
            EchelonLevel::Platoon => write!(f, "Platoon"),
            EchelonLevel::Company => write!(f, "Company"),
            EchelonLevel::Battalion => write!(f, "Battalion"),
            EchelonLevel::Brigade => write!(f, "Brigade"),
            EchelonLevel::Division => write!(f, "Division"),
            EchelonLevel::Corps => write!(f, "Corps"),
            EchelonLevel::Army => write!(f, "Army"),
            EchelonLevel::ArmyGroup => write!(f, "Army Group"),
            EchelonLevel::Theater => write!(f, "Theater"),
            EchelonLevel::Strategic => write!(f, "Strategic"),
        }
    }
}

/// Command authority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CommandAuthority {
    /// Full command authority
    Command,
    /// Operational control
    OPCON,
    /// Tactical control
    TACON,
    /// Administrative control
    ADCON,
    /// Support relationship
    Support,
    /// Coordination authority
    Coordination,
}

impl std::fmt::Display for CommandAuthority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandAuthority::Command => write!(f, "Command"),
            CommandAuthority::OPCON => write!(f, "OPCON"),
            CommandAuthority::TACON => write!(f, "TACON"),
            CommandAuthority::ADCON => write!(f, "ADCON"),
            CommandAuthority::Support => write!(f, "Support"),
            CommandAuthority::Coordination => write!(f, "Coordination"),
        }
    }
}
