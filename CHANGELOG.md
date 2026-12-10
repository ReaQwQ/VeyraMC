# Changelog

## Unreleased

### Added

- Minimal native window using Rust, egui / eframe, and Glow, with a shared development workflow for CLion, VS Code, and the CLI.
- Rust coding standards, Cargo lint settings, GitHub Actions checks, issue and PR templates, and Dependabot.
- Contribution, vulnerability reporting, repository workflow, and release guidance.
- Product specification, Minecraft Java Edition protocol compatibility, UI and application architecture, and an implementation plan.
- Local vanilla server setup and synthetic framing test cases for the initial Minecraft targets.

### Changed

- Added concise English and Japanese READMEs with a roadmap, usage guidance, and credits for the official Deluxe Seal (Clean) SVG.
- Distinguished the owner's direct push workflow from external contributors' PR, CI, and review requirements.
- Made English the repository default and paired the documentation, contribution guide, and security policy with Japanese versions.
- Made ordinary pushes and GitHub Actions verification part of owner-requested work.
- Moved window rendering to `src/ui/` and defined the UI-independent Core boundary within the single Cargo package.
- Defined the reference projects for UI, client management, and protocol design, and recorded the initial online authentication feasibility findings.
