//! Basic C4ISR simulation example
//! 
//! This example demonstrates how to create a simple military scenario
//! with command, communication, and intelligence systems.

use fmus_c4isr::prelude::*;
use fmus_c4isr::mission::MissionType;
use fmus_c4isr::utils::geography::Coordinate;
use fmus_c4isr::utils::time::TimeDuration;
use fmus_c4isr::utils::probability::Probability;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FMUS-C4ISR Basic Simulation Example");
    println!("===================================");

    // Create a brigade-level command system
    let brigade_command = CommandSystem::new("1st Brigade TOC")
        .with_echelon(EchelonLevel::Brigade)
        .with_capability(CommandCapability::battle_management())
        .with_capability(CommandCapability::mission_planning())
        .build();

    println!("✓ Created brigade command system: {}", brigade_command.name);

    // Create communication networks
    let voice_net = Network::new("Voice Net", NetworkType::Radio(RadioNetwork::default()));
    let data_net = Network::new("Data Net", NetworkType::Satellite(SatelliteNetwork::default()));

    let comm_system = CommunicationSystem::new("Brigade Communications")
        .with_capability(CommunicationCapability::Voice(VoiceCapability::default()))
        .with_capability(CommunicationCapability::Data(DataCapability::default()))
        .with_network(voice_net)
        .with_network(data_net)
        .build();

    println!("✓ Created communication system with {} networks", comm_system.networks.len());

    // Create intelligence system
    let mut intel_system = IntelligenceSystem::new("Brigade S2");
    intel_system.capabilities.push(IntelligenceCapability::HUMINT(HUMINTCapability {
        agent_networks: 3,
        coverage_areas: vec!["AO North".to_string(), "AO South".to_string()],
        collection_types: vec!["OPSEC".to_string(), "Morale".to_string()],
    }));
    intel_system.capabilities.push(IntelligenceCapability::SIGINT(SIGINTCapability {
        frequency_ranges: vec!["30-300 MHz".to_string(), "300-3000 MHz".to_string()],
        signal_types: vec!["Communications".to_string(), "Radar".to_string()],
        processing_power: 1000.0,
    }));

    println!("✓ Created intelligence system with {} capabilities", intel_system.capabilities.len());

    // Create surveillance system
    let mut surveillance_system = SurveillanceSystem::new("Perimeter Watch");
    surveillance_system.capabilities.push(SurveillanceCapability::AreaSurveillance(
        AreaSurveillanceCapability {
            coverage_area_km2: 50.0,
            resolution_meters: 2.0,
            update_rate_hz: 0.5,
        }
    ));

    println!("✓ Created surveillance system");

    // Create units
    let mut battalion = Unit::infantry_battalion("1-1 INF");
    let company_a = Unit::new("A Company", UnitType::Infantry, EchelonLevel::Company);
    let company_b = Unit::new("B Company", UnitType::Infantry, EchelonLevel::Company);
    
    battalion.add_subordinate(company_a.id);
    battalion.add_subordinate(company_b.id);

    println!("✓ Created {} with {} subordinate units", battalion.designation, battalion.subordinate_units.len());

    // Create command structure
    let command_structure = CommandStructure::new("Brigade", brigade_command);

    // Create forces
    let friendly_force = Force::friendly()
        .with_unit(battalion);

    // Create mission objectives
    let primary_objective = Objective::seize_terrain("Hill 456");
    let secondary_objective = Objective::seize_terrain("Enemy Strongpoint");

    // Create C4ISR plan
    let c4isr_plan = C4ISRPlan::new()
        .with_command_structure(command_structure)
        .with_communication_plan(CommunicationPlan::new()
            .with_primary_network(comm_system.networks[0].id));

    // Create the mission
    let mission = Mission::new(MissionType::Offensive)
        .with_objective(primary_objective)
        .with_objective(secondary_objective)
        .with_force(friendly_force)
        .with_c4isr_plan(c4isr_plan)
        .build();

    println!("✓ Created mission with {} objectives and {} forces", 
             mission.objectives.len(), mission.forces.len());

    // Create and run simulation
    println!("\nRunning simulation...");
    
    let simulation = Simulation::new(mission)
        .with_time_step(TimeDuration::minutes(5))
        .with_max_duration(TimeDuration::hours(12));

    let result = simulation.run();

    // Display results
    println!("\nSimulation Results:");
    println!("==================");
    println!("Success Probability: {:.1}%", result.success_probability() * 100.0);
    println!("Final State: {:?}", result.final_state);
    println!("Events Processed: {}", result.metrics.events_processed);
    println!("Execution Time: {}ms", result.metrics.execution_time_ms);
    println!("Performance Score: {:.2}", result.metrics.performance_score);

    // Test some utility functions
    println!("\nUtility Examples:");
    println!("================");
    
    let coord1 = Coordinate::new(45.0, -122.0);
    let coord2 = Coordinate::new(45.1, -122.1);
    let distance = coord1.distance_to(&coord2);
    println!("Distance between coordinates: {:.2} km", distance.as_kilometers());

    let probability = Probability::from_percentage(75.0);
    println!("Probability: {}%", probability.as_percentage());

    let duration = TimeDuration::hours(2);
    println!("Duration: {} minutes", duration.as_minutes());

    println!("\n✓ Simulation completed successfully!");

    Ok(())
}
