use crate::state::{AgentSnapshot, KnownAgentInfo, SpaceSnapshot, ThemePalette};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;

const CARD_SIZE: u32 = 144;

/// Encodes raw SVG markup as a data URI accepted by OpenDeck's `setImage`.
pub fn svg_to_data_uri(svg: &str) -> String {
    format!("data:image/svg+xml;base64,{}", STANDARD.encode(svg.as_bytes()))
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    let trimmed = input.trim();
    let count = trimmed.chars().count();
    if count <= max_chars {
        return trimmed.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let prefix: String = trimmed.chars().take(max_chars - 1).collect();
    format!("{}…", prefix)
}

/// Extracts `(viewBox, inner_elements)` from a character sprite SVG so it can be nested
/// crisply inside the 144x144 key card with `shape-rendering="crispEdges"`.
pub fn extract_nested_sprite(raw_svg: &str) -> Option<(String, String)> {
    let start_tag = raw_svg.find("<svg")?;
    let open_end = raw_svg[start_tag..].find('>')? + start_tag;
    let close_tag = raw_svg.rfind("</svg>")?;
    if close_tag <= open_end {
        return None;
    }

    let header = &raw_svg[start_tag..=open_end];
    let view_box = extract_attr(header, "viewBox").unwrap_or_else(|| "0 0 32 32".to_string());
    let inner = strip_tag_block(&raw_svg[open_end + 1..close_tag], "title");
    Some((view_box, inner))
}

/// Embeds a vector provider SVG icon (Claude, Antigravity, Copilot, Pi, Codex, etc.) cleanly
/// at `(x, y, size, size)`, resolving `currentColor` and preserving `fill-rule` for monochrome icons.
pub fn embed_provider_icon(
    raw_svg: &str,
    tint: bool,
    x: u32,
    y: u32,
    size: u32,
    tint_color: &str,
) -> Option<String> {
    let start_tag = raw_svg.find("<svg")?;
    let open_end = raw_svg[start_tag..].find('>')? + start_tag;
    let close_tag = raw_svg.rfind("</svg>")?;
    if close_tag <= open_end {
        return None;
    }

    let header = &raw_svg[start_tag..=open_end];
    let view_box = extract_attr(header, "viewBox").unwrap_or_else(|| "0 0 24 24".to_string());
    let fill_rule = extract_attr(header, "fill-rule");
    let root_fill = extract_attr(header, "fill");
    let mut inner = strip_tag_block(&raw_svg[open_end + 1..close_tag], "title");
    inner = inner.replace("currentColor", tint_color);

    let use_tint = tint
        || root_fill
            .as_deref()
            .map(|f| f.eq_ignore_ascii_case("currentColor"))
            .unwrap_or(false);
    let fill_attr = if use_tint {
        format!(r#" fill="{}" color="{}""#, xml_escape(tint_color), xml_escape(tint_color))
    } else if let Some(rf) = root_fill {
        format!(r#" fill="{}""#, xml_escape(&rf))
    } else {
        String::new()
    };
    let rule_attr = fill_rule
        .map(|r| format!(r#" fill-rule="{}""#, xml_escape(&r)))
        .unwrap_or_default();

    Some(format!(
        r#"<svg x="{x}" y="{y}" width="{size}" height="{size}" viewBox="{vb}"{fill_attr}{rule_attr}>{inner}</svg>"#,
        x = x,
        y = y,
        size = size,
        vb = xml_escape(&view_box),
        fill_attr = fill_attr,
        rule_attr = rule_attr,
        inner = inner,
    ))
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let needle = format!("{}=", name);
    let idx = tag.find(&needle)?;
    let rest = &tag[idx + needle.len()..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let after = &rest[1..];
    let end = after.find(quote)?;
    Some(after[..end].to_string())
}

fn strip_tag_block(src: &str, tag: &str) -> String {
    let open = format!("<{}", tag);
    let close = format!("</{}>", tag);
    let mut out = src.to_string();
    while let Some(s) = out.find(&open) {
        if let Some(rel_e) = out[s..].find(&close) {
            let e = s + rel_e + close.len();
            out.replace_range(s..e, "");
        } else {
            break;
        }
    }
    out
}

fn status_visuals<'a>(status: &str, theme: &'a ThemePalette) -> (&'a str, &'static str, &'static str) {
    match status {
        "blocked" => (theme.blocked.as_str(), "!", "NEEDS YOU"),
        "done" => (theme.done.as_str(), "✓", "DONE"),
        "working" => (theme.working.as_str(), "●", "WORK"),
        _ => (theme.dim.as_str(), "○", "IDLE"),
    }
}

fn short_provider(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    match lower.as_str() {
        "" => "AGENT".to_string(),
        "antigravity" | "agy" => "AGY".to_string(),
        "claude" | "claude-code" | "claude code" => "CLAUDE".to_string(),
        "pi" => "PI".to_string(),
        "codex" | "openai-codex" => "CODEX".to_string(),
        "gemini" | "gemini-cli" => "GEMINI".to_string(),
        "opencode" => "OPENCODE".to_string(),
        "cursor" => "CURSOR".to_string(),
        "aider" => "AIDER".to_string(),
        _ => truncate_chars(&raw.trim().to_uppercase(), 9),
    }
}

/// Renders an LCD key card for an Agent Slot: big pixel-art sprite + provider + space/fleet.
pub fn render_agent_slot_svg(
    agent: Option<&AgentSnapshot>,
    slot_num: usize,
    page: usize,
    total_pages: usize,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    let Some(agent) = agent else {
        let subtitle = if connected { "EMPTY" } else { "OFFLINE" };
        let dot_color = if connected { &theme.dim } else { &theme.blocked };
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="3" y="3" width="138" height="138" rx="18" fill="{bg}" stroke="{border}" stroke-width="3"/>
  <text x="72" y="66" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="30" font-weight="800" fill="{dim}">{slot}</text>
  <circle cx="38" cy="98" r="5" fill="{dot}"/>
  <text x="80" y="104" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="15" font-weight="800" fill="{muted}">{sub}</text>
  <text x="72" y="130" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="{dim}">{p}/{tp}</text>
</svg>"##,
            s = CARD_SIZE,
            bg = xml_escape(&theme.background),
            border = xml_escape(&theme.border),
            muted = xml_escape(&theme.muted),
            dim = xml_escape(&theme.dim),
            dot = xml_escape(dot_color),
            slot = slot_num,
            sub = subtitle,
            p = page + 1,
            tp = total_pages.max(1),
        );
    };

    let (status_color, _glyph, _status_word) = status_visuals(&agent.status, theme);
    let border_color = if agent.status == "blocked" {
        theme.blocked.as_str()
    } else if agent.focused {
        theme.accent.as_str()
    } else if agent.status == "working" || agent.status == "done" {
        status_color
    } else {
        theme.border.as_str()
    };
    let border_width = if agent.status == "blocked" {
        "7"
    } else if agent.focused {
        "6"
    } else if agent.status == "working" || agent.status == "done" {
        "4.5"
    } else {
        "3"
    };
    let bg_fill = if agent.focused { &theme.surface } else { &theme.background };

    let provider_label = short_provider(&agent.program);
    let space_raw = if !agent.space_name.trim().is_empty() {
        agent.space_name.trim()
    } else if !agent.title.trim().is_empty() {
        agent.title.trim()
    } else {
        agent.address.trim()
    };
    let space_label = truncate_chars(space_raw, 12);

    let sprite_layer = agent
        .hero
        .svg
        .as_deref()
        .and_then(extract_nested_sprite)
        .map(|(vb, inner)| {
            format!(
                r#"<svg x="28" y="25" width="88" height="88" viewBox="{vb}" shape-rendering="crispEdges">{inner}</svg>"#,
                vb = xml_escape(&vb),
                inner = inner
            )
        })
        .unwrap_or_else(|| {
            let initial = agent
                .hero
                .name
                .chars()
                .next()
                .or_else(|| provider_label.chars().next())
                .unwrap_or('A')
                .to_uppercase()
                .to_string();
            format!(
                r#"<circle cx="72" cy="69" r="34" fill="{surf}" stroke="{col}" stroke-width="4"/>
<text x="72" y="81" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="34" font-weight="800" fill="{fg}">{init}</text>"#,
                surf = xml_escape(&theme.surface),
                col = xml_escape(status_color),
                fg = xml_escape(&theme.foreground),
                init = xml_escape(&initial),
            )
        });

    let status_indicator = match agent.status.as_str() {
        "blocked" => format!(
            r##"<circle cx="122" cy="20" r="11" fill="{col}"/>
<text x="122" y="25" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="15" font-weight="900" fill="#ffffff">!</text>"##,
            col = xml_escape(&theme.blocked),
        ),
        "done" => format!(
            r##"<circle cx="122" cy="20" r="10" fill="{col}"/>
<text x="122" y="25" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="900" fill="#0b0f17">✓</text>"##,
            col = xml_escape(&theme.done),
        ),
        "working" => format!(
            r#"<circle cx="122" cy="19" r="7" fill="{col}"/>"#,
            col = xml_escape(&theme.working),
        ),
        _ => format!(
            r#"<circle cx="122" cy="19" r="5" fill="{col}"/>"#,
            col = xml_escape(&theme.dim),
        ),
    };

    let provider_icon = agent
        .program_icon_svg
        .as_deref()
        .and_then(|svg| embed_provider_icon(svg, agent.program_tint, 14, 10, 18, &theme.foreground));
    let provider_x = if provider_icon.is_some() { 37 } else { 16 };
    let provider_font = if provider_icon.is_some() { 15 } else { 16 };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="{bw}"/>
  {provider_icon}
  <text x="{px}" y="25" text-anchor="start" font-family="system-ui, -apple-system, sans-serif" font-size="{pfs}" font-weight="800" fill="{muted}">{provider}</text>
  {status_indicator}
  {sprite_layer}
  <text x="72" y="132" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">{space}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(bg_fill),
        border = xml_escape(border_color),
        bw = border_width,
        provider_icon = provider_icon.unwrap_or_default(),
        px = provider_x,
        pfs = provider_font,
        muted = xml_escape(&theme.muted),
        provider = xml_escape(&provider_label),
        status_indicator = status_indicator,
        sprite_layer = sprite_layer,
        fg = xml_escape(&theme.foreground),
        space = xml_escape(&space_label),
    )
}

/// Renders Next Page / Prev Page / Page Indicator LCD key cards for N-page navigation.
pub fn render_page_nav_svg(
    direction: &str,
    page: usize,
    total_pages: usize,
    agent_count: usize,
    off_page_blocked: usize,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    let (arrow, title) = match direction {
        "prev" => ("◀", "PREV PAGE"),
        "indicator" => ("◎", "AGENTS PAGE"),
        _ => ("▶", "NEXT PAGE"),
    };
    let accent = if off_page_blocked > 0 {
        &theme.blocked
    } else if connected {
        &theme.accent
    } else {
        &theme.dim
    };

    let alert_badge = if off_page_blocked > 0 {
        format!(
            r##"<rect x="92" y="10" width="40" height="22" rx="11" fill="{blk}"/>
<text x="112" y="25" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="12" font-weight="800" fill="#ffffff">! {cnt}</text>"##,
            blk = xml_escape(&theme.blocked),
            cnt = off_page_blocked,
        )
    } else {
        String::new()
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="3" y="3" width="138" height="138" rx="18" fill="{bg}" stroke="{border}" stroke-width="3"/>
  {alert_badge}
  <text x="72" y="58" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="34" font-weight="800" fill="{accent}">{arrow}</text>
  <text x="72" y="84" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="12" font-weight="800" fill="{fg}">{title}</text>
  <rect x="26" y="94" width="92" height="24" rx="12" fill="{surface}" stroke="{border}" stroke-width="1.5"/>
  <text x="72" y="110" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="800" fill="{accent}">{p} / {tp}</text>
  <text x="72" y="133" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="10" font-weight="600" fill="{muted}">{cnt} AGENTS</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        surface = xml_escape(&theme.surface),
        border = xml_escape(if off_page_blocked > 0 { &theme.blocked } else { &theme.border }),
        alert_badge = alert_badge,
        accent = xml_escape(accent),
        arrow = arrow,
        fg = xml_escape(&theme.foreground),
        title = title,
        p = page + 1,
        tp = total_pages.max(1),
        muted = xml_escape(&theme.muted),
        cnt = agent_count,
    )
}

/// Renders the dedicated Urgent / Needs-You LCD key card with the top urgent agent's character sprite.
pub fn render_urgent_svg(
    urgent: Option<&AgentSnapshot>,
    blocked_count: usize,
    done_count: usize,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    if !connected {
        return render_action_svg("offline", Some("HERDR OFFLINE"), None, theme, false);
    }

    if blocked_count == 0 && done_count == 0 {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="3" y="3" width="138" height="138" rx="18" fill="{bg}" stroke="{done}" stroke-width="3"/>
  <circle cx="72" cy="56" r="24" fill="{surface}" stroke="{done}" stroke-width="2.5"/>
  <text x="72" y="66" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="28" font-weight="800" fill="{done}">✓</text>
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="800" fill="{fg}">ALL CLEAR</text>
  <text x="72" y="122" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="10" font-weight="600" fill="{muted}">NO ALERTS</text>
</svg>"##,
            s = CARD_SIZE,
            bg = xml_escape(&theme.background),
            surface = xml_escape(&theme.surface),
            done = xml_escape(&theme.done),
            fg = xml_escape(&theme.foreground),
            muted = xml_escape(&theme.muted),
        );
    }

    let is_blocked = blocked_count > 0;
    let badge_color = if is_blocked { &theme.blocked } else { &theme.done };
    let badge_text = if is_blocked {
        format!("! {}", blocked_count)
    } else {
        format!("✓ {}", done_count)
    };
    let label = if is_blocked { "NEEDS YOU" } else { "FINISHED" };

    let space_label = urgent
        .map(|a| {
            if !a.space_name.trim().is_empty() {
                truncate_chars(&a.space_name, 12)
            } else {
                truncate_chars(&a.hero.name, 12)
            }
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "JUMP".to_string());

    let provider_label = urgent
        .map(|a| short_provider(&a.program))
        .unwrap_or_else(|| label.to_string());

    let sprite_layer = urgent
        .and_then(|a| a.hero.svg.as_deref())
        .and_then(extract_nested_sprite)
        .map(|(vb, inner)| {
            format!(
                r#"<svg x="28" y="25" width="88" height="88" viewBox="{vb}" shape-rendering="crispEdges">{inner}</svg>"#,
                vb = xml_escape(&vb),
                inner = inner
            )
        })
        .unwrap_or_else(|| {
            format!(
                r#"<text x="72" y="84" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="44" font-weight="900" fill="{col}">!</text>"#,
                col = xml_escape(badge_color),
            )
        });

    let provider_icon = urgent
        .and_then(|a| {
            a.program_icon_svg
                .as_deref()
                .and_then(|svg| embed_provider_icon(svg, a.program_tint, 13, 11, 17, &theme.foreground))
        });
    let provider_x = if provider_icon.is_some() { 34 } else { 15 };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{col}" stroke-width="6"/>
  {provider_icon}
  <text x="{px}" y="25" text-anchor="start" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="800" fill="{col}">{provider}</text>
  <rect x="92" y="10" width="40" height="22" rx="11" fill="{col}"/>
  <text x="112" y="26" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="900" fill="#ffffff">{badge}</text>
  {sprite}
  <text x="72" y="132" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">{space}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        col = xml_escape(badge_color),
        provider_icon = provider_icon.unwrap_or_default(),
        px = provider_x,
        provider = xml_escape(&provider_label),
        badge = badge_text,
        sprite = sprite_layer,
        fg = xml_escape(&theme.foreground),
        space = xml_escape(&space_label),
    )
}

/// Renders a Quick Action LCD key card (Approve, Yes, Ctrl+C, Esc, Pin, Zoom, New Agent, Theme, Bomb Run, Doom Scroll).
pub fn render_action_svg(
    action_kind: &str,
    custom_label: Option<&str>,
    focused_agent: Option<&AgentSnapshot>,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    let (glyph, default_label, accent): (&str, &str, &str) = match action_kind {
        "approve_enter" => ("⏎", "APPROVE", &theme.done),
        "approve_yes" => ("Y⏎", "SEND YES", &theme.done),
        "interrupt" => ("^C", "INTERRUPT", &theme.blocked),
        "escape" => ("ESC", "ESCAPE", &theme.muted),
        "pin" => ("PIN", "PIN AGENT", &theme.accent),
        "zoom" => ("⛶", "ZOOM PANE", &theme.accent),
        "new_agent" => ("+", "NEW AGENT", &theme.accent),
        "theme_toggle" => ("◐", "THEME", &theme.accent),
        "space_filter" => ("⏣", "SPACE FILTER", &theme.accent),
        "bomb_run" => ("💣", "BOMB RUN", &theme.done),
        "doom_scroll" => ("▶", "DOOM SCROLL", &theme.accent),
        "open_bridge" => ("⌘", "DECK UI", &theme.accent),
        "offline" => ("○", "OFFLINE", &theme.blocked),
        _ => ("★", "ACTION", &theme.accent),
    };

    let label = custom_label
        .filter(|s| !s.trim().is_empty())
        .map(|s| truncate_chars(s, 13))
        .unwrap_or_else(|| default_label.to_string());

    let sub = if !connected {
        "WAITING HERDR".to_string()
    } else if let Some(agent) = focused_agent {
        truncate_chars(&agent.hero.name, 14)
    } else {
        "HERDR".to_string()
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="3" y="3" width="138" height="138" rx="18" fill="{bg}" stroke="{col}" stroke-width="3"/>
  <rect x="34" y="22" width="76" height="54" rx="14" fill="{surface}" stroke="{col}" stroke-width="2"/>
  <text x="72" y="59" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="26" font-weight="800" fill="{col}">{glyph}</text>
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="800" fill="{fg}">{label}</text>
  <text x="72" y="124" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="10" font-weight="600" fill="{muted}">{sub}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        surface = xml_escape(&theme.surface),
        col = xml_escape(if connected { accent } else { &theme.dim }),
        glyph = xml_escape(glyph),
        fg = xml_escape(&theme.foreground),
        label = xml_escape(&label),
        muted = xml_escape(&theme.muted),
        sub = xml_escape(&sub),
    )
}

/// Renders one of the 6 LCD keys while the per-agent Long-Press Context Menu is open.
pub fn render_agent_menu_slot_svg(
    slot_num: usize,
    agent: &AgentSnapshot,
    confirm_delete: bool,
    theme: &ThemePalette,
) -> String {
    if slot_num == 1 {
        let sprite = agent
            .hero
            .svg
            .as_deref()
            .and_then(extract_nested_sprite)
            .map(|(vb, inner)| {
                format!(
                    r#"<svg x="40" y="30" width="64" height="64" viewBox="{vb}" shape-rendering="crispEdges">{inner}</svg>"#,
                    vb = xml_escape(&vb),
                    inner = inner
                )
            })
            .unwrap_or_default();
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{surface}" stroke="{muted}" stroke-width="4"/>
  <text x="72" y="26" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="16" font-weight="800" fill="{muted}">← BACK</text>
  {sprite}
  <text x="72" y="130" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="15" font-weight="800" fill="{fg}">{space}</text>
</svg>"##,
            s = CARD_SIZE,
            surface = xml_escape(&theme.surface),
            muted = xml_escape(&theme.muted),
            sprite = sprite,
            fg = xml_escape(&theme.foreground),
            space = xml_escape(&truncate_chars(&agent.space_name, 12)),
        );
    }

    if slot_num == 6 && confirm_delete {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{blk}" stroke="#ffffff" stroke-width="5"/>
  <text x="72" y="64" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="40" font-weight="900" fill="#ffffff">✕</text>
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="900" fill="#ffffff">CONFIRM?</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="#ffffff">TAP TO KILL</text>
</svg>"##,
            s = CARD_SIZE,
            blk = xml_escape(&theme.blocked),
        );
    }

    let (glyph, title, sub, col): (&str, &str, &str, &str) = match slot_num {
        2 => ("⏎", "APPROVE", "SEND ENTER", &theme.done),
        3 => ("^C", "STOP", "INTERRUPT", &theme.working),
        4 => ("★", if agent.pinned { "UNPIN" } else { "PIN" }, "TOGGLE PIN", &theme.accent),
        5 => ("⛶", "ZOOM", "FOCUS PANE", &theme.accent),
        6 => ("✕", "DELETE", "KILL AGENT", &theme.blocked),
        _ => ("←", "BACK", "", &theme.muted),
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{col}" stroke-width="5"/>
  <text x="72" y="66" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="38" font-weight="900" fill="{col}">{glyph}</text>
  <text x="72" y="104" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">{title}</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="12" font-weight="700" fill="{muted}">{sub}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        col = xml_escape(col),
        glyph = xml_escape(glyph),
        fg = xml_escape(&theme.foreground),
        title = xml_escape(title),
        muted = xml_escape(&theme.muted),
        sub = xml_escape(sub),
    )
}

