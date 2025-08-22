//! Command system implementation

use super::*;
use crate::communication::CommunicationChannel;
use crate::error::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// A command and control system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandSystem {
    /// Unique identifier
    pub id: EntityId,
    /// System name
    pub name: String,
    /// Command capabilities
    pub capabilities: Vec<CommandCapability>,
    /// Echelon level
    pub echelon: EchelonLevel,
    /// Subordinate relationships
    pub subordinates: Vec<CommandRelationship>,
    /// Superior relationships
    pub superiors: Vec<CommandRelationship>,
    /// Staff sections
    pub staff_sections: Vec<StaffSection>,
    /// Decision cycle configuration
    pub decision_cycle: DecisionCycle,
    /// Command authority
    pub command_authority: CommandAuthority,
    /// Current operational status
    pub status: OperationalStatus,
    /// Resource requirements
    pub resource_requirements: ResourceRequirement,
}

impl CommandSystem {
    /// Create a new command system
    pub fn new(name: &str) -> CommandSystemBuilder {
        CommandSystemBuilder::new(name)
    }

    /// Add a capability to the system
    pub fn add_capability(&mut self, capability: CommandCapability) {
        self.capabilities.push(capability);
    }

    /// Remove a capability from the system
    pub fn remove_capability(&mut self, capability: &CommandCapability) {
        self.capabilities.retain(|c| c != capability);
    }

    /// Add a subordinate relationship
    pub fn add_subordinate(&mut self, relationship: CommandRelationship) -> C4ISRResult<()> {
        // Validate relationship doesn't create cycles
        if self.would_create_cycle(&relationship) {
            return Err(CommandError::RelationshipConflict(
                "Adding relationship would create a cycle".to_string()
            ).into());
        }
        
        self.subordinates.push(relationship);
        Ok(())
    }

    /// Add a superior relationship
    pub fn add_superior(&mut self, relationship: CommandRelationship) -> C4ISRResult<()> {
        // Validate relationship doesn't create cycles
        if self.would_create_cycle(&relationship) {
            return Err(CommandError::RelationshipConflict(
                "Adding relationship would create a cycle".to_string()
            ).into());
        }
        
        self.superiors.push(relationship);
        Ok(())
    }

    /// Check if adding a relationship would create a cycle
    fn would_create_cycle(&self, _relationship: &CommandRelationship) -> bool {
        // Simplified cycle detection - in a real implementation,
        // this would traverse the command graph
        false
    }

    /// Get all units under command
    pub fn get_subordinate_units(&self) -> Vec<&Unit> {
        self.subordinates.iter().map(|r| &r.unit).collect()
    }

    /// Get all superior units
    pub fn get_superior_units(&self) -> Vec<&Unit> {
        self.superiors.iter().map(|r| &r.unit).collect()
    }

    /// Get staff section by type
    pub fn get_staff_section(&self, section_type: StaffSectionType) -> Option<&StaffSection> {
        self.staff_sections.iter().find(|s| s.section_type == section_type)
    }

    /// Execute a decision cycle
    pub fn execute_decision_cycle(&mut self, situation: &Situation) -> C4ISRResult<Decision> {
        self.decision_cycle.execute(situation, &self.capabilities)
    }

    /// Update operational status
    pub fn update_status(&mut self, status: OperationalStatus) {
        self.status = status;
    }

    /// Check if system is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, OperationalStatus::Operational)
    }

    /// Get effectiveness rating for a specific capability
    pub fn get_capability_effectiveness(&self, capability: &CommandCapability) -> Option<EffectivenessRating> {
        match capability {
            CommandCapability::BattleManagement(bm) => Some(bm.effectiveness),
            CommandCapability::MissionPlanning(mp) => Some(mp.effectiveness),
            CommandCapability::ForceTracking(_) => Some(EffectivenessRating::default()),
            CommandCapability::DecisionSupport(_) => Some(EffectivenessRating::default()),
            CommandCapability::OrderDissemination(_) => Some(EffectivenessRating::default()),
        }
    }
}

impl CommandCapable for CommandSystem {
    fn command_capabilities(&self) -> &[CommandCapability] {
        &self.capabilities
    }

    fn echelon_level(&self) -> EchelonLevel {
        self.echelon
    }

    fn command_authority(&self) -> CommandAuthority {
        self.command_authority
    }
}

impl Validate for CommandSystem {
    fn validate(&self) -> C4ISRResult<()> {
        if self.name.is_empty() {
            return Err(validation_error("name", "Command system name cannot be empty"));
        }

        if self.capabilities.is_empty() {
            return Err(validation_error("capabilities", "Command system must have at least one capability"));
        }

        // Validate staff sections are appropriate for echelon
        let required_sections = self.echelon.required_staff_sections();
        for required in required_sections {
            if !self.staff_sections.iter().any(|s| s.section_type == required) {
                return Err(validation_error(
                    "staff_sections",
                    &format!("Missing required staff section: {:?}", required)
                ));
            }
        }

        Ok(())
    }
}

