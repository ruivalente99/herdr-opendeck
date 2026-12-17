# OpenDeck ↔ Herdr Bridge Protocol (`v1`)

The Rust OpenDeck plugin hosts a loopback-only HTTP/1.1 JSON server on `127.0.0.1:47321` (configurable via `HERDR_DECK_PORT`).
The Herdr mod (`opendeck-bridge`) connects to this local bridge to push live agent/character state and receive instant hardware actions via HTTP long-polling.

## Endpoints

### `GET /api/health`
Returns plugin status and current pagination state.

```json
{
  "ok": true,
  "version": "0.1.0",
  "connected": true,
  "page": 0,
  "pageSize": 6,
  "totalPages": 2,
  "agentCount": 9
}
```

### `POST /api/state`
Pushed by the Herdr mod whenever agents, focus, cast assignments, theme colors, or stats change (plus a periodic heartbeat).

```json
{
  "version": 1,
  "timestamp": 1766000000000,
  "layout": "star-wars",
  "pack": {
    "id": "star-wars-agents",
    "name": "Star Wars",
    "dark": true
  },
  "theme": {
    "background": "#0b0f17",
    "surface": "#141a26",
    "chrome": "#0f141e",
    "border": "#263044",
    "foreground": "#e6edf7",
    "muted": "#8fa0b8",
    "dim": "#64748b",
    "accent": "#38bdf8",
    "working": "#38bdf8",
    "blocked": "#f43f5e",
    "done": "#22c55e",
    "idle": "#64748b"
  },
  "focusedAddress": "t3",
  "agents": [
    {
      "address": "t3",
      "pane": "p7",
      "space": "s1",
      "spaceName": "herdr-opendeck",
      "tab": "tab2",
      "tabIndex": 2,
      "tabName": "Build Rust plugin",
      "title": "Build Rust plugin",
      "status": "blocked",
      "mood": "Needs backup",
      "program": "Claude Code",
      "model": "opus",
      "ctx": 64,
      "focused": true,
      "pinned": false,
      "seq": 42,
      "hero": {
        "id": "vader",
        "name": "Darth Vader",
        "svg": "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\" ...>...</svg>"
      }
    }
  ],
  "spaces": [
    {
      "id": "s1",
      "index": 1,
      "name": "herdr-opendeck",
      "active": true,
      "status": "blocked"
    }
  ],
  "knownAgents": [
    {
      "key": "claude",
      "name": "Claude Code",
      "run": ["claude"],
      "installed": true
    },
    {
      "key": "antigravity",
      "name": "Antigravity",
      "run": ["agy"],
      "installed": true
    }
  ]
}
```

Response includes the plugin's current deck pagination state so Herdr's preview stays in sync:

```json
{
  "ok": true,
  "page": 0,
  "pageSize": 6,
  "totalPages": 2
}
```

### `GET /api/commands/poll?waitMs=15000`
Long-polls for pending hardware actions triggered on the Ajazz AKP03E.
Returns immediately when one or more commands are queued, or returns `{ "commands": [], "page": 0, "totalPages": 1 }` after `waitMs`.

```json
{
  "commands": [
    {
      "id": "cmd-1",
      "type": "agent.focus",
      "payload": {
        "terminal": "t3",
        "raiseWindow": true
      }
    }
  ],
  "page": 0,
  "pageSize": 6,
  "totalPages": 2
}
```

### `POST /api/page`
Allows the Herdr overlay UI to sync or change the active deck page (`{ "page": 1 }` or `{ "delta": 1 }`).

### `POST /api/bridge-closed`
Called by the Herdr mod's `View.close()` lifecycle hook so the Rust plugin immediately hands off from live JS bridge mode to native background auto-sync (`herdr-app`) with zero wait window.

### `GET /api/debug`
Returns a live diagnostic snapshot of the Rust plugin: uptime, active sync source (`bridge-mod`, `native-poller`, or `disconnected`), browse mode, drilled space, active overlay, page state, provider/space/agent/slot counts, log file paths (`pluginLog`, `crashLog`), recent commands (last 25), and recent errors (last 25).