/// Renders one of the 6 LCD keys while the New Agent Launcher Menu is open.
pub fn render_new_agent_menu_slot_svg(
    slot_num: usize,
    space_name: &str,
    providers: &[KnownAgentInfo],
    theme: &ThemePalette,
) -> String {
    let space = truncate_chars(space_name, 12);
    if slot_num == 1 {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{surface}" stroke="{muted}" stroke-width="4"/>
  <text x="72" y="66" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="36" font-weight="900" fill="{muted}">←</text>
  <text x="72" y="104" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">BACK</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="{muted}">{space}</text>
</svg>"##,
            s = CARD_SIZE,
            surface = xml_escape(&theme.surface),
            muted = xml_escape(&theme.muted),
            fg = xml_escape(&theme.foreground),
            space = xml_escape(&space),
        );
    }

    if slot_num == 6 {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="4"/>
  <text x="72" y="64" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="34" font-weight="900" fill="{muted}">&gt;_</text>
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">SHELL</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="{muted}">{space}</text>
</svg>"##,
            s = CARD_SIZE,
            bg = xml_escape(&theme.background),
            border = xml_escape(&theme.border),
            muted = xml_escape(&theme.muted),
            fg = xml_escape(&theme.foreground),
            space = xml_escape(&space),
        );
    }

    let provider = providers.get(slot_num - 2);
    let Some(p) = provider else {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="3"/>
</svg>"##,
            s = CARD_SIZE,
            bg = xml_escape(&theme.background),
            border = xml_escape(&theme.border),
        );
    };

    let label = short_provider(&p.key);
    let col = if p.installed { &theme.done } else { &theme.accent };
    let center_visual = p
        .icon_svg
        .as_deref()
        .and_then(|svg| embed_provider_icon(svg, p.tint, 46, 18, 52, &theme.foreground))
        .map(|icon| {
            format!(
                r#"{icon}
  <text x="122" y="28" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="22" font-weight="900" fill="{col}">+</text>"#,
                icon = icon,
                col = xml_escape(col),
            )
        })
        .unwrap_or_else(|| {
            format!(
                r#"<text x="72" y="58" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="36" font-weight="900" fill="{col}">+</text>"#,
                col = xml_escape(col),
            )
        });

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{col}" stroke-width="5"/>
  {center_visual}
  <text x="72" y="98" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="20" font-weight="900" fill="{fg}">{label}</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="700" fill="{muted}">{space}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        col = xml_escape(col),
        center_visual = center_visual,
        fg = xml_escape(&theme.foreground),
        label = xml_escape(&label),
        muted = xml_escape(&theme.muted),
        space = xml_escape(&space),
    )
}

