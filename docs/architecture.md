# Architecture and Development Approach

[日本語](architecture.ja.md)

## Current Structure

`src/main.rs` initializes the application and starts eframe with the Glow renderer and native OS window decorations. `src/ui/` owns the current window contents. This exercises the event loop, OpenGL context, and initial egui rendering. Put static assets in `assets/` when needed. Use `tests/` for integration tests of behavior observable from outside the application.

## Feature Boundaries

Implement the [product specification](product-specification.md) in the existing single Cargo package. Defer a Cargo workspace or crate split until a concrete need arises. Keep startup configuration and component initialization in `src/main.rs`. Put egui and eframe presentation code in `src/ui/`, and put application operations, networking, game state, storage, and diagnostics in `src/core/` as they are implemented.

Within the application, dependencies flow from startup to UI and Core, and from UI to Core. Core types and operations must be independent of `src/ui/`, egui, and eframe. UI sends requests using Core types and converts Core results and read-only snapshots into presentation state. Add modules and directories with their first use, keeping types and functions concrete until a shared need emerges.

| Responsibility | Owned data and interfaces |
| --- | --- |
| UI | egui windows, pages, selections, search, draft input, and display snapshots. Send operation requests to the application layer and render results. [UI design](ui-design.md) |
| Application | Relationships between clients, servers, accounts, and profiles, plus session startup, shutdown, operation availability, and results. Wire components together at startup. Project game state for read-only use and keep I/O waits out of UI frames. |
| Networking | Sockets, connection state, authentication, framing, and version-specific decoding. Pass incoming data to game logic and translate game operations into packets appropriate for the current state. [Protocol compatibility](protocol-compatibility.md) |
| Game state | Session-local player, chunk, entity, inventory, chat, Navigation, and Utility state. Use types independent of egui and persistence formats. |
| Storage and diagnostics | Versioned settings I/O, integration with credential storage, log classification, and bounded retention. Supply the UI and exports only with data suitable for disclosure. |

## Reference Projects

