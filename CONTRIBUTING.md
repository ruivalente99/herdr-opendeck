# Contributing to `herdr-opendeck`

Bug reports, hardware compatibility notes (other OpenDeck / MiraJazz / Elgato devices), new actions, and pull requests are very welcome.

## Development Workflow

1. **Herdr mod tests (Node.js ≥ 20):**
   ```sh
   npm run test:mod
   ```
2. **Rust OpenDeck plugin tests:**
   ```sh
   npm run test:plugin
   ```
3. **Validate the Herdr mod with `herdr-app check`:**
   ```sh
   npm run check:mod
   ```
4. **Full local install & smoke test:**
   ```sh
   ./install.sh
   ```
   On macOS, fully quit OpenDeck from the menu bar icon and reopen it so OpenDeck loads the freshly built Rust binary.

## Code Guidelines

- Keep all code, comments, commit messages, and documentation in **English**.
- Keep the Herdr mod (`herdr-mod/mods/opendeck-bridge/`) dependency-free ESM JavaScript with `checking()` guards around all side effects (`fetch`, `exec`, `hc`, timers, `localStorage`).
- Keep the Rust plugin (`opendeck-plugin/`) free of compiler warnings (`cargo test` and `cargo build --release` should build cleanly).
- Keep the localhost bridge strictly bound to `127.0.0.1` — never expose it on `0.0.0.0`.
- Update [`protocol/schema.md`](protocol/schema.md) whenever adding or modifying HTTP endpoints or command payloads.
- Update [`CHANGELOG.md`](CHANGELOG.md) for notable user-facing changes.
