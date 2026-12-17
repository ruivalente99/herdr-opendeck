import { BRIDGE_DEFAULTS, bridgeBaseUrl } from "./config.js";

/**
 * Computes a fast fingerprint of the snapshot excluding timestamps so unchanged states
 * only re-send on heartbeat intervals.
 */
export function snapshotDigest(snapshot) {
  if (!snapshot) return "";
  const { timestamp: _ts, ...rest } = snapshot;
  return JSON.stringify(rest);
}

/**
 * Manages localhost HTTP push + long-poll command delivery with the Rust OpenDeck plugin.
 */
export class OpenDeckBridgeClient {
  constructor(getPrefs) {
    this.getPrefs = getPrefs;
    this.connected = false;
    this.lastError = null;
    this.lastSyncAt = 0;
    this.lastDigest = "";
    this.deckPage = 0;
    this.deckTotalPages = 1;
    this.deckPageSize = BRIDGE_DEFAULTS.pageSize;
    this.lastCommand = null;
    this.debugInfo = null;
    this.stopped = false;
    this.polling = false;
    this.pushInFlight = false;
    this.backoffMs = 500;
  }

  baseUrl() {
    return bridgeBaseUrl(this.getPrefs());
  }

  async pushState(snapshot, force = false) {
    if (this.stopped || this.pushInFlight || !snapshot) return false;
    const now = Date.now();
    const digest = snapshotDigest(snapshot);
    if (!force && this.connected && digest === this.lastDigest && now - this.lastSyncAt < BRIDGE_DEFAULTS.heartbeatMs) {
      return true;
    }

    this.pushInFlight = true;
    try {
      const res = await fetch(`${this.baseUrl()}/api/state`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(snapshot),
      });
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const data = await res.json().catch(() => null);
      this.connected = true;
      this.lastError = null;
      this.lastDigest = digest;
      this.lastSyncAt = now;
      this.backoffMs = 500;
      if (data && typeof data === "object") {
        if (typeof data.page === "number") this.deckPage = data.page;
        if (typeof data.totalPages === "number") this.deckTotalPages = Math.max(1, data.totalPages);
        if (typeof data.pageSize === "number") this.deckPageSize = Math.max(1, data.pageSize);
      }
      return true;
    } catch (err) {
      this.connected = false;
      this.lastError = String(err?.message ?? err).slice(0, 140);
      return false;
    } finally {
      this.pushInFlight = false;
    }
  }

  async setPage({ page, delta }) {
    if (this.stopped) return false;
    try {
      const res = await fetch(`${this.baseUrl()}/api/page`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(delta != null ? { delta } : { page }),
      });
      if (!res.ok) return false;
      const data = await res.json().catch(() => null);
      if (data && typeof data === "object") {
        if (typeof data.page === "number") this.deckPage = data.page;
        if (typeof data.totalPages === "number") this.deckTotalPages = Math.max(1, data.totalPages);
      }
      return true;
    } catch {
      return false;
    }
  }

  async startPolling(onCommands, onUpdate) {
    if (this.polling || this.stopped) return;
    this.polling = true;
    try {
      while (!this.stopped) {
        try {
          const res = await fetch(`${this.baseUrl()}/api/commands/poll?waitMs=${BRIDGE_DEFAULTS.pollWaitMs}`);
          if (!res.ok) throw new Error(`HTTP ${res.status}`);
          const data = await res.json();
          const wasConnected = this.connected;
          this.connected = true;
          this.lastError = null;
          this.backoffMs = 500;

          let pageChanged = false;
          if (typeof data?.page === "number" && data.page !== this.deckPage) {
            this.deckPage = data.page;
            pageChanged = true;
          }
          if (typeof data?.totalPages === "number" && data.totalPages !== this.deckTotalPages) {
            this.deckTotalPages = Math.max(1, data.totalPages);
            pageChanged = true;
          }

          const cmds = Array.isArray(data?.commands) ? data.commands : [];
          if (cmds.length > 0) {
            this.lastCommand = `${cmds[cmds.length - 1].type} (${new Date().toLocaleTimeString()})`;
            await onCommands(cmds);
            onUpdate?.();
          } else if (!wasConnected || pageChanged) {
            onUpdate?.();
          }
        } catch (err) {
          if (this.stopped) break;
          const wasConnected = this.connected;
          this.connected = false;
          this.lastError = String(err?.message ?? err).slice(0, 140);
          if (wasConnected) onUpdate?.();
          await new Promise((r) => setTimeout(r, this.backoffMs));
          this.backoffMs = Math.min(4000, Math.round(this.backoffMs * 1.5));
        }
      }
    } finally {
      this.polling = false;
    }
  }

  async fetchDebug() {
    if (this.stopped) return null;
    try {
      const res = await fetch(`${this.baseUrl()}/api/debug`);
      if (!res.ok) return null;
      const data = await res.json().catch(() => null);
      if (data && typeof data === "object") {
        this.debugInfo = data;
      }
      return this.debugInfo;
    } catch {
      return null;
    }
  }

  async forceRefresh() {
    if (this.stopped) return false;
    try {
      const res = await fetch(`${this.baseUrl()}/api/debug/refresh`, { method: "POST" });
      return res.ok;
    } catch {
      return false;
    }
  }

  async clearLogs() {
    if (this.stopped) return false;
    try {
      const res = await fetch(`${this.baseUrl()}/api/debug/clear-logs`, { method: "POST" });
      if (res.ok) await this.fetchDebug();
      return res.ok;
    } catch {
      return false;
    }
  }

  async notifyClosed() {
    try {
      await fetch(`${this.baseUrl()}/api/bridge-closed`, { method: "POST" });
    } catch {}
  }

  stop() {
    this.stopped = true;
  }
}
