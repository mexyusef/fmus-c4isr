//! Communication system implementation

use super::*;
use crate::error::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A communication system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationSystem {
    /// Unique identifier
    pub id: EntityId,
    /// System name
    pub name: String,
    /// Communication capabilities
    pub capabilities: Vec<CommunicationCapability>,
    /// Networks this system can access
    pub networks: Vec<Network>,
    /// Communication terminals
    pub terminals: Vec<CommunicationTerminal>,
    /// Security features
    pub security_features: Vec<SecurityFeature>,
    /// Current operational status
    pub status: OperationalStatus,
    /// Resource requirements
    pub resource_requirements: ResourceRequirement,
    /// Performance metrics
    pub performance_metrics: PerformanceMetrics,
}

impl CommunicationSystem {
    /// Create a new communication system
    pub fn new(name: &str) -> CommunicationSystemBuilder {
        CommunicationSystemBuilder::new(name)
    }

    /// Add a capability to the system
    pub fn add_capability(&mut self, capability: CommunicationCapability) {
        self.capabilities.push(capability);
    }

    /// Add a network to the system
    pub fn add_network(&mut self, network: Network) {
        self.networks.push(network);
    }

    /// Add a terminal to the system
    pub fn add_terminal(&mut self, terminal: CommunicationTerminal) {
        self.terminals.push(terminal);
    }

    /// Get networks by type
    pub fn get_networks_by_type(&self, network_type: &NetworkType) -> Vec<&Network> {
        self.networks.iter()
            .filter(|n| std::mem::discriminant(&n.network_type) == std::mem::discriminant(network_type))
            .collect()
    }

    /// Get operational networks
    pub fn get_operational_networks(&self) -> Vec<&Network> {
        self.networks.iter()
            .filter(|n| n.is_operational())
            .collect()
    }

    /// Get terminals by capability
    pub fn get_terminals_by_capability(&self, capability: &TerminalCapability) -> Vec<&CommunicationTerminal> {
        self.terminals.iter()
            .filter(|t| t.capabilities.contains(capability))
            .collect()
    }

    /// Check if system can communicate with another system
    pub fn can_communicate_with(&self, other: &CommunicationSystem) -> bool {
        // Check for common networks
        for our_network in &self.networks {
            for their_network in &other.networks {
                if our_network.is_compatible_with(their_network) {
                    return true;
                }
            }
        }
        false
    }

    /// Establish communication with another system
    pub fn establish_communication(&mut self, other: &mut CommunicationSystem) -> C4ISRResult<CommunicationLink> {
        if !self.can_communicate_with(other) {
            return Err(CommunicationError::CommunicationFailure(
                "No compatible networks found".to_string()
            ).into());
        }

        // Find best compatible network
        let our_network = self.get_operational_networks().into_iter()
            .find(|n| other.networks.iter().any(|on| n.is_compatible_with(on)))
            .ok_or_else(|| CommunicationError::NetworkUnavailable(
                "No operational compatible network".to_string()
            ))?;

        let link = CommunicationLink::new(
            self.id,
            other.id,
            our_network.id,
            LinkType::PointToPoint,
        );

        Ok(link)
    }

    /// Send a message through the system
    pub fn send_message(&self, message: Message, destination: EntityId) -> C4ISRResult<MessageStatus> {
        // Find appropriate network for the message
        let network = self.networks.iter()
            .find(|n| n.can_handle_message(&message))
            .ok_or_else(|| CommunicationError::NetworkUnavailable(
                "No suitable network for message".to_string()
            ))?;

        // Check security clearance
        if message.security_level > network.security_level {
            return Err(CommunicationError::SecurityViolation(
                "Message security level exceeds network clearance".to_string()
            ).into());
        }

        // Simulate message transmission
        let transmission_time = self.calculate_transmission_time(&message, network);
        
        Ok(MessageStatus {
            message_id: message.id,
            status: TransmissionStatus::InTransit,
            sent_time: chrono::Utc::now(),
            estimated_delivery: chrono::Utc::now() + transmission_time.to_chrono_duration(),
            delivery_confirmation: false,
        })
    }

