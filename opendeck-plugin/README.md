# Herdr Agents Deck — OpenDeck Rust Plugin (`com.ruivalente.herdr-deck.sdPlugin`)

A native Rust plugin built on the official [`openaction`](https://crates.io/crates/openaction) SDK (`v2.8`) for **OpenDeck** (`nekename/OpenDeck`) and Elgato Stream Deck SDK v2-compatible hosts.

---

## Features

- **Zero External Runtime Dependencies:** Single optimized native Rust binary (~3 MB) powered by `openaction`, `tokio`, `serde`, and `base64`.
- **Native Background Herdr Auto-Sync:** Automatically polls `herdr-app status`, `herdr-app ls`, and `~/.config/herdr-app/{shared.json,settings.json,layouts,mods,themes}` every `800 ms` whenever the in-Herdr JS bridge overlay isn't open. Resolves `~/.local/bin/herdr-app` and Homebrew paths automatically even when OpenDeck is launched from macOS Finder/Dock with a minimal `PATH`.
- **Embedded Loopback Bridge Server:** Hosts an async HTTP/1.1 server on `127.0.0.1:47321` (configurable via `HERDR_DECK_PORT`) so the Herdr `opendeck-bridge` mod can push instant updates and consume hardware commands via HTTP long-polling.
- **Dynamic `144×144` Crisp Pixel-Art SVG Renderer:** Embeds raw character `<svg>` sprites from Herdr's active theme pack directly into `data:image/svg+xml;base64,...` key frames with `shape-rendering="crispEdges"` — crisp on both OpenDeck's UI canvas and Ajazz AKP03E hardware LCDs without triggering disk profile writes in OpenDeck `v2.11+`.

---

## Available Actions (7 Actions)

| Action | UUID | Controller | Behavior |
|---|---|---|---|
| **Agent Slot** | `com.ruivalente.herdr-deck.agent-slot` | Keypad | Displays big `88×88` character sprite + provider (`CLAUDE`, `AGY`, `PI`, `CODEX`) + Space/Fleet name. Auto-detects slot `1–6` from key coordinates. **Tap:** focus agent. **Hold (≥ 550 ms):** opens the 6-key **Agent Context Menu** (`← BACK`, `⏎ APPROVE`, `^C STOP`, `★ PIN`, `⛶ ZOOM`, `✕ DELETE` → `CONFIRM?`) or runs a direct action. |
| **Agent Page Nav** | `com.ruivalente.herdr-deck.page-nav` | Keypad | **Next Page**, **Previous Page**, or **Page Indicator** across N pages and N agents. Displays a red `! N` alert badge whenever blocked agents sit on another page. **Hold:** reset to Page 1. |
| **New Agent in Space** | `com.ruivalente.herdr-deck.new-agent` | Keypad | Shows `+ NEW AGENT` + active Space/Fleet name. **Tap (Picker mode):** opens a 6-key launcher populated from your installed Herdr agents (`Claude`, `AGY`, `Copilot`, etc.) + `Shell`. **Hold:** launches default installed agent directly. Also supports direct 1-tap preset providers or custom `argv`. |
| **Space / Fleet Switcher** | `com.ruivalente.herdr-deck.space-switcher` | Keypad | Displays active Space/Fleet name + total space count. **Tap:** opens 6-key Space Switcher menu (`← BACK` + up to 5 spaces). **Hold:** toggles **Active Space Only** filter on Agent Slots. |
| **Next Urgent Agent** | `com.ruivalente.herdr-deck.urgent-agent` | Keypad | Shows the top `blocked` (`Needs You`) or `done` agent sprite + alert badge count. **Tap:** focuses agent & jumps deck pagination to its page. **Hold:** approves (`Enter`). |
| **Agent Quick Action** | `com.ruivalente.herdr-deck.agent-action` | Keypad | Dedicated 1-tap button for `Approve (Enter)`, `Send y+Enter`, `Interrupt (Ctrl+C)`, `Escape`, `Pin/Unpin`, `Zoom Pane`, `New Agent`, `Toggle Light/Dark Theme`, `Toggle Active Space Filter`, `Open Bomb Run`, `Open Doom Scroll`, `Open Bridge UI`, or any custom Herdr key (`keys.json` syntax). |
| **Herdr Rotary Dial** | `com.ruivalente.herdr-deck.agent-dial` | Encoder | Controls rotary knobs (e.g. Ajazz AKP03E's 3 metal dials): **Flip Agent Pages**, **Cycle Agents**, **Scroll Terminal History**, **Switch Spaces**, or **Switch Tabs**, with distinct short-press and long-press actions. |

---

## Configuration (Environment Variables)

| Variable | Default | Description |
|---|---|---|
| `HERDR_DECK_PORT` | `47321` | Loopback HTTP bridge port (`127.0.0.1:<port>`) |
| `HERDR_APP_BIN` | Auto-detected | Explicit path to the `herdr-app` binary |
| `HERDR_APP_HOME` | `~/.config/herdr-app` | Herdr configuration directory used by native auto-sync |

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
