import { normalizeStatus } from "./snapshot.js";

/**
 * Picks the highest-priority agent needing attention (blocked first, then done).
 */
export function pickUrgentAgent(agentsList) {
  const list = Array.isArray(agentsList) ? agentsList : [];
  const blocked = list
    .filter((a) => normalizeStatus(a.status) === "blocked")
    .sort((a, b) => (b.seq ?? 0) - (a.seq ?? 0));
  if (blocked.length) return blocked[0];

  const done = list
    .filter((a) => normalizeStatus(a.status) === "done")
    .sort((a, b) => (b.seq ?? 0) - (a.seq ?? 0));
  if (done.length) return done[0];

  return list[0] ?? null;
}

/**
 * Executes a single command sent from the Rust OpenDeck plugin inside Herdr.
 */
export async function executeDeckCommand(cmd, env) {
  if (!cmd || typeof cmd.type !== "string") return false;
  const payload = cmd.payload && typeof cmd.payload === "object" ? cmd.payload : {};
  const { run, exec, hc, agents, focused, themes, settings, packConfig, raiseWindowEnabled, platform } = env;

  const maybeRaise = async (forceFlag) => {
    const shouldRaise = typeof forceFlag === "boolean" ? forceFlag : Boolean(raiseWindowEnabled);
    if (!shouldRaise || platform !== "macos" || !exec) return;
    try {
      await exec("open", ["-a", "Herdr"]);
    } catch {}
  };

  switch (cmd.type) {
    case "agent.focus": {
      if (!payload.terminal) return false;
      run("agent.focus", { terminal: String(payload.terminal) });
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "agent.urgent": {
      const target = pickUrgentAgent(agents());
      if (!target) return false;
      run("agent.focus", { terminal: target.address });
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "agent.next": {
      run("agent.next");
      return true;
    }

    case "agent.prev": {
      run("agent.prev");
      return true;
    }

    case "agent.approve": {
      const target = payload.terminal ?? focused()?.terminal;
      if (target) {
        run("agent.focus", { terminal: String(target) });
      }
      const mode = payload.mode === "yes" ? "yes" : "enter";
      if (mode === "yes") {
        run("terminal.send_key", target ? { keys: "y", terminal: String(target) } : { keys: "y" });
      }
      run("terminal.send_key", target ? { keys: "enter", terminal: String(target) } : { keys: "enter" });
      return true;
    }

    case "agent.interrupt": {
      const target = payload.terminal ?? focused()?.terminal;
      run("terminal.send_key", target ? { keys: "ctrl-c", terminal: String(target) } : { keys: "ctrl-c" });
      return true;
    }

    case "agent.escape": {
      const target = payload.terminal ?? focused()?.terminal;
      run("terminal.send_key", target ? { keys: "escape", terminal: String(target) } : { keys: "escape" });
      return true;
    }

    case "agent.send_key": {
      if (!payload.keys) return false;
      const target = payload.terminal ?? focused()?.terminal;
      run("terminal.send_key", target
        ? { keys: String(payload.keys), terminal: String(target) }
        : { keys: String(payload.keys) });
      return true;
    }

    case "agent.pin": {
      const target = payload.terminal ?? focused()?.terminal;
      if (!target) return false;
      const current = agents().find((a) => a.address === target);
      const pinned = typeof payload.pinned === "boolean" ? payload.pinned : !Boolean(current?.pinned);
      run("terminal.pin", { terminal: String(target), pinned });
      return true;
    }

    case "agent.peek": {
      const target = payload.terminal ?? focused()?.terminal;
      if (!target) return false;
      run("terminal.peek", { terminal: String(target) });
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "agent.delete": {
      const closeSpace = Boolean(payload.closeSpace);
      const spaceId = typeof payload.space === "string" && payload.space.trim() ? payload.space.trim() : null;
      if (closeSpace && spaceId) {
        run("space.close", { id: spaceId, confirmed: true });
        return true;
      }
      const pane = typeof payload.pane === "string" && payload.pane.trim() ? payload.pane.trim() : null;
      const target = payload.terminal ?? focused()?.terminal;
      if (pane) {
        run("pane.close", { pane });
        return true;
      }
      if (!target) return false;
      run("terminal.kill", { terminal: String(target) });
      return true;
    }

    case "space.close": {
      const spaceId = typeof (payload.id ?? payload.space) === "string" ? String(payload.id ?? payload.space).trim() : "";
      if (!spaceId) return false;
      run("space.close", { id: spaceId, confirmed: true });
      return true;
    }

    case "agent.zoom": {
      const target = payload.terminal ?? focused()?.terminal;
      if (target) {
        run("agent.focus", { terminal: String(target) });
      }
      run("pane.zoom");
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "agent.new": {
      const args = {};
      if (Array.isArray(payload.argv) && payload.argv.length) args.argv = payload.argv;
      if (typeof payload.name === "string" && payload.name.trim()) args.name = payload.name.trim();
      if (typeof payload.space === "string" && payload.space.trim()) args.space = payload.space.trim();
      run("tab.new", args);
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "space.new": {
      const args = {};
      if (Array.isArray(payload.argv) && payload.argv.length) args.argv = payload.argv;
      if (typeof payload.name === "string" && payload.name.trim()) args.name = payload.name.trim();
      if (typeof payload.folder === "string" && payload.folder.trim()) args.folder = payload.folder.trim();
      run("space.new", args);
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "terminal.scroll": {
      const args = {};
      if (typeof payload.lines === "number") args.lines = payload.lines;
      else if (typeof payload.pages === "number") args.pages = payload.pages;
      else if (payload.to === "top" || payload.to === "bottom") args.to = payload.to;
      else args.lines = 0;
      if (payload.terminal) args.terminal = String(payload.terminal);
      run("terminal.scroll", args);
      return true;
    }

    case "space.next":
      run("space.next");
      return true;

    case "space.prev":
      run("space.prev");
      return true;

    case "space.select": {
      if (!payload.id) return false;
      run("space.select", { id: String(payload.id) });
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "tab.next":
      run("tab.next");
      return true;

    case "tab.prev":
      run("tab.prev");
      return true;

    case "pane.zoom":
      run("pane.zoom");
      return true;

    case "pane.go": {
      const dir = payload.direction;
      if (dir === "left" || dir === "right" || dir === "up" || dir === "down") {
        run("pane.go", { direction: dir });
        return true;
      }
      return false;
    }

    case "app.zoom_in":
      run("app.zoom_in");
      return true;

    case "app.zoom_out":
      run("app.zoom_out");
      return true;

    case "app.zoom_reset":
      run("app.zoom_reset");
      return true;

    case "app.theme.toggle": {
      const dark = Boolean(settings?.()?.dark);
      if (packConfig?.themes?.light && packConfig?.themes?.dark) {
        run("app.theme", { name: dark ? packConfig.themes.light : packConfig.themes.dark });
        return true;
      }
      const list = typeof themes === "function" ? themes() : [];
      const alt = list.find((item) => Boolean(item.light) === dark);
      if (alt?.name) {
        run("app.theme", { name: alt.name });
        return true;
      }
      return false;
    }

    case "mod.open": {
      if (!payload.name) return false;
      run("mod.open", { name: String(payload.name) });
      await maybeRaise(payload.raiseWindow);
      return true;
    }

    case "mod.command": {
      const command = typeof payload.command === "string" ? payload.command.trim() : "";
      if (!command) return false;
      run(command);
      return true;
    }

    case "terminal.send_text": {
      const text = typeof payload.text === "string" ? payload.text.trim() : "";
      if (!text || typeof hc !== "function") return false;
      const target = payload.terminal ?? focused()?.terminal;
      await hc(target ? ["send", String(target), text] : ["send", text]);
      return true;
    }

    default:
      return false;
  }
}