/// Renders the dedicated "New Agent" button key (shows provider SVG icon or + NEW + active space name).
pub fn render_new_agent_button_svg(
    provider_mode: &str,
    provider_icon_svg: Option<&str>,
    provider_tint: bool,
    space_name: &str,
    menu_open: bool,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    let space = truncate_chars(space_name, 12);
    if menu_open {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{surface}" stroke="{accent}" stroke-width="5"/>
  <text x="72" y="64" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="36" font-weight="900" fill="{accent}">✕</text>
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">CLOSE</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="700" fill="{muted}">{space}</text>
</svg>"##,
            s = CARD_SIZE,
            surface = xml_escape(&theme.surface),
            accent = xml_escape(&theme.accent),
            fg = xml_escape(&theme.foreground),
            muted = xml_escape(&theme.muted),
            space = xml_escape(&space),
        );
    }

    let title = match provider_mode {
        "" | "picker" => "NEW AGENT".to_string(),
        "shell" => "NEW SHELL".to_string(),
        other => short_provider(other),
    };
    let col = if connected { &theme.done } else { &theme.dim };

    let top_visual = provider_icon_svg
        .and_then(|svg| embed_provider_icon(svg, provider_tint, 47, 18, 50, &theme.foreground))
        .map(|icon| {
            format!(
                r#"{icon}
  <text x="122" y="28" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="22" font-weight="900" fill="{col}">+</text>"#,
                icon = icon,
                col = xml_escape(col),
            )
        })
        .unwrap_or_else(|| {
            format!(
                r#"<text x="72" y="62" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="42" font-weight="900" fill="{col}">+</text>"#,
                col = xml_escape(col),
            )
        });

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{col}" stroke-width="5"/>
  {top_visual}
  <text x="72" y="102" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="17" font-weight="800" fill="{fg}">{title}</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="700" fill="{muted}">{space}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(&theme.background),
        col = xml_escape(col),
        top_visual = top_visual,
        fg = xml_escape(&theme.foreground),
        title = xml_escape(&title),
        muted = xml_escape(&theme.muted),
        space = xml_escape(&space),
    )
}

