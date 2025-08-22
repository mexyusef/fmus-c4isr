//! Decision cycles and processes

use super::*;
use crate::error::*;
use crate::utils::time::*;
use crate::utils::*;
use crate::utils::probability::ConfidenceLevel;
use serde::{Deserialize, Serialize};

/// A decision cycle for command systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionCycle {
    /// Cycle type
    pub cycle_type: DecisionCycleType,
    /// Cycle duration
    pub duration: TimeDuration,
    /// Phases in the cycle
    pub phases: Vec<DecisionPhase>,
    /// Current phase index
    pub current_phase: usize,
    /// Cycle start time
    pub start_time: Option<chrono::DateTime<chrono::Utc>>,
    /// Decision criteria
    pub decision_criteria: Vec<DecisionCriterion>,
}

impl DecisionCycle {
    /// Create a new decision cycle
    pub fn new(cycle_type: DecisionCycleType, duration: TimeDuration) -> Self {
        let phases = cycle_type.default_phases();
        Self {
            cycle_type,
            duration,
            phases,
            current_phase: 0,
            start_time: None,
            decision_criteria: Vec::new(),
        }
    }

    /// Create an OODA loop decision cycle
    pub fn ooda_loop(duration: TimeDuration) -> Self {
        Self::new(DecisionCycleType::OODALoop, duration)
    }

    /// Create an MDMP decision cycle
    pub fn mdmp(duration: TimeDuration) -> Self {
        Self::new(DecisionCycleType::MDMP, duration)
    }

    /// Start the decision cycle
    pub fn start(&mut self) {
        self.start_time = Some(chrono::Utc::now());
        self.current_phase = 0;
    }

    /// Execute the decision cycle with a given situation
    pub fn execute(&mut self, situation: &Situation, capabilities: &[CommandCapability]) -> C4ISRResult<Decision> {
        if self.start_time.is_none() {
            self.start();
        }

        let mut decision_context = DecisionContext::new(situation.clone(), capabilities.to_vec());

        // Execute each phase
        for (index, phase) in self.phases.iter().enumerate() {
            self.current_phase = index;
            decision_context = self.execute_phase(phase, decision_context)?;
        }

        // Generate final decision
        let decision = self.generate_decision(decision_context)?;
        
        // Reset for next cycle
        self.current_phase = 0;
        self.start_time = None;

        Ok(decision)
    }

    /// Execute a single phase of the decision cycle
    fn execute_phase(&self, phase: &DecisionPhase, mut context: DecisionContext) -> C4ISRResult<DecisionContext> {
        match phase.phase_type {
            DecisionPhaseType::Observe => {
                context.observations = self.observe(&context.situation)?;
            },
            DecisionPhaseType::Orient => {
                context.orientation = self.orient(&context.observations, &context.situation)?;
            },
            DecisionPhaseType::Decide => {
                context.decision_options = self.decide(&context.orientation, &context.capabilities)?;
            },
            DecisionPhaseType::Act => {
                context.selected_action = self.act(&context.decision_options)?;
            },
            DecisionPhaseType::Analyze => {
                context.analysis = self.analyze(&context.situation, &context.capabilities)?;
            },
            DecisionPhaseType::Plan => {
                context.plans = self.plan(&context.analysis, &context.capabilities)?;
            },
            DecisionPhaseType::Execute => {
                context.execution_status = self.execute_plan(&context.plans)?;
            },
            DecisionPhaseType::Assess => {
                context.assessment = self.assess(&context.execution_status, &context.situation)?;
            },
        }

        Ok(context)
    }

    /// Observe phase - gather information about the situation
    fn observe(&self, situation: &Situation) -> C4ISRResult<Vec<Observation>> {
        let mut observations = Vec::new();
        
        // Observe enemy forces
        if let Some(enemy_forces) = &situation.enemy_forces {
            observations.push(Observation {
                observation_type: ObservationType::EnemyForces,
                description: format!("Enemy forces detected: {} units", enemy_forces.len()),
                confidence: ConfidenceLevel::Medium,
                timestamp: chrono::Utc::now(),
                source: "Intelligence".to_string(),
            });
        }

        // Observe friendly forces
        observations.push(Observation {
            observation_type: ObservationType::FriendlyForces,
            description: format!("Friendly forces: {} units", situation.friendly_forces.len()),
            confidence: ConfidenceLevel::High,
            timestamp: chrono::Utc::now(),
            source: "Force Tracking".to_string(),
        });

        // Observe terrain and weather
        if let Some(terrain) = &situation.terrain {
            observations.push(Observation {
                observation_type: ObservationType::Terrain,
                description: format!("Terrain: {:?}", terrain),
                confidence: ConfidenceLevel::High,
                timestamp: chrono::Utc::now(),
                source: "Maps".to_string(),
            });
        }

        Ok(observations)
    }

