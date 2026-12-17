import { View } from "gpui-kit";
import {
  agents,
  appHome,
  checking,
  closeOverlay,
  exec,
  focused,
  hc,
  knownAgents,
  layout,
  nextCommand,
  openOverlay,
  props,
  readTextFile,
  run,
  settings,
  shared,
  spaces,
  terminals,
  theme,
  themes,
  window as hostWindow,
} from "herdr";
import { OpenDeckBridgeClient } from "./bridge.js";
import { CastResolver, detectAgentsModName } from "./cast.js";
import { executeDeckCommand } from "./commands.js";
import { BRIDGE_DEFAULTS, STORAGE_KEYS, normalizePrefs } from "./config.js";
import { buildSnapshot, parseContext, parseModel } from "./snapshot.js";
import { compactBridgeView, fullBridgeView } from "./ui.js";

function readStorage(key) {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

function writeStorage(key, value) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {}
}

export default class OpenDeckBridge extends View {
  init(_props, cx) {
    this.prefs = checking() ? normalizePrefs({}) : normalizePrefs(readStorage(STORAGE_KEYS.prefs));
    this.cast = new CastResolver({ readTextFile, appHome });
    this.bridge = new OpenDeckBridgeClient(() => this.prefs);
    this.stats = {};
    this.workingSince = {};
    this.knownAgentsCache = [];
    this.showDiagnostics = false;
    this.lastSnapshot = null;

    if (checking()) return;

    // Periodic stats scan (context % and model name, matching Herdr's agents mod).
    cx.timer.every(BRIDGE_DEFAULTS.statsPeriodMs, (cx) => this.refreshStats(cx));
    this.refreshStats(cx);
    this.refreshKnownAgents(cx);

    // Periodic push & sprite hydration loop.
    cx.timer.every(BRIDGE_DEFAULTS.pushIntervalMs, (cx) => this.syncNow(cx, false));

    // Start instant HTTP long-poll loop for hardware presses from OpenDeck.
    cx.spawn(async (cx) => {
      await this.bridge.startPolling(
        async (cmds) => {
          for (const cmd of cmds) {
            await this.handleCommand(cmd);
          }
          await this.syncNow(cx, true);
        },
        () => cx.notify(),
      );
    });

    // Listen for palette / key commands targeted at this mod.
    cx.spawn(async (cx) => {
      for (;;) {
        const cmd = await nextCommand();
        if (cmd === "reconnect") {
          await this.bridge.forceRefresh();
          await this.syncNow(cx, true);
          if (this.showDiagnostics) await this.bridge.fetchDebug();
          cx.notify();
        } else if (cmd === "page-next") {
          await this.bridge.setPage({ delta: 1 });
          cx.notify();
        } else if (cmd === "page-prev") {
          await this.bridge.setPage({ delta: -1 });
          cx.notify();
        } else if (cmd === "diagnostics") {
          this.showDiagnostics = !this.showDiagnostics;
          if (this.showDiagnostics) await this.bridge.fetchDebug();
          cx.notify();
        }
      }
    });
  }

  async close() {
    this.bridge.stop();
    await this.bridge.notifyClosed();
  }

  savePrefs() {
    if (!checking()) writeStorage(STORAGE_KEYS.prefs, this.prefs);
  }

  trackWorkingSince(list, now) {
    const alive = new Set();
    for (const a of list) {
      alive.add(a.address);
      if (a.status === "working") {
        if (!this.workingSince[a.address]) this.workingSince[a.address] = now;
      } else {
        delete this.workingSince[a.address];
      }
    }
    for (const addr of Object.keys(this.workingSince)) {
      if (!alive.has(addr)) delete this.workingSince[addr];
    }
  }

  refreshKnownAgents(cx) {
    cx.spawn(async (innerCx) => {
      try {
        const list = await knownAgents();
        if (Array.isArray(list) && list.length > 0) {
          this.knownAgentsCache = list;
          await this.syncNow(innerCx, false);
          innerCx.notify();
        }
      } catch {}
    });
  }

  refreshStats(cx) {
    cx.spawn(async (cx) => {
      const list = agents();
      if (!list.length) return;
      const reads = await Promise.allSettled(list.map((a) => hc(["read", a.address])));
      const next = {};
      reads.forEach((result, i) => {
        const addr = list[i].address;
        const prev = this.stats[addr];
        if (result.status === "rejected" || result.value?.code !== 0) {
          if (prev) next[addr] = prev;
          return;
        }
        next[addr] = {
          model: parseModel(result.value.stdout) ?? prev?.model ?? null,
          ctx: parseContext(result.value.stdout),
        };
      });
      if (JSON.stringify(next) === JSON.stringify(this.stats)) return;
      this.stats = next;
      cx.notify();
    });
  }

  computeSnapshot() {
    const now = Date.now();
    const list = agents();
    this.trackWorkingSince(list, now);
    const layoutTree = layout();
    const layoutName = typeof shared("layout") === "string" ? shared("layout") : "main";
    const agentsModName = detectAgentsModName(layoutTree);
    const packConfig = this.cast.getPackConfig(agentsModName);
    const sortMode = shared("agents.sort") === "grouped" ? "grouped" : "priority";

    const newMenu = shared("new-menu.agents");
    const sharedKnown = newMenu && typeof newMenu === "object"
      ? (Array.isArray(newMenu[""]) ? newMenu[""] : Object.values(newMenu).find(Array.isArray) ?? [])
      : [];
    const knownAgentsList = this.knownAgentsCache.length > 0 ? this.knownAgentsCache : sharedKnown;

    return {
      agentsModName,
      packConfig,
      snapshot: buildSnapshot({
        agentsList: list,
        terminalsList: terminals(),
        spacesList: spaces(),
        knownAgentsList,
        focusedInfo: focused(),
        themeObj: theme(),
        settingsObj: settings(),
        layoutName,
        agentsModName,
        packConfig,
        sortMode,
        statsByAddress: this.stats,
        workingSinceByAddress: this.workingSince,
        resolveHero: (address) => this.cast.resolveHero({
          address,
          packConfig,
          sharedReader: (key) => shared(key),
        }),
        resolveIconSvg: (iconPath) => this.cast.getCachedSprite(iconPath),
        now,
      }),
    };
  }