/// Builder for command systems
pub struct CommandSystemBuilder {
    name: String,
    capabilities: Vec<CommandCapability>,
    echelon: EchelonLevel,
    subordinates: Vec<CommandRelationship>,
    superiors: Vec<CommandRelationship>,
    staff_sections: Vec<StaffSection>,
    decision_cycle: Option<DecisionCycle>,
    command_authority: CommandAuthority,
    resource_requirements: ResourceRequirement,
}

impl CommandSystemBuilder {
    /// Create a new builder
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            capabilities: Vec::new(),
            echelon: EchelonLevel::Company,
            subordinates: Vec::new(),
            superiors: Vec::new(),
            staff_sections: Vec::new(),
            decision_cycle: None,
            command_authority: CommandAuthority::Command,
            resource_requirements: ResourceRequirement::default(),
        }
    }

    /// Set echelon level
    pub fn with_echelon(mut self, echelon: EchelonLevel) -> Self {
        self.echelon = echelon;
        self
    }

    /// Add a capability
    pub fn with_capability(mut self, capability: CommandCapability) -> Self {
        self.capabilities.push(capability);
        self
    }

    /// Add a subordinate relationship
    pub fn with_subordinate(mut self, relationship: CommandRelationship) -> Self {
        self.subordinates.push(relationship);
        self
    }

    /// Add a superior relationship
    pub fn with_superior(mut self, relationship: CommandRelationship) -> Self {
        self.superiors.push(relationship);
        self
    }

    /// Add a staff section
    pub fn with_staff_section(mut self, section: StaffSection) -> Self {
        self.staff_sections.push(section);
        self
    }

    /// Set decision cycle
    pub fn with_decision_cycle(mut self, cycle: DecisionCycle) -> Self {
        self.decision_cycle = Some(cycle);
        self
    }

    /// Set command authority
    pub fn with_command_authority(mut self, authority: CommandAuthority) -> Self {
        self.command_authority = authority;
        self
    }

    /// Set resource requirements
    pub fn with_resource_requirements(mut self, requirements: ResourceRequirement) -> Self {
        self.resource_requirements = requirements;
        self
    }

    /// Build the command system
    pub fn build(self) -> CommandSystem {
        let decision_cycle = self.decision_cycle.unwrap_or_else(|| {
            DecisionCycle::ooda_loop(crate::utils::time::TimeDuration::minutes(30))
        });

        let mut staff_sections = self.staff_sections;
        if staff_sections.is_empty() {
            staff_sections = self.echelon.default_staff_sections();
        }

        CommandSystem {
            id: new_entity_id(),
            name: self.name,
            capabilities: self.capabilities,
            echelon: self.echelon,
            subordinates: self.subordinates,
            superiors: self.superiors,
            staff_sections,
            decision_cycle,
            command_authority: self.command_authority,
            status: OperationalStatus::Operational,
            resource_requirements: self.resource_requirements,
        }
    }
}

impl Builder<CommandSystem> for CommandSystemBuilder {
    fn build(self) -> CommandSystem {
        self.build()
    }
}

/// Operational status of a command system
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum OperationalStatus {
    /// Fully operational
    Operational,
    /// Partially operational with degraded capabilities
    Degraded,
    /// Non-operational but repairable
    NonOperational,
    /// Destroyed and non-repairable
    Destroyed,
    /// Under maintenance
    Maintenance,
}

impl std::fmt::Display for OperationalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperationalStatus::Operational => write!(f, "Operational"),
            OperationalStatus::Degraded => write!(f, "Degraded"),
            OperationalStatus::NonOperational => write!(f, "Non-Operational"),
            OperationalStatus::Destroyed => write!(f, "Destroyed"),
            OperationalStatus::Maintenance => write!(f, "Maintenance"),
        }
    }
}

/// Staff section in a command system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StaffSection {
    /// Section type
    pub section_type: StaffSectionType,
    /// Section name
    pub name: String,
    /// Personnel assigned
    pub personnel: u32,
    /// Capabilities
    pub capabilities: Vec<String>,
    /// Current workload (0.0 to 1.0)
    pub workload: f64,
}

impl StaffSection {
    /// Create a new staff section
    pub fn new(section_type: StaffSectionType, name: String, personnel: u32) -> Self {
        Self {
            section_type,
            name,
            personnel,
            capabilities: section_type.default_capabilities(),
            workload: 0.5,
        }
    }

    /// Check if section is overloaded
    pub fn is_overloaded(&self) -> bool {
        self.workload > 0.8
    }

    /// Add workload
    pub fn add_workload(&mut self, additional: f64) {
        self.workload = (self.workload + additional).min(1.0);
    }

