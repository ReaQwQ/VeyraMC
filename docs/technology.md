# Technology Choices

[日本語](technology.ja.md)

Research date: 2026-12-10. See the [ytm-rs research notes](ytm-rs.md) for findings from the reference implementation.

## Rust and Cargo

Use the stable [Rust 1.100.1](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) patch release and [Rust 2024 Edition](https://doc.rust-lang.org/edition-guide/rust-2024/index.html). eframe 0.38.0 requires Rust 1.95 or later. Pinning a stable patch release makes checks reproducible with the same compiler and tools and avoids nightly-specific changes. Review toolchain and lockfile changes and rerun the full check suite when updating. [rustup override order](https://rust-lang.github.io/rustup/overrides.html) · [eframe package information](https://docs.rs/crate/eframe/0.38.0)

Start with one binary package. Use Edition 2024's resolver 3 and build against the resolved versions with `Cargo.lock` and `--locked`. Consider a workspace when packages need independent use or build requirements warrant it. Use Cargo's standard profiles and measure optimizations if startup, idle CPU or memory, or distribution size becomes a problem. [Cargo dependency resolution](https://doc.rust-lang.org/cargo/reference/resolver.html) · [Cargo profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)

## GUI and Rendering

| Option | Decision |
| --- | --- |
| **egui / eframe 0.38** | Adopted. Immediate mode lets tools express UI and state in Rust, and eframe runs the window and event loop. The UI is rebuilt each frame, so move heavy work and large list scans out of that path. Use egui through eframe. Manage patch updates through the lockfile and review the changelog and API for 0.x minor updates. MIT or Apache-2.0. [Architecture](https://github.com/emilk/egui/blob/0.38.0/ARCHITECTURE.md) · [Release](https://github.com/emilk/egui/releases/tag/0.38.0) |
| iced | Its Elm-inspired messages and state transitions are explicit. Adopting its architecture takes onboarding effort and the specified toolkit is egui. MIT. [Official repository](https://github.com/iced-rs/iced) |
| Slint | Supports declarative UI in separate files. It requires a boundary between the UI and Rust, and distribution requires reviewing its licensing options, including those for embedded use. [Official repository](https://github.com/slint-ui/slint) |

Disable eframe's default features and select `glow` and `default_fonts`. Glow uses an OpenGL context and is sufficient for the 2D management UI, with a dependency on an available OpenGL driver. eframe's default wgpu supports multiple platform graphics APIs and brings additional backend and shader dependencies. If a problem is reproducible on target hardware, compare startup, memory, distribution size, and rendering stability on the same screen. Evaluate accessibility, clipboard, and Japanese font features and assets once the target UI and distribution terms are known. [eframe Cargo.toml](https://github.com/emilk/egui/blob/0.38.0/crates/eframe/Cargo.toml) · [glutin](https://docs.rs/glutin/0.32.3/glutin/) · [wgpu](https://github.com/gfx-rs/wgpu)

The initial comparison disabled defaults on eframe 0.38.0 and enabled `default_fonts` with one rendering feature at a time. On Windows x64, `cargo tree` showed 103 distinct crate versions for Glow and 143 for wgpu, excluding VeyraMC and including build dependencies. Runtime performance has yet to be measured.

## Library Candidates for Future Features

These are candidates with adoption criteria. The initial build uses eframe as its only direct runtime dependency.

| Area | Selection criteria |
| --- | --- |
| Networking and async | Standard threads and bounded channels can handle a few blocking operations. Consider Tokio for multiple connections, timeouts, or cancellation and enable only required features. For I/O-bound work, start with a current-thread runtime on a dedicated thread and measure whether more parallelism is needed. Compare reqwest and TLS backends once the HTTP API is known. Choose server management protocols according to target server requirements. [Tokio](https://docs.rs/tokio/latest/tokio/runtime/) · [reqwest](https://github.com/seanmonstar/reqwest) |
| Configuration and credentials | Consider Serde + TOML for human-editable settings and `directories::ProjectDirs` for OS-standard paths. JSON fits external specifications or mostly machine-generated data. Store credentials in OS credential storage and evaluate keyring's target-specific backend and failure behavior. [Serde](https://github.com/serde-rs/serde) · [toml](https://github.com/toml-rs/toml) · [directories](https://docs.rs/directories/latest/directories/) · [keyring](https://github.com/open-source-cooperative/keyring-rs) |
| Logging | Consider `log` + `env_logger` for simple diagnostics. Consider `tracing` + `tracing-subscriber` when async operations need IDs or spans. Configure sinks and filters at application startup. [env_logger](https://github.com/rust-cli/env_logger) · [tracing](https://github.com/tokio-rs/tracing) |
| Errors | Start with standard `Result` and dependency-provided types. Use typed errors at boundaries that distinguish recovery paths, with thiserror when formatting and conversion boilerplate grows. Consider anyhow if the top level needs to add context to heterogeneous errors. [thiserror](https://github.com/dtolnay/thiserror) · [anyhow](https://github.com/dtolnay/anyhow) |

Before adding a dependency, check the chosen version's MSRV, license, release and maintenance status, transitive dependencies, and native requirements for the target OS. Evaluate the actual feature set for TLS and credential storage because it changes dependencies and distribution requirements.

## Verification and Development Tools

Use rustfmt, Cargo Check, Clippy, standard libtest, and Cargo Build. CLion's Rust plugin and VS Code's rust-analyzer read the same Cargo manifest. Evaluate nextest when test count or parallelism warrants another tool, and cargo-deny when license and advisory policies need automation. Use `cargo tree --locked -e features` to inspect dependency changes. [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html) · [CLion](https://www.jetbrains.com/help/clion/rust-plugin.html) · [VS Code](https://code.visualstudio.com/docs/languages/rust) · [nextest](https://nexte.st/) · [cargo-deny](https://github.com/EmbarkStudios/cargo-deny)
