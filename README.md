# VeyraMC

[日本語](README.ja.md)

[![CERTIFIED AI SLOP — PRO MAX](https://narusenia.github.io/ai-slop-badge/badges/ai-slop-deluxe-clean.svg)](https://github.com/narusenia/ai-slop-badge#4-deluxe-seal-clean)
[![CI](https://github.com/ReaQwQ/VeyraMC/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ReaQwQ/VeyraMC/actions/workflows/ci.yml)

VeyraMC is a lightweight Rust desktop app for managing and inspecting headless Minecraft: Java Edition clients.

## Development status

The current build opens a basic desktop window.

## Roadmap

- Connect to Java Edition 1.21 and 1.21.1, then add support for 1.20 through 1.20.6.
- Manage client sessions, send and receive chat, and inspect inventories and worlds.
- Add navigation, client utilities, and packet logs for troubleshooting.

[Implementation plan](docs/implementation-plan.md)

## Platform

Windows x64. Running the app requires an OpenGL-capable graphics driver.

## Build and run

Set up the [Windows toolchain](docs/development.md#environment-and-setup), then run these commands from the repository root:

```powershell
cargo build --locked
cargo run --locked
```

## Usage

Use VeyraMC only on servers you administer or in test environments where you have permission to run headless clients.

## Documentation

[Product specification](docs/product-specification.md) · [Protocol compatibility](docs/protocol-compatibility.md) · [Architecture](docs/architecture.md)

English and Japanese versions are available for each guide.

## Contributing

Bug reports and suggestions are welcome in [Issues](https://github.com/ReaQwQ/VeyraMC/issues). See the [contribution guide](CONTRIBUTING.md) before opening a pull request.

## Credits

See [Credits](docs/credits.md) for the banner’s source and license.
