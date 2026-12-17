#!/usr/bin/env sh
set -eu

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
PLUGIN_ID="com.ruivalente.herdr-deck.sdPlugin"
PLUGIN_SRC="$ROOT_DIR/opendeck-plugin/plugin-bundle/$PLUGIN_ID"
MOD_SRC="$ROOT_DIR/herdr-mod/mods/opendeck-bridge"

HERDR_HOME="${HERDR_APP_HOME:-$HOME/.config/herdr-app}"
OS_NAME="$(uname -s)"

if [ -n "${OPENDECK_PLUGINS_DIR:-}" ]; then
  OPENDECK_DIR="$OPENDECK_PLUGINS_DIR"
elif [ "$OS_NAME" = "Darwin" ]; then
  OPENDECK_DIR="$HOME/Library/Application Support/opendeck/plugins"
else
  OPENDECK_DIR="${XDG_CONFIG_HOME:-$HOME/.config}/opendeck/plugins"
fi

echo "==> Building Rust OpenDeck plugin (release)..."
cargo build --release --manifest-path "$ROOT_DIR/opendeck-plugin/Cargo.toml"

BIN_SRC="$ROOT_DIR/opendeck-plugin/target/release/herdr-opendeck-plugin"
if [ ! -x "$BIN_SRC" ]; then
  echo "Error: compiled binary not found at $BIN_SRC" >&2
  exit 1
fi

echo "==> Staging OpenDeck plugin bundle to $OPENDECK_DIR/$PLUGIN_ID..."
mkdir -p "$OPENDECK_DIR"
rm -rf "$OPENDECK_DIR/$PLUGIN_ID"
cp -R "$PLUGIN_SRC" "$OPENDECK_DIR/$PLUGIN_ID"
mkdir -p "$OPENDECK_DIR/$PLUGIN_ID/bin"
cp "$BIN_SRC" "$OPENDECK_DIR/$PLUGIN_ID/bin/herdr-opendeck-plugin"
chmod +x "$OPENDECK_DIR/$PLUGIN_ID/bin/herdr-opendeck-plugin"

echo "==> Installing Herdr mod to $HERDR_HOME/mods/opendeck-bridge..."
mkdir -p "$HERDR_HOME/mods"
rm -rf "$HERDR_HOME/mods/opendeck-bridge"
cp -R "$MOD_SRC" "$HERDR_HOME/mods/opendeck-bridge"

if command -v herdr-app >/dev/null 2>&1; then
  echo "==> Validating Herdr mod with herdr-app check..."
  herdr-app check "$HERDR_HOME/mods/opendeck-bridge"
fi

echo ""
echo "Done!"
echo "  OpenDeck plugin: $OPENDECK_DIR/$PLUGIN_ID"
echo "  Herdr mod:       $HERDR_HOME/mods/opendeck-bridge"
echo ""
echo "Next steps:"
echo "  1. Restart OpenDeck so it loads 'Herdr Agents Deck'."
echo "  2. In Herdr, open Command Palette -> 'OpenDeck Bridge' (keeps running as a floating window)."
echo "  3. Drag 'Agent Slot' onto your 6 Ajazz AKP03E LCD keys and 'Agent Page Nav' onto your bottom keys."
