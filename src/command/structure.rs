//! Command structures and hierarchies

use super::*;
use crate::error::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A complete command structure
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandStructure {
    /// Unique identifier
    pub id: EntityId,
    /// Structure name
    pub name: String,
    /// Headquarters unit
    pub headquarters: CommandSystem,
    /// Subordinate units and their relationships
    pub subordinate_units: Vec<CommandRelationship>,
    /// Command posts in the structure
    pub command_posts: Vec<CommandPost>,
    /// Succession plan
    pub succession_plan: SuccessionPlan,
    /// Span of control metrics
    pub span_of_control: SpanOfControl,
    /// Command philosophy
    pub command_philosophy: CommandPhilosophy,
}

impl CommandStructure {
    /// Create a new command structure
    pub fn new(name: &str, headquarters: CommandSystem) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            headquarters,
            subordinate_units: Vec::new(),
            command_posts: Vec::new(),
            succession_plan: SuccessionPlan::default(),
            span_of_control: SpanOfControl::default(),
            command_philosophy: CommandPhilosophy::default(),
        }
    }

    /// Add a subordinate unit
    pub fn add_subordinate(&mut self, relationship: CommandRelationship) -> C4ISRResult<()> {
        // Validate the relationship
        self.validate_relationship(&relationship)?;
        
        // Check span of control
        if self.subordinate_units.len() >= self.span_of_control.max_subordinates as usize {
            return Err(CommandError::InvalidStructure(
                "Exceeds maximum span of control".to_string()
            ).into());
        }

        self.subordinate_units.push(relationship);
        self.update_span_of_control();
        Ok(())
    }

    /// Remove a subordinate unit
    pub fn remove_subordinate(&mut self, unit_id: &EntityId) {
        self.subordinate_units.retain(|r| r.unit.id != *unit_id);
        self.update_span_of_control();
    }

    /// Add a command post
    pub fn add_command_post(&mut self, command_post: CommandPost) {
        self.command_posts.push(command_post);
    }

    /// Remove a command post
    pub fn remove_command_post(&mut self, post_id: &EntityId) {
        self.command_posts.retain(|cp| cp.id != *post_id);
    }

    /// Get command post by type
    pub fn get_command_post_by_type(&self, post_type: CommandPostType) -> Option<&CommandPost> {
        self.command_posts.iter().find(|cp| cp.post_type == post_type)
    }

    /// Get all operational command posts
    pub fn get_operational_command_posts(&self) -> Vec<&CommandPost> {
        self.command_posts.iter()
            .filter(|cp| cp.is_operational())
            .collect()
    }

    /// Validate a command relationship
    fn validate_relationship(&self, relationship: &CommandRelationship) -> C4ISRResult<()> {
        // Check if unit already exists in structure
        if self.subordinate_units.iter().any(|r| r.unit.id == relationship.unit.id) {
            return Err(CommandError::RelationshipConflict(
                "Unit already exists in command structure".to_string()
            ).into());
        }

        // Validate echelon hierarchy
        if relationship.unit.echelon >= self.headquarters.echelon {
            return Err(CommandError::InvalidEchelon(
                "Subordinate unit cannot be same or higher echelon than headquarters".to_string()
            ).into());
        }

        Ok(())
    }

    /// Update span of control metrics
    fn update_span_of_control(&mut self) {
        self.span_of_control.current_subordinates = self.subordinate_units.len() as u32;
        self.span_of_control.calculate_effectiveness();
    }

    /// Get all units in the structure
    pub fn get_all_units(&self) -> Vec<&Unit> {
        self.subordinate_units.iter().map(|r| &r.unit).collect()
    }

    /// Get units by echelon level
    pub fn get_units_by_echelon(&self, echelon: EchelonLevel) -> Vec<&Unit> {
        self.subordinate_units.iter()
            .filter(|r| r.unit.echelon == echelon)
            .map(|r| &r.unit)
            .collect()
    }

    /// Get units by relationship type
    pub fn get_units_by_relationship(&self, relationship_type: RelationshipType) -> Vec<&Unit> {
        self.subordinate_units.iter()
            .filter(|r| r.relationship_type == relationship_type)
            .map(|r| &r.unit)
            .collect()
    }

    /// Calculate command structure effectiveness
    pub fn calculate_effectiveness(&self) -> EffectivenessRating {
        let mut effectiveness = 1.0;

        // Factor in span of control
        effectiveness *= self.span_of_control.effectiveness.value();

        // Factor in command post availability
        let operational_posts = self.get_operational_command_posts().len() as f64;
        let total_posts = self.command_posts.len() as f64;
        if total_posts > 0.0 {
            effectiveness *= operational_posts / total_posts;
        }

        // Factor in headquarters effectiveness
        if !self.headquarters.is_operational() {
            effectiveness *= 0.5;
        }

        EffectivenessRating::new(effectiveness)
    }

    /// Execute succession plan
    pub fn execute_succession(&mut self) -> C4ISRResult<()> {
        if let Some(successor_id) = self.succession_plan.get_next_successor() {
            // In a real implementation, this would transfer command authority
            log::info!("Executing succession plan: transferring command to {}", successor_id);
            self.succession_plan.activate_successor(successor_id)?;
        } else {
            return Err(CommandError::InvalidStructure(
                "No successor available in succession plan".to_string()
            ).into());
        }
        Ok(())
    }

    /// Get command chain from headquarters to a specific unit
    pub fn get_command_chain(&self, target_unit_id: &EntityId) -> Option<Vec<EntityId>> {
        // Simplified implementation - in reality this would traverse the full hierarchy
        if self.subordinate_units.iter().any(|r| r.unit.id == *target_unit_id) {
            Some(vec![self.headquarters.id, *target_unit_id])
        } else {
            None
        }
    }

    /// Check if structure is valid
    pub fn is_valid(&self) -> bool {
        // Check basic structure requirements
        if self.subordinate_units.is_empty() {
            return false;
        }

        // Check that all relationships are valid
        for relationship in &self.subordinate_units {
            if relationship.unit.echelon >= self.headquarters.echelon {
                return false;
            }
        }

        // Check span of control
        if self.span_of_control.current_subordinates > self.span_of_control.max_subordinates {
            return false;
        }

        true
    }
}