    /// Orient phase - understand the meaning of observations
    fn orient(&self, observations: &[Observation], _situation: &Situation) -> C4ISRResult<Orientation> {
        let threat_level = if observations.iter().any(|o| o.observation_type == ObservationType::EnemyForces) {
            ThreatLevel::Moderate
        } else {
            ThreatLevel::Low
        };

        Ok(Orientation {
            threat_assessment: threat_level,
            situation_understanding: "Developing situation requires continued monitoring".to_string(),
            key_factors: observations.iter().map(|o| o.description.clone()).collect(),
            recommended_posture: if threat_level == ThreatLevel::Low {
                "Defensive".to_string()
            } else {
                "Aggressive".to_string()
            },
        })
    }

    /// Decide phase - determine possible courses of action
    fn decide(&self, orientation: &Orientation, _capabilities: &[CommandCapability]) -> C4ISRResult<Vec<DecisionOption>> {
        let mut options = Vec::new();

        // Generate options based on threat level
        match orientation.threat_assessment {
            ThreatLevel::Low => {
                options.push(DecisionOption {
                    name: "Continue Current Operations".to_string(),
                    description: "Maintain current posture and activities".to_string(),
                    risk_level: RiskLevel::Low,
                    resource_requirements: ResourceRequirement::default(),
                    expected_outcome: "Stable situation".to_string(),
                    probability_of_success: crate::utils::probability::Probability::new(0.8),
                });
            },
            ThreatLevel::Moderate => {
                options.push(DecisionOption {
                    name: "Increase Readiness".to_string(),
                    description: "Elevate force protection and readiness levels".to_string(),
                    risk_level: RiskLevel::Medium,
                    resource_requirements: ResourceRequirement::default(),
                    expected_outcome: "Enhanced defensive posture".to_string(),
                    probability_of_success: crate::utils::probability::Probability::new(0.7),
                });
            },
            ThreatLevel::High | ThreatLevel::Critical => {
                options.push(DecisionOption {
                    name: "Immediate Response".to_string(),
                    description: "Deploy forces to counter immediate threat".to_string(),
                    risk_level: RiskLevel::High,
                    resource_requirements: ResourceRequirement::default(),
                    expected_outcome: "Threat neutralized".to_string(),
                    probability_of_success: crate::utils::probability::Probability::new(0.6),
                });
            },
        }

        Ok(options)
    }

    /// Act phase - select and implement a course of action
    fn act(&self, options: &[DecisionOption]) -> C4ISRResult<Option<String>> {
        if options.is_empty() {
            return Ok(None);
        }

        // Select the option with highest probability of success
        let best_option = options.iter()
            .max_by(|a, b| a.probability_of_success.value().partial_cmp(&b.probability_of_success.value()).unwrap())
            .unwrap();

        Ok(Some(best_option.name.clone()))
    }

    /// Analyze phase - detailed analysis of the situation
    fn analyze(&self, _situation: &Situation, _capabilities: &[CommandCapability]) -> C4ISRResult<Analysis> {
        Ok(Analysis {
            strengths: vec!["Good communication".to_string(), "Adequate resources".to_string()],
            weaknesses: vec!["Limited intelligence".to_string()],
            opportunities: vec!["Favorable terrain".to_string()],
            threats: vec!["Unknown enemy capabilities".to_string()],
            recommendations: vec!["Improve intelligence collection".to_string()],
        })
    }

    /// Plan phase - develop detailed plans
    fn plan(&self, _analysis: &Analysis, _capabilities: &[CommandCapability]) -> C4ISRResult<Vec<Plan>> {
        Ok(vec![Plan {
            name: "Standard Response Plan".to_string(),
            description: "Execute standard operating procedures".to_string(),
            phases: vec!["Preparation".to_string(), "Execution".to_string(), "Assessment".to_string()],
            timeline: TimeDuration::hours(2),
            resources_required: ResourceRequirement::default(),
        }])
    }

