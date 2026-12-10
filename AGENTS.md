# VeyraMC Development Rules

- English is the primary repository language. Keep paired English and Japanese documents in sync within the same change and link both versions. Use English for agent instructions, changelog entries, issue and PR templates, commit messages, and source comments. Report work to the owner in Japanese. See the [language policy](docs/repository.md#language-policy).
- Use Cargo and `Cargo.lock` across CLI, IDE, and CI. Run `tools/verify.ps1` as described in [Development Guide](docs/development.md#verification).
- Keep blocking work off the UI event loop. Follow the [architecture](docs/architecture.md) and [Rust coding standards](docs/coding-standards.md). Record significant dependency or platform decisions in [Technology Choices](docs/technology.md).
- Keep credentials, production server configuration, user-specific paths, and local IDE settings out of commits. Record the source and license for third-party assets.
- For requests from ReaQwQ, review the staged diff and verification results and make an English Conventional Commit. A PR is optional for owner work. See the [owner workflow](docs/repository.md#owner-delivery-checklist).
- History rewrites, force pushes, tags, and releases require separate explicit instructions. Get the owner's final approval before any remote history rewrite. Follow the [release procedure](docs/release.md#release-procedure) for authorized releases.
