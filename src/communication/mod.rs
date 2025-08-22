//! Communication Systems
//!
//! This module provides comprehensive modeling of military communication systems,
//! including networks, terminals, security, and message handling.

pub mod system;
pub mod network;
pub mod terminal;
pub mod security;
pub mod message;

pub use system::*;
pub use network::*;
pub use terminal::*;
pub use security::*;
pub use message::*;

use crate::utils::*;
use serde::{Deserialize, Serialize};

/// Core trait for communication capabilities
pub trait CommunicationCapable {
    /// Get communication capabilities
    fn communication_capabilities(&self) -> &[CommunicationCapability];

    /// Check if has specific capability
    fn has_capability(&self, capability: &CommunicationCapability) -> bool {
        self.communication_capabilities().contains(capability)
    }

    /// Get supported frequency bands
    fn supported_frequency_bands(&self) -> Vec<FrequencyBand>;

    /// Get maximum range
    fn maximum_range(&self) -> crate::utils::units::Distance;
}

/// Communication capabilities available to C4ISR systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CommunicationCapability {
    /// Voice communication capabilities
    Voice(VoiceCapability),
    /// Data communication capabilities
    Data(DataCapability),
    /// Video communication capabilities
    Video(VideoCapability),
    /// Messaging capabilities
    Messaging(MessagingCapability),
    /// File transfer capabilities
    FileTransfer(FileTransferCapability),
}

/// Voice communication capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VoiceCapability {
    /// Supported voice codecs
    pub codecs: Vec<VoiceCodec>,
    /// Quality level
    pub quality: AudioQuality,
    /// Encryption support
    pub encryption_support: bool,
    /// Conference capability
    pub conference_support: bool,
    /// Maximum participants in conference
    pub max_conference_participants: u32,
}

impl Default for VoiceCapability {
    fn default() -> Self {
        Self {
            codecs: vec![VoiceCodec::G711, VoiceCodec::G729],
            quality: AudioQuality::Standard,
            encryption_support: true,
            conference_support: true,
            max_conference_participants: 10,
        }
    }
}

/// Voice codecs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VoiceCodec {
    G711,
    G729,
    G722,
    Opus,
    MELP,
}

/// Audio quality levels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AudioQuality {
    Low,
    Standard,
    High,
    Military,
}

/// Data communication capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataCapability {
    /// Maximum data rate
    pub max_data_rate: crate::utils::units::Bandwidth,
    /// Supported protocols
    pub protocols: Vec<DataProtocol>,
    /// Error correction capability
    pub error_correction: bool,
    /// Packet switching support
    pub packet_switching: bool,
    /// Quality of service support
    pub qos_support: bool,
}

impl Default for DataCapability {
    fn default() -> Self {
        Self {
            max_data_rate: crate::utils::units::Bandwidth::megabits_per_second(10),
            protocols: vec![DataProtocol::TCP, DataProtocol::UDP, DataProtocol::SCTP],
            error_correction: true,
            packet_switching: true,
            qos_support: true,
        }
    }
}

/// Data communication protocols
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DataProtocol {
    TCP,
    UDP,
    SCTP,
    HTTP,
    FTP,
    SMTP,
    SNMP,
    Custom(String),
}

/// Video communication capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoCapability {
    /// Supported video codecs
    pub codecs: Vec<VideoCodec>,
    /// Maximum resolution
    pub max_resolution: VideoResolution,
    /// Frame rate
    pub frame_rate: u32,
    /// Streaming support
    pub streaming_support: bool,
    /// Recording capability
    pub recording_capability: bool,
}

impl Default for VideoCapability {
    fn default() -> Self {
        Self {
            codecs: vec![VideoCodec::H264, VideoCodec::H265],
            max_resolution: VideoResolution::HD720p,
            frame_rate: 30,
            streaming_support: true,
            recording_capability: true,
        }
    }
}

/// Video codecs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VideoCodec {
    H264,
    H265,
    VP8,
    VP9,
    AV1,
}

/// Video resolutions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VideoResolution {
    QVGA,
    VGA,
    HD720p,
    HD1080p,
    UHD4K,
}

/// Messaging capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessagingCapability {
    /// Message formats supported
    pub formats: Vec<MessageFormat>,
    /// Maximum message size
    pub max_message_size: u32,
    /// Store and forward capability
    pub store_and_forward: bool,
    /// Priority handling
    pub priority_handling: bool,
    /// Delivery confirmation
    pub delivery_confirmation: bool,
}

impl Default for MessagingCapability {
    fn default() -> Self {
        Self {
            formats: vec![MessageFormat::Text, MessageFormat::XML, MessageFormat::JSON],
            max_message_size: 1024 * 1024, // 1MB
            store_and_forward: true,
            priority_handling: true,
            delivery_confirmation: true,
        }
    }
}

/// Message formats
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageFormat {
    Text,
    XML,
    JSON,
    Binary,
    USMTF,
    VMF,
    Custom(String),
}

/// File transfer capability details
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileTransferCapability {
    /// Maximum file size
    pub max_file_size: u64,
    /// Supported file types
    pub supported_file_types: Vec<String>,
    /// Resume capability
    pub resume_capability: bool,
    /// Compression support
    pub compression_support: bool,
    /// Integrity checking
    pub integrity_checking: bool,
}

