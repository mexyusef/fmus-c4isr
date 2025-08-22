//! Error types and handling for the FMUS-C4ISR library

use thiserror::Error;

/// Main error type for the FMUS-C4ISR library
#[derive(Error, Debug)]
pub enum C4ISRError {
    /// Command and control related errors
    #[error("Command error: {0}")]
    Command(#[from] CommandError),

    /// Communication system errors
    #[error("Communication error: {0}")]
    Communication(#[from] CommunicationError),

    /// Computer system errors
    #[error("Computer error: {0}")]
    Computer(#[from] ComputerError),

    /// Intelligence system errors
    #[error("Intelligence error: {0}")]
    Intelligence(#[from] IntelligenceError),

    /// Surveillance system errors
    #[error("Surveillance error: {0}")]
    Surveillance(#[from] SurveillanceError),

    /// Reconnaissance system errors
    #[error("Reconnaissance error: {0}")]
    Reconnaissance(#[from] ReconnaissanceError),

    /// Integration and interoperability errors
    #[error("Integration error: {0}")]
    Integration(#[from] IntegrationError),

    /// Mission planning and execution errors
    #[error("Mission error: {0}")]
    Mission(#[from] MissionError),

    /// Simulation errors
    #[error("Simulation error: {0}")]
    Simulation(#[from] SimulationError),

    /// Configuration errors
    #[error("Configuration error: {message}")]
    Configuration { message: String },

    /// Validation errors
    #[error("Validation error: {field} - {message}")]
    Validation { field: String, message: String },

    /// I/O errors
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization errors
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_yaml::Error),
}

/// Command and control specific errors
#[derive(Error, Debug)]
pub enum CommandError {
    #[error("Invalid command structure: {0}")]
    InvalidStructure(String),
    #[error("Command relationship conflict: {0}")]
    RelationshipConflict(String),
    #[error("Invalid echelon level: {0}")]
    InvalidEchelon(String),
    #[error("Command post not available: {0}")]
    CommandPostUnavailable(String),
}

/// Communication system specific errors
#[derive(Error, Debug)]
pub enum CommunicationError {
    #[error("Network unavailable: {0}")]
    NetworkUnavailable(String),
    #[error("Communication failure: {0}")]
    CommunicationFailure(String),
    #[error("Security violation: {0}")]
    SecurityViolation(String),
    #[error("Bandwidth exceeded: {0}")]
    BandwidthExceeded(String),
}

/// Computer system specific errors
#[derive(Error, Debug)]
pub enum ComputerError {
    #[error("System overload: {0}")]
    SystemOverload(String),
    #[error("Software incompatibility: {0}")]
    SoftwareIncompatibility(String),
    #[error("Hardware failure: {0}")]
    HardwareFailure(String),
    #[error("Interface error: {0}")]
    InterfaceError(String),
}

/// Intelligence system specific errors
#[derive(Error, Debug)]
pub enum IntelligenceError {
    #[error("Collection failure: {0}")]
    CollectionFailure(String),
    #[error("Processing error: {0}")]
    ProcessingError(String),
    #[error("Analysis error: {0}")]
    AnalysisError(String),
    #[error("Dissemination failure: {0}")]
    DisseminationFailure(String),
}

/// Surveillance system specific errors
#[derive(Error, Debug)]
pub enum SurveillanceError {
    #[error("Sensor failure: {0}")]
    SensorFailure(String),
    #[error("Coverage gap: {0}")]
    CoverageGap(String),
    #[error("Detection failure: {0}")]
    DetectionFailure(String),
    #[error("Platform unavailable: {0}")]
    PlatformUnavailable(String),
}

/// Reconnaissance system specific errors
#[derive(Error, Debug)]
pub enum ReconnaissanceError {
    #[error("Mission failure: {0}")]
    MissionFailure(String),
    #[error("Platform loss: {0}")]
    PlatformLoss(String),
    #[error("Intelligence gap: {0}")]
    IntelligenceGap(String),
    #[error("Route compromised: {0}")]
    RouteCompromised(String),
}

/// Integration system specific errors
#[derive(Error, Debug)]
pub enum IntegrationError {
    #[error("Interoperability failure: {0}")]
    InteroperabilityFailure(String),
    #[error("Data fusion error: {0}")]
    DataFusionError(String),
    #[error("Interface mismatch: {0}")]
    InterfaceMismatch(String),
    #[error("Translation error: {0}")]
    TranslationError(String),
}

/// Mission planning and execution specific errors
#[derive(Error, Debug)]
pub enum MissionError {
    #[error("Planning error: {0}")]
    PlanningError(String),
    #[error("Execution failure: {0}")]
    ExecutionFailure(String),
    #[error("Resource conflict: {0}")]
    ResourceConflict(String),
    #[error("Timeline violation: {0}")]
    TimelineViolation(String),
}

/// Simulation specific errors
#[derive(Error, Debug)]
pub enum SimulationError {
    #[error("Scenario error: {0}")]
    ScenarioError(String),
    #[error("Timeline error: {0}")]
    TimelineError(String),
    #[error("Event processing error: {0}")]
    EventProcessingError(String),
    #[error("State inconsistency: {0}")]
    StateInconsistency(String),
}

/// Result type alias for convenience
pub type C4ISRResult<T> = Result<T, C4ISRError>;

/// Helper function to create validation errors
pub fn validation_error(field: &str, message: &str) -> C4ISRError {
    C4ISRError::Validation {
        field: field.to_string(),
        message: message.to_string(),
    }
}

/// Helper function to create configuration errors
pub fn configuration_error(message: &str) -> C4ISRError {
    C4ISRError::Configuration {
        message: message.to_string(),
    }
}
