# Changelog

All notable changes to `herdr-opendeck` are documented in this file.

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
