# OpenDeck Bridge — Herdr Mod (`opendeck-bridge`)

![OpenDeck Bridge](preview.png)

A standalone Herdr mod that connects your live Herdr workspace to **OpenDeck** (`herdr-opendeck`) with `< 5 ms` reactive state pushing, active theme-pack character sprite resolution, live session titles (`terminals()` `report.msg`), `ctx%` & model detection, an interactive **OpenDeck live LCD preview**, and an inline **Diagnostics & Logs** drawer inside Herdr.

> **Standalone & Optional:** The companion Rust OpenDeck plugin already performs automatic background sync using `herdr-app` + `~/.config/herdr-app/`. Installing and opening `opendeck-bridge` inside Herdr adds instant push updates, live context usage (`ctx%`), model detection, and an interactive visual preview of your deck.

---

## Installation

### Via Root Installer (Recommended)
```sh
./install.sh
```

### Standalone Mod Install (Herdr Gallery)
```sh
cp -R herdr-mod/mods/opendeck-bridge ~/.config/herdr-app/mods/opendeck-bridge
herdr-app check ~/.config/herdr-app/mods/opendeck-bridge
```

Optionally merge [`keys.json`](keys.json) into `~/.config/herdr-app/keys.json` to bind `Ctrl+Shift+O` to open **OpenDeck Bridge**.

---

## Features

- **Automatic Theme Pack Discovery & Provider Icon Fallback:** Inspects `layout()` and `shared()` to find the active `*-agents` mod (`star-wars-agents`, `hogwarts-agents`, `doomsday-agents`, or any future `herdr-common` pack), reads its `AGENTS_CONFIG`, resolves each agent's cast character, and streams its crisp pixel-art SVG sprite to OpenDeck. When no character pack is active, agents display their official provider SVG icon prominently instead, with 8 built-in fallback pixel-art SVG characters (`Atlas`, `Nova`, `Byte`, `Spark`, `Cipher`, `Echo`, `Pulse`, `Orbit`) in `mods/opendeck-bridge/sprites/` for terminals without a provider icon.
- **Live Session Titles & Provider Discovery:** Reads `terminals()` (`report.msg`) for accurate live tab/session titles and queries `knownAgents()` directly so all installed providers are immediately available in the deck launcher.
- **Deck-Agnostic Live Preview & Quick Actions:** Opens as a persistent floating window (`kind: "window", keep: true`) displaying live LCD slots, pagination bar, urgent count, quick `+ Agent` / `+ Space` buttons, 4-dial reference strip, connection badge, and `Raise: ON/OFF` toggle.
- **Inline Diagnostics & Crash Log Inspector:** Toggle **Debug** inside the window (or via Command Palette → `OpenDeck: Toggle Diagnostics`) to inspect `GET /api/debug` (sync source, browse mode, active overlay, agent/space/provider counts, log file paths, recent commands/errors) and trigger **Refresh** or **Clear Logs** directly from Herdr.
- **Compact Status-Bar Pill Mode:** Embed `{ "mod": "opendeck-bridge", "props": { "compact": true } }` in any custom Herdr layout bar to keep the `< 5 ms` bridge always active with a tiny status pill (`Deck P1/2 (6)`).
- **Instant Handoff on Close:** Closing the floating window calls `POST /api/bridge-closed` so the Rust plugin's native background sync takes over immediately with zero gap.

## Command Palette Actions

| Command Title | Command | Description |
|---|---|---|
| `OpenDeck Bridge` | `mod.open { name: "opendeck-bridge" }` | Opens the persistent floating bridge & deck preview window |
| `OpenDeck: Reconnect & Refresh Deck` | `opendeck-bridge.reconnect` | Forces a full plugin redraw and snapshot sync |
| `OpenDeck: Toggle Diagnostics` | `opendeck-bridge.diagnostics` | Toggles the inline plugin diagnostics & log inspector |
| `OpenDeck: Next Agent Page` | `opendeck-bridge.page-next` | Advances the hardware deck to the next page |
| `OpenDeck: Previous Agent Page` | `opendeck-bridge.page-prev` | Moves the hardware deck to the previous page |

## Running Tests

```sh
node --test herdr-mod/test/opendeck-bridge.test.mjs
herdr-app check herdr-mod/mods/opendeck-bridge
```

See [`RECIPE.md`](RECIPE.md) for the full Herdr Gallery specification and host permission breakdown.
