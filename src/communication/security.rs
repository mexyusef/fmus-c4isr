//! Communication security features

use super::*;
use crate::utils::*;
use serde::{Deserialize, Serialize};

/// Security features for communication systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SecurityFeature {
    Encryption(EncryptionFeature),
    Authentication(AuthenticationFeature),
    AccessControl(AccessControlFeature),
    AntiJam(AntiJamFeature),
    LPI(LPIFeature), // Low Probability of Intercept
    LPD(LPDFeature), // Low Probability of Detection
}

/// Encryption security feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncryptionFeature {
    /// Encryption algorithm
    pub algorithm: EncryptionAlgorithm,
    /// Key length in bits
    pub key_length: u32,
    /// Key management system
    pub key_management: KeyManagement,
    /// Encryption strength
    pub strength: EncryptionStrength,
}

impl Default for EncryptionFeature {
    fn default() -> Self {
        Self {
            algorithm: EncryptionAlgorithm::AES,
            key_length: 256,
            key_management: KeyManagement::Manual,
            strength: EncryptionStrength::Strong,
        }
    }
}

/// Authentication security feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthenticationFeature {
    /// Authentication method
    pub method: AuthenticationMethod,
    /// Certificate authority
    pub certificate_authority: Option<String>,
    /// Authentication strength
    pub strength: AuthenticationStrength,
}

impl Default for AuthenticationFeature {
    fn default() -> Self {
        Self {
            method: AuthenticationMethod::Certificate,
            certificate_authority: Some("DoD PKI".to_string()),
            strength: AuthenticationStrength::Strong,
        }
    }
}

/// Access control security feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessControlFeature {
    /// Access control model
    pub model: AccessControlModel,
    /// Security clearance required
    pub required_clearance: SecurityLevel,
    /// Role-based permissions
    pub role_permissions: Vec<RolePermission>,
}

impl Default for AccessControlFeature {
    fn default() -> Self {
        Self {
            model: AccessControlModel::RBAC,
            required_clearance: SecurityLevel::Secret,
            role_permissions: Vec::new(),
        }
    }
}

/// Anti-jamming security feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AntiJamFeature {
    /// Anti-jam technique
    pub technique: AntiJamTechnique,
    /// Effectiveness rating
    pub effectiveness: EffectivenessRating,
    /// Frequency agility
    pub frequency_agility: bool,
}

impl Default for AntiJamFeature {
    fn default() -> Self {
        Self {
            technique: AntiJamTechnique::FrequencyHopping,
            effectiveness: EffectivenessRating::new(0.8),
            frequency_agility: true,
        }
    }
}

/// Low Probability of Intercept feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LPIFeature {
    /// LPI technique
    pub technique: LPITechnique,
    /// Detection probability
    pub detection_probability: crate::utils::probability::Probability,
    /// Signal spreading factor
    pub spreading_factor: f64,
}

impl Default for LPIFeature {
    fn default() -> Self {
        Self {
            technique: LPITechnique::SpreadSpectrum,
            detection_probability: crate::utils::probability::Probability::new(0.1),
            spreading_factor: 100.0,
        }
    }
}

/// Low Probability of Detection feature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LPDFeature {
    /// LPD technique
    pub technique: LPDTechnique,
    /// Detection range reduction factor
    pub range_reduction_factor: f64,
    /// Burst transmission
    pub burst_transmission: bool,
}

impl Default for LPDFeature {
    fn default() -> Self {
        Self {
            technique: LPDTechnique::LowPower,
            range_reduction_factor: 0.5,
            burst_transmission: true,
        }
    }
}

// Supporting enums and types

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EncryptionAlgorithm {
    AES,
    DES,
    TripleDES,
    RSA,
    ECC,
    ChaCha20,
    Blowfish,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum KeyManagement {
    Manual,
    Automatic,
    PKI,
    KMI, // Key Management Infrastructure
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EncryptionStrength {
    Weak,
    Moderate,
    Strong,
    VeryStrong,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AuthenticationMethod {
    Password,
    Certificate,
    Biometric,
    TwoFactor,
    SmartCard,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AuthenticationStrength {
    Weak,
    Moderate,
    Strong,
    VeryStrong,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AccessControlModel {
    DAC, // Discretionary Access Control
    MAC, // Mandatory Access Control
    RBAC, // Role-Based Access Control
    ABAC, // Attribute-Based Access Control
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RolePermission {
    /// Role name
    pub role: String,
    /// Permissions granted
    pub permissions: Vec<Permission>,
    /// Security clearance required
    pub required_clearance: SecurityLevel,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Permission {
    Read,
    Write,
    Execute,
    Delete,
    Admin,
    Custom(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AntiJamTechnique {
    FrequencyHopping,
    DirectSequence,
    TimeHopping,
    Adaptive,
    Nulling,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LPITechnique {
    SpreadSpectrum,
    FrequencyHopping,
    BurstTransmission,
    Beamforming,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LPDTechnique {
    LowPower,
    Directional,
    BurstTransmission,
    FrequencyAgility,
}
