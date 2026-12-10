# VeyraMC Product Specification

[日本語](product-specification.ja.md)

These requirements incorporate the supplied product specification. See the [architecture](architecture.md) for implementation boundaries, [protocol compatibility](protocol-compatibility.md) for support criteria, and the [implementation plan](implementation-plan.md) for work order and acceptance criteria.

## Purpose and Scope

VeyraMC is a native Windows x64 desktop app for managing, operating, monitoring, and debugging headless Minecraft Java Edition clients. Use it on servers you administer or in test environments authorized by their owners. The app works without launching Minecraft itself. The language, GUI, renderer, and development environment follow the [technology choices](technology.md).

The initial targets are Java Edition 1.21 and 1.21.1. The 1.20 series is the next expansion. The 1.21 series from 1.21.2 onward and the 26.x series onward are future candidates. Show supported versions and feature status in the UI, and assess implementation and verification per version. [Protocol scope and version numbers](protocol-compatibility.md#support-scope)

## Interface and Interaction

The window contains a Title Bar, Sidebar, Workspace, Inspector, Activity Panel, and Status Bar. The Inspector and Activity Panel are collapsible. Provide a custom title bar, dark and light themes, an accent color, DPI and UI scaling, shared components, restrained animations, shortcuts, context menus, and saved window state.

Support single selection, Ctrl multi-select, Shift range selection, and Ctrl+A. Provide search and filtering, and preserve selection across pages. Make the client shown in detail and the targets of an operation explicit in the UI. [UI design](ui-design.md)

| Area | Page | Requirements |
| --- | --- | --- |
| Workspace | Overview | Show connection totals, client states, recent activity, errors and warnings, and resource use. |
| Workspace | Clients | Register and remove clients, connect and disconnect, and show connection phases and disconnect reasons. Show username, UUID, version, HP, hunger, experience, coordinates, dimension, per-client settings, and logs. |
| Workspace | Chat | Provide per-client receive logs, chat and command input, input history, search, and filtering. Render text formatting and show Text Component details, clickEvent and hoverEvent contents, and permitted Raw data for inspection or copying. |
| Workspace | Navigation | MoveCoords walks to specified coordinates around obstacles. Show current and target coordinates, a path preview, progress, and state. Handle cancellation, unreachable targets, and search failures. Follow normal movement and collision rules. |
| Workspace | Inventory | Show the inventory, hotbar, armor, offhand, and open windows. Synchronize item names, counts, durability, and details with server state. |
| Workspace | Utility | Let users find modules by category, search, or favorites. Per client, expose enable and disable controls, detailed settings, execution state, and errors. |
| Workspace | World | Show the current dimension, nearby blocks and chunks, entity and player lists, a simplified visualization, and a pathfinding debug view. |
| Developer | Packet Log | Show direction, timestamp, client, protocol number, connection state, packet name, ID, size, decoded results, and permitted Raw / Hex data. Provide search, filtering, start and stop controls, and export. Bound record count and memory. |
| Developer | Inspector | Inspect client internals and data structures. The layout's Inspector panel shows the current detail target, while the Developer page is for internal state inspection. |
| Developer | Console | Provide app and client logs, level filters, search, copying, export, and error details. |
| Developer | Profiler | Show process CPU and memory, UI frame times, background timings, and usage over time. Keep measurement overhead low. |
| Management | Servers | Add, edit, and delete destinations. Track host, port, target version, connection history, and authorized test environments. |
| Management | Accounts | Add, edit, and delete authorized accounts. Show authentication status and protect credentials. |
| Management | Profiles | Save, load, duplicate, edit, delete, import, and export Utility settings. |
| Management | Settings | General, Appearance, Keybindings, Logging, Performance, Advanced, and About. |

## Utility

| Category | Modules |
| --- | --- |
| Survival | AutoRespawn, AutoEat, MobDefense (hostile mobs in authorized environments only), AutoEquip |
| Movement | AutoJump, Sprint, Sneak |
| Player | AutoTool |
| Misc | HealthAlert, DeathLogger |

Store settings and state per client. Show the result of applying settings and explain conflicts that prevent execution. Allow new modules to be added with limited changes to existing modules and the UI as a whole. [Utility design](architecture.md#utility)

## Quality and Acceptance

- Keep networking and computation from blocking UI use. Limit redraws, allocations, and copying to what is needed. Bound logs and caches, and compare performance under consistent measurement conditions.
- Show failures, disconnections, and timeouts. Isolate failures by client. Support stopping running operations and release resources on exit. Reflect confirmed state in the UI.
- Save and restore app settings, window state, server profiles, account information, Utility settings, and user profiles. Report corrupted or invalid data. Exclude credentials from logs, Raw views, and exports.
- For each initial version, verify both interoperability with an authorized local server and official online authentication. Check feature behavior, interface consistency, selection clarity, failure paths, and persistence. Pass the repository's verification suite. Distinguish unimplemented, unverified, and partial support. Fixtures and placeholder displays do not count as product verification.

## Out of Scope

Bedrock Edition, Java Edition 1.19.x and earlier, snapshots, pre-releases, full 3D game rendering, automated combat against players, teleportation or invalid position changes in MoveCoords, bypassing cheat detection or access, authentication, or usage restrictions, unauthorized load tests, and unnecessary cloud services or telemetry are outside the product scope.
