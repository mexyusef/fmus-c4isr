//! Mission Planning and Execution
//!
//! This module provides modeling of military mission planning and execution capabilities.

use crate::utils::*;
use crate::command::{Unit, CommandStructure};
use serde::{Deserialize, Serialize};

/// Mission placeholder
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mission {
    pub id: EntityId,
    pub name: String,
    pub mission_type: MissionType,
    pub objectives: Vec<Objective>,
    pub forces: Vec<Force>,
    pub c4isr_plan: C4ISRPlan,
    pub timeline: Timeline,
}

impl Mission {
    pub fn new(mission_type: MissionType) -> Self {
        Self {
            id: new_entity_id(),
            name: "Unnamed Mission".to_string(),
            mission_type,
            objectives: Vec::new(),
            forces: Vec::new(),
            c4isr_plan: C4ISRPlan::default(),
            timeline: Timeline::default(),
        }
    }

    pub fn with_objective(mut self, objective: Objective) -> Self {
        self.objectives.push(objective);
        self
    }

    pub fn with_force(mut self, force: Force) -> Self {
        self.forces.push(force);
        self
    }

    pub fn with_c4isr_plan(mut self, plan: C4ISRPlan) -> Self {
        self.c4isr_plan = plan;
        self
    }

    pub fn build(self) -> Self {
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MissionType {
    Offensive,
    Defensive,
    Stability,
    Support,
    SpecialOperations,
    JointOperations,
    CoalitionOperations,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub name: String,
    pub objective_type: ObjectiveType,
    pub priority: u32,
    pub success_criteria: Vec<String>,
    pub location: Option<crate::utils::geography::Coordinate>,
}

impl Objective {
    pub fn seize_terrain(name: &str) -> Self {
        Self {
            name: name.to_string(),
            objective_type: ObjectiveType::SeizeTerrain,
            priority: 1,
            success_criteria: vec!["Terrain secured".to_string()],
            location: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveType {
    SeizeTerrain,
    DefendPosition,
    DestroyTarget,
    ProtectForces,
    GatherIntelligence,
    EstablishControl,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Force {
    pub name: String,
    pub force_type: ForceType,
    pub units: Vec<Unit>,
    pub strength: u32,
    pub readiness: f64,
}

impl Force {
    pub fn friendly() -> Self {
        Self {
            name: "Friendly Forces".to_string(),
            force_type: ForceType::Friendly,
            units: Vec::new(),
            strength: 0,
            readiness: 0.8,
        }
    }

    pub fn with_unit(mut self, unit: Unit) -> Self {
        self.strength += unit.estimated_size();
        self.units.push(unit);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ForceType {
    Friendly,
    Enemy,
    Neutral,
    Civilian,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct C4ISRPlan {
    pub command_structure: Option<CommandStructure>,
    pub communication_plan: Option<CommunicationPlan>,
    pub intelligence_requirements: Vec<IntelligenceRequirement>,
    pub surveillance_plan: Option<SurveillancePlan>,
    pub reconnaissance_plan: Option<ReconnaissancePlan>,
}

impl C4ISRPlan {
    pub fn new() -> Self {
        Self {
            command_structure: None,
            communication_plan: None,
            intelligence_requirements: Vec::new(),
            surveillance_plan: None,
            reconnaissance_plan: None,
        }
    }

    pub fn with_command_structure(mut self, structure: CommandStructure) -> Self {
        self.command_structure = Some(structure);
        self
    }

    pub fn with_communication_plan(mut self, plan: CommunicationPlan) -> Self {
        self.communication_plan = Some(plan);
        self
    }
}

impl Default for C4ISRPlan {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationPlan {
    pub primary_networks: Vec<EntityId>,
    pub alternate_networks: Vec<EntityId>,
    pub contingency_networks: Vec<EntityId>,
    pub emergency_networks: Vec<EntityId>,
    pub frequency_plan: FrequencyPlan,
    pub call_signs: std::collections::HashMap<EntityId, String>,
}

impl CommunicationPlan {
    pub fn new() -> Self {
        Self {
            primary_networks: Vec::new(),
            alternate_networks: Vec::new(),
            contingency_networks: Vec::new(),
            emergency_networks: Vec::new(),
            frequency_plan: FrequencyPlan::default(),
            call_signs: std::collections::HashMap::new(),
        }
    }

    pub fn with_primary_network(mut self, network_id: EntityId) -> Self {
        self.primary_networks.push(network_id);
        self
    }

    pub fn with_alternate_network(mut self, network_id: EntityId) -> Self {
        self.alternate_networks.push(network_id);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyPlan {
    pub assignments: std::collections::HashMap<String, crate::utils::units::Frequency>,
    pub backup_frequencies: Vec<crate::utils::units::Frequency>,
    pub coordination_required: bool,
}

impl Default for FrequencyPlan {
    fn default() -> Self {
        Self {
            assignments: std::collections::HashMap::new(),
            backup_frequencies: Vec::new(),
            coordination_required: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntelligenceRequirement {
    pub name: String,
    pub priority: u32,
    pub collection_methods: Vec<String>,
    pub deadline: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurveillancePlan {
    pub coverage_areas: Vec<crate::utils::geography::Area>,
    pub sensors_assigned: Vec<EntityId>,
    pub update_frequency: crate::utils::time::TimeDuration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconnaissancePlan {
    pub targets: Vec<ReconnaissanceTarget>,
    pub platforms_assigned: Vec<EntityId>,
    pub mission_timeline: crate::utils::time::TimeDuration,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReconnaissanceTarget {
    pub name: String,
    pub location: crate::utils::geography::Coordinate,
    pub priority: u32,
    pub information_requirements: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub start_time: chrono::DateTime<chrono::Utc>,
    pub events: Vec<Event>,
    pub current_time: chrono::DateTime<chrono::Utc>,
}

impl Default for Timeline {
    fn default() -> Self {
        let now = chrono::Utc::now();
        Self {
            start_time: now,
            events: Vec::new(),
            current_time: now,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub time: chrono::DateTime<chrono::Utc>,
    pub description: String,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub description: String,
    pub impact: f64,
    pub duration: Option<crate::utils::time::TimeDuration>,
}