    /// Execute phase - implement the selected plan
    fn execute_plan(&self, _plans: &[Plan]) -> C4ISRResult<ExecutionStatus> {
        Ok(ExecutionStatus {
            status: "In Progress".to_string(),
            completion_percentage: 50.0,
            issues: vec!["Minor communication delays".to_string()],
            next_steps: vec!["Continue monitoring".to_string()],
        })
    }

    /// Assess phase - evaluate the results
    fn assess(&self, _execution_status: &ExecutionStatus, _situation: &Situation) -> C4ISRResult<Assessment> {
        Ok(Assessment {
            effectiveness: EffectivenessRating::new(0.7),
            lessons_learned: vec!["Communication protocols need improvement".to_string()],
            recommendations: vec!["Update SOPs".to_string()],
            next_cycle_inputs: vec!["Monitor enemy response".to_string()],
        })
    }

    /// Generate the final decision
    fn generate_decision(&self, context: DecisionContext) -> C4ISRResult<Decision> {
        Ok(Decision {
            decision_id: new_entity_id(),
            decision_type: DecisionType::Operational,
            description: context.selected_action.unwrap_or_else(|| "No action selected".to_string()),
            rationale: "Based on current situation assessment".to_string(),
            decision_maker: "Command System".to_string(),
            timestamp: chrono::Utc::now(),
            confidence_level: ConfidenceLevel::Medium,
            implementation_timeline: self.duration,
            resource_impact: ResourceRequirement::default(),
            risk_assessment: RiskAssessment {
                overall_risk: RiskLevel::Medium,
                risk_factors: vec!["Uncertain enemy intentions".to_string()],
                mitigation_measures: vec!["Maintain surveillance".to_string()],
            },
        })
    }

    /// Get current phase
    pub fn get_current_phase(&self) -> Option<&DecisionPhase> {
        self.phases.get(self.current_phase)
    }

    /// Check if cycle is complete
    pub fn is_complete(&self) -> bool {
        self.current_phase >= self.phases.len()
    }

    /// Get progress percentage
    pub fn progress_percentage(&self) -> f64 {
        if self.phases.is_empty() {
            100.0
        } else {
            (self.current_phase as f64 / self.phases.len() as f64) * 100.0
        }
    }
}

/// Types of decision cycles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionCycleType {
    /// Observe, Orient, Decide, Act
    OODALoop,
    /// Military Decision Making Process
    MDMP,
    /// Rapid Decision Synchronization Process
    RDSP,
    /// Crisis Action Planning
    CAP,
    /// Custom decision cycle
    Custom,
}

impl DecisionCycleType {
    /// Get default phases for this cycle type
    pub fn default_phases(&self) -> Vec<DecisionPhase> {
        match self {
            DecisionCycleType::OODALoop => vec![
                DecisionPhase::new(DecisionPhaseType::Observe, TimeDuration::minutes(5)),
                DecisionPhase::new(DecisionPhaseType::Orient, TimeDuration::minutes(10)),
                DecisionPhase::new(DecisionPhaseType::Decide, TimeDuration::minutes(10)),
                DecisionPhase::new(DecisionPhaseType::Act, TimeDuration::minutes(5)),
            ],
            DecisionCycleType::MDMP => vec![
                DecisionPhase::new(DecisionPhaseType::Analyze, TimeDuration::hours(2)),
                DecisionPhase::new(DecisionPhaseType::Plan, TimeDuration::hours(4)),
                DecisionPhase::new(DecisionPhaseType::Decide, TimeDuration::hours(1)),
                DecisionPhase::new(DecisionPhaseType::Execute, TimeDuration::hours(1)),
                DecisionPhase::new(DecisionPhaseType::Assess, TimeDuration::minutes(30)),
            ],
            DecisionCycleType::RDSP => vec![
                DecisionPhase::new(DecisionPhaseType::Analyze, TimeDuration::minutes(30)),
                DecisionPhase::new(DecisionPhaseType::Decide, TimeDuration::minutes(15)),
                DecisionPhase::new(DecisionPhaseType::Act, TimeDuration::minutes(15)),
            ],
            DecisionCycleType::CAP => vec![
                DecisionPhase::new(DecisionPhaseType::Analyze, TimeDuration::hours(1)),
                DecisionPhase::new(DecisionPhaseType::Plan, TimeDuration::hours(2)),
                DecisionPhase::new(DecisionPhaseType::Execute, TimeDuration::minutes(30)),
            ],
            DecisionCycleType::Custom => Vec::new(),
        }
    }
}

