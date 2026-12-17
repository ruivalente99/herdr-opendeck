import { div, image, svg } from "gpui-kit";
import { h_flex, v_flex } from "gpui-base";
import { paginate } from "./snapshot.js";

const STATUS_LABEL = {
  blocked: "NEEDS YOU",
  done: "DONE",
  working: "WORKING",
  idle: "IDLE",
};

function statusColor(status, t) {
  if (status === "blocked") return t.blocked ?? "#f43f5e";
  if (status === "done") return t.done ?? "#22c55e";
  if (status === "working") return t.working ?? t.accent ?? "#38bdf8";
  return t.dim ?? "#64748b";
}

function chipButton(id, label, t, onClick, { active = false, danger = false, tip = label } = {}) {
  const border = danger ? t.blocked : active ? t.accent : t.border;
  const fg = danger ? t.blocked : active ? t.accent : t.foreground;
  const bg = active ? t.selected : t.raised;
  return div().id(id).h(26).px(9).rounded(6)
    .bg(bg).border(1).border_color(border).text_color(fg)
    .flex().items_center().justify_center().text_size(11).font_medium()
    .cursor_pointer().role("button").tooltip(tip)
    .hover((el) => el.bg(t.hover))
    .on_click(onClick)
    .child(label);
}

function shortProvider(raw) {
  const s = String(raw ?? "").trim().toLowerCase();
  if (!s) return "AGENT";
  if (s === "antigravity" || s === "agy") return "AGY";
  if (s === "claude" || s === "claude-code" || s === "claude code") return "CLAUDE";
  if (s === "pi") return "PI";
  if (s === "codex" || s === "openai-codex") return "CODEX";
  if (s === "gemini" || s === "gemini-cli") return "GEMINI";
  return s.toUpperCase().slice(0, 9);
}

function lcdKeyCard(slotIdx, agent, t, onFocus) {
  const id = `deck-slot-${slotIdx}`;
  if (!agent) {
    return v_flex().id(id).flex_1().h(124).p(8).rounded(10)
      .bg(t.surface).border(1).border_color(t.border)
      .items_center().justify_center().gap(4)
      .child(div().text_size(12).font_semibold().text_color(t.dim).child(`Slot ${slotIdx + 1}`))
      .child(div().text_size(10).text_color(t.dim).child("Empty"));
  }

  const color = statusColor(agent.status, t);
  const borderColor = agent.status === "blocked" ? t.blocked : agent.focused ? t.accent : color;
  const spritePath = agent.hero?.spritePath;
  const truncate = (s, max) => (s.length > max ? `${s.slice(0, max - 1)}…` : s);
  const providerLabel = shortProvider(agent.program);
  const spaceLabel = truncate(agent.spaceName || agent.address, 11);
  const rawTab = agent.title && agent.title.toLowerCase() !== String(agent.program ?? "").toLowerCase()
    ? agent.title
    : (agent.tabName && !/^\d+$/.test(agent.tabName) ? agent.tabName : `Tab ${agent.tabIndex || 1}`);
  const tabLabel = truncate(rawTab, 14);

  return v_flex().id(id).flex_1().h(124).p(7).rounded(10)
    .bg(agent.focused ? t.selected : t.raised)
    .border(1).border_color(borderColor)
    .overflow_hidden().justify_between().cursor_pointer().role("button")
    .tooltip(`${agent.hero?.name || providerLabel} · ${agent.spaceName} · ${tabLabel}`)
    .hover((el) => el.bg(t.hover))
    .on_click(() => onFocus(agent.address))
    .child(
      h_flex().w_full().items_center().justify_between()
        .child(
          h_flex().gap(5).items_center()
            .when(Boolean(agent.programIconPath), (el) =>
              el.child(
                agent.programTint
                  ? svg(agent.programIconPath).size(16).flex_none().text_color(t.foreground)
                  : image(agent.programIconPath).w(16).h(16).flex_none(),
              ),
            )
            .child(div().text_size(11).font_bold().text_color(t.foreground).child(spaceLabel)),
        )
        .child(div().size(8).rounded(4).bg(color)),
    )
    .child(
      h_flex().w_full().justify_center()
        .child(div().text_size(10).font_medium().text_color(t.muted).child(tabLabel)),
    )
    .child(
      v_flex().w_full().h(58).overflow_hidden().items_center().justify_start()
        .when(Boolean(spritePath), (el) =>
          el.child(image(spritePath).w(78).h(78).flex_none()),
        )
        .when(!spritePath && Boolean(agent.programIconPath), (el) =>
          el.child(
            agent.programTint
              ? svg(agent.programIconPath).size(42).flex_none().text_color(t.foreground)
              : image(agent.programIconPath).w(42).h(42).flex_none(),
          ),
        ),
    );
}