    /// Remove workload
    pub fn remove_workload(&mut self, reduction: f64) {
        self.workload = (self.workload - reduction).max(0.0);
    }
}

/// Types of staff sections
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StaffSectionType {
    /// Personnel (S1/G1)
    Personnel,
    /// Intelligence (S2/G2)
    Intelligence,
    /// Operations (S3/G3)
    Operations,
    /// Logistics (S4/G4)
    Logistics,
    /// Plans (S5/G5)
    Plans,
    /// Communications (S6/G6)
    Communications,
    /// Training (S7/G7)
    Training,
    /// Finance (S8/G8)
    Finance,
    /// Civil Affairs (S9/G9)
    CivilAffairs,
}

impl StaffSectionType {
    /// Get default capabilities for this staff section type
    pub fn default_capabilities(&self) -> Vec<String> {
        match self {
            StaffSectionType::Personnel => vec![
                "Personnel Management".to_string(),
                "Casualty Reporting".to_string(),
                "Morale Assessment".to_string(),
            ],
            StaffSectionType::Intelligence => vec![
                "Intelligence Collection".to_string(),
                "Threat Assessment".to_string(),
                "Intelligence Preparation".to_string(),
            ],
            StaffSectionType::Operations => vec![
                "Mission Planning".to_string(),
                "Battle Management".to_string(),
                "Coordination".to_string(),
            ],
            StaffSectionType::Logistics => vec![
                "Supply Management".to_string(),
                "Maintenance".to_string(),
                "Transportation".to_string(),
            ],
            StaffSectionType::Plans => vec![
                "Future Operations".to_string(),
                "Contingency Planning".to_string(),
                "Course of Action Development".to_string(),
            ],
            StaffSectionType::Communications => vec![
                "Communications Planning".to_string(),
                "Network Management".to_string(),
                "Information Systems".to_string(),
            ],
            StaffSectionType::Training => vec![
                "Training Planning".to_string(),
                "Readiness Assessment".to_string(),
                "Exercise Management".to_string(),
            ],
            StaffSectionType::Finance => vec![
                "Budget Management".to_string(),
                "Financial Planning".to_string(),
                "Resource Allocation".to_string(),
            ],
            StaffSectionType::CivilAffairs => vec![
                "Civil-Military Operations".to_string(),
                "Population Assessment".to_string(),
                "Infrastructure Analysis".to_string(),
            ],
        }
    }
}

impl std::fmt::Display for StaffSectionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StaffSectionType::Personnel => write!(f, "Personnel (S1/G1)"),
            StaffSectionType::Intelligence => write!(f, "Intelligence (S2/G2)"),
            StaffSectionType::Operations => write!(f, "Operations (S3/G3)"),
            StaffSectionType::Logistics => write!(f, "Logistics (S4/G4)"),
            StaffSectionType::Plans => write!(f, "Plans (S5/G5)"),
            StaffSectionType::Communications => write!(f, "Communications (S6/G6)"),
            StaffSectionType::Training => write!(f, "Training (S7/G7)"),
            StaffSectionType::Finance => write!(f, "Finance (S8/G8)"),
            StaffSectionType::CivilAffairs => write!(f, "Civil Affairs (S9/G9)"),
        }
    }
}

impl EchelonLevel {
    /// Get required staff sections for this echelon level
    pub fn required_staff_sections(&self) -> Vec<StaffSectionType> {
        match self {
            EchelonLevel::FireTeam | EchelonLevel::Squad => vec![],
            EchelonLevel::Platoon => vec![
                StaffSectionType::Operations,
            ],
            EchelonLevel::Company => vec![
                StaffSectionType::Operations,
                StaffSectionType::Logistics,
            ],
            EchelonLevel::Battalion => vec![
                StaffSectionType::Personnel,
                StaffSectionType::Intelligence,
                StaffSectionType::Operations,
                StaffSectionType::Logistics,
            ],
            EchelonLevel::Brigade | EchelonLevel::Division | EchelonLevel::Corps | 
            EchelonLevel::Army | EchelonLevel::ArmyGroup | EchelonLevel::Theater | 
            EchelonLevel::Strategic => vec![
                StaffSectionType::Personnel,
                StaffSectionType::Intelligence,
                StaffSectionType::Operations,
                StaffSectionType::Logistics,
                StaffSectionType::Plans,
                StaffSectionType::Communications,
            ],
        }
    }

    /// Get default staff sections for this echelon level
    pub fn default_staff_sections(&self) -> Vec<StaffSection> {
        self.required_staff_sections()
            .into_iter()
            .map(|section_type| {
                let personnel = match self {
                    EchelonLevel::Battalion => 5,
                    EchelonLevel::Brigade => 10,
                    EchelonLevel::Division => 20,
                    EchelonLevel::Corps => 30,
                    _ => 15,
                };
                StaffSection::new(section_type, format!("{}", section_type), personnel)
            })
            .collect()
    }
}