impl Validate for CommandStructure {
    fn validate(&self) -> C4ISRResult<()> {
        if self.name.is_empty() {
            return Err(validation_error("name", "Command structure name cannot be empty"));
        }

        if !self.is_valid() {
            return Err(validation_error("structure", "Command structure is invalid"));
        }

        // Validate headquarters
        self.headquarters.validate()?;

        // Validate all command posts
        for post in &self.command_posts {
            if post.name.is_empty() {
                return Err(validation_error("command_post", "Command post name cannot be empty"));
            }
        }

        Ok(())
    }
}

/// Succession plan for command continuity
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuccessionPlan {
    /// Primary successor
    pub primary_successor: Option<EntityId>,
    /// Alternate successors in order of precedence
    pub alternate_successors: Vec<EntityId>,
    /// Current active commander
    pub current_commander: Option<EntityId>,
    /// Succession criteria
    pub succession_criteria: Vec<SuccessionCriterion>,
    /// Automatic succession enabled
    pub automatic_succession: bool,
}

impl SuccessionPlan {
    /// Create a new succession plan
    pub fn new() -> Self {
        Self {
            primary_successor: None,
            alternate_successors: Vec::new(),
            current_commander: None,
            succession_criteria: Vec::new(),
            automatic_succession: true,
        }
    }

    /// Set primary successor
    pub fn set_primary_successor(&mut self, successor_id: EntityId) {
        self.primary_successor = Some(successor_id);
    }

    /// Add alternate successor
    pub fn add_alternate_successor(&mut self, successor_id: EntityId) {
        if !self.alternate_successors.contains(&successor_id) {
            self.alternate_successors.push(successor_id);
        }
    }

    /// Get next available successor
    pub fn get_next_successor(&self) -> Option<EntityId> {
        if let Some(primary) = self.primary_successor {
            Some(primary)
        } else if !self.alternate_successors.is_empty() {
            Some(self.alternate_successors[0])
        } else {
            None
        }
    }

    /// Activate a successor
    pub fn activate_successor(&mut self, successor_id: EntityId) -> C4ISRResult<()> {
        if Some(successor_id) == self.primary_successor {
            self.current_commander = Some(successor_id);
            self.primary_successor = None;
        } else if let Some(pos) = self.alternate_successors.iter().position(|&id| id == successor_id) {
            self.current_commander = Some(successor_id);
            self.alternate_successors.remove(pos);
        } else {
            return Err(CommandError::InvalidStructure(
                "Successor not found in succession plan".to_string()
            ).into());
        }
        Ok(())
    }

    /// Check if succession should be triggered
    pub fn should_trigger_succession(&self, _current_situation: &Situation) -> bool {
        // Simplified logic - in reality this would check various criteria
        self.automatic_succession && self.current_commander.is_none()
    }
}

impl Default for SuccessionPlan {
    fn default() -> Self {
        Self::new()
    }
}

/// Criteria for succession
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuccessionCriterion {
    /// Criterion name
    pub name: String,
    /// Criterion description
    pub description: String,
    /// Trigger condition
    pub trigger_condition: String,
    /// Priority level
    pub priority: u32,
}

/// Span of control metrics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpanOfControl {
    /// Current number of subordinates
    pub current_subordinates: u32,
    /// Maximum recommended subordinates
    pub max_subordinates: u32,
    /// Optimal number of subordinates
    pub optimal_subordinates: u32,
    /// Current effectiveness
    pub effectiveness: EffectivenessRating,
}