| Project | Role in VeyraMC |
| --- | --- |
| [ytm-rs](ytm-rs.md) | Primary UI and UX reference for desktop layout, styling, shared widgets, motion, and window behavior. See the [UI design](ui-design.md). |
| [TrafficerMC](https://github.com/TrafficerMC/TrafficerMC) | Reference for organizing client and account management and exposing session controls. M1-02 uses explicit connection destinations and targets, per-client states, and explicit connect and disconnect actions within the [product scope](product-specification.md#purpose-and-scope). The nominated URL returned 404 during review. The archived project lineage documents the workflow and carries an MIT license. [Archived README](https://github.com/TrafficerMC-Development/TrafficerMC/blob/0de22b653b6f6db49600deaa1d23b56dd6cd4f0f/README.md) · [Archive license](https://github.com/TrafficerMC-Development/TrafficerMC/blob/0de22b653b6f6db49600deaa1d23b56dd6cd4f0f/LICENSE) |
| [Minecraft Console Client](https://github.com/MCCTeam/Minecraft-Console-Client) | Comparison for version boundaries and phase-specific packet handling. VeyraMC's protocol behavior and support claims follow the [protocol evidence and verification criteria](protocol-compatibility.md#implementation-approach). |

Implement the selected patterns independently in VeyraMC. If a third-party dependency or asset is proposed, verify the exact revision and applicable license terms before adoption. Record the source and required notices for material actually used in [Credits](credits.md).

## State and Concurrency

- Give each client a persistent ID independent of its account and display name. Assign a new session generation to that ID on reconnect. Requests carry the target ID, generation, and request ID. Recheck the generation, permission, connection phase, and required data just before sending. Return results per request and per client. Apply display updates in session emission order and discard updates and completions from older generations. For work that can finish out of order, such as pathfinding, check its input state when accepting the result.
- Give one task ownership of each session's networking and game state so it can order incoming data and local operations. Bound the operation queue and report when it is full. Stop and disconnect must work without waiting for the regular queue to drain. Coalesce frequently changing display values such as position. Keep connection results and operation failures visible when diagnostic logging backs up. Show missing or dropped counts in the feed.
- The first networking candidate is Tokio's current-thread runtime on a dedicated thread. This runs I/O and timers separately from the single UI event loop and keeps thread counts low for a few connections. Settle the runtime and dependency in the connection issue. Send pathfinding to a bounded worker to keep networking and UI responsive. Recheck the session, dimension, and path when accepting a result. Use load measurements to decide where else to isolate or parallelize work.
- At shutdown, stop accepting operations, cancel movement and Utility actions, and close sockets and workers. Wait for saves within a deadline and report unsaved data or failures. Reflect failures in the affected client's state. Keep waits off the UI thread and require a new request for operations interrupted by a disconnect.

## Game State

- **World** retains the current dimension and received chunks. Invalidate data when chunks update or unload and when the dimension changes. Scope entity IDs to the session and dimension. Distinguish a player's profile from their in-world entity. The simplified map reads summaries for the visible area and marks unreceived areas as unknown.
- **Inventory** interprets container IDs, state IDs, slot order, and update types by version. Combine the initial snapshot with incremental changes. Discard window state on close and keep late updates from reopening the view. Confirm equipment changes initiated by Utility only after an authoritative server update. The product scope covers inventory viewing and excludes manual dragging.
- **Chat** retains a common component model for display and formatting and selectively stores the source representation under the diagnostics policy. Use a safe fallback for unresolved translation keys. Show clickEvent and hoverEvent for inspection, keeping commands and external links in received messages inert. See [Authentication and Server Policy](protocol-compatibility.md#authentication-and-server-policy) for sending and signing.
- **Navigation** finds walkable routes through loaded terrain. The initial candidate is A* with bounds on search area and compute. Determine footing, headroom, collision shapes, and elevation changes from world state and movement rules. Exclude areas whose walkability is unknown. Distinguish an unreachable destination in known terrain from an incomplete search caused by missing data or a depleted compute budget. Respect block updates and server position corrections during movement. Stop or replan within bounds if a path becomes invalid. Reach the destination without directly setting the position.

## Utility

Give built-in modules IDs and categories. Use a shared list and running-state display, keeping settings inputs and prerequisites with each feature. Separate a client's saved preferences from what is active in its current session. Loading a profile or reconnecting requires explicit user intent before starting automation.

Distinguish disabled, waiting, running, stopped by a conflict, and failed states. Resolve exclusive operations such as movement, stance, item use, and equipment in one place per client. Prioritize explicit stop requests. Pause or stop automation that conflicts with manual operations or MoveCoords and show the reason. Present incompatible settings before applying them to prevent silent overrides. AutoRespawn requires the player to be dead. MobDefense requires an authorized environment and a hostile mob, with players excluded. HealthAlert and DeathLogger produce observational events. Test with fixed scheduling order and verify suppression of duplicate actions and inactivity after stop.

## Storage and Diagnostics

| Data | Storage and recovery |
| --- | --- |
| Settings, windows, servers, clients, account references, Utility, and Profiles | Save schema-versioned data in the OS application directory. Serde + TOML and `ProjectDirs` are candidates. Write a temporary file in the same directory and replace the original after validation. Test replacement and failure recovery on Windows. Preserve corrupted originals and open with safe defaults or in read-only mode. Protect unknown schema versions from being overwritten by older versions. |
| Credentials | Windows credential storage is the candidate. Keep only account references and necessary display data in settings. Report storage failures and avoid a silent plaintext fallback. On removal, handle the session and stored credentials, and report the result. |
| Import and export | Profile exchange covers Utility settings and the schema version. Validate size, value ranges, references, and naming conflicts before saving. Reject unknown versions or invalid values before applying changes. Exclude credentials and sensitive connection information. Diagnostic exports require an explicit action. |
| History and caches | Discard chunks and entities on session end or dimension change. Bound process-wide diagnostic history and drop the oldest entries first. Cap bytes where record sizes affect memory use, and add per-client limits if one client can crowd out others. Set limits using the [measurement and acceptance criteria](implementation-plan.md#measurement-and-acceptance-criteria). |

Packet Log starts with recording off. For sessions explicitly selected for recording, retain metadata such as time, direction, type, and size, plus sanitized decoded results. Permit Raw / Hex only for reviewed types and uses. At collection, omit authentication data, keys, tokens, and unknown or unclassified payloads. Apply the same classification and masking when displaying, copying, or exporting content, identifiers, or server information. Mark content as omitted when redaction prevents preserving the original bytes. Raw capture of every packet would provide more detail and retain secrets, so capture is limited to reviewed data.

Console searches structured levels, operations, and client information. Developer Inspector reads snapshots. Profiler samples process CPU and memory less frequently than display refresh and aggregates UI and background timings in bounded time series. Measure its own overhead.

## Verifying Changes

Place behavior unit tests close to the code. Use local protocol-boundary tests for successful and failed networking behavior. Keep routine tests independent of real servers and their credentials. For startup or rendering changes, check window startup, display, and shutdown on the target OS. Compare performance before and after with the OS, GPU, window conditions, and data volume held constant.

Record the reason and reconsideration criteria for longer-term decisions about dependencies, supported operating systems, or rendering in [Technology Choices](technology.md).