    /// Calculate transmission time for a message
    fn calculate_transmission_time(&self, message: &Message, network: &Network) -> crate::utils::time::TimeDuration {
        let message_size_bits = message.size_bytes * 8;
        let transmission_time_seconds = message_size_bits as f64 / network.bandwidth.as_bits_per_second() as f64;
        let latency_seconds = network.latency.as_seconds();
        
        crate::utils::time::TimeDuration::milliseconds(
            ((transmission_time_seconds + latency_seconds) * 1000.0) as i64
        )
    }

    /// Update system status
    pub fn update_status(&mut self, status: OperationalStatus) {
        self.status = status;
    }

    /// Check if system is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, OperationalStatus::Operational)
    }

    /// Get system effectiveness
    pub fn effectiveness(&self) -> EffectivenessRating {
        if !self.is_operational() {
            return EffectivenessRating::new(0.0);
        }

        let network_effectiveness = if self.networks.is_empty() {
            0.0
        } else {
            let operational_networks = self.get_operational_networks().len() as f64;
            operational_networks / self.networks.len() as f64
        };

        let terminal_effectiveness = if self.terminals.is_empty() {
            0.0
        } else {
            let operational_terminals = self.terminals.iter()
                .filter(|t| t.is_operational())
                .count() as f64;
            operational_terminals / self.terminals.len() as f64
        };

        let overall_effectiveness = (network_effectiveness + terminal_effectiveness) / 2.0;
        EffectivenessRating::new(overall_effectiveness)
    }

    /// Update performance metrics
    pub fn update_performance_metrics(&mut self) {
        let mut total_throughput = 0;
        let mut total_latency = 0.0;
        let mut network_count = 0;

        for network in &self.networks {
            if network.is_operational() {
                total_throughput += network.bandwidth.as_bits_per_second();
                total_latency += network.latency.as_milliseconds();
                network_count += 1;
            }
        }

        if network_count > 0 {
            self.performance_metrics.average_throughput = crate::utils::units::Bandwidth::bits_per_second(
                total_throughput / network_count as u64
            );
            self.performance_metrics.average_latency = crate::utils::units::Latency::milliseconds(
                total_latency / network_count as f64
            );
        }

        self.performance_metrics.availability = self.effectiveness().value();
    }
}

impl CommunicationCapable for CommunicationSystem {
    fn communication_capabilities(&self) -> &[CommunicationCapability] {
        &self.capabilities
    }

    fn supported_frequency_bands(&self) -> Vec<FrequencyBand> {
        let mut bands = Vec::new();
        for network in &self.networks {
            bands.extend(network.supported_frequency_bands());
        }
        bands.sort_by_key(|b| format!("{:?}", b));
        bands.dedup();
        bands
    }

    fn maximum_range(&self) -> crate::utils::units::Distance {
        self.networks.iter()
            .map(|n| n.maximum_range())
            .max()
            .unwrap_or_else(|| crate::utils::units::Distance::kilometers(0.0))
    }
}

impl Validate for CommunicationSystem {
    fn validate(&self) -> C4ISRResult<()> {
        if self.name.is_empty() {
            return Err(validation_error("name", "Communication system name cannot be empty"));
        }

        if self.capabilities.is_empty() {
            return Err(validation_error("capabilities", "Communication system must have at least one capability"));
        }

        if self.networks.is_empty() {
            return Err(validation_error("networks", "Communication system must have at least one network"));
        }

        // Validate all networks
        for network in &self.networks {
            network.validate()?;
        }

        Ok(())
    }
}

/// Builder for communication systems
pub struct CommunicationSystemBuilder {
    name: String,
    capabilities: Vec<CommunicationCapability>,
    networks: Vec<Network>,
    terminals: Vec<CommunicationTerminal>,
    security_features: Vec<SecurityFeature>,
    resource_requirements: ResourceRequirement,
}

