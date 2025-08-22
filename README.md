# fmus-c4isr

A Rust library for modeling Command, Control, Communications, Computers, Intelligence, Surveillance, and Reconnaissance (C4ISR) systems and capabilities.

## Overview

`fmus-c4isr` provides a robust foundation for simulation, analysis, and training in modern military operations across all domains. It models the complete C4ISR stack from tactical command posts to theater-level intelligence fusion centers.

## Key Features

- **Command and Control**: Model command structures, decision cycles, and battle management systems
- **Communications**: Simulate tactical networks, communication terminals, and message formats
- **Intelligence**: Model collection, processing, analysis, and dissemination of intelligence
- **Surveillance**: Simulate persistent monitoring systems across all domains
- **Reconnaissance**: Model tactical, operational, and strategic reconnaissance capabilities
- **Integration**: Create common operating pictures and cross-domain solutions

## Use Cases

- Military simulation and training
- C4ISR system design and evaluation
- Mission planning and rehearsal
- Operational analysis
- Interoperability testing
- Concept development and experimentation

## Getting Started

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-c4isr = "1.0.0"
```

### Basic Example

```rust
use fmus_c4isr::prelude::*;
use fmus_c4isr::mission::MissionType;

// Create a command system
let command_system = CommandSystem::new("Brigade TOC")
    .with_echelon(EchelonLevel::Brigade)
    .with_capability(CommandCapability::battle_management())
    .build();

// Create a communication network
let voice_net = Network::new("Command Net", NetworkType::Radio(RadioNetwork::default()));

// Create a command structure
let command_structure = CommandStructure::new("Brigade", command_system);

// Plan a mission
let mission = Mission::new(MissionType::Offensive)
    .with_objective(Objective::seize_terrain("Hill 123"))
    .with_c4isr_plan(C4ISRPlan::new()
        .with_command_structure(command_structure))
    .build();

// Run simulation
let simulation = Simulation::new(mission)
    .with_time_step(TimeDuration::minutes(1))
    .with_max_duration(TimeDuration::hours(24));

let result = simulation.run();
println!("Mission success probability: {:.1}%", result.success_probability() * 100.0);
```

## Testing

Run the test suite:

```bash
cargo test
```

Run with output:

```bash
cargo test -- --nocapture
```

## Documentation

Run `cargo doc --open` to view the full API documentation.

See the `tests/integration_test.rs` file for comprehensive examples of library usage.

## Integration

`fmus-c4isr` is designed to integrate seamlessly with other libraries in the FMUS ecosystem:

- **fmus-ewarfare**: Model electronic warfare effects on C4ISR systems
- **fmus-weapons**: Integrate targeting and effects with C4ISR networks
- **fmus-radar**: Connect radar systems into surveillance networks
- **fmus-jets**: Model airborne C4ISR platforms and capabilities

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Contributing

Contributions are welcome! Please see our [contributing guidelines](CONTRIBUTING.md) for details.
