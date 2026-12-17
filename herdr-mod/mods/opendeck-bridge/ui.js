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
 * Full Ajazz AKP03E live preview & OpenDeck Bridge control panel.
 */
export function fullBridgeView({
  t,
  snapshot,
  bridge,
  prefs,
  onReconnect,
  onPrevPage,
  onNextPage,
  onFocusAgent,
  onUrgent,
  onToggleRaise,
  onClose,
  canClose,
}) {
  const agents = snapshot?.agents ?? [];
  const paged = paginate(agents, bridge.deckPage, prefs.pageSize);
  const topRow = [0, 1, 2].map((i) => paged.items[i] ?? null);
  const bottomRow = [3, 4, 5].map((i) => paged.items[i] ?? null);
  const blockedCount = agents.filter((a) => a.status === "blocked").length;
  const doneCount = agents.filter((a) => a.status === "done").length;

  return v_flex().size_full().p(14).gap(12).bg(t.chrome).text_color(t.foreground)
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
                    .child(`Ajazz AKP03E · Pack: ${snapshot?.pack?.name ?? "Herdr"}`),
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
              el.child(chipButton("deck-close", "✕", t, onClose, { tip: "Close OpenDeck Bridge window" })),
            ),
        ),
    )

    // Summary bar
    .child(
      h_flex().w_full().px(10).py(7).rounded(8).bg(t.surface).border(1).border_color(t.border)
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
        .child(div().text_size(10.5).text_color(t.muted).child(`Page ${paged.page + 1} / ${paged.totalPages}`)),
    )

    // Ajazz AKP03E Hardware Preview (2x3 LCD Keys + 3 Bottom Nav Keys + 3 Dials)
    .child(
      v_flex().w_full().p(10).gap(8).rounded(12).bg(t.background).border(1).border_color(t.border)
        .child(
          h_flex().w_full().items_center().justify_between()
            .child(div().text_size(10).font_semibold().text_color(t.muted).child("AJAZZ AKP03E LIVE LCD PREVIEW"))
            .child(div().text_size(10).text_color(t.dim).child("Click any key to focus")),
        )
        .child(
          h_flex().w_full().gap(8)
            .children(topRow.map((agent, idx) => lcdKeyCard(idx, agent, t, onFocusAgent))),
        )
        .child(
          h_flex().w_full().gap(8)
            .children(bottomRow.map((agent, idx) => lcdKeyCard(idx + 3, agent, t, onFocusAgent))),
        )
        // Bottom 3 physical scene / pagination keys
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
        // 3 rotary dials hint row
        .child(
          h_flex().w_full().gap(8).pt(2)
            .child(
              v_flex().flex_1().py(5).rounded(8).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9.5).font_semibold().text_color(t.muted).child("DIAL 1"))
                .child(div().text_size(9).text_color(t.dim).child("Pages / Urgent")),
            )
            .child(
              v_flex().flex_1().py(5).rounded(8).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9.5).font_semibold().text_color(t.muted).child("DIAL 2"))
                .child(div().text_size(9).text_color(t.dim).child("Agents / Approve")),
            )
            .child(
              v_flex().flex_1().py(5).rounded(8).bg(t.surface).border(1).border_color(t.border).items_center()
                .child(div().text_size(9.5).font_semibold().text_color(t.muted).child("DIAL 3"))
                .child(div().text_size(9).text_color(t.dim).child("Scroll / Zoom")),
            ),
        ),
    )

    // Footer controls & diagnostics
    .child(
      v_flex().w_full().p(10).gap(8).rounded(8).bg(t.surface).border(1).border_color(t.border)
        .child(
          h_flex().w_full().items_center().justify_between().gap(8)
            .child(div().text_size(10.5).text_color(t.muted).child(`Bridge: http://${prefs.host}:${prefs.port}`))
            .child(
              h_flex().gap(6)
                .child(chipButton("deck-raise-toggle", prefs.raiseWindow ? "Raise: ON" : "Raise: OFF", t, onToggleRaise, {
                  active: prefs.raiseWindow,
                  tip: "Bring Herdr to front when focusing an agent from OpenDeck",
                }))
                .child(chipButton("deck-reconnect", "Sync Now", t, onReconnect, {
                  tip: "Force push current state to OpenDeck plugin",
                })),
            ),
        )
        .when(Boolean(bridge.lastCommand), (el) =>
          el.child(div().text_size(10).text_color(t.dim).child(`Last deck action: ${bridge.lastCommand}`)),
        )
        .when(!bridge.connected && Boolean(bridge.lastError), (el) =>
          el.child(div().text_size(10).text_color(t.blocked).child(`OpenDeck plugin not reachable (${bridge.lastError})`)),
        ),
    );
}
