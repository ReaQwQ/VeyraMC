# Implementation Plan

[日本語](implementation-plan.ja.md)

The [product specification](product-specification.md) defines the requirements. Each table row is an issue candidate, with an ID used only within this plan. The suggested splits identify independently verifiable units of work. Follow the [repository workflow](repository.md) for issues and PRs. P0 covers prerequisites and initial support, P1 is expansion, and P2 is future evaluation.

## M0 — Test Environment and External Dependencies

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M0-01 Local interoperability test conditions | P0, none | Follow the [local vanilla server test procedure](development.md#local-vanilla-server-tests) to reproduce each target server independently. Use its authentication conditions and synthetic fixture cases to prepare and record the initial interoperability tests. |
| M0-02 Official authentication feasibility | P0, none | Record whether VeyraMC can register, the usage terms, candidate authentication libraries, and test account requirements. Define connection, refresh, and revocation tests without borrowing another application's ID. Split the work into checking eligibility and evaluating implementation candidates. |

**Exit criteria** — Document reproducible local environments for both versions and the known eligibility or open conditions for online authentication. Synthetic and local tests can proceed while approval is pending. Mark online connectivity as supported only after M1-03.

See [authentication and server policy](protocol-compatibility.md#authentication-and-server-policy) for the M0-02 findings and the remaining approval work.

## M1 — Basic 767 Connectivity and UI

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M1-01 Connect and initialize 767 | P0, M0-01 | Handle frame limits, short reads, compression, Configuration and reconfiguration, registries, initial Play, Keep Alive, and disconnects. Split synthetic framing and transition tests from isolated interoperability tests on both versions. Verify wrong versions, malformed inputs, refusals, timeouts, and stopped operations during reconfiguration. |
| M1-02 Session management and basic controls | P0, M1-01 | Provide the basic Servers and Clients flows, connection totals in Overview, and the initial Sidebar, Inspector, and Activity Panel. Verify registration, connection, disconnection and its reason, and rejection of results from older session generations. M3-05 handles persistence. Split session management and display from selection and keyboard tests. |
| M1-03 Accounts and online authentication | P0, eligibility confirmed in M0-02, M1-01, M1-02 | Add, edit, and delete accounts, show authentication state, and store credentials. On both versions, check encrypted online joins, expiration, revocation, and state after deletion. Split storage and account management from authentication and connectivity. Verify credentials stay out of diagnostic views, logs, and exports. |

**Exit criteria** — Launch, connect, display state, disconnect, and exit with both versions. Verify one failed client leaves other clients operable. If official online connectivity in M1-03 is unverified, mark M1 as partial and proceed with work independent of M1-03.

For M1-01, follow the [protocol evidence requirements](protocol-compatibility.md#implementation-approach). In M1-02, establish the shared styles while building Servers and Clients and apply the [selection and action rules](ui-design.md#selection-and-actions) to both pages. M4-01 is where the [UI acceptance checks](ui-design.md#windows-and-rendering) cover both themes, motion, and Windows behavior.

## M2 — Workspace and Diagnostics

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M2-01 Player state and Inventory | P0, M1-01, M1-02 | Surface HP and related player state in Clients. Verify synchronization of slots, stacks, equipment, and windows. Split player state from container support. Check window changes and stale updates. |
| M2-02 Chat and Text Components | P0, M1-01, M1-02. Real-environment sending and signing verification depends on M1-03 | Support receiving, styling, details, search, input history, and chat and command sends. Split receive and inspection from sending. For connections where policy blocks sending, verify the UI explains why. |
| M2-03 World and Developer Inspector | P0, M1-01, M1-02 | Synchronize chunks, blocks, dimensions, entities, and players, with a simplified visualization and internal inspection. Split state sync from read-only views. Verify unloads, dimension changes, and unreceived areas. |
| M2-04 Packet Log and Console | P0, M1-01, M1-02 | Bound retention and add start and stop controls, classification and redaction, search, safe copying, and export. Split the diagnostic data boundary from individual views. Verify retention limits and ensure synthetic secrets are absent from every output path. |

**Exit criteria** — Observed data agrees with server state on both versions, and the UI distinguishes missing, unverified, and unsupported data. Verify Chat send and receive conditions with real authentication and reproduce tests for log growth and raw-data leaks.

## M3 — Navigation, Utility, and Settings

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M3-01 MoveCoords | P0, M2-03 | Search, preview, follow, and cancel normal walking routes in loaded areas. Split planning and preview from execution and replanning. Use fixed maps and official servers to verify obstacles, unreceived terrain, unreachable destinations, corrections, and cancellation. |
| M3-02 Utility management and observation modules | P0, M2-01 | Provide categories, search, favorites, settings and their results, active state, conflict handling, HealthAlert, and DeathLogger. Split the shared list and settings from read-only modules. Check session generations, invalid settings, and disable behavior. |
| M3-03 Movement utilities | P0, M3-01, M3-02 | Add AutoJump, Sprint, and Sneak. Verify conflicts with MoveCoords, incompatible stances, and stopping on disconnect or disable. |
| M3-04 Survival and Player utilities with actions | P0, M3-02, M2-01, M2-03 | Add AutoRespawn, AutoEat, AutoEquip, AutoTool, and MobDefense. Split respawn and eating, equipment and tools, and MobDefense. Verify server rejection, unavailable items, conflicts, and that MobDefense excludes players. |
| M3-05 Profiles and Settings | P0, M3-02 | Persist client registrations, server profiles, authorized-environment identifiers and connection history, and app settings. Edit and remove destinations. Duplicate, edit, remove, apply, import, and export Utility profiles. M4-01 applies Appearance and Keybindings in the UI. Split persistence and migration from management screens. Verify restores, removal of references, corruption, unknown versions, write failures, and exclusion of credentials. |

**Exit criteria** — Verify that each feature applies per client and that persistence, restoration, conflict and error reporting, and stopping work in the target environment. Test movement and Utility only in authorized local environments.

## M4 — Windows UI and Initial Support Acceptance

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M4-01 Window and UI completion | P0, M1-02, M3-05 | Verify themes, accents, keybindings, shared components, DPI, custom title bar, window state, collapsible panels, and multi-select during search. Test different detail and operation targets and selection changes during confirmation. Split styles and interactions from Windows window integration. [UI design](ui-design.md) |
| M4-02 Profiler and baseline measurements | P0, M2-04, M3-01 | Verify CPU, memory, frame and background timings, summaries in the Status Bar and Overview, and profiler overhead. Split sampling from display and baseline measurement. |
| M4-03 End-to-end tests on both initial versions | P0, M1-03, M2-02, M3-03, M3-04, M4-01, M4-02 | Record results for each version in the feature matrix. Verify error recovery, shutdown, restored settings, safeguards against targeting the wrong client, and common checks. Break problems into issues and verify the UI marks unverified and partial support. |

**Exit criteria** — Meet the initial product requirements and the [support criteria](protocol-compatibility.md#support-criteria). Review results and performance for each version before marking initial support complete. Outstanding items keep the milestone open.

## M5 — 1.20 Expansion

| Issue | Priority and dependencies | Deliverables and verification |
| --- | --- | --- |
| M5-01 Support 766 | P1, M4-03 | Verify registries, items, connections, and Chat on 1.20.5 and 1.20.6. |
| M5-02 Support 765 | P1, M4-03 | Verify NBT text, resource packs, and legacy items on 1.20.3 and 1.20.4. |
| M5-03 Support 764 | P1, M5-02 | Verify Configuration, legacy text and item conversion on 1.20.2, and regression coverage for supported versions. |
| M5-04 Support 763 | P1, M5-03 | Verify transitions and initialization without Configuration on 1.20 and 1.20.1. |

**Exit criteria** — Keep version groups in separate, independently verifiable changes. When using PRs, split them by version group. Pass that group's fixtures and tests against each official server, publish the feature-matrix differences, and check for regressions in 767 and previously supported older versions.

## M6 — Future Version Evaluation

P2. After M4-03, choose candidate releases individually from the 1.21 series starting at 1.21.2 and the 26.x series. Record the reason and scope in an issue. Decide based on protocol changes, test environments, dependencies, and maintenance cost. If a version is added, use the same checks as M5 and keep the work separable by version. **Exit criteria** — Record each candidate's decision and what has been verified.

## Measurement and Acceptance Criteria

- Run [common verification](development.md#verification) for each change and record applicable unit, synthetic-networking, authorized local-server, and physical Windows results. Keep routine CI independent of external accounts and real servers. Distinguish local results from GitHub results.
- Record the exact server version, Windows version, GPU, DPI, client count, world or fixture, measurement duration, and logging state. Compare disconnected, single-connection, small multi-connection, and concurrent recording and movement scenarios under the same conditions. Record UI frame time, CPU, memory, action latency, and dropped records. Define regression criteria in M4-02.
- Test full queues, log, chunk, and packet-buffer limits, corrupted files, revoked authentication, dimension changes, and unfinished work at shutdown. Test provisional count, byte, and time limits in M0 fixtures and their implementation issues. Finalize public defaults using M4-02 measurements.

## Open Decisions

| Topic | Approach and alternatives |
| --- | --- |
| Official online authentication | Confirm eligibility in M0-02. If approval is pending, continue synthetic and authorized local tests and leave initial Accounts and online support incomplete. Shipping less would require a product-scope decision. |
| Raw / Hex and sensitive data | Use the allowlist approach in [Storage and Diagnostics](architecture.md#storage-and-diagnostics). Broader capture aids analysis and risks retaining secrets. M2-04 decides excluded types and retention and export formats. |
| Custom title bar and native window behavior | M4-01 verifies [UI compatibility](ui-design.md#windows-and-rendering). Native decorations preserve OS behavior in the interim, with the custom title bar marked partial. |
| Unreceived chunks and movement | Plan only known walking routes. Assuming unknown terrain is walkable makes long-distance planning easier and weakens reproducibility and collision checks. Set arrival tolerance, search budget, and supported terrain in M3-01 with fixtures. |
| Target environments and performance figures | Use the documented steps to establish initial test environments and thresholds for recording limits, connection counts, and performance. Leave unverified authentication conditions, servers with mandatory resource packs, and future versions outside declared support. |
