# OpenDeck Bridge — Herdr Mod (`opendeck-bridge`)

A standalone Herdr mod that connects your live Herdr workspace to **OpenDeck** (`herdr-opendeck`) with `< 5 ms` reactive state pushing, active theme-pack character sprite resolution, `ctx%` & model detection, and an interactive **Ajazz AKP03E live preview** inside Herdr.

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

- **Automatic Theme Pack Discovery:** Inspects `layout()` and `shared()` to find the active `*-agents` mod (`star-wars-agents`, `hogwarts-agents`, `doomsday-agents`, or any future `herdr-common` pack), reads its `AGENTS_CONFIG`, resolves each agent's cast character, and streams its crisp pixel-art SVG sprite to OpenDeck.
- **8 Built-In Fallback Pixel-Art Heroes:** Ships with 8 original `16×16` crisp pixel-art SVG characters (`Atlas`, `Nova`, `Byte`, `Spark`, `Cipher`, `Echo`, `Pulse`, `Orbit`) in `mods/opendeck-bridge/sprites/` for vanilla Herdr layouts.
- **Live Ajazz AKP03E Preview:** Opens as a persistent floating window (`kind: "window", keep: true`) displaying your 6 LCD slots, pagination bar, urgent count, dial cheat sheet, connection badge, and `Raise: ON/OFF` toggle.
- **Compact Status-Bar Pill Mode:** Embed `{ "mod": "opendeck-bridge", "props": { "compact": true } }` in any custom Herdr layout bar to keep the `< 5 ms` bridge always active with a tiny status pill (`Deck P1/2 (6)`).
- **Instant Handoff on Close:** Closing the floating window calls `POST /api/bridge-closed` so the Rust plugin's native background sync takes over immediately with zero gap.

## Command Palette Actions

| Command Title | Command | Description |
|---|---|---|
| `OpenDeck Bridge` | `mod.open { name: "opendeck-bridge" }` | Opens the persistent floating bridge & deck preview window |
| `OpenDeck: Reconnect Bridge` | `opendeck-bridge.reconnect` | Forces an immediate snapshot sync to the OpenDeck plugin |
| `OpenDeck: Next Agent Page` | `opendeck-bridge.page-next` | Advances the hardware deck to the next page of agents |
| `OpenDeck: Previous Agent Page` | `opendeck-bridge.page-prev` | Moves the hardware deck to the previous page of agents |

## Running Tests

```sh
node --test herdr-mod/test/opendeck-bridge.test.mjs
herdr-app check herdr-mod/mods/opendeck-bridge
```

See [`RECIPE.md`](RECIPE.md) for the full Herdr Gallery specification and host permission breakdown.
