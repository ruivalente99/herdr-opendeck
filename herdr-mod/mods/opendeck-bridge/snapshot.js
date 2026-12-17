import { DEFAULT_MOODS } from "./config.js";
import { formatPackTitle } from "./cast.js";

const RANK = { blocked: 4, done: 3, working: 2, idle: 1 };
const MINUTE = 60000;
const TAIL_LINES = 12;

const USED_PATTERNS = [
  /\bctx (\d{1,3})%/,
  /[▓█▒░]{3,}\s*(\d{1,3})%/,
  /(\d{1,3}(?:\.\d+)?)%\/\d+(?:\.\d+)?[kKmM]\b/,
];
const LEFT_PATTERNS = [
  /Context left until auto-compact:\s*(\d{1,3})%/i,
  /(\d{1,3})% context left/i,
];
const MODEL_PATTERNS = [
  /\([\w.-]+\)\s+(\S+)\s+•/,
  /\b((?:Opus|Sonnet|Haiku|Fable) \d+(?:\.\d+)?)\b/,
  /\b(gpt-[\w.-]+)/,
];
const BANNER = /\b((?:Opus|Sonnet|Haiku|Fable) \d+(?:\.\d+)?) with \w+ effort/;

export function parseContext(text) {
  const lines = String(text ?? "").split("\n").filter((l) => l.trim()).slice(-TAIL_LINES).reverse();
  for (const line of lines) {
    for (const pattern of USED_PATTERNS) {
      const m = line.match(pattern);
      if (m) return Math.min(100, Math.round(Number(m[1])));
    }
    for (const pattern of LEFT_PATTERNS) {
      const m = line.match(pattern);
      if (m) return Math.max(0, 100 - Number(m[1]));
    }
  }
  return null;
}

export function parseModel(text) {
  const raw = String(text ?? "");
  const lines = raw.split("\n").filter((l) => l.trim()).slice(-TAIL_LINES).reverse();
  for (const line of lines) {
    for (const pattern of MODEL_PATTERNS) {
      const m = line.match(pattern);
      if (m) return m[1];
    }
  }
  return raw.match(BANNER)?.[1] ?? null;
}

export function cleanTitle(value) {
  return String(value ?? "")
    .replace(/^[^\p{L}\p{N}\p{Ps}\p{Pi}]+/u, "")
    .replace(/^\[ [!.] \] /, "")
    .trim();
}

function isTellingTitle(cleaned, raw, agent) {
  const prog = agent?.program?.name ?? "";
  const pathLike = /^[~/]|^[A-Za-z]:\\/.test(String(raw ?? "").replace(/^[^\p{L}\p{N}~/]+/u, ""));
  return Boolean(
    cleaned
    && cleaned !== agent?.address
    && cleaned !== prog
    && !pathLike
    && !cleaned.includes("@")
    && cleaned.toLowerCase() !== String(agent?.program?.key ?? "").toLowerCase(),
  );
}

export function agentDisplayTitle(agent, terminalInfo = null) {
  const prog = agent?.program?.name ?? "";
  if (agent?.pane_name) return agent.pane_name;

  const rawReport = terminalInfo?.report?.msg ?? agent?.report?.msg ?? "";
  const reportTitle = cleanTitle(rawReport);
  if (isTellingTitle(reportTitle, rawReport, agent)) return reportTitle;

  const rawLive = agent?.title ?? terminalInfo?.title ?? "";
  const live = cleanTitle(rawLive);
  if (isTellingTitle(live, rawLive, agent)) return live;

  if (agent?.tab_name && agent.tab_name !== String(agent.tab_index) && !/^\d+$/.test(agent.tab_name)) {
    return agent.tab_name;
  }
  return prog || agent?.space_name || agent?.address || "Agent";
}

export function normalizeStatus(status) {
  if (status === "error") return "blocked";
  if (status === "blocked" || status === "done" || status === "working" || status === "idle") return status;
  return "idle";
}

export function moodForAgent(status, workingForMs, packConfig) {
  const moods = packConfig?.mood ?? DEFAULT_MOODS;
  if (status === "working" && Array.isArray(packConfig?.roadStages)) {
    for (const stage of packConfig.roadStages) {
      if (workingForMs >= (Number(stage.afterMinutes) || 0) * MINUTE) {
        return stage.mood ?? moods.working ?? DEFAULT_MOODS.working;
      }
    }
  }
  return moods[status] ?? DEFAULT_MOODS[status] ?? "";
}

/**
 * Sorts agents using Herdr's sidebar convention:
 * - "priority": pinned first, then urgency rank (blocked > done > working > idle), then most recent seq.
 * - "grouped": space order, then pinned, then tab/pane order.
 */
export function sortAgents(agentList, spacesList = [], sortMode = "priority") {
  const list = Array.isArray(agentList) ? [...agentList] : [];
  if (sortMode === "grouped") {
    const spaceOrder = new Map((spacesList ?? []).map((s, i) => [s.id, i]));
    return list.sort((a, b) => {
      const sa = spaceOrder.get(a.space) ?? 9999;
      const sb = spaceOrder.get(b.space) ?? 9999;
      if (sa !== sb) return sa - sb;
      if (Boolean(a.pinned) !== Boolean(b.pinned)) return a.pinned ? -1 : 1;
      if ((a.tab_index ?? 0) !== (b.tab_index ?? 0)) return (a.tab_index ?? 0) - (b.tab_index ?? 0);
      return String(a.address).localeCompare(String(b.address));
    });
  }

  return list.sort((a, b) => {
    if (Boolean(a.pinned) !== Boolean(b.pinned)) return a.pinned ? -1 : 1;
    const ra = RANK[normalizeStatus(a.status)] ?? 0;
    const rb = RANK[normalizeStatus(b.status)] ?? 0;
    if (ra !== rb) return rb - ra;
    return (b.seq ?? 0) - (a.seq ?? 0);
  });
}

