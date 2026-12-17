export const BRIDGE_DEFAULTS = {
  host: "127.0.0.1",
  port: 47321,
  pageSize: 6,
  raiseWindow: true,
  pollWaitMs: 15000,
  pushIntervalMs: 450,
  heartbeatMs: 2500,
  statsPeriodMs: 15000,
};

export const STORAGE_KEYS = {
  prefs: "opendeck-bridge.prefs.v1",
};

export const FALLBACK_HEROES = [
  { id: "atlas", name: "Atlas", accent: "#38bdf8" },
  { id: "nova", name: "Nova", accent: "#f472b6" },
  { id: "byte", name: "Byte", accent: "#4ade80" },
  { id: "spark", name: "Spark", accent: "#fbbf24" },
  { id: "cipher", name: "Cipher", accent: "#a78bfa" },
  { id: "echo", name: "Echo", accent: "#2dd4bf" },
  { id: "pulse", name: "Pulse", accent: "#fb7185" },
  { id: "orbit", name: "Orbit", accent: "#60a5fa" },
];

export const DEFAULT_MOODS = {
  working: "Working",
  idle: "Idle",
  done: "Done",
  blocked: "Needs you",
};

export function normalizePrefs(raw) {
  const src = raw && typeof raw === "object" ? raw : {};
  const portNum = Number(src.port);
  const pageSizeNum = Number(src.pageSize);
  return {
    host: typeof src.host === "string" && src.host.trim() ? src.host.trim() : BRIDGE_DEFAULTS.host,
    port: Number.isInteger(portNum) && portNum >= 1024 && portNum <= 65535 ? portNum : BRIDGE_DEFAULTS.port,
    pageSize: Number.isInteger(pageSizeNum) && pageSizeNum >= 1 && pageSizeNum <= 32 ? pageSizeNum : BRIDGE_DEFAULTS.pageSize,
    raiseWindow: typeof src.raiseWindow === "boolean" ? src.raiseWindow : BRIDGE_DEFAULTS.raiseWindow,
  };
}

export function bridgeBaseUrl(prefs) {
  const p = normalizePrefs(prefs);
  return `http://${p.host}:${p.port}`;
}
