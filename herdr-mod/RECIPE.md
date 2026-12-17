# OpenDeck Bridge

A standalone Herdr companion mod (`Ctrl+Shift+O` or Command Palette → **OpenDeck Bridge**) that streams live agent state, theme colors, context percentages, installed providers, and active theme-pack pixel-art character sprites to **OpenDeck** (`com.ruivalente.herdr-deck.sdPlugin`) for physical control on stream controllers such as the **Ajazz AKP03E**.

## What you see

- **Floating window (`480×660`, `kind: "window"`, `keep: true`):**
  - **Header:** Deck icon, active theme pack name (`Star Wars`, `Hogwarts`, `Doomsday`, or `Herdr`), live space/provider counts, connection badge (`Connected` / `Waiting`), and close (`✕`) button.
  - **Summary & quick spawn bar:** Live total agent count, `needs you` and `done` counters, and quick `+ Agent` / `+ Space` spawn buttons.
  - **OpenDeck Live LCD Preview:** 2×3 clickable key grid mirroring your hardware LCDs (official provider icon, Space/Fleet name, status dot/border, live tab/session title, head-and-torso bust crop or large provider logo fallback), bottom `◀ Prev Page` / `Urgent` / `Next Page ▶` bar, and 4-dial reference row (`Pages`, `Control`, `Spaces`, `Scroll`).
  - **Footer controls & Diagnostics drawer:** Bridge endpoint (`http://127.0.0.1:47321`), `Raise: ON/OFF` foreground toggle, collapsible `Debug ▼/▲` drawer (live sync source, browse mode, active overlay, log paths, recent commands/errors, `Clear Logs`), and `Refresh` button.
- **Compact pill mode (`props: { compact: true }`):** Renders a `22 px` status pill (`Deck P1/2 (6)` or `Deck offline`) suitable for docking permanently inside any layout's status bar. Clicking the pill opens the full floating window.

## How it behaves

- **Reactive snapshot push:** Computes a sidebar-ordered snapshot (`priority` or `grouped` matching `shared("agents.sort")`), deduplicates unchanged payloads, and pushes JSON updates to `POST http://127.0.0.1:47321/api/state` on state transitions plus a `2.5 s` heartbeat.
- **Theme pack cast, live titles & provider discovery:** Walks `layout()` to locate the active `*-agents` mod, parses its `AGENTS_CONFIG` once via `readTextFile()`, reads the live cast from `shared(castKey)` (with `legacyCastKey` fallback), resolves live session titles via `terminals()` (`report.msg`), queries `knownAgents()` for all installed providers, and displays official provider icons when no character pack is active (with 8 built-in `16×16` pixel-art SVG sprites as final fallback).
- **Low-latency command execution:** Long-polls `GET http://127.0.0.1:47321/api/commands/poll?waitMs=15000` to execute hardware presses (`agent.focus`, `agent.urgent`, `agent.approve`, `agent.interrupt`, `agent.escape`, `agent.pin`, `agent.peek`, `agent.delete`, `agent.zoom`, `agent.new`, `space.new`, `space.close`, `terminal.scroll`, `space.select/next/prev`, `tab.next/prev`, `pane.zoom`, `pane.go`, `app.zoom_in/out/reset`, `app.theme.toggle`, `mod.open`) in `< 5 ms`.
- **Clean close handoff:** `View.close()` stops polling and calls `POST /api/bridge-closed` so the Rust OpenDeck plugin immediately resumes native background sync without waiting for timeout expiry.

## Built from

- **Mod directory:** `herdr-mod/mods/opendeck-bridge/`
  - `mod.json` — `"place": "none"`, `"title": "OpenDeck Bridge"`, keepable floating window (`480×660`), and 5 Command Palette actions.
  - `main.js` — `OpenDeckBridge` `View` controller, `knownAgents()` discovery, `15 s` `hc read` stats scanner (`ctx%` & model), reactive snapshot sync, long-poll consumer, and `View.close()` handoff.
  - `cast.js` — `CastResolver`, `detectAgentsModName()`, `parseAgentsConfigSource()`, and deterministic fallback casting.
  - `snapshot.js` — Pure `buildSnapshot()`, `agentDisplayTitle()` (with `terminals()` `report.msg` priority), `sortAgents()`, `paginate()`, `parseContext()`, `parseModel()`, and `pickThemePalette()`.
  - `bridge.js` — `OpenDeckBridgeClient` with exponential reconnect backoff, digest deduplication, and `/api/debug` + `/api/debug/refresh` + `/api/debug/clear-logs` helpers.
  - `commands.js` — Pure `executeDeckCommand()` and `pickUrgentAgent()`.
  - `ui.js` — Deck-agnostic live LCD preview, inline Diagnostics drawer, and compact status-bar pill view.
  - `config.js` — Defaults (`127.0.0.1:47321`, `pageSize: 6`), preference normalizer, and fallback hero catalog.
  - `sprites/*.svg` — 8 original crisp pixel-art SVG heroes (`atlas`, `nova`, `byte`, `spark`, `cipher`, `echo`, `pulse`, `orbit`).
  - `icon.svg` — 24×24 tintable stream-controller icon.
- **Optional keybinding snippet (`herdr-mod/keys.json`):** binds `ctrl-shift-o` to `mod.open:opendeck-bridge`.
- **Host APIs & permissions:** uses `agents`, `appHome`, `checking`, `closeOverlay`, `exec` (macOS only: optional `open -a Herdr` when `raiseWindow` is enabled), `fetch` (strictly `127.0.0.1` loopback to the local OpenDeck plugin), `focused`, `hc` (`read` for `ctx%` and model name), `knownAgents`, `layout`, `nextCommand`, `openOverlay`, `props`, `readTextFile`, `run`, `settings`, `shared`, `spaces`, `terminals`, `theme`, `themes`, `window`.

## Watch out

- **Check safety:** `checking()` guards timers, `fetch`, `exec`, `hc`, and `localStorage` so `herdr-app check mods/opendeck-bridge` executes cleanly with zero side effects.
- **No external network calls:** All HTTP communication stays strictly on `127.0.0.1`.
- **Docking permanently:** Add `{ "id": "opendeck-pill", "type": "block", "content": { "mod": "opendeck-bridge", "props": { "compact": true } }, "size": { "px": 136 } }` inside any horizontal status bar if you want `< 5 ms` live sync without opening the floating window.

## Done when

1. `node --test herdr-mod/test/opendeck-bridge.test.mjs` passes with zero failures.
2. `herdr-app check herdr-mod/mods/opendeck-bridge` prints `check passed`.
3. Opening **OpenDeck Bridge** displays your active theme pack's character sprites and syncs bidirectionally with OpenDeck.
