//! Integration tests for FMUS-C4ISR library

use fmus_c4isr::prelude::*;
use fmus_c4isr::utils::geography::{Coordinate, Area};
use fmus_c4isr::utils::units::{Distance, Speed, Frequency, Bandwidth};
use fmus_c4isr::utils::probability::{Probability, Reliability};
use fmus_c4isr::utils::time::{TimeDuration, TimeWindow, TimeWindowType};
use fmus_c4isr::mission::MissionType;

#[test]
fn test_command_system_creation() {
    let command_system = CommandSystem::new("Brigade TOC")
        .with_echelon(EchelonLevel::Brigade)
        .with_capability(CommandCapability::battle_management())
        .with_capability(CommandCapability::mission_planning())
        .build();

    assert_eq!(command_system.name, "Brigade TOC");
    assert_eq!(command_system.echelon, EchelonLevel::Brigade);
    assert_eq!(command_system.capabilities.len(), 2);
    assert!(command_system.is_operational());
}

#[test]
fn test_communication_network_creation() {
    let network = Network::new("Command Net", NetworkType::Radio(RadioNetwork::default()));
    
    assert_eq!(network.name, "Command Net");
    assert!(network.is_operational());
    assert!(matches!(network.network_type, NetworkType::Radio(_)));
}

#[test]
fn test_unit_creation_and_relationships() {
    let mut battalion = Unit::infantry_battalion("1-1 INF");
    let company = Unit::new("A Company", UnitType::Infantry, EchelonLevel::Company);
    
    battalion.add_subordinate(company.id);
    
    assert_eq!(battalion.designation, "1-1 INF");
    assert_eq!(battalion.unit_type, UnitType::Infantry);
    assert_eq!(battalion.echelon, EchelonLevel::Battalion);
    assert_eq!(battalion.subordinate_units.len(), 1);
    assert!(battalion.is_combat_ready());
}

#[test]
fn test_command_post_operations() {
    let mut toc = CommandPost::tactical_operations_center(
        "Brigade TOC",
        Coordinate::new(45.0, -122.0)
    );
    
    assert_eq!(toc.name, "Brigade TOC");
    assert!(toc.is_operational());
    assert!(toc.is_mobile()); // TOC is mobile according to the default implementation
    
    // Add personnel
    toc.add_personnel(25).unwrap();
    assert_eq!(toc.current_personnel, 25);
    assert!(!toc.is_overcrowded());
}

#[test]
fn test_mission_planning() {
    let objective = Objective::seize_terrain("Hill 123");
    let force = Force::friendly()
        .with_unit(Unit::infantry_battalion("1-1 INF"));
    
    let mission = Mission::new(MissionType::Offensive)
        .with_objective(objective)
        .with_force(force)
        .with_c4isr_plan(C4ISRPlan::new())
        .build();
    
    assert!(matches!(mission.mission_type, MissionType::Offensive));
    assert_eq!(mission.objectives.len(), 1);
    assert_eq!(mission.forces.len(), 1);
}

#[test]
fn test_decision_cycle() {
    let mut decision_cycle = DecisionCycle::ooda_loop(TimeDuration::minutes(30));
    let situation = Situation::default();
    let capabilities = vec![CommandCapability::battle_management()];
    
    let decision = decision_cycle.execute(&situation, &capabilities).unwrap();
    
    assert!(matches!(decision.decision_type, DecisionType::Operational));
    assert!(!decision.description.is_empty());
}

#[test]
fn test_communication_system() {
    let mut comm_system = CommunicationSystem::new("Brigade Comms")
        .with_capability(CommunicationCapability::Voice(VoiceCapability::default()))
        .with_network(Network::new("Voice Net", NetworkType::Radio(RadioNetwork::default())))
        .build();
    
    assert_eq!(comm_system.name, "Brigade Comms");
    assert!(comm_system.is_operational());
    assert_eq!(comm_system.networks.len(), 1);
    
    // Test communication establishment
    let mut other_system = CommunicationSystem::new("Company Comms")
        .with_network(Network::new("Voice Net 2", NetworkType::Radio(RadioNetwork::default())))
        .build();
    
    let link_result = comm_system.establish_communication(&mut other_system);
    assert!(link_result.is_ok());
}

