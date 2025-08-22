//! # FMUS-C4ISR: Command, Control, Communications, Computers, Intelligence, Surveillance, and Reconnaissance
//!
//! A comprehensive Rust library for modeling C4ISR systems and capabilities.
//! This library provides a robust foundation for simulation, analysis, and training
//! in modern military operations across all domains.
//!
//! ## Core Philosophy
//!
//! - **Human-oriented**: Intuitive APIs that match human understanding of C4ISR concepts
//! - **Great DX**: Consistent patterns, comprehensive documentation, helpful errors
//! - **Terse/brief API**: Minimize boilerplate while maintaining clarity
//! - **Memorable**: Naming conventions that are easy to recall and understand
//! - **Scalable**: From small tactical units to theater-wide operations
//! - **Modular**: Components that can be used independently or integrated seamlessly
//!
//! ## Quick Start
//!
//! ```rust
//! use fmus_c4isr::prelude::*;
//! use fmus_c4isr::mission::MissionType;
//!
//! // Create a command system
//! let command_system = CommandSystem::new("Brigade TOC")
//!     .with_echelon(EchelonLevel::Brigade)
//!     .with_capability(CommandCapability::battle_management())
//!     .build();
//!
//! // Create a communication network
//! let voice_net = Network::new("Command Net", NetworkType::Radio(RadioNetwork::default()));
//!
//! // Create a command structure
//! let command_structure = CommandStructure::new("Brigade", command_system);
//!
//! // Plan a mission
//! let mission = Mission::new(MissionType::Offensive)
//!     .with_objective(Objective::seize_terrain("Hill 123"))
//!     .with_c4isr_plan(C4ISRPlan::new()
//!         .with_command_structure(command_structure))
//!     .build();
//! ```

#![warn(missing_docs)]
#![warn(clippy::all)]
#![allow(clippy::module_inception)]

pub mod command;
pub mod communication;
pub mod computer;
pub mod intelligence;
pub mod surveillance;
pub mod reconnaissance;
pub mod integration;
pub mod mission;
pub mod simulation;
pub mod utils;
pub mod error;

/// Core traits and types used throughout the library
pub mod core {
    pub use crate::error::*;
    pub use crate::utils::*;
}

/// Convenient re-exports for common usage
pub mod prelude {
    pub use crate::command::*;
    pub use crate::communication::*;
    pub use crate::computer::*;
    pub use crate::intelligence::*;
    pub use crate::surveillance::*;
    pub use crate::reconnaissance::*;
    pub use crate::integration::*;
    pub use crate::mission::*;
    pub use crate::simulation::*;
    pub use crate::core::*;
}

// Re-export commonly used external types
pub use chrono::{DateTime, Utc};
pub use uuid::Uuid;
