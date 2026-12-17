# Herdr Agents Deck — OpenDeck Rust Plugin (`com.ruivalente.herdr-deck.sdPlugin`)

![Herdr Agents Deck](../preview.png)

A native Rust plugin built on the official [`openaction`](https://crates.io/crates/openaction) SDK (`v2.8`) for **OpenDeck** (`nekename/OpenDeck`) and Elgato Stream Deck SDK v2-compatible hosts.

---

## Features

- **Zero External Runtime Dependencies:** Single optimized native Rust binary (~3 MB) powered by `openaction`, `tokio`, `serde`, and `base64`.
- **Native Background Herdr Auto-Sync:** Automatically polls `herdr-app status`, `herdr-app ls`, and `~/.config/herdr-app/{shared.json,settings.json,layouts,mods,themes}` every `800 ms` whenever the in-Herdr JS bridge overlay isn't open. Resolves `~/.local/bin/herdr-app` and Homebrew paths automatically even when OpenDeck is launched from macOS Finder/Dock with a minimal `PATH`.
- **Embedded Loopback Bridge Server:** Hosts an async HTTP/1.1 server on `127.0.0.1:47321` (configurable via `HERDR_DECK_PORT`) so the Herdr `opendeck-bridge` mod can push instant updates and consume hardware commands via HTTP long-polling.
- **Dynamic `144×144` Crisp Pixel-Art SVG Renderer:** Embeds raw character `<svg>` sprites from Herdr's active theme pack directly into `data:image/svg+xml;base64,...` key frames with `shape-rendering="crispEdges"` — crisp on both OpenDeck's UI canvas and Ajazz AKP03E hardware LCDs without triggering disk profile writes in OpenDeck `v2.11+`.

---

## Available Actions (10 Actions — 6 Keypad + 4 Encoder)

| Action | UUID | Controller | Behavior |
|---|---|---|---|
| **Agent Slot** | `com.ruivalente.herdr-deck.agent-slot` | Keypad | Displays big `88×88` character sprite + provider (`CLAUDE`, `AGY`, `PI`, `CODEX`) + Space/Fleet name. Auto-detects slot `1–6` from key coordinates. **Tap:** focus agent. **Hold (≥ 550 ms):** opens the 6-key **Agent Context Menu** (`← BACK`, `⏎ APPROVE`, `^C STOP`, `★ PIN`, `⛶ ZOOM`, `✕ DELETE` → `CONFIRM?`) or runs a direct action. |
| **Agent Page Nav** | `com.ruivalente.herdr-deck.page-nav` | Keypad | **Next Page**, **Previous Page**, or **Page Indicator** across N pages of agents, Spaces/Fleets, **New Agent providers**, and the **Space Switcher** menu. Displays a red `! N` alert badge whenever blocked agents sit on another page. **Hold:** reset to Page 1. |
| **New Agent / Space** | `com.ruivalente.herdr-deck.new-agent` | Keypad | Shows `+ NEW AGENT` + active Space/Fleet name (or `NEW SPACE`). **Tap (Picker mode):** opens a paginated provider launcher filtered to **available (installed) providers** by default, with an interactive Property Inspector editor to toggle **Only show available**, hide/show entries, reorder (`▲`/`▼`), or add custom provider commands. Slot 6 toggles `NEW SPACE` on tap / launches `SHELL` on hold. Use `Page Nav` keys or `Dial: Agent Pages` to browse additional provider pages. **Hold:** launches your first active provider directly. |
| **Space / Fleet Switcher** | `com.ruivalente.herdr-deck.space-switcher` | Keypad | Displays active Space/Fleet name + total space count. **Tap:** opens a paginated Space Switcher menu (`← BACK` + all spaces across N pages via `Page Nav` or `Dial: Agent Pages`). **Hold:** toggles **Active Space Only** filter on Agent Slots. |
| **Next Urgent Agent** | `com.ruivalente.herdr-deck.urgent-agent` | Keypad | Shows the top `blocked` (`Needs You`) or `done` agent sprite + alert badge count. **Tap:** focuses agent & jumps deck pagination to its page. **Hold:** approves (`Enter`). |
| **Agent Quick Action** | `com.ruivalente.herdr-deck.agent-action` | Keypad | Dedicated 1-tap button for `Approve (Enter)`, `Send y+Enter`, `Interrupt (Ctrl+C)`, `Escape`, `Pin/Unpin`, `Zoom Pane`, `New Agent`, `Toggle Light/Dark Theme`, `Toggle Active Space Filter`, `Open Bomb Run`, `Open Doom Scroll`, `Open Bridge UI`, or any custom Herdr key (`keys.json` syntax). |
| **Dial: Agent Pages** | `com.ruivalente.herdr-deck.agent-dial` | Encoder | Multi-mode rotary knob (defaults to flipping pages `1..N`, hold+rotate switches Spaces, press jumps to Urgent, hold resets to Page 1). Also supports `Agents`, `Scroll`, `Spaces`, `Tabs`, `Zoom`, and `Panes` modes. |
| **Dial: Agent Control** | `com.ruivalente.herdr-deck.control-dial` | Encoder | Rotate cycles agent focus (`agent.prev` / `agent.next`), hold+rotate adjusts Herdr zoom, short press approves (`Enter`), long press opens the 6-key **Agent Context Menu** for the focused agent (or interrupts). |
| **Dial: Spaces & Tabs** | `com.ruivalente.herdr-deck.space-dial` | Encoder | Dual-axis knob: rotate switches **Spaces** and hold+rotate switches **Tabs** (swappable). Short press opens the 6-key **Space Switcher**; long press toggles **Active Space Only** filtering. |
| **Dial: Scroll & Zoom** | `com.ruivalente.herdr-deck.scroll-dial` | Encoder | Rotate smoothly scrolls terminal history (configurable lines/tick & invert), hold+rotate adjusts Herdr zoom (or half-page fast scroll), short press jumps to bottom, long press toggles **Pane Zoom**. |

---

## Configuration (Environment Variables)

| Variable | Default | Description |
|---|---|---|
| `HERDR_DECK_PORT` | `47321` | Loopback HTTP bridge port (`127.0.0.1:<port>`) |
| `HERDR_DECK_LOG` | `info` | Log level (`error`, `warn`, `info`, `debug`, `trace`) written to stderr and `plugin.log` |
| `HERDR_APP_BIN` | Auto-detected | Explicit path to the `herdr-app` binary |
| `HERDR_APP_HOME` | `~/.config/herdr-app` | Herdr configuration directory used by native auto-sync |

---

## Debugging & Crash Logs

The plugin installs a global panic/crash handler and persistent file logger automatically at startup:

- **Runtime Log:** `~/.config/herdr-app/data/opendeck/plugin.log` (auto-truncates at 2 MiB)
- **Crash Backtraces:** `~/.config/herdr-app/data/opendeck/crash.log` (records timestamp, plugin version, thread, panic location, message, and full stack backtrace)

Inspect live plugin state or logs directly from your terminal (or via the **Debug** drawer inside the Herdr `OpenDeck Bridge` window):

```sh
# Live diagnostics (sync source, browse mode, active overlay, counts, recent commands/errors)
curl -s http://127.0.0.1:47321/api/debug | jq

# Tail plugin.log and crash.log
curl -s "http://127.0.0.1:47321/api/logs?tail=80" | jq

# Force redraw all deck keys
curl -s -X POST http://127.0.0.1:47321/api/debug/refresh

# Clear plugin.log, crash.log, and in-memory errors
curl -s -X POST http://127.0.0.1:47321/api/debug/clear-logs
```

---

## Building & Testing

```sh
# Run Rust unit & HTTP bridge integration tests
cargo test --manifest-path opendeck-plugin/Cargo.toml

# Build optimized release binary
cargo build --release --manifest-path opendeck-plugin/Cargo.toml

# Build and install into OpenDeck's plugins folder
./install.sh
```

### Manual Packaging
Copy `opendeck-plugin/plugin-bundle/com.ruivalente.herdr-deck.sdPlugin` into your OpenDeck plugins folder and place the compiled binary at `com.ruivalente.herdr-deck.sdPlugin/bin/herdr-opendeck-plugin` (or `.exe` on Windows).
