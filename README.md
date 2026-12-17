# herdr-opendeck

![OpenDeck Bridge](preview.png)

Manage and monitor your **Herdr** AI agents from **OpenDeck** ([`nekename/OpenDeck`](https://github.com/nekename/OpenDeck)) and hardware stream controllers like the **Ajazz AKP03E** — complete with **live pixel-art character sprites** from your active Herdr theme pack (`herdr-star-wars`, `herdr-harry-potter`, `herdr-doomsday-heroes`, or any `herdr-common` pack), N-page pagination for unlimited agents, long-press context menus, one-tap agent launching, space/fleet switching, and rotary dial controls.

---

## Highlights

- **Deck-Agnostic LCD Layout (Any OpenDeck Controller):** Automatically reads your controller's grid dimensions (`columns × rows`) and visible slot count — works seamlessly on Ajazz AKP03E (3×2), Elgato Stream Deck Mini/MK.2/XL (3×2, 5×3, 8×4), MiraJazz, or Loupedeck.
- **High-Legibility Bust Portrait UI:** Each agent key displays a large official **provider icon** (`26×26` Claude, Antigravity, Copilot, Pi, Codex, Gemini, etc.) alongside the **Space/Fleet name**, the **Tab title** below it, and an oversized **head-and-torso bust crop** of your active Herdr theme-pack sprite at the bottom. When no character sprite pack is active, the agent provider's official icon renders large (`68×68`) instead.
- **Optional Group by Space / Fleet Mode:** Switch **Browse Mode** to **Group by Space / Fleet** (via Property Inspector or `Agent Quick Action` → `Toggle Browse Mode`) to list your Spaces/Fleets at the top level; tapping any Space drills into all agents belonging to that Space with a `← SPACES` back key on Slot 1.
- **Always-On Background Sync (Zero Windows Required):** The Rust OpenDeck plugin runs a native background sync loop (`herdr-app` + `~/.config/herdr-app/{shared,layouts,mods,themes}`) so creating, closing, or switching agents updates your deck automatically within ~800 ms — even when the Herdr bridge overlay is closed. Opening the Herdr `OpenDeck Bridge` mod upgrades the link to `< 5 ms` reactive push + live `ctx%` + an interactive AKP03E preview inside Herdr.
- **Universal N-Page Pagination (Agents, Spaces & Providers):** Browse any number of running agents, Spaces/Fleets, **New Agent providers**, and **Space Switcher** items with `Previous` / `Next` keys or `Dial: Agent Pages`, complete with a red `! N` alert badge whenever blocked agents sit on another page.
- **Long-Press Context Menus (Agents & Spaces):** Hold any agent key (`≥ 550 ms`) to open the **Agent Context Menu** (`← BACK`, `⏎ APPROVE`, `^C STOP`, `★ PIN/UNPIN`, `⛶ ZOOM`, and `✕ DELETE` → `CONFIRM?`, auto-closing the Space when deleting its last agent). Hold any Space key in **Group by Space** mode to open the **Space Context Menu** with `✕ DELETE ALL` → `CONFIRM?`.
- **Built-In Crash Logger & Live Debugging:** Automatic panic hook writing full stack backtraces to `~/.config/herdr-app/data/opendeck/crash.log`, persistent file logging in `plugin.log` (configurable via `HERDR_DECK_LOG=debug`), HTTP debug endpoints (`/api/debug`, `/api/logs`, `/api/debug/refresh`, `/api/debug/clear-logs`), and a live **Debug** drawer inside the Herdr `OpenDeck Bridge` window.
- **One-Tap New Agent Launcher:** Dedicated **`New Agent in Space`** action opens a 6-key provider picker populated automatically from your installed Herdr agents (`Claude`, `AGY`, `Copilot`, `Pi`, `Codex`, `Shell`) or spawns a preset directly in the active Space/Fleet.
- **Space / Fleet Switcher & Active Space Filter:** Dedicated **`Space / Fleet Switcher`** action opens a 6-key Space Switcher menu on tap and toggles **Active Space Only** filtering on hold.
- **Auto-Closing Submenus:** All interactive deck menus (`Agent Menu`, `New Agent Launcher`, `Space Switcher`) automatically return to your live agents after 15 seconds of inactivity.

---

## Architecture

```text
┌───────────────────────────────────────┐                                ┌────────────────────────────────────────────┐
│               Herdr App               │  Optional live push (< 5 ms)   │          OpenDeck Rust Plugin              │
│   herdr-mod/mods/opendeck-bridge      │ ─────────────────────────────► │   com.ruivalente.herdr-deck.sdPlugin       │
│                                       │  POST /api/state (sprites+ctx) │   (openaction v2.8 + Tokio + SVG engine)   │
│  • Interactive AKP03E live preview    │  GET  /api/commands/poll       │                                            │
│  • Optional compact status-bar pill   │ ◄───────────────────────────── │  • Native background auto-sync (~800 ms)   │
│  • 8 built-in fallback pixel sprites  │                                │  • 144×144 crisp SVG LCD card renderer     │
└───────────────────────────────────────┘                                │  • 7 OpenAction actions (Keypad + Encoder) │
                                                                         │  • Interactive 6-key menus & pagination    │
                                                                         └─────────────────────┬──────────────────────┘
                                                                                               │ OpenAction WebSocket
                                                                                               ▼
                                                                                     ┌───────────────────────┐
                                                                                     │     Ajazz AKP03E      │
                                                                                     │  6 LCD · 3 Nav · 3 ⟳  │
                                                                                     └───────────────────────┘
```

### Repository Structure

```text
herdr-opendeck/
├── install.sh                                   # Builds Rust plugin & installs both OpenDeck plugin and Herdr mod
├── package.json                                 # Root test, build, check, and install scripts
├── preview.png                                  # 1040×640 deterministic pixel-art preview poster
├── README.md                                    # Project overview & Ajazz AKP03E setup guide
├── CHANGELOG.md                                 # Release history
├── CONTRIBUTING.md                              # Development & PR guidelines
├── tools/
│   └── build-preview.py                         # Zero-dependency deterministic preview.png generator
├── protocol/
│   └── schema.md                                # Localhost HTTP JSON bridge protocol (v1)
├── herdr-mod/                                   # Standalone Herdr Gallery mod package
│   ├── README.md                                # Herdr mod documentation
│   ├── RECIPE.md                                # Herdr Gallery specification card
│   ├── preview.png                              # 1040×640 Herdr Gallery preview poster
│   ├── keys.json                                # Optional Ctrl+Shift+O shortcut snippet
│   ├── mods/opendeck-bridge/                    # Runtime GPUI JS mod + 8 fallback pixel-art SVG sprites
│   └── test/opendeck-bridge.test.mjs            # Node.js unit test suite
└── opendeck-plugin/                             # Native Rust OpenDeck / OpenAction plugin
    ├── README.md                                # OpenDeck plugin & Property Inspector reference
    ├── Cargo.toml                               # Rust crate manifest (`openaction = "2"`)
    ├── src/                                     # Bridge server, native Herdr sync, SVG renderer, 7 actions, tests
    └── plugin-bundle/
        └── com.ruivalente.herdr-deck.sdPlugin/  # Ready-to-load OpenDeck bundle, icons & Property Inspectors
```

---

## Recommended Ajazz AKP03E Layout

### Top 2×3 LCD Keys (6 Keys)
Drag **Herdr → Agent Slot** onto all 6 LCD keys (leave Slot set to **Auto from key position** to map `1–6` automatically):
- **Tap:** Focus that agent in Herdr and bring Herdr to the front.
- **Hold (≥ 550 ms):** Open the 6-key **Agent Context Menu** (`← BACK`, `⏎ APPROVE`, `^C STOP`, `★ PIN`, `⛶ ZOOM`, `✕ DELETE` → `CONFIRM?`).

### Bottom 3 Physical Buttons
| Button | Recommended Action | Tap | Hold |
|---|---|---|---|
| **Left** | `Agent Page Nav` (`Previous`) | Previous page (wraps across N pages) | Jump to Page 1 |
| **Middle** | `New Agent in Space` *(or `Next Urgent Agent`)* | Open 6-key Provider Picker in active Space | Launch default installed agent |
| **Right** | `Agent Page Nav` (`Next`) | Next page (shows red `! N` badge for off-page alerts) | Jump to Page 1 |

### 3 Metal Rotary Dials (Knobs)
Drag dedicated **Herdr** dial actions directly onto each Ajazz AKP03E knob:
| Dial | Action | Rotate | Hold + Rotate | Press | Long Press |
|---|---|---|---|---|---|
| **Dial 1** | `Dial: Agent Pages` | Flip pages (`1..N`) | Switch Spaces | Jump to top Urgent Agent | Reset to Page 1 |
| **Dial 2** | `Dial: Agent Control` *(or `Dial: Spaces & Tabs`)* | Cycle Agents (`prev`/`next`) | Herdr App Zoom | Approve (`Enter`) | Open 6-key Agent Context Menu |
| **Dial 3** | `Dial: Scroll & Zoom` | Scroll terminal history | Herdr App Zoom / Fast Scroll | Jump to Bottom | Toggle Pane Zoom |

*(You can also assign **Dial: Spaces & Tabs** to control both Spaces and Tabs from a single knob, plus **Space / Fleet Switcher**, **Next Urgent Agent**, or **Agent Quick Action** on any key.)*

---

## Quick Install (macOS & Linux)

Prerequisites: **Rust** (`cargo`), **Herdr** (`herdr-app`), and **OpenDeck** (`nekename/OpenDeck`).

```sh
git clone https://github.com/ruivalente99/herdr-opendeck.git
cd herdr-opendeck
./install.sh
```

`install.sh` compiles the Rust plugin in release mode, installs `com.ruivalente.herdr-deck.sdPlugin` into OpenDeck's plugins directory (`~/Library/Application Support/opendeck/plugins/` on macOS, `~/.config/opendeck/plugins/` on Linux), installs `opendeck-bridge` into `~/.config/herdr-app/mods/opendeck-bridge`, and validates the mod with `herdr-app check`.

Then:
1. **Quit & reopen OpenDeck** (on macOS, quit from the menu bar icon so OpenDeck reloads the plugin binary).
2. Drag actions from the **Herdr** category onto your Ajazz AKP03E (or any OpenDeck-compatible controller).
3. *(Optional)* Open Command Palette in Herdr → **`OpenDeck Bridge`** whenever you want the live in-app preview or `< 5 ms` push with `ctx%`. Closing it seamlessly hands off to the plugin's native background sync.

---

## Debugging & Crash Logs

- **Plugin Log:** `~/.config/herdr-app/data/opendeck/plugin.log` (set `HERDR_DECK_LOG=debug` for verbose logging)
- **Crash Backtraces:** `~/.config/herdr-app/data/opendeck/crash.log`
- **Live HTTP Inspection:**
  ```sh
  curl -s http://127.0.0.1:47321/api/debug | jq
  curl -s "http://127.0.0.1:47321/api/logs?tail=80" | jq
  ```
- **In-Herdr Diagnostics:** Open Command Palette → **`OpenDeck Bridge`** → click **Debug ▼** to inspect live plugin metrics, recent commands/errors, force a redraw, or clear logs.

## Component Docs

- **Herdr Mod:** [`herdr-mod/README.md`](herdr-mod/README.md) · [`herdr-mod/RECIPE.md`](herdr-mod/RECIPE.md)
- **OpenDeck Rust Plugin:** [`opendeck-plugin/README.md`](opendeck-plugin/README.md)
- **Bridge Protocol:** [`protocol/schema.md`](protocol/schema.md)
- **Contributing & Releases:** [`CONTRIBUTING.md`](CONTRIBUTING.md) · [`CHANGELOG.md`](CHANGELOG.md)

## Development & Tests

```sh
# Run Herdr mod unit tests (Node.js)
npm run test:mod

# Run Rust OpenDeck plugin unit tests (Cargo)
npm run test:plugin

# Run full test suite
npm test

# Validate the Herdr mod with herdr-app
npm run check:mod
```

## License

MIT — see [`LICENSE`](LICENSE).