### `GET /api/logs?tail=80`
Returns the last `N` lines (default `80`, max `500`) of `~/.config/herdr-app/data/opendeck/plugin.log` and `crash.log`, plus the in-memory `recentErrors` ring buffer.

### `POST /api/debug/refresh`
Triggers an immediate re-render of all registered OpenDeck keys and dials.

### `POST /api/debug/clear-logs`
Truncates `plugin.log` and `crash.log` and clears the in-memory `recentErrors` buffer.

### `GET /api/providers`
Returns the discovered Herdr providers (`key`, `name`, `run`, `installed`), current launcher filter/order/custom preferences (`onlyAvailable`, `order`, `hidden`, `custom`), and the effective provider list rendered on the deck.

### `POST /api/providers`
Updates and persists provider launcher preferences (`~/.config/herdr-app/data/opendeck/providers.json`) — toggling `onlyAvailable` (default `true`), reordering `order`, hiding keys in `hidden`, or adding `custom` provider entries — and immediately redraws the deck.

## Supported Command Types

| Command `type` | Payload | Action in Herdr |
|---|---|---|
| `agent.focus` | `{ terminal, raiseWindow? }` | Focuses agent terminal (`agent.focus`) and optionally raises Herdr |
| `agent.urgent` | `{ raiseWindow? }` | Focuses highest-priority agent (`blocked` > `done`) |
| `agent.next` / `agent.prev` | `{}` | Cycles to next/previous agent in sidebar order |
| `agent.approve` | `{ terminal?, mode?: "enter" \| "yes" }` | Focuses terminal and sends `enter` or `y` + `enter` |
| `agent.interrupt` | `{ terminal? }` | Sends `ctrl-c` to target/focused terminal |
| `agent.escape` | `{ terminal? }` | Sends `escape` to target/focused terminal |
| `agent.send_key` | `{ terminal?, keys }` | Sends key in Herdr `keys.json` syntax |
| `agent.pin` | `{ terminal, pinned? }` | Toggles or sets `terminal.pin` |
| `agent.peek` | `{ terminal }` | Opens `terminal.peek` for target agent |
| `agent.zoom` | `{ terminal?, raiseWindow? }` | Focuses agent and toggles `pane.zoom` |
| `agent.delete` | `{ terminal, pane?, space?, closeSpace? }` | Closes pane (`pane.close`) or kills sub-agent (`terminal.kill`); when `closeSpace: true`, closes the entire Space (`space.close { id, confirmed: true }`) |
| `space.close` | `{ id }` | Closes a Space/Fleet and all agents inside it (`space.close { id, confirmed: true }`) |
| `agent.new` | `{ argv?, name?, space?, raiseWindow? }` | Opens a new tab (`tab.new`) in the target/active Space |
| `space.new` | `{ argv?, name?, folder?, raiseWindow? }` | Creates a new Space/Fleet (`space.new`) with optional agent & folder |
| `terminal.scroll` | `{ lines?, pages?, to?, terminal? }` | Scrolls terminal history |
| `space.select` | `{ id, raiseWindow? }` | Switches directly to the specified Space/Fleet |
| `space.next` / `space.prev` | `{}` | Switches active space |
| `tab.next` / `tab.prev` | `{}` | Switches active tab |
| `pane.zoom` | `{}` | Toggles `pane.zoom` |
| `pane.go` | `{ direction: "left" \| "right" \| "up" \| "down" }` | Moves focus to the neighboring pane |
| `app.zoom_in` / `app.zoom_out` / `app.zoom_reset` | `{}` | Adjusts or resets Herdr UI/terminal zoom |
| `app.theme.toggle` | `{}` | Toggles Light/Dark theme for the active pack |
| `mod.open` | `{ name }` | Opens a Herdr mod (e.g. `bomb-run`, `doom-scroll`, `opendeck-bridge`) |