/// A phase in a decision cycle
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionPhase {
    /// Phase type
    pub phase_type: DecisionPhaseType,
    /// Duration of this phase
    pub duration: TimeDuration,
    /// Phase description
    pub description: String,
    /// Required inputs
    pub required_inputs: Vec<String>,
    /// Expected outputs
    pub expected_outputs: Vec<String>,
}

impl DecisionPhase {
    /// Create a new decision phase
    pub fn new(phase_type: DecisionPhaseType, duration: TimeDuration) -> Self {
        Self {
            phase_type,
            duration,
            description: format!("{:?} phase", phase_type),
            required_inputs: phase_type.default_inputs(),
            expected_outputs: phase_type.default_outputs(),
        }
    }
}

/// Types of decision phases
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DecisionPhaseType {
    Observe,
    Orient,
    Decide,
    Act,
    Analyze,
    Plan,
    Execute,
    Assess,
}

impl DecisionPhaseType {
    /// Get default inputs for this phase type
    pub fn default_inputs(&self) -> Vec<String> {
        match self {
            DecisionPhaseType::Observe => vec!["Sensor data".to_string(), "Intelligence reports".to_string()],
            DecisionPhaseType::Orient => vec!["Observations".to_string(), "Previous knowledge".to_string()],
            DecisionPhaseType::Decide => vec!["Situation understanding".to_string(), "Available options".to_string()],
            DecisionPhaseType::Act => vec!["Selected decision".to_string(), "Available resources".to_string()],
            DecisionPhaseType::Analyze => vec!["Mission".to_string(), "Enemy".to_string(), "Terrain".to_string()],
            DecisionPhaseType::Plan => vec!["Analysis results".to_string(), "Commander's intent".to_string()],
            DecisionPhaseType::Execute => vec!["Approved plan".to_string(), "Resources".to_string()],
            DecisionPhaseType::Assess => vec!["Execution results".to_string(), "Feedback".to_string()],
        }
    }

    /// Get default outputs for this phase type
    pub fn default_outputs(&self) -> Vec<String> {
        match self {
            DecisionPhaseType::Observe => vec!["Observations".to_string(), "Situation picture".to_string()],
            DecisionPhaseType::Orient => vec!["Situation understanding".to_string(), "Threat assessment".to_string()],
            DecisionPhaseType::Decide => vec!["Decision".to_string(), "Course of action".to_string()],
            DecisionPhaseType::Act => vec!["Orders".to_string(), "Actions".to_string()],
            DecisionPhaseType::Analyze => vec!["Situation analysis".to_string(), "Problem statement".to_string()],
            DecisionPhaseType::Plan => vec!["Course of action".to_string(), "Plans".to_string()],
            DecisionPhaseType::Execute => vec!["Results".to_string(), "Status updates".to_string()],
            DecisionPhaseType::Assess => vec!["Assessment".to_string(), "Lessons learned".to_string()],
        }
    }
}

// Supporting data structures for decision making

/// Context for decision making
#[derive(Debug, Clone)]
struct DecisionContext {
    situation: Situation,
    capabilities: Vec<CommandCapability>,
    observations: Vec<Observation>,
    orientation: Orientation,
    decision_options: Vec<DecisionOption>,
    selected_action: Option<String>,
    analysis: Analysis,
    plans: Vec<Plan>,
    execution_status: ExecutionStatus,
    assessment: Assessment,
}

impl DecisionContext {
    fn new(situation: Situation, capabilities: Vec<CommandCapability>) -> Self {
        Self {
            situation,
            capabilities,
            observations: Vec::new(),
            orientation: Orientation::default(),
            decision_options: Vec::new(),
            selected_action: None,
            analysis: Analysis::default(),
            plans: Vec::new(),
            execution_status: ExecutionStatus::default(),
            assessment: Assessment::default(),
        }
    }
}

