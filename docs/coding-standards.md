# Rust Coding Standards

[日本語](coding-standards.ja.md)

Format Rust code with the repository's rustfmt configuration and follow the Rust Style Guide. Use the Rust API Guidelines for API naming, type design, and documentation. [Rust Style Guide](https://doc.rust-lang.org/style-guide/) · [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

## Naming, Organization, and Visibility

- Use `snake_case` for modules, functions, and variables, `UpperCamelCase` for types and traits, and `SCREAMING_SNAKE_CASE` for constants and statics. Name items for their purpose. Follow the ownership and cost conventions for `as_*`, `to_*`, and `into_*` conversions.
- Keep related types and behavior in the same feature module. Split modules when their responsibilities become distinct, and make dependencies easy to follow from the entry point. Keep items private by default and choose `pub(super)`, `pub(crate)`, or `pub` according to who needs access.
- Follow the [architecture](architecture.md) for the boundaries between UI, operations, networking, and storage. Share code when multiple callers need to preserve the same behavior and invariants. Avoid forwarding layers that only hide the operation and generic `utils` modules.

## Errors, Logging, and Documentation

- Return `Result` when the caller can act on the error. Preserve the underlying cause when adding context and distinguish recoverable failures from failures that must stop the operation. Handle input, I/O, and configuration errors explicitly. When an invariant or test warrants `expect`, state the expected condition in its message.
- Log the relevant error details once, at the boundary that handles the failure. Include operation names or safe identifiers, keeping credentials and production settings out of logs. When users can act on an error, show the cause and the available action in the UI.
- Write source comments and rustdoc in English. Explain constraints, invariants, and the reasons for decisions. Document how to use public APIs and describe their error, panic, and safety conditions where applicable.

## Async Work, Concurrency, and Resources

- Define who owns each task, connection, and file, and when it ends. Release handles through RAII. When explicit flushing or waiting for shutdown is needed, do so at a boundary that can handle the failure.
- Keep lock scopes short and release locks before `.await`. Follow the [architecture](architecture.md#feature-boundaries) for queues, cancellation, and stale results. Base parallelization, caching, and copy reduction on measurements.

## Lints, Unsafe Code, Dependencies, and Tests

- [Cargo.toml](../Cargo.toml) defines project-wide lint settings. Rust lints detect unhandled `must_use` results and `unsafe` code. Clippy detects `dbg!` and unsafe blocks without safety comments. See the [verification guide](development.md#verification) for the shared Clippy invocation.
- Use `unsafe` only when safe Rust cannot satisfy the constraints. Explain exceptions and lint suppressions in the code and keep them narrowly scoped. Put a `SAFETY:` comment immediately before an allowed unsafe block explaining how its preconditions are met. Document public unsafe APIs with a `# Safety` section.
- Add dependencies with the change that first uses them and enable only the required features. Evaluate candidates against the [technology criteria](technology.md#library-candidates-for-future-features) and review `Cargo.lock`.
- Test behavior visible to users or callers. Cover boundaries and regressions likely to recur, and control time, the network, and external state. Follow the [architecture](architecture.md#verifying-changes) for test placement and UI verification.