/**
 * Compact status-bar pill when mounted with `{ compact: true }`.
 */
export function compactBridgeView({ connected, snapshot, page, totalPages, t, onOpen }) {
  const count = snapshot?.agents?.length ?? 0;
  const blocked = (snapshot?.agents ?? []).filter((a) => a.status === "blocked").length;
  const dotColor = !connected ? t.dim : blocked > 0 ? t.blocked : t.done;
  return h_flex().id("opendeck-compact-pill").h(22).px(8).gap(6).rounded(6)
    .items_center().cursor_pointer().role("button")
    .bg(t.raised).border(1).border_color(connected ? t.border : t.dim)
    .hover((el) => el.bg(t.hover))
    .on_click(onOpen)
    .child(div().size(7).rounded(4).bg(dotColor))
    .child(svg("mods/opendeck-bridge/icon.svg").size(12).flex_none().text_color(t.foreground))
    .child(div().text_size(10.5).text_color(t.foreground).child(connected ? `Deck P${page + 1}/${totalPages}` : "Deck offline"))
    .when(count > 0, (el) => el.child(div().text_size(10).text_color(t.muted).child(`(${count})`)));
}

/**
 * Full deck-agnostic live preview & OpenDeck Bridge control panel.
 */
export function fullBridgeView({
  t,
  snapshot,
  bridge,
  prefs,
  showDiagnostics,
  onReconnect,
  onPrevPage,
  onNextPage,
  onFocusAgent,
  onNewAgent,
  onNewSpace,
  onUrgent,
  onToggleRaise,
  onToggleDiagnostics,
  onClearLogs,
  onClose,
  canClose,
}) {
  const agents = snapshot?.agents ?? [];
  const spacesCount = snapshot?.spaces?.length ?? 0;
  const providersCount = snapshot?.knownAgents?.length ?? 0;
  const paged = paginate(agents, bridge.deckPage, prefs.pageSize);
  const topRow = [0, 1, 2].map((i) => paged.items[i] ?? null);
  const bottomRow = [3, 4, 5].map((i) => paged.items[i] ?? null);
  const blockedCount = agents.filter((a) => a.status === "blocked").length;
  const doneCount = agents.filter((a) => a.status === "done").length;
  const dbg = bridge.debugInfo;
  const recentErrors = Array.isArray(dbg?.recentErrors) ? dbg.recentErrors : [];
  const recentCommands = Array.isArray(dbg?.recentCommands) ? dbg.recentCommands.slice(-3).reverse() : [];

  return v_flex().size_full().p(14).gap(10).bg(t.chrome).text_color(t.foreground)
    // Header
    .child(
      h_flex().w_full().items_center().justify_between().gap(8)
        .child(
          h_flex().gap(8).items_center()
            .child(svg("mods/opendeck-bridge/icon.svg").size(18).flex_none().text_color(t.accent))
            .child(
              v_flex().gap(1)
                .child(div().text_size(13.5).font_semibold().text_color(t.foreground).child("OpenDeck Bridge"))
                .child(
                  div().text_size(10.5).text_color(t.muted)
                    .child(`Pack: ${snapshot?.pack?.name ?? "Herdr"} · ${spacesCount} spaces · ${providersCount} providers`),
                ),
            ),
        )
        .child(
          h_flex().gap(6).items_center()
            .child(
              h_flex().px(8).h(22).rounded(11).gap(5).items_center()
                .bg(t.surface).border(1).border_color(bridge.connected ? t.done : t.blocked)
                .child(div().size(7).rounded(4).bg(bridge.connected ? t.done : t.blocked))
                .child(div().text_size(10).font_medium().text_color(bridge.connected ? t.done : t.blocked)
                  .child(bridge.connected ? "Connected" : "Waiting")),
            )
            .when(canClose, (el) =>
              el.child(chipButton("deck-close", "✕", t, onClose, { tip: "Close OpenDeck Bridge window (native background sync continues)" })),
            ),
        ),
    )

    // Summary & quick spawn bar
    .child(
      h_flex().w_full().px(10).py(6).rounded(8).bg(t.surface).border(1).border_color(t.border)
        .items_center().justify_between().gap(8)
        .child(
          h_flex().gap(10).items_center()
            .child(div().text_size(11).text_color(t.foreground).child(`${agents.length} agents`))
            .when(blockedCount > 0, (el) =>
              el.child(div().text_size(11).font_semibold().text_color(t.blocked).child(`${blockedCount} needs you`)),
            )
            .when(doneCount > 0, (el) =>
              el.child(div().text_size(11).text_color(t.done).child(`${doneCount} done`)),
            ),
        )
        .child(
          h_flex().gap(6).items_center()
            .child(chipButton("deck-new-agent", "+ Agent", t, onNewAgent, { tip: "Spawn a new agent tab in the active space" }))
            .child(chipButton("deck-new-space", "+ Space", t, onNewSpace, { tip: "Create a new space with an agent" })),
        ),
    )

    // Live Deck LCD Preview (2x3 LCD Keys + Nav Keys + 4 Rotary Dial Modes)
    .child(
      v_flex().w_full().p(10).gap(8).rounded(12).bg(t.background).border(1).border_color(t.border)
        .child(
          h_flex().w_full().items_center().justify_between()
            .child(div().text_size(10).font_semibold().text_color(t.muted).child("OPENDECK LIVE LCD PREVIEW"))
            .child(div().text_size(10).text_color(t.dim).child(`Page ${paged.page + 1}/${paged.totalPages} · Click key to focus`)),
        )
        .child(
          h_flex().w_full().gap(8)
            .children(topRow.map((agent, idx) => lcdKeyCard(idx, agent, t, onFocusAgent))),
        )
        .child(
          h_flex().w_full().gap(8)
            .children(bottomRow.map((agent, idx) => lcdKeyCard(idx + 3, agent, t, onFocusAgent))),
        )
        // Navigation row
        .child(
          h_flex().w_full().gap(8).pt(2)
            .child(
              div().id("deck-prev-page").flex_1().h(30).rounded(7)
                .bg(t.surface).border(1).border_color(t.border)
                .flex().items_center().justify_center().text_size(11).text_color(t.foreground)
                .cursor_pointer().role("button").hover((el) => el.bg(t.hover))
                .on_click(onPrevPage)
                .child("◀ Prev Page"),
            )
            .child(
              div().id("deck-urgent-btn").flex_1().h(30).rounded(7)
                .bg(blockedCount > 0 ? t.selected : t.surface)
                .border(1).border_color(blockedCount > 0 ? t.blocked : t.border)
                .flex().items_center().justify_center().text_size(11)
                .text_color(blockedCount > 0 ? t.blocked : t.foreground)
                .cursor_pointer().role("button").hover((el) => el.bg(t.hover))
                .on_click(onUrgent)
                .child(blockedCount > 0 ? `! Urgent (${blockedCount})` : `Page ${paged.page + 1}/${paged.totalPages}`),
            )
            .child(
              div().id("deck-next-page").flex_1().h(30).rounded(7)
                .bg(t.surface).border(1).border_color(t.border)
                .flex().items_center().justify_center().text_size(11).text_color(t.foreground)
                .cursor_pointer().role("button").hover((el) => el.bg(t.hover))
                .on_click(onNextPage)
                .child("Next Page ▶"),
            ),
        )
        // Rotary dial modes reference row
        .child(
          h_flex().w_full().gap(6).pt(2)
            .child(
              v_flex().flex_1().py(5).rounded(7).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9).font_semibold().text_color(t.muted).child("PAGES"))
                .child(div().text_size(8.5).text_color(t.dim).child("Pages / Urgent")),
            )
            .child(
              v_flex().flex_1().py(5).rounded(7).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9).font_semibold().text_color(t.muted).child("CONTROL"))
                .child(div().text_size(8.5).text_color(t.dim).child("Agents / Menu")),
            )
            .child(
              v_flex().flex_1().py(5).rounded(7).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9).font_semibold().text_color(t.muted).child("SPACES"))
                .child(div().text_size(8.5).text_color(t.dim).child("Spaces / Tabs")),
            )
            .child(
              v_flex().flex_1().py(5).rounded(7).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9).font_semibold().text_color(t.muted).child("SCROLL"))
                .child(div().text_size(8.5).text_color(t.dim).child("Scroll / Zoom")),
            ),
        ),
    )

    // Footer controls & optional Diagnostics drawer
    .child(
      v_flex().w_full().p(10).gap(7).rounded(8).bg(t.surface).border(1).border_color(t.border)
        .child(
          h_flex().w_full().items_center().justify_between().gap(8)
            .child(div().text_size(10.5).text_color(t.muted).child(`http://${prefs.host}:${prefs.port}`))
            .child(
              h_flex().gap(6)
                .child(chipButton("deck-raise-toggle", prefs.raiseWindow ? "Raise: ON" : "Raise: OFF", t, onToggleRaise, {
                  active: prefs.raiseWindow,
                  tip: "Bring Herdr to front when focusing an agent from OpenDeck",
                }))
                .child(chipButton("deck-debug-toggle", showDiagnostics ? "Debug ▲" : "Debug ▼", t, onToggleDiagnostics, {
                  active: showDiagnostics,
                  tip: "Inspect live plugin diagnostics, crash logs, and recent commands",
                }))
                .child(chipButton("deck-reconnect", "Refresh", t, onReconnect, {
                  tip: "Force redraw all OpenDeck keys and sync state",
                })),
            ),
        )
        .when(Boolean(bridge.lastCommand) && !showDiagnostics, (el) =>
          el.child(div().text_size(10).text_color(t.dim).child(`Last deck action: ${bridge.lastCommand}`)),
        )
        .when(!bridge.connected && Boolean(bridge.lastError), (el) =>
          el.child(div().text_size(10).text_color(t.blocked).child(`OpenDeck plugin not reachable (${bridge.lastError})`)),
        )
        .when(Boolean(showDiagnostics), (el) =>
          el.child(
            v_flex().w_full().pt(6).gap(4).border_t(1).border_color(t.border)
              .child(
                h_flex().w_full().items_center().justify_between()
                  .child(
                    div().text_size(10).font_semibold().text_color(t.foreground)
                      .child(dbg
                        ? `Sync: ${dbg.syncSource} · Mode: ${dbg.browseMode} · Overlay: ${dbg.overlay}`
                        : "Diagnostics unavailable (plugin offline)"),
                  )
                  .child(chipButton("deck-clear-logs", "Clear Logs", t, onClearLogs, {
                    tip: "Clear plugin.log, crash.log, and recent error history",
                  })),
              )
              .when(Boolean(dbg), (inner) =>
                inner
                  .child(
                    div().text_size(9.5).text_color(t.muted)
                      .child(`Uptime ${dbg.uptimeSec ?? 0}s · ${dbg.agentCount ?? 0} agents · ${dbg.spaceCount ?? 0} spaces · ${dbg.providerCount ?? 0} providers · ${dbg.cachedInstances ?? 0} keys`),
                  )
                  .child(
                    div().text_size(9.5).text_color(t.dim)
                      .child(`Logs: ${dbg.paths?.pluginLog ?? "~/.config/herdr-app/data/opendeck/plugin.log"}`),
                  )
                  .when(recentErrors.length > 0, (errEl) =>
                    errEl.child(
                      div().text_size(9.5).text_color(t.blocked)
                        .child(`Errors (${recentErrors.length}): ${recentErrors[recentErrors.length - 1]}`),
                    ),
                  )
                  .when(recentCommands.length > 0, (cmdEl) =>
                    cmdEl.child(
                      div().text_size(9.5).text_color(t.dim)
                        .child(`Recent: ${recentCommands.join(" · ")}`),
                    ),
                  ),
              ),
          ),
        ),
    );
}
