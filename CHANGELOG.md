# Changelog

All notable changes to `herdr-opendeck` are documented in this file.

## [0.4.0] - 2026-12-17

### Added
- **Universal Overlay Pagination (Providers & Spaces):**
  - `New Agent / Space` launcher now exposes **all** known Herdr providers across multiple pages (not capped to 4) and scales cleanly across larger decks (Slots `8..N`).
  - `Space / Fleet Switcher` menu now paginates across **all** Spaces/Fleets (not capped to 5).
  - `Agent Page Nav` (`Previous`/`Next`) and `Dial: Agent Pages` automatically step pages inside active `NewAgentMenu` and `SpaceMenu` overlays, showing `P1/N` and `SPACES 1/N` indicators on Slot 1.
- **Crash Logger & Live Debugging Toolkit:**
  - Installed global panic hook (`src/diagnostics.rs`) capturing full backtraces to `~/.config/herdr-app/data/opendeck/crash.log`.
  - Added dual stderr + file logger to `~/.config/herdr-app/data/opendeck/plugin.log` with `HERDR_DECK_LOG` level support and 2 MiB size guard.
  - Added loopback HTTP debug endpoints: `GET /api/debug`, `GET /api/logs?tail=N`, `POST /api/debug/refresh`, and `POST /api/debug/clear-logs`.
- **Space Long-Press Context Menu:** Holding a Space card in **Group by Space** mode opens a context menu (`← BACK`, `OPEN`, `DELETE ALL` with two-tap `CONFIRM?` protection) that closes the entire Space cleanly via `space.close { id, confirmed: true }`.
- **Up-to-Date Herdr `opendeck-bridge` Mod:**
  - Reads live session titles from `terminals()` (`report.msg`) and fetches all installed providers via `knownAgents()`.
  - Matches the Rust plugin's provider-icon fallback when no character pack is active.
  - Added deck-agnostic UI copy, `+ Agent` / `+ Space` quick buttons, 4-dial reference strip, and a collapsible **Diagnostics** drawer wired to `/api/debug`, `/api/debug/refresh`, and `/api/debug/clear-logs`.

### Fixed
- **Auto-Close Last Agent's Space:** `space.close` now passes `confirmed: true` in both `herdr-mod` and the Rust CLI fallback (`herdr-app do space.close`), reliably closing the Space when deleting its last remaining agent.

## [0.3.0] - 2026-12-17

### Added
- **Deck-Agnostic Grid & Pagination:** Slot coordinates now read actual device column counts via `openaction::get_connected_devices()`, and `pageSize = 0` automatically matches the number of visible `Agent Slot` keys on any OpenDeck controller (Ajazz AKP03E, Stream Deck Mini/MK.2/XL, etc.).
- **Optional Space / Fleet Drill-Down Mode (`Browse Mode`):** Configure `Group by Space / Fleet` in `Agent Slot` settings (or toggle via `Agent Quick Action` → `Toggle Browse Mode`) to display Spaces/Fleets first when 2+ spaces exist; automatically displays agents directly when only a single space is open.
- **Auto-Close Empty Space on Delete:** Deleting the last remaining agent in a Space closes the Space automatically via `space.close`.
- **Offline "Open Herdr" Launcher Keys:** When Herdr is closed, deck keys render Herdr's official icon with `OPEN HERDR` and launch Herdr directly on tap.
- **Create New Space from New Agent Actions:** `New Agent / Space` supports choosing between **Active Space** and **Create a New Space** (with optional folder path), plus an inline **Slot 6 `NEW SPACE` toggle** inside the provider launcher (tap flips Active Space ↔ New Space; hold launches an empty Shell) and a dedicated `Create New Space / Fleet` Quick Action.

### Changed
- **Redesigned `144×144` Agent Slot Card UI:**
  - Top row: larger `26×26` official provider SVG icon alongside the Space/Fleet name and status indicator.
  - Middle row: live Tab name / title.
  - Bottom area: oversized `120×120` head-and-torso bust crop (`clipPath` waist crop) of the active theme-pack pixel-art sprite, automatically falling back to a large `68×68` official agent provider SVG icon when no character sprite is present.