  async syncNow(cx, force = false) {
    if (checking()) return;
    const { agentsModName, snapshot } = this.computeSnapshot();

    // Hydrate pack config & missing sprite SVGs asynchronously before pushing.
    let hydrated = false;
    if (agentsModName && agentsModName !== "agents" && !this.cast.configCache.has(agentsModName)) {
      await this.cast.ensurePackConfig(agentsModName);
      hydrated = true;
    }

    const spritePaths = new Set();
    for (const a of snapshot.agents) {
      if (a.hero?.spritePath && !a.hero.svg) spritePaths.add(a.hero.spritePath);
      if (a.programIconPath && !a.programIconSvg) spritePaths.add(a.programIconPath);
    }
    for (const k of snapshot.knownAgents ?? []) {
      if (k.iconPath && !k.iconSvg) spritePaths.add(k.iconPath);
    }
    if (spritePaths.size > 0) {
      await Promise.all([...spritePaths].map((p) => this.cast.ensureSprite(p)));
      hydrated = true;
    }

    const finalSnapshot = hydrated ? this.computeSnapshot().snapshot : snapshot;
    this.lastSnapshot = finalSnapshot;

    const wasConnected = this.bridge.connected;
    const prevPage = this.bridge.deckPage;
    await this.bridge.pushState(finalSnapshot, force);
    if (hydrated || wasConnected !== this.bridge.connected || prevPage !== this.bridge.deckPage) {
      cx.notify();
    }
  }

  async handleCommand(cmd) {
    const layoutTree = layout();
    const agentsModName = detectAgentsModName(layoutTree);
    const packConfig = this.cast.getPackConfig(agentsModName);
    return executeDeckCommand(cmd, {
      run,
      exec,
      hc,
      agents,
      focused,
      themes,
      settings,
      packConfig,
      raiseWindowEnabled: this.prefs.raiseWindow,
      platform: hostWindow()?.platform ?? "macos",
    });
  }

  render(cx) {
    const t = theme();
    const { snapshot } = this.computeSnapshot();
    this.lastSnapshot = snapshot;

    // Trigger an immediate reactive sync on state changes when not checking.
    if (!checking()) {
      cx.spawn(async (innerCx) => {
        await this.syncNow(innerCx, false);
      });
    }

    if (props()?.compact) {
      return compactBridgeView({
        connected: this.bridge.connected,
        snapshot,
        page: this.bridge.deckPage,
        totalPages: this.bridge.deckTotalPages,
        t,
        onOpen: () => openOverlay({
          mod: "opendeck-bridge",
          kind: "window",
          width: 480,
          height: 660,
          key: "opendeck-bridge",
          keep: true,
        }),
      });
    }

    const overlayId = props()?.overlay ?? null;
    const activeSpaceId = snapshot.spaces.find((s) => s.active)?.id ?? null;
    const defaultAgent = snapshot.knownAgents.find((k) => k.installed) ?? snapshot.knownAgents[0] ?? null;

    return fullBridgeView({
      t,
      snapshot,
      bridge: this.bridge,
      prefs: this.prefs,
      showDiagnostics: this.showDiagnostics,
      canClose: Boolean(overlayId),
      onClose: () => {
        if (overlayId) closeOverlay(overlayId);
      },
      onReconnect: () => {
        cx.spawn(async (innerCx) => {
          await this.bridge.forceRefresh();
          await this.syncNow(innerCx, true);
          if (this.showDiagnostics) await this.bridge.fetchDebug();
          innerCx.notify();
        });
      },
      onPrevPage: () => {
        cx.spawn(async (innerCx) => {
          await this.bridge.setPage({ delta: -1 });
          innerCx.notify();
        });
      },
      onNextPage: () => {
        cx.spawn(async (innerCx) => {
          await this.bridge.setPage({ delta: 1 });
          innerCx.notify();
        });
      },
      onFocusAgent: (address) => {
        run("agent.focus", { terminal: address });
      },
      onNewAgent: () => {
        const args = {};
        if (activeSpaceId) args.space = activeSpaceId;
        if (defaultAgent?.run?.length) args.argv = defaultAgent.run;
        run("tab.new", args);
      },
      onNewSpace: () => {
        const args = {};
        if (defaultAgent?.run?.length) args.argv = defaultAgent.run;
        run("space.new", args);
      },
      onUrgent: () => {
        cx.spawn(async () => {
          await this.handleCommand({ type: "agent.urgent", payload: { raiseWindow: false } });
        });
      },
      onToggleRaise: () => {
        this.prefs = { ...this.prefs, raiseWindow: !this.prefs.raiseWindow };
        this.savePrefs();
        cx.notify();
      },
      onToggleDiagnostics: () => {
        this.showDiagnostics = !this.showDiagnostics;
        if (this.showDiagnostics) {
          cx.spawn(async (innerCx) => {
            await this.bridge.fetchDebug();
            innerCx.notify();
          });
        }
        cx.notify();
      },
      onClearLogs: () => {
        cx.spawn(async (innerCx) => {
          await this.bridge.clearLogs();
          innerCx.notify();
        });
      },
    });
  }
}