/// Current situation for decision making
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Situation {
    /// Friendly forces
    pub friendly_forces: Vec<Unit>,
    /// Enemy forces (if known)
    pub enemy_forces: Option<Vec<Unit>>,
    /// Terrain information
    pub terrain: Option<TerrainType>,
    /// Weather conditions
    pub weather: Option<WeatherCondition>,
    /// Mission context
    pub mission: Option<String>,
    /// Time constraints
    pub time_constraints: Option<TimeDuration>,
}

impl Default for Situation {
    fn default() -> Self {
        Self {
            friendly_forces: Vec::new(),
            enemy_forces: None,
            terrain: None,
            weather: None,
            mission: None,
            time_constraints: None,
        }
    }
}

/// An observation made during the observe phase
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    pub observation_type: ObservationType,
    pub description: String,
    pub confidence: ConfidenceLevel,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub source: String,
}

/// Types of observations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObservationType {
    EnemyForces,
    FriendlyForces,
    Terrain,
    Weather,
    Communications,
    Logistics,
    Other(String),
}

/// Orientation understanding
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Orientation {
    pub threat_assessment: ThreatLevel,
    pub situation_understanding: String,
    pub key_factors: Vec<String>,
    pub recommended_posture: String,
}

impl Default for Orientation {
    fn default() -> Self {
        Self {
            threat_assessment: ThreatLevel::Low,
            situation_understanding: "Situation developing".to_string(),
            key_factors: Vec::new(),
            recommended_posture: "Defensive".to_string(),
        }
    }
}

/// A decision option
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionOption {
    pub name: String,
    pub description: String,
    pub risk_level: RiskLevel,
    pub resource_requirements: ResourceRequirement,
    pub expected_outcome: String,
    pub probability_of_success: crate::utils::probability::Probability,
}

/// Risk levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

/// Analysis results
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Analysis {
    pub strengths: Vec<String>,
    pub weaknesses: Vec<String>,
    pub opportunities: Vec<String>,
    pub threats: Vec<String>,
    pub recommendations: Vec<String>,
}

impl Default for Analysis {
    fn default() -> Self {
        Self {
            strengths: Vec::new(),
            weaknesses: Vec::new(),
            opportunities: Vec::new(),
            threats: Vec::new(),
            recommendations: Vec::new(),
        }
    }
}

/// A plan
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    pub description: String,
    pub phases: Vec<String>,
    pub timeline: TimeDuration,
    pub resources_required: ResourceRequirement,
}

/// Execution status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExecutionStatus {
    pub status: String,
    pub completion_percentage: f64,
    pub issues: Vec<String>,
    pub next_steps: Vec<String>,
}

impl Default for ExecutionStatus {
    fn default() -> Self {
        Self {
            status: "Not Started".to_string(),
            completion_percentage: 0.0,
            issues: Vec::new(),
            next_steps: Vec::new(),
        }
    }
}

/// Assessment results
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assessment {
    pub effectiveness: EffectivenessRating,
    pub lessons_learned: Vec<String>,
    pub recommendations: Vec<String>,
    pub next_cycle_inputs: Vec<String>,
}

impl Default for Assessment {
    fn default() -> Self {
        Self {
            effectiveness: EffectivenessRating::default(),
            lessons_learned: Vec::new(),
            recommendations: Vec::new(),
            next_cycle_inputs: Vec::new(),
        }
    }
}

/// A decision made by the system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    pub decision_id: EntityId,
    pub decision_type: DecisionType,
    pub description: String,
    pub rationale: String,
    pub decision_maker: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub confidence_level: ConfidenceLevel,
    pub implementation_timeline: TimeDuration,
    pub resource_impact: ResourceRequirement,
    pub risk_assessment: RiskAssessment,
}

/// Types of decisions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DecisionType {
    Strategic,
    Operational,
    Tactical,
    Administrative,
    Logistical,
}

/// Risk assessment for a decision
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RiskAssessment {
    pub overall_risk: RiskLevel,
    pub risk_factors: Vec<String>,
    pub mitigation_measures: Vec<String>,
}

/// Decision criteria for evaluation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionCriterion {
    pub name: String,
    pub weight: f64,
    pub evaluation_method: String,
}
