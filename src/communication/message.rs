//! Message handling and formats

use super::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};

/// A communication message
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    /// Message identifier
    pub id: EntityId,
    /// Message type
    pub message_type: MessageType,
    /// Sender
    pub sender: EntityId,
    /// Recipients
    pub recipients: Vec<EntityId>,
    /// Message content
    pub content: MessageContent,
    /// Priority level
    pub priority: MessagePriority,
    /// Security level
    pub security_level: SecurityLevel,
    /// Size in bytes
    pub size_bytes: u32,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Delivery requirements
    pub delivery_requirements: DeliveryRequirements,
}

impl Message {
    /// Create a new message
    pub fn new(
        message_type: MessageType,
        sender: EntityId,
        recipients: Vec<EntityId>,
        content: MessageContent,
    ) -> Self {
        let size_bytes = content.size_estimate();
        Self {
            id: new_entity_id(),
            message_type,
            sender,
            recipients,
            content,
            priority: MessagePriority::Routine,
            security_level: SecurityLevel::Unclassified,
            size_bytes,
            timestamp: chrono::Utc::now(),
            delivery_requirements: DeliveryRequirements::default(),
        }
    }

    /// Set priority
    pub fn with_priority(mut self, priority: MessagePriority) -> Self {
        self.priority = priority;
        self
    }

    /// Set security level
    pub fn with_security_level(mut self, security_level: SecurityLevel) -> Self {
        self.security_level = security_level;
        self
    }

    /// Set delivery requirements
    pub fn with_delivery_requirements(mut self, requirements: DeliveryRequirements) -> Self {
        self.delivery_requirements = requirements;
        self
    }
}

/// Types of messages
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageType {
    /// Operational messages
    Operational(OperationalMessageType),
    /// Administrative messages
    Administrative(AdministrativeMessageType),
    /// Intelligence messages
    Intelligence(IntelligenceMessageType),
    /// Logistics messages
    Logistics(LogisticsMessageType),
    /// Emergency messages
    Emergency(EmergencyMessageType),
}

/// Operational message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum OperationalMessageType {
    Order,
    Report,
    Request,
    Acknowledgment,
    StatusUpdate,
    SituationReport,
    MissionUpdate,
}

/// Administrative message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AdministrativeMessageType {
    Personnel,
    Training,
    Maintenance,
    Finance,
    General,
}

/// Intelligence message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum IntelligenceMessageType {
    IntelligenceReport,
    ThreatWarning,
    TargetUpdate,
    CollectionRequest,
    AnalysisReport,
}

/// Logistics message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LogisticsMessageType {
    SupplyRequest,
    SupplyStatus,
    MaintenanceRequest,
    TransportRequest,
    InventoryUpdate,
}

/// Emergency message types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EmergencyMessageType {
    Distress,
    MedicalEmergency,
    SecurityAlert,
    EvacuationOrder,
    CasualtyReport,
}

/// Message content
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MessageContent {
    /// Plain text message
    Text(String),
    /// Structured data
    Structured(StructuredData),
    /// Binary data
    Binary(Vec<u8>),
    /// File attachment
    File(FileAttachment),
    /// Multimedia content
    Multimedia(MultimediaContent),
}

impl MessageContent {
    /// Estimate size in bytes
    pub fn size_estimate(&self) -> u32 {
        match self {
            MessageContent::Text(text) => text.len() as u32,
            MessageContent::Structured(data) => data.size_estimate(),
            MessageContent::Binary(data) => data.len() as u32,
            MessageContent::File(file) => file.size_bytes,
            MessageContent::Multimedia(media) => media.size_bytes,
        }
    }
}

/// Structured data content
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuredData {
    /// Data format
    pub format: DataFormat,
    /// Data fields
    pub fields: std::collections::HashMap<String, String>,
    /// Schema version
    pub schema_version: String,
}

impl StructuredData {
    /// Estimate size in bytes
    pub fn size_estimate(&self) -> u32 {
        let mut size = self.schema_version.len() as u32;
        for (key, value) in &self.fields {
            size += key.len() as u32 + value.len() as u32;
        }
        size
    }
}

/// File attachment
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileAttachment {
    /// File name
    pub filename: String,
    /// File type
    pub file_type: String,
    /// File size in bytes
    pub size_bytes: u32,
    /// File hash for integrity
    pub hash: String,
    /// File data (or reference)
    pub data: FileData,
}

/// File data representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FileData {
    /// Embedded data
    Embedded(Vec<u8>),
    /// Reference to external file
    Reference(String),
    /// URL to file
    URL(String),
}

/// Multimedia content
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultimediaContent {
    /// Media type
    pub media_type: MediaType,
    /// Size in bytes
    pub size_bytes: u32,
    /// Duration (for audio/video)
    pub duration_seconds: Option<u32>,
    /// Resolution (for images/video)
    pub resolution: Option<(u32, u32)>,
    /// Media data
    pub data: MediaData,
}

/// Media types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MediaType {
    Image,
    Audio,
    Video,
    Document,
}

/// Media data representation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MediaData {
    /// Embedded media
    Embedded(Vec<u8>),
    /// Streaming reference
    Stream(String),
    /// File reference
    File(String),
}

/// Message priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum MessagePriority {
    /// Routine priority
    Routine,
    /// Priority message
    Priority,
    /// Immediate priority
    Immediate,
    /// Flash priority (highest)
    Flash,
}

impl std::fmt::Display for MessagePriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessagePriority::Routine => write!(f, "Routine"),
            MessagePriority::Priority => write!(f, "Priority"),
            MessagePriority::Immediate => write!(f, "Immediate"),
            MessagePriority::Flash => write!(f, "Flash"),
        }
    }
}

/// Delivery requirements for messages
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryRequirements {
    /// Delivery confirmation required
    pub confirmation_required: bool,
    /// Maximum delivery time
    pub max_delivery_time: Option<crate::utils::time::TimeDuration>,
    /// Retry attempts
    pub max_retry_attempts: u32,
    /// Store and forward allowed
    pub store_and_forward: bool,
    /// Encryption required
    pub encryption_required: bool,
}

impl Default for DeliveryRequirements {
    fn default() -> Self {
        Self {
            confirmation_required: false,
            max_delivery_time: None,
            max_retry_attempts: 3,
            store_and_forward: true,
            encryption_required: false,
        }
    }
}

/// Message transmission status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessageStatus {
    /// Message identifier
    pub message_id: EntityId,
    /// Current status
    pub status: TransmissionStatus,
    /// Time sent
    pub sent_time: chrono::DateTime<chrono::Utc>,
    /// Estimated delivery time
    pub estimated_delivery: chrono::DateTime<chrono::Utc>,
    /// Delivery confirmation received
    pub delivery_confirmation: bool,
}

/// Transmission status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransmissionStatus {
    /// Queued for transmission
    Queued,
    /// Currently transmitting
    InTransit,
    /// Successfully delivered
    Delivered,
    /// Delivery failed
    Failed,
    /// Delivery confirmed by recipient
    Confirmed,
    /// Transmission cancelled
    Cancelled,
}
