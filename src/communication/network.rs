//! Communication networks

use super::*;
use crate::error::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};

/// A communication network
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Network {
    /// Unique identifier
    pub id: EntityId,
    /// Network name
    pub name: String,
    /// Network type
    pub network_type: NetworkType,
    /// Bandwidth capacity
    pub bandwidth: crate::utils::units::Bandwidth,
    /// Network latency
    pub latency: crate::utils::units::Latency,
    /// Reliability metrics
    pub reliability: crate::utils::probability::Reliability,
    /// Security level
    pub security_level: SecurityLevel,
    /// Network nodes
    pub nodes: Vec<NetworkNode>,
    /// Current status
    pub status: NetworkStatus,
}

impl Network {
    /// Create a new network
    pub fn new(name: &str, network_type: NetworkType) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            network_type,
            bandwidth: crate::utils::units::Bandwidth::megabits_per_second(10),
            latency: crate::utils::units::Latency::milliseconds(50.0),
            reliability: crate::utils::probability::Reliability::default(),
            security_level: SecurityLevel::Unclassified,
            nodes: Vec::new(),
            status: NetworkStatus::Operational,
        }
    }

    /// Check if network is operational
    pub fn is_operational(&self) -> bool {
        matches!(self.status, NetworkStatus::Operational)
    }

    /// Check if compatible with another network
    pub fn is_compatible_with(&self, other: &Network) -> bool {
        // Simplified compatibility check
        std::mem::discriminant(&self.network_type) == std::mem::discriminant(&other.network_type)
    }

    /// Check if network can handle a message
    pub fn can_handle_message(&self, message: &Message) -> bool {
        self.is_operational() && message.security_level <= self.security_level
    }

    /// Get supported frequency bands
    pub fn supported_frequency_bands(&self) -> Vec<FrequencyBand> {
        match &self.network_type {
            NetworkType::Radio(_) => vec![FrequencyBand::VHF, FrequencyBand::UHF],
            NetworkType::Satellite(_) => vec![FrequencyBand::SHF, FrequencyBand::EHF],
            NetworkType::Cellular(_) => vec![FrequencyBand::UHF],
            NetworkType::FieldWire(_) => vec![], // No radio frequency
            NetworkType::DataLink(_) => vec![FrequencyBand::UHF, FrequencyBand::SHF],
            NetworkType::Mesh(_) => vec![FrequencyBand::UHF],
        }
    }

    /// Get maximum range
    pub fn maximum_range(&self) -> crate::utils::units::Distance {
        match &self.network_type {
            NetworkType::Radio(radio) => radio.range,
            NetworkType::Satellite(_) => crate::utils::units::Distance::kilometers(40000.0),
            NetworkType::Cellular(_) => crate::utils::units::Distance::kilometers(50.0),
            NetworkType::FieldWire(_) => crate::utils::units::Distance::kilometers(10.0),
            NetworkType::DataLink(_) => crate::utils::units::Distance::kilometers(500.0),
            NetworkType::Mesh(_) => crate::utils::units::Distance::kilometers(100.0),
        }
    }
}

impl Validate for Network {
    fn validate(&self) -> C4ISRResult<()> {
        if self.name.is_empty() {
            return Err(validation_error("name", "Network name cannot be empty"));
        }
        Ok(())
    }
}

/// Types of communication networks
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NetworkType {
    Radio(RadioNetwork),
    Satellite(SatelliteNetwork),
    Cellular(CellularNetwork),
    FieldWire(FieldWireNetwork),
    DataLink(DataLinkNetwork),
    Mesh(MeshNetwork),
}

/// Radio network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadioNetwork {
    /// Operating frequency
    pub frequency: crate::utils::units::Frequency,
    /// Transmission power in watts
    pub power_watts: f64,
    /// Antenna gain in dBi
    pub antenna_gain_dbi: f64,
    /// Range
    pub range: crate::utils::units::Distance,
    /// Modulation type
    pub modulation: ModulationType,
}

impl Default for RadioNetwork {
    fn default() -> Self {
        Self {
            frequency: crate::utils::units::Frequency::megahertz(150.0),
            power_watts: 50.0,
            antenna_gain_dbi: 3.0,
            range: crate::utils::units::Distance::kilometers(25.0),
            modulation: ModulationType::FM,
        }
    }
}