impl Default for FileTransferCapability {
    fn default() -> Self {
        Self {
            max_file_size: 100 * 1024 * 1024, // 100MB
            supported_file_types: vec![
                "txt".to_string(),
                "pdf".to_string(),
                "doc".to_string(),
                "xls".to_string(),
                "jpg".to_string(),
                "png".to_string(),
            ],
            resume_capability: true,
            compression_support: true,
            integrity_checking: true,
        }
    }
}

/// Frequency bands for communication
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FrequencyBand {
    VLF, // Very Low Frequency (3-30 kHz)
    LF,  // Low Frequency (30-300 kHz)
    MF,  // Medium Frequency (300 kHz - 3 MHz)
    HF,  // High Frequency (3-30 MHz)
    VHF, // Very High Frequency (30-300 MHz)
    UHF, // Ultra High Frequency (300 MHz - 3 GHz)
    SHF, // Super High Frequency (3-30 GHz)
    EHF, // Extremely High Frequency (30-300 GHz)
}

impl FrequencyBand {
    /// Get frequency range for this band
    pub fn frequency_range(&self) -> (crate::utils::units::Frequency, crate::utils::units::Frequency) {
        match self {
            FrequencyBand::VLF => (
                crate::utils::units::Frequency::kilohertz(3.0),
                crate::utils::units::Frequency::kilohertz(30.0),
            ),
            FrequencyBand::LF => (
                crate::utils::units::Frequency::kilohertz(30.0),
                crate::utils::units::Frequency::kilohertz(300.0),
            ),
            FrequencyBand::MF => (
                crate::utils::units::Frequency::kilohertz(300.0),
                crate::utils::units::Frequency::megahertz(3.0),
            ),
            FrequencyBand::HF => (
                crate::utils::units::Frequency::megahertz(3.0),
                crate::utils::units::Frequency::megahertz(30.0),
            ),
            FrequencyBand::VHF => (
                crate::utils::units::Frequency::megahertz(30.0),
                crate::utils::units::Frequency::megahertz(300.0),
            ),
            FrequencyBand::UHF => (
                crate::utils::units::Frequency::megahertz(300.0),
                crate::utils::units::Frequency::gigahertz(3.0),
            ),
            FrequencyBand::SHF => (
                crate::utils::units::Frequency::gigahertz(3.0),
                crate::utils::units::Frequency::gigahertz(30.0),
            ),
            FrequencyBand::EHF => (
                crate::utils::units::Frequency::gigahertz(30.0),
                crate::utils::units::Frequency::gigahertz(300.0),
            ),
        }
    }

    /// Get typical range for this frequency band
    pub fn typical_range(&self) -> crate::utils::units::Distance {
        match self {
            FrequencyBand::VLF => crate::utils::units::Distance::kilometers(10000.0),
            FrequencyBand::LF => crate::utils::units::Distance::kilometers(1000.0),
            FrequencyBand::MF => crate::utils::units::Distance::kilometers(500.0),
            FrequencyBand::HF => crate::utils::units::Distance::kilometers(3000.0),
            FrequencyBand::VHF => crate::utils::units::Distance::kilometers(100.0),
            FrequencyBand::UHF => crate::utils::units::Distance::kilometers(50.0),
            FrequencyBand::SHF => crate::utils::units::Distance::kilometers(25.0),
            FrequencyBand::EHF => crate::utils::units::Distance::kilometers(10.0),
        }
    }
}

impl std::fmt::Display for FrequencyBand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FrequencyBand::VLF => write!(f, "VLF (3-30 kHz)"),
            FrequencyBand::LF => write!(f, "LF (30-300 kHz)"),
            FrequencyBand::MF => write!(f, "MF (300 kHz - 3 MHz)"),
            FrequencyBand::HF => write!(f, "HF (3-30 MHz)"),
            FrequencyBand::VHF => write!(f, "VHF (30-300 MHz)"),
            FrequencyBand::UHF => write!(f, "UHF (300 MHz - 3 GHz)"),
            FrequencyBand::SHF => write!(f, "SHF (3-30 GHz)"),
            FrequencyBand::EHF => write!(f, "EHF (30-300 GHz)"),
        }
    }
}

/// Communication channel for command relationships
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CommunicationChannel {
    /// Channel identifier
    pub id: EntityId,
    /// Channel name
    pub name: String,
    /// Channel type
    pub channel_type: ChannelType,
    /// Frequency or address
    pub frequency: String,
    /// Security level
    pub security_level: SecurityLevel,
    /// Bandwidth
    pub bandwidth: crate::utils::units::Bandwidth,
    /// Current status
    pub status: ChannelStatus,
}

impl CommunicationChannel {
    /// Create a new communication channel
    pub fn new(name: &str, channel_type: ChannelType) -> Self {
        Self {
            id: new_entity_id(),
            name: name.to_string(),
            channel_type,
            frequency: "TBD".to_string(),
            security_level: SecurityLevel::Unclassified,
            bandwidth: crate::utils::units::Bandwidth::kilobits_per_second(64),
            status: ChannelStatus::Available,
        }
    }
}

/// Types of communication channels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ChannelType {
    Voice,
    Data,
    Video,
    Text,
    Mixed,
}

/// Communication channel status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ChannelStatus {
    Available,
    InUse,
    Degraded,
    Unavailable,
}
