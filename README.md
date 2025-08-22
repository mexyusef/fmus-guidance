# fmus-guidance

A Rust library for modeling, simulating, and prototyping guidance systems for various guided platforms.

## Overview

`fmus-guidance` serves as the "brain and eyes" of modern munitions, combining guidance algorithms, sensor management, and decision-making systems. This library provides a complete suite of tools for modeling, simulating, and analyzing guidance systems across multiple platforms:

- Missiles (AAM, SAM, BGM, ATGM)
- Bombs (smart bombs, glide bombs)
- Torpedoes
- Rockets (guided, semi-guided)
- Drones / loitering munitions
- Artillery shells (e.g., Excalibur)

## Features

- **Rich Type System**: Comprehensive modeling of guidance technologies
- **Multi-stage Guidance**: Support for launch, mid-course, and terminal guidance phases
- **Sensor Fusion**: Combine data from multiple sensors with configurable fusion algorithms
- **Performance Modeling**: Accuracy, seeker capabilities, countermeasure resistance
- **Simulation Engine**: Analyze guidance performance against moving targets
- **Presets Library**: Well-known guidance systems ready to use
- **Interoperability**: Integration with other fmus-* modules

## Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-guidance = "1.0.0"
```

## Quick Start

```rust
use fmus_guidance::prelude::*;

// Get a preset guidance system
let amraam = guidance::get("aim-120");

// Access its properties
let terminal_range = amraam.terminal().range();
let hit_prob = amraam.performance().accuracy().hit_probability();

// Create a target
let target = Target::builder()
    .position(Vector3::new(10_000.0, 5_000.0, 1_000.0))
    .velocity(Vector3::new(-200.0, 0.0, 0.0))
    .signature(Signature::radar(10.0))
    .build();

// Run a simulation
let result = amraam.simulate()
    .against(target)
    .in_environment(Environment::standard())
    .run();

println!("Hit probability: {:.2}%", result.hit_probability() * 100.0);
```

## Creating Custom Guidance Systems

```rust
// Create a custom guidance system
let custom_system = GuidanceSystem::builder()
    .name("Advanced Multi-Mode Missile")
    .code("AMMM-1")
    .type_class(GuidanceTypeClass::Missile)
    .origin(Country::USA)
    .manufacturer(Manufacturer::Raytheon)
    // Build a multi-stage guidance profile
    .add_stage(
        GuidanceStage::builder()
            .stage_type(StageType::Launch)
            .guidance_type(GuidanceType::Inertial(
                InertialSystem::INS(INSSpecification::high_precision())
            ))
            .build()
    )
    // Add more stages...
    .build();

// Register the new system
guidance::registry().register(custom_system);
```

## Documentation

For detailed documentation, see:
- [User Guide](https://docs.rs/fmus-guidance/latest/fmus_guidance/guide/)
- [API Reference](https://docs.rs/fmus-guidance/latest/fmus_guidance/)
- [Examples](https://github.com/mexyusef/fmus-guidance/tree/main/examples)

## License

Licensed under MIT. 