impl CommunicationSystemBuilder {
    /// Create a new builder
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            capabilities: Vec::new(),
            networks: Vec::new(),
            terminals: Vec::new(),
            security_features: Vec::new(),
            resource_requirements: ResourceRequirement::default(),
        }
    }

    /// Add a capability
    pub fn with_capability(mut self, capability: CommunicationCapability) -> Self {
        self.capabilities.push(capability);
        self
    }

    /// Add a network
    pub fn with_network(mut self, network: Network) -> Self {
        self.networks.push(network);
        self
    }

    /// Add a terminal
    pub fn with_terminal(mut self, terminal: CommunicationTerminal) -> Self {
        self.terminals.push(terminal);
        self
    }

    /// Add a security feature
    pub fn with_security_feature(mut self, feature: SecurityFeature) -> Self {
        self.security_features.push(feature);
        self
    }

    /// Set resource requirements
    pub fn with_resource_requirements(mut self, requirements: ResourceRequirement) -> Self {
        self.resource_requirements = requirements;
        self
    }

    /// Build the communication system
    pub fn build(self) -> CommunicationSystem {
        CommunicationSystem {
            id: new_entity_id(),
            name: self.name,
            capabilities: self.capabilities,
            networks: self.networks,
            terminals: self.terminals,
            security_features: self.security_features,
            status: OperationalStatus::Operational,
            resource_requirements: self.resource_requirements,
            performance_metrics: PerformanceMetrics::default(),
        }
    }
}

impl Builder<CommunicationSystem> for CommunicationSystemBuilder {
    fn build(self) -> CommunicationSystem {
        self.build()
    }
}

/// Operational status of a communication system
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

/// Performance metrics for communication systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    /// Average throughput
    pub average_throughput: crate::utils::units::Bandwidth,
    /// Average latency
    pub average_latency: crate::utils::units::Latency,
    /// System availability (0.0 to 1.0)
    pub availability: f64,
    /// Error rate
    pub error_rate: f64,
    /// Messages sent
    pub messages_sent: u64,
    /// Messages received
    pub messages_received: u64,
    /// Bytes transmitted
    pub bytes_transmitted: u64,
    /// Bytes received
    pub bytes_received: u64,
}

impl Default for PerformanceMetrics {
    fn default() -> Self {
        Self {
            average_throughput: crate::utils::units::Bandwidth::kilobits_per_second(64),
            average_latency: crate::utils::units::Latency::milliseconds(100.0),
            availability: 0.95,
            error_rate: 0.01,
            messages_sent: 0,
            messages_received: 0,
            bytes_transmitted: 0,
            bytes_received: 0,
        }
    }
}

/// Communication link between systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationLink {
    /// Link identifier
    pub id: EntityId,
    /// Source system
    pub source: EntityId,
    /// Destination system
    pub destination: EntityId,
    /// Network used for the link
    pub network_id: EntityId,
    /// Link type
    pub link_type: LinkType,
    /// Link status
    pub status: LinkStatus,
    /// Quality metrics
    pub quality: LinkQuality,
    /// Established time
    pub established_time: chrono::DateTime<chrono::Utc>,
}

impl CommunicationLink {
    /// Create a new communication link
    pub fn new(source: EntityId, destination: EntityId, network_id: EntityId, link_type: LinkType) -> Self {
        Self {
            id: new_entity_id(),
            source,
            destination,
            network_id,
            link_type,
            status: LinkStatus::Establishing,
            quality: LinkQuality::default(),
            established_time: chrono::Utc::now(),
        }
    }

    /// Check if link is active
    pub fn is_active(&self) -> bool {
        matches!(self.status, LinkStatus::Active)
    }

    /// Update link quality
    pub fn update_quality(&mut self, quality: LinkQuality) {
        self.quality = quality;
    }
}

/// Types of communication links
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LinkType {
    PointToPoint,
    Multicast,
    Broadcast,
    Mesh,
}

/// Communication link status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LinkStatus {
    Establishing,
    Active,
    Degraded,
    Failed,
    Terminated,
}

/// Link quality metrics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinkQuality {
    /// Signal strength (0.0 to 1.0)
    pub signal_strength: f64,
    /// Signal-to-noise ratio in dB
    pub signal_to_noise_ratio: f64,
    /// Bit error rate
    pub bit_error_rate: f64,
    /// Packet loss rate
    pub packet_loss_rate: f64,
    /// Jitter in milliseconds
    pub jitter_ms: f64,
}

impl Default for LinkQuality {
    fn default() -> Self {
        Self {
            signal_strength: 0.8,
            signal_to_noise_ratio: 20.0,
            bit_error_rate: 0.001,
            packet_loss_rate: 0.01,
            jitter_ms: 5.0,
        }
    }
}