impl SpanOfControl {
    /// Create a new span of control
    pub fn new(max_subordinates: u32, optimal_subordinates: u32) -> Self {
        Self {
            current_subordinates: 0,
            max_subordinates,
            optimal_subordinates,
            effectiveness: EffectivenessRating::default(),
        }
    }

    /// Calculate effectiveness based on current span
    pub fn calculate_effectiveness(&mut self) {
        let effectiveness = if self.current_subordinates <= self.optimal_subordinates {
            1.0
        } else if self.current_subordinates <= self.max_subordinates {
            // Linear decrease from optimal to max
            let excess = self.current_subordinates - self.optimal_subordinates;
            let max_excess = self.max_subordinates - self.optimal_subordinates;
            1.0 - (excess as f64 / max_excess as f64) * 0.3
        } else {
            // Severe penalty for exceeding max
            0.5
        };

        self.effectiveness = EffectivenessRating::new(effectiveness);
    }

    /// Check if span is optimal
    pub fn is_optimal(&self) -> bool {
        self.current_subordinates <= self.optimal_subordinates
    }

    /// Check if span is manageable
    pub fn is_manageable(&self) -> bool {
        self.current_subordinates <= self.max_subordinates
    }
}

impl Default for SpanOfControl {
    fn default() -> Self {
        Self::new(7, 5) // Standard military span of control
    }
}

/// Command philosophy and doctrine
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommandPhilosophy {
    /// Command style
    pub command_style: CommandStyle,
    /// Decision making approach
    pub decision_making: DecisionMakingApproach,
    /// Risk tolerance
    pub risk_tolerance: RiskTolerance,
    /// Communication preferences
    pub communication_preferences: CommunicationPreferences,
    /// Delegation level
    pub delegation_level: DelegationLevel,
}

impl Default for CommandPhilosophy {
    fn default() -> Self {
        Self {
            command_style: CommandStyle::MissionCommand,
            decision_making: DecisionMakingApproach::Collaborative,
            risk_tolerance: RiskTolerance::Moderate,
            communication_preferences: CommunicationPreferences::Formal,
            delegation_level: DelegationLevel::Moderate,
        }
    }
}

/// Command styles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandStyle {
    /// Mission command - decentralized execution
    MissionCommand,
    /// Detailed command - centralized control
    DetailedCommand,
    /// Directive command - general guidance
    DirectiveCommand,
    /// Collaborative command - team-based
    CollaborativeCommand,
}

impl std::fmt::Display for CommandStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandStyle::MissionCommand => write!(f, "Mission Command"),
            CommandStyle::DetailedCommand => write!(f, "Detailed Command"),
            CommandStyle::DirectiveCommand => write!(f, "Directive Command"),
            CommandStyle::CollaborativeCommand => write!(f, "Collaborative Command"),
        }
    }
}

/// Decision making approaches
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionMakingApproach {
    Autocratic,
    Consultative,
    Collaborative,
    Delegative,
}

impl std::fmt::Display for DecisionMakingApproach {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DecisionMakingApproach::Autocratic => write!(f, "Autocratic"),
            DecisionMakingApproach::Consultative => write!(f, "Consultative"),
            DecisionMakingApproach::Collaborative => write!(f, "Collaborative"),
            DecisionMakingApproach::Delegative => write!(f, "Delegative"),
        }
    }
}

/// Risk tolerance levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskTolerance {
    Conservative,
    Moderate,
    Aggressive,
    HighRisk,
}

impl std::fmt::Display for RiskTolerance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RiskTolerance::Conservative => write!(f, "Conservative"),
            RiskTolerance::Moderate => write!(f, "Moderate"),
            RiskTolerance::Aggressive => write!(f, "Aggressive"),
            RiskTolerance::HighRisk => write!(f, "High Risk"),
        }
    }
}

/// Communication preferences
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommunicationPreferences {
    Formal,
    Informal,
    Mixed,
    Minimal,
}

impl std::fmt::Display for CommunicationPreferences {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommunicationPreferences::Formal => write!(f, "Formal"),
            CommunicationPreferences::Informal => write!(f, "Informal"),
            CommunicationPreferences::Mixed => write!(f, "Mixed"),
            CommunicationPreferences::Minimal => write!(f, "Minimal"),
        }
    }
}

/// Delegation levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DelegationLevel {
    Minimal,
    Limited,
    Moderate,
    Extensive,
    Full,
}

impl std::fmt::Display for DelegationLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DelegationLevel::Minimal => write!(f, "Minimal"),
            DelegationLevel::Limited => write!(f, "Limited"),
            DelegationLevel::Moderate => write!(f, "Moderate"),
            DelegationLevel::Extensive => write!(f, "Extensive"),
            DelegationLevel::Full => write!(f, "Full"),
        }
    }
}
