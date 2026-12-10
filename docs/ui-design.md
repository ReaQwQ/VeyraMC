# UI Design

[日本語](ui-design.ja.md)

The [product's UI requirements](product-specification.md#interface-and-interaction) call for a desktop interface that keeps connection destinations and operation targets visible. [ytm-rs](ytm-rs.md) is the primary UI and UX reference. Build a cohesive native desktop interface with VeyraMC's own visual hierarchy, style, and interactions on egui. Keep presentation in `src/ui/` and use the Core boundary defined in the [architecture](architecture.md#feature-boundaries).

## Layout and Shared Components

| Area | Placement and role |
| --- | --- |
| Title Bar | At the top, show the app name and minimize, maximize/restore, and close controls. Separate drag regions from input controls. Verify Windows Snap, keyboard window controls, and maximized behavior. |
| Sidebar | On the left, group Workspace, Developer, and Management pages and show the current page. Preserve client selection when navigating. |
| Workspace | In the center, show the page title, relevant actions, and the target list or content. On pages with bulk actions, place the target count and summary next to the action. |
| Inspector | On the right, show the detail target's name, connection information, and selected item. The panel is collapsible and has a heading distinct from the Developer Inspector page. |
| Activity Panel | Below the Workspace, show events and recent activity. Skip rendering when collapsed and surface significant failures beside the relevant action or state. |
| Status Bar | At the bottom, summarize connections, CPU, and memory. Individual operation targets remain visible by their controls even when the selection summary above is truncated. |

- Define shared surface, divider, text, accent, focus, and status colors for both themes. Group persistent navigation and connection information around a stable Workspace. Use a small scale for logical-point spacing, padding, and row heights so lists and panel edges align. Pair connection and error colors with wording or an icon.
- Define page title, section title, body, and metadata text roles with consistent weight and line height. Check English and Japanese glyph coverage and long server and client names. Use a consistent icon size and stroke weight. Give icon-only controls an accessible name and visible tooltip, and keep visible labels on important actions.
- Start with selection rows, status indicators, search and filter fields, results with stop or retry actions, and collapsible panels. Share components when a second caller needs the same behavior. Use consistent hover, focus, selected, and disabled states and keep keyboard focus visible.

## Selection and Actions

- Use a stable `ClientId` and track the selection set, Shift anchor, focused row, and detail target separately. A plain click sets both the selection and detail target. Ctrl toggles individual rows. Shift selects a range from the anchor in visible order. Ctrl or Shift changes preserve the detail target. If the anchor is hidden, use the current row as the new anchor.
- With focus on the client list, Ctrl+A selects all rows matching the current filter, including rows outside the viewport. In a text field, it selects text. Keep selection and the detail target across filter changes and display selected and hidden counts. Indicate a hidden detail target in the Inspector. Remove deleted clients from the selection, anchor, and detail state.
- Capture the target set when the user invokes a bulk action. If it includes rows hidden by the filter, show the targets and count for confirmation before sending. Identify the target of single-client edits and sends. Identify a row context menu's target in its heading and keep it independent of other selections. Show reasons for unsupported, disconnected, or unauthorized actions, along with completion, failure, or ineligibility per client.
- Support Tab and arrow navigation. Esc closes menus or pre-execution confirmations. Scope shortcuts to the relevant page or control, preserving text editing behavior. Settings detects conflicting keybindings.

## Windows and Rendering

- Use native Windows decorations as the baseline. Prefer egui viewport operations for a custom title bar. Test dragging, edge resizing, maximize and restore, Alt+F4, Windows Snap, and restoring across monitors independently. If OS integration falls short, continue testing with native decorations and record the custom title bar as partial. Evaluate the maintenance and safety costs of Win32 extensions in a separate PR and avoid building full custom window management. [egui ViewportCommand](https://docs.rs/egui/0.38.0/egui/viewport/enum.ViewportCommand.html) · [Windows title bar design](https://learn.microsoft.com/en-us/windows/apps/develop/title-bar)
- Share the theme and UI scale across pages. Treat OS DPI and user-configured UI scaling separately. Manually test 100%, 150%, and 200% and movement between monitors. Restore a window into the current work area if its previous position lies outside it. At narrow widths, prioritize the Workspace and keep targets and errors readable when the Inspector and Activity Panel cannot both stay open.
- Use short page and panel transitions that preserve hit targets and keyboard focus. Show connection and action results immediately. Request frames while motion is active and let the UI settle when it completes. Honor reduced-motion preferences where available. Batch background updates before requesting a redraw. Render only visible rows in large log and client lists, and reuse search results until filters or the input revision change. Validate with Glow as the single rendering backend.

For M4-01, compare Servers and Clients in both themes at the listed DPI settings. Check alignment, contrast, icons and tooltips, keyboard focus, long Japanese and English labels, and an idle window after a transition. Exercise the native window operations above with the custom title bar enabled and record any gaps in OS behavior.