/// Renders one of the 6 LCD keys while the Space / Fleet Switcher Menu is open.
pub fn render_space_menu_slot_svg(
    slot_num: usize,
    spaces: &[SpaceSnapshot],
    theme: &ThemePalette,
) -> String {
    if slot_num == 1 {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{surface}" stroke="{muted}" stroke-width="4"/>
  <text x="72" y="66" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="36" font-weight="900" fill="{muted}">←</text>
  <text x="72" y="104" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="18" font-weight="800" fill="{fg}">BACK</text>
  <text x="72" y="128" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="{muted}">SPACES</text>
</svg>"##,
            s = CARD_SIZE,
            surface = xml_escape(&theme.surface),
            muted = xml_escape(&theme.muted),
            fg = xml_escape(&theme.foreground),
        );
    }

    let Some(space) = spaces.get(slot_num - 2) else {
        return format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="3"/>
</svg>"##,
            s = CARD_SIZE,
            bg = xml_escape(&theme.background),
            border = xml_escape(&theme.border),
        );
    };

    let status = space.status.as_deref().unwrap_or("idle");
    let (scol, _, _) = status_visuals(status, theme);
    let border = if space.active { &theme.accent } else { scol };
    let bw = if space.active { "6" } else { "4" };
    let bg = if space.active { &theme.surface } else { &theme.background };
    let name = truncate_chars(&space.name, 11);
    let badge = if space.active { "ACTIVE" } else { "SWITCH" };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="{bw}"/>
  <text x="18" y="28" text-anchor="start" font-family="system-ui, -apple-system, sans-serif" font-size="15" font-weight="800" fill="{muted}">#{idx}</text>
  <circle cx="122" cy="22" r="7" fill="{scol}"/>
  <text x="72" y="82" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="20" font-weight="900" fill="{fg}">{name}</text>
  <text x="72" y="124" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="800" fill="{border}">{badge}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(bg),
        border = xml_escape(border),
        bw = bw,
        muted = xml_escape(&theme.muted),
        idx = space.index,
        scol = xml_escape(scol),
        fg = xml_escape(&theme.foreground),
        name = xml_escape(&name),
        badge = badge,
    )
}