export function pickThemePalette(themeObj) {
  const t = themeObj && typeof themeObj === "object" ? themeObj : {};
  return {
    background: t.background ?? "#0b0f17",
    surface: t.surface ?? "#141a26",
    chrome: t.chrome ?? "#0f141e",
    border: t.border ?? "#263044",
    foreground: t.foreground ?? "#e6edf7",
    muted: t.muted ?? "#8fa0b8",
    dim: t.dim ?? "#64748b",
    accent: t.accent ?? "#38bdf8",
    working: t.working ?? t.accent ?? "#38bdf8",
    blocked: t.blocked ?? "#f43f5e",
    done: t.done ?? "#22c55e",
    idle: t.idle ?? "#64748b",
  };
}

export function paginate(items, page, pageSize = 6) {
  const size = Math.max(1, Number(pageSize) || 6);
  const totalPages = Math.max(1, Math.ceil(items.length / size));
  const safePage = Math.max(0, Math.min(totalPages - 1, Number(page) || 0));
  const start = safePage * size;
  return {
    page: safePage,
    pageSize: size,
    totalPages,
    items: items.slice(start, start + size),
  };
}

/**
 * Builds the complete v1 bridge snapshot sent to the Rust OpenDeck plugin.
 */
export function buildSnapshot({
  agentsList,
  terminalsList,
  spacesList,
  knownAgentsList,
  focusedInfo,
  themeObj,
  settingsObj,
  layoutName,
  agentsModName,
  packConfig,
  sortMode,
  statsByAddress,
  workingSinceByAddress,
  resolveHero,
  resolveIconSvg,
  now = Date.now(),
}) {
  const terminalByAddress = new Map(
    (Array.isArray(terminalsList) ? terminalsList : [])
      .filter((term) => term && typeof term.address === "string")
      .map((term) => [term.address, term]),
  );
  const ordered = sortAgents(agentsList, spacesList, sortMode);
  const agents = ordered.map((a) => {
    const status = normalizeStatus(a.status);
    const stats = statsByAddress?.[a.address] ?? {};
    const workingSince = workingSinceByAddress?.[a.address] ?? now;
    const workingFor = status === "working" ? Math.max(0, now - workingSince) : 0;
    const terminalInfo = terminalByAddress.get(a.address) ?? null;
    const progIconPath = a.program?.icon ?? null;
    const progIconSvg = progIconPath && typeof resolveIconSvg === "function" ? resolveIconSvg(progIconPath) : null;
    const resolvedHero = resolveHero(a.address);
    // When no character pack is active and an official provider icon exists, keep hero sprite null
    // so OpenDeck displays the crisp provider logo prominently instead of a generic placeholder.
    const useProviderFallback = !packConfig && Boolean(progIconPath);
    const hero = useProviderFallback
      ? { id: a.program?.key ?? "agent", name: a.program?.name ?? a.app ?? "Agent", spritePath: null, svg: null }
      : resolvedHero;
    return {
      address: a.address,
      pane: a.pane ?? null,
      space: a.space ?? null,
      spaceName: a.space_name ?? "",
      tab: a.tab ?? null,
      tabIndex: a.tab_index ?? 0,
      tabName: a.tab_name ?? "",
      title: agentDisplayTitle(a, terminalInfo),
      status,
      mood: moodForAgent(status, workingFor, packConfig),
      program: a.program?.name ?? a.app ?? "Agent",
      programIconPath: progIconPath,
      programIconSvg: progIconSvg,
      programTint: Boolean(a.program?.tint),
      model: stats.model ?? null,
      ctx: typeof stats.ctx === "number" ? stats.ctx : null,
      focused: Boolean(a.focused || (focusedInfo?.terminal && focusedInfo.terminal === a.address)),
      pinned: Boolean(a.pinned),
      seq: a.seq ?? 0,
      hero: {
        id: hero.id,
        name: hero.name,
        spritePath: hero.spritePath ?? null,
        svg: hero.svg ?? null,
      },
    };
  });

  const spaces = (spacesList ?? []).map((s) => ({
    id: s.id,
    index: s.index,
    name: s.name,
    active: Boolean(s.active),
    status: s.status ? normalizeStatus(s.status) : null,
  }));

  const knownAgents = (knownAgentsList ?? [])
    .filter((k) => k && typeof k.key === "string" && Array.isArray(k.run) && k.run.length)
    .map((k) => ({
      key: k.key,
      name: k.name ?? k.key,
      run: k.run,
      installed: Boolean(k.installed),
      iconPath: k.icon ?? null,
      iconSvg: k.icon && typeof resolveIconSvg === "function" ? resolveIconSvg(k.icon) : null,
      tint: Boolean(k.tint),
    }));

  return {
    version: 1,
    timestamp: now,
    layout: layoutName ?? "main",
    pack: {
      id: agentsModName ?? "default",
      name: formatPackTitle(agentsModName, layoutName),
      dark: Boolean(settingsObj?.dark),
    },
    theme: pickThemePalette(themeObj),
    focusedAddress: focusedInfo?.terminal ?? agents.find((a) => a.focused)?.address ?? null,
    agents,
    spaces,
    knownAgents,
  };
}
