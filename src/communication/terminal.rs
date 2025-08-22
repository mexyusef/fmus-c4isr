//! Communication terminals

use super::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};

/// A communication terminal
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationTerminal {
    /// Unique identifier
    pub id: EntityId,
    /// Terminal model/name
    pub model: String,
    /// Terminal capabilities
    pub capabilities: Vec<TerminalCapability>,
    /// Form factor
    pub form_factor: FormFactor,
    /// Power requirements
    pub power_requirements: PowerRequirement,
    /// Interfaces available
    pub interfaces: Vec<Interface>,
    /// Current status
    pub status: TerminalStatus,
}

impl CommunicationTerminal {
    /// Create a new communication terminal
    pub fn new(model: &str, form_factor: FormFactor) -> Self {
        Self {
            id: new_entity_id(),
            model: model.to_string(),
            capabilities: Vec::new(),
            form_factor,
            power_requirements: PowerRequirement::default(),
            interfaces: Vec::new(),
            status: TerminalStatus::Operational,
        }
    }

    /// Check if terminal is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, TerminalStatus::Operational)
    }

    /// Add capability
    pub fn add_capability(&mut self, capability: TerminalCapability) {
        self.capabilities.push(capability);
    }

    /// Add interface
    pub fn add_interface(&mut self, interface: Interface) {
        self.interfaces.push(interface);
    }
}

/// Terminal capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TerminalCapability {
    Voice,
    Data,
    Video,
    Encryption,
    FrequencyHopping,
    AntiJam,
    LowProbabilityIntercept,
    Mesh,
    Relay,
}

/// Terminal operational status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TerminalStatus {
    Operational,
    Degraded,
    Failed,
    Maintenance,
    PowerOff,
}

/// Interface types for terminals
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Interface {
    /// Interface name
    pub name: String,
    /// Interface type
    pub interface_type: InterfaceType,
    /// Data format supported
    pub data_format: DataFormat,
    /// Throughput capacity
    pub throughput: crate::utils::units::Bandwidth,
    /// Security features
    pub security_features: Vec<SecurityFeature>,
}

impl Interface {
    /// Create a new interface
    pub fn new(name: &str, interface_type: InterfaceType) -> Self {
        Self {
            name: name.to_string(),
            interface_type,
            data_format: DataFormat::Binary,
            throughput: crate::utils::units::Bandwidth::kilobits_per_second(64),
            security_features: Vec::new(),
        }
    }
}

/// Types of interfaces
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InterfaceType {
    API,
    MessageQueue,
    DataBus,
    DirectLink,
    TacticalDataLink,
    HumanInterface,
    Serial,
    Ethernet,
    USB,
    Wireless,
}

/// Data formats
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DataFormat {
    Binary,
    ASCII,
    XML,
    JSON,
    USMTF,
    VMF,
    Custom(String),
}

/// Throughput measurement
pub type Throughput = crate::utils::units::Bandwidth;
