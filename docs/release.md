# Versioning and Releases

[日本語](release.ja.md)

## Versioning

`package.version` in `Cargo.toml` is the source of truth for the application version, in `MAJOR.MINOR.PATCH` format. From 1.0.0, bump MAJOR for incompatible changes to the public contract, MINOR for backward-compatible features, and PATCH for backward-compatible fixes. During `0.y.z` development, bump MINOR for new features or incompatible changes and PATCH for compatible fixes. Document the impact and migration steps for incompatible changes in the changelog. [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html)

Reserve tags for published releases and create one `vMAJOR.MINOR.PATCH` tag per release. Tag creation and publication require explicit authorization.

## Release Procedure

1. Set the release version in `Cargo.toml` and synchronize the lockfile with `cargo update --workspace`. Review the diff for unintended dependency updates. If the first release uses the current development version, confirm that number.
2. Move the entries being released in [CHANGELOG.md](../CHANGELOG.md) under `## MAJOR.MINOR.PATCH - YYYY-MM-DD` and keep `Unreleased` for future changes. Use the versioned section for the release notes.
3. Pass the [usual verification](development.md#verification) and CI. Run `cargo build --release --locked` at the release commit and verify that the resulting executable opens and exits on the target platform.
4. After the release change is on `main`, a maintainer with publication rights checks that the manifest, the application version in `Cargo.lock`, and the changelog heading agree. Create an annotated `vMAJOR.MINOR.PATCH` tag on that commit and publish the GitHub Release from that tag. Attach verified distribution builds when available.
5. Keep published tags and artifacts fixed. Publish a new version for corrections, with the appropriate version bump.