/// Satellite network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SatelliteNetwork {
    /// Satellite constellation
    pub constellation: String,
    /// Uplink frequency
    pub uplink_frequency: crate::utils::units::Frequency,
    /// Downlink frequency
    pub downlink_frequency: crate::utils::units::Frequency,
    /// Coverage area
    pub coverage: SatelliteCoverage,
}

impl Default for SatelliteNetwork {
    fn default() -> Self {
        Self {
            constellation: "MILSTAR".to_string(),
            uplink_frequency: crate::utils::units::Frequency::gigahertz(44.0),
            downlink_frequency: crate::utils::units::Frequency::gigahertz(20.0),
            coverage: SatelliteCoverage::Global,
        }
    }
}

/// Cellular network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CellularNetwork {
    /// Network standard
    pub standard: CellularStandard,
    /// Carrier frequency
    pub frequency: crate::utils::units::Frequency,
    /// Cell tower range
    pub cell_range: crate::utils::units::Distance,
}

impl Default for CellularNetwork {
    fn default() -> Self {
        Self {
            standard: CellularStandard::LTE,
            frequency: crate::utils::units::Frequency::megahertz(1800.0),
            cell_range: crate::utils::units::Distance::kilometers(10.0),
        }
    }
}

/// Field wire network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldWireNetwork {
    /// Wire type
    pub wire_type: WireType,
    /// Maximum distance
    pub max_distance: crate::utils::units::Distance,
    /// Number of circuits
    pub circuits: u32,
}

impl Default for FieldWireNetwork {
    fn default() -> Self {
        Self {
            wire_type: WireType::TwistedPair,
            max_distance: crate::utils::units::Distance::kilometers(5.0),
            circuits: 4,
        }
    }
}

/// Data link network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataLinkNetwork {
    /// Data link standard
    pub standard: DataLinkStandard,
    /// Operating frequency
    pub frequency: crate::utils::units::Frequency,
    /// Data rate
    pub data_rate: crate::utils::units::Bandwidth,
}

impl Default for DataLinkNetwork {
    fn default() -> Self {
        Self {
            standard: DataLinkStandard::Link16,
            frequency: crate::utils::units::Frequency::gigahertz(1.0),
            data_rate: crate::utils::units::Bandwidth::kilobits_per_second(238),
        }
    }
}

/// Mesh network details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshNetwork {
    /// Mesh topology
    pub topology: MeshTopology,
    /// Node capacity
    pub max_nodes: u32,
    /// Routing protocol
    pub routing_protocol: String,
}

impl Default for MeshNetwork {
    fn default() -> Self {
        Self {
            topology: MeshTopology::FullMesh,
            max_nodes: 50,
            routing_protocol: "OLSR".to_string(),
        }
    }
}

/// Network node in a communication network
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NetworkNode {
    /// Node identifier
    pub id: EntityId,
    /// Node name
    pub name: String,
    /// Node type
    pub node_type: NodeType,
    /// Node location
    pub location: Option<crate::utils::geography::Coordinate>,
    /// Node status
    pub status: NodeStatus,
    /// Connected nodes
    pub connections: Vec<EntityId>,
}

impl NetworkNode {
    /// Create a new network node
    pub fn new(name: &str, node_type: NodeType) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            node_type,
            location: None,
            status: NodeStatus::Active,
            connections: Vec::new(),
        }
    }
}

// Supporting enums and types

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ModulationType {
    AM,
    FM,
    PSK,
    QAM,
    OFDM,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SatelliteCoverage {
    Regional,
    Global,
    Polar,
    Geostationary,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CellularStandard {
    GSM,
    CDMA,
    LTE,
    FiveG,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WireType {
    TwistedPair,
    Coaxial,
    FiberOptic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DataLinkStandard {
    Link11,
    Link16,
    Link22,
    JREAP,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MeshTopology {
    PartialMesh,
    FullMesh,
    Star,
    Ring,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeType {
    Router,
    Switch,
    Gateway,
    Terminal,
    Repeater,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NodeStatus {
    Active,
    Inactive,
    Failed,
    Maintenance,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NetworkStatus {
    Operational,
    Degraded,
    Failed,
    Maintenance,
}