/// Renders the dedicated Space / Fleet Switcher button key.
pub fn render_space_switcher_button_svg(
    space_name: &str,
    space_count: usize,
    filter_active: bool,
    menu_open: bool,
    theme: &ThemePalette,
    connected: bool,
) -> String {
    let name = truncate_chars(space_name, 11);
    let border = if menu_open || filter_active {
        &theme.accent
    } else if connected {
        &theme.border
    } else {
        &theme.dim
    };
    let top_label = if menu_open {
        "CLOSE"
    } else if filter_active {
        "FILTERED"
    } else {
        "SPACE"
    };
    let sub = format!("{} SPACES", space_count);

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{s}" height="{s}" viewBox="0 0 {s} {s}">
  <rect x="4" y="4" width="136" height="136" rx="18" fill="{bg}" stroke="{border}" stroke-width="5"/>
  <text x="72" y="30" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="14" font-weight="800" fill="{accent}">{top}</text>
  <text x="72" y="82" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="20" font-weight="900" fill="{fg}">{name}</text>
  <text x="72" y="124" text-anchor="middle" font-family="system-ui, -apple-system, sans-serif" font-size="13" font-weight="700" fill="{muted}">{sub}</text>
</svg>"##,
        s = CARD_SIZE,
        bg = xml_escape(if menu_open { &theme.surface } else { &theme.background }),
        border = xml_escape(border),
        accent = xml_escape(if connected { &theme.accent } else { &theme.dim }),
        top = top_label,
        fg = xml_escape(&theme.foreground),
        name = xml_escape(&name),
        muted = xml_escape(&theme.muted),
        sub = sub,
    )
}