## [0.2.0] - 2026-12-17

### Added
- **3 Dedicated Rotary Dial Actions for Ajazz AKP03E (10 total actions):**
  - `Dial: Agent Control` (`control-dial`) — rotate cycles agents, hold+rotate zooms Herdr, press approves (`Enter`), long press opens the 6-key Agent Context Menu for the focused agent.
  - `Dial: Spaces & Tabs` (`space-dial`) — dual-axis knob (rotate switches Spaces, hold+rotate switches Tabs), press opens the 6-key Space Switcher, long press toggles Active Space Only filtering.
  - `Dial: Scroll & Zoom` (`scroll-dial`) — rotate scrolls terminal history (with configurable speed & invert), hold+rotate adjusts Herdr zoom or half-page fast scroll, press jumps to bottom, long press toggles Pane Zoom.
- Upgraded `Dial: Agent Pages` (`agent-dial`) with `zoom` and `panes` modes plus hold+rotate support.
- Added `pane.go`, `app.zoom_in`, `app.zoom_out`, and `app.zoom_reset` commands across both the Herdr mod and Rust CLI fallback.

## [0.1.0] - 2026-12-17

### Added
- **Herdr Mod (`opendeck-bridge`):**
  - Reactive snapshot sync (`POST /api/state`) and `< 5 ms` command long-polling (`GET /api/commands/poll`).
  - Automatic active theme-pack cast & pixel-art SVG sprite discovery (`herdr-star-wars`, `herdr-harry-potter`, `herdr-doomsday-heroes`, and any `herdr-common` pack) plus 8 built-in fallback pixel-art heroes.
  - Persistent floating window with live Ajazz AKP03E preview, plus compact status-bar pill mode (`props: { compact: true }`).
  - Instant close handoff (`POST /api/bridge-closed`) and `herdr-app check` safety.
- **OpenDeck Rust Plugin (`com.ruivalente.herdr-deck.sdPlugin`):**
  - Built on `openaction` v2.8 with embedded Tokio loopback HTTP bridge and native background Herdr auto-sync (`~800 ms`, works without opening any window in Herdr).
  - High-legibility `144×144` crisp pixel-art SVG key renderer showing big `88×88` character sprites, short provider labels (`CLAUDE`, `AGY`, `PI`, `CODEX`, `COPILOT`), Space/Fleet name, and status borders/badges.
  - **7 OpenDeck actions** with custom HTML Property Inspectors:
    - `Agent Slot` (auto-detects `1–6` grid slots, tap to focus, hold for 6-key **Agent Context Menu** with 2-tap delete confirmation).
    - `Agent Page Nav` (`Previous` / `Next` / `Indicator` for N pages × N agents with off-page blocked alert badges).
    - `New Agent in Space` (6-key installed provider launcher + direct preset launch mode in the active Space/Fleet).
    - `Space / Fleet Switcher` (6-key Space Switcher menu + hold to toggle Active Space Only filtering).
    - `Next Urgent Agent` (top blocked/done character sprite + jump-to-page + long-press approve).
    - `Agent Quick Action` (approve, yes, interrupt, escape, pin, zoom, new agent, theme toggle, space filter, Bomb Run, Doom Scroll, custom key).
    - `Herdr Rotary Dial` (page flipping, agent cycling, terminal scrolling, space switching, tab switching).
  - 15-second automatic submenu timeout so interactive deck menus always return cleanly to live agents.
- **Tooling & Docs:**
  - POSIX `./install.sh` builder/installer for macOS and Linux.
  - Full English documentation (`README.md`, `herdr-mod/README.md`, `herdr-mod/RECIPE.md`, `opendeck-plugin/README.md`, `protocol/schema.md`, `CONTRIBUTING.md`) and GitHub Actions CI workflow.