#[test]
fn test_surveillance_system() {
    let mut surveillance = SurveillanceSystem::new("Perimeter Watch");
    surveillance.capabilities.push(SurveillanceCapability::AreaSurveillance(
        AreaSurveillanceCapability {
            coverage_area_km2: 100.0,
            resolution_meters: 1.0,
            update_rate_hz: 1.0,
        }
    ));

    assert_eq!(surveillance.name, "Perimeter Watch");
    assert_eq!(surveillance.capabilities.len(), 1);
}

#[test]
fn test_intelligence_system() {
    let mut intel_system = IntelligenceSystem::new("Brigade S2");
    intel_system.capabilities.push(IntelligenceCapability::HUMINT(HUMINTCapability {
        agent_networks: 5,
        coverage_areas: vec!["AO North".to_string(), "AO South".to_string()],
        collection_types: vec!["OPSEC".to_string(), "Morale".to_string()],
    }));

    assert_eq!(intel_system.name, "Brigade S2");
    assert_eq!(intel_system.capabilities.len(), 1);
}

#[test]
fn test_simulation_execution() {
    let mission = Mission::new(MissionType::Offensive)
        .with_objective(Objective::seize_terrain("Objective Alpha"))
        .with_force(Force::friendly()
            .with_unit(Unit::infantry_battalion("1-1 INF")))
        .build();
    
    let simulation = Simulation::new(mission)
        .with_time_step(TimeDuration::minutes(1))
        .with_max_duration(TimeDuration::hours(24));
    
    let result = simulation.run();
    
    assert!(result.success_probability() >= 0.0 && result.success_probability() <= 1.0);
    assert!(matches!(result.final_state, SimulationState::Completed));
}

#[test]
fn test_geographic_utilities() {
    let coord1 = Coordinate::new(45.0, -122.0);
    let coord2 = Coordinate::new(45.1, -122.1);
    
    let distance = coord1.distance_to(&coord2);
    let bearing = coord1.bearing_to(&coord2);
    
    assert!(distance.as_kilometers() > 0.0);
    assert!(bearing >= 0.0 && bearing < 360.0);
    
    // Test area creation
    let area = Area::circle(
        "Test Area".to_string(),
        coord1,
        Distance::kilometers(5.0)
    );
    
    assert_eq!(area.name, "Test Area");
    assert!(area.contains(&coord1));
}

#[test]
fn test_probability_utilities() {
    let prob = Probability::from_percentage(75.0);
    assert_eq!(prob.as_percentage(), 75.0);
    
    let complement = prob.complement();
    assert_eq!(complement.as_percentage(), 25.0);
    
    let reliability = Reliability::new(1000.0, 2.0);
    let availability = reliability.availability();
    assert!(availability.value() > 0.99);
}

#[test]
fn test_time_utilities() {
    let duration = TimeDuration::hours(2);
    assert_eq!(duration.as_minutes(), 120);
    
    let window = TimeWindow::from_duration(
        chrono::Utc::now(),
        TimeDuration::hours(4),
        TimeWindowType::Execution
    );
    
    assert_eq!(window.duration().as_hours(), 4);
}

#[test]
fn test_units_and_measurements() {
    let distance = Distance::kilometers(10.0);
    assert_eq!(distance.as_meters(), 10000.0);
    
    let speed = Speed::kilometers_per_hour(60.0);
    assert!((speed.as_meters_per_second() - 16.67).abs() < 0.1);
    
    let frequency = Frequency::megahertz(150.0);
    assert_eq!(frequency.as_hertz(), 150_000_000.0);
    
    let bandwidth = Bandwidth::megabits_per_second(10);
    assert_eq!(bandwidth.as_kilobits_per_second(), 10_000);
}

#[test]
fn test_effectiveness_ratings() {
    let rating = EffectivenessRating::new(0.85);
    assert_eq!(rating.value(), 0.85);
    assert_eq!(rating.as_percentage(), 85.0);
    
    let other_rating = EffectivenessRating::new(0.90);
    let combined_value = (rating.value() + other_rating.value()) / 2.0;
    assert!(combined_value > 0.85); // Should be average of the two
}


