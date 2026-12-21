use crate::bridge::spawn_bridge_server;
use crate::herdr_sync::parse_agents_config_js;
use crate::renderer::{
    extract_nested_sprite, render_action_svg, render_agent_menu_slot_svg, render_agent_slot_svg,
    render_back_to_spaces_svg, render_new_agent_button_svg, render_new_agent_menu_slot_svg,
    render_page_nav_svg, render_space_action_menu_slot_svg, render_space_drill_card_svg,
    render_space_menu_slot_svg, render_space_switcher_button_svg, render_urgent_svg,
    svg_to_data_uri,
};
use crate::state::{
    AgentSnapshot, AppState, BrowseMode, CustomProviderEntry, DeckOverlay, HerdrSnapshot,
    HeroSnapshot, KnownAgentInfo, ProviderLauncherPrefs, SpaceSnapshot, ThemePalette,
};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

fn sample_agent(addr: &str, hero_id: &str, hero_name: &str, status: &str, seq: u64) -> AgentSnapshot {
    AgentSnapshot {
        address: addr.to_string(),
        space_name: "plutus-ios".to_string(),
        title: format!("Task {}", addr),
        status: status.to_string(),
        mood: "On mission".to_string(),
        program: "Claude Code".to_string(),
        ctx: Some(64),
        focused: addr == "t1",
        pinned: addr == "t1",
        seq,
        hero: HeroSnapshot {
            id: hero_id.to_string(),
            name: hero_name.to_string(),
            sprite_path: Some(format!("mods/star-wars-agents/sprites/star-wars/{}.svg", hero_id)),
            svg: Some(
                r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><title>Hero</title><rect x="8" y="8" width="16" height="16" fill="#ff0000"/></svg>"##
                    .to_string(),
            ),
        },
        ..Default::default()
    }
}

fn sample_snapshot(count: usize) -> HerdrSnapshot {
    let mut agents = Vec::new();
    for i in 0..count {
        let status = match i {
            0 => "working",
            7 => "blocked",
            8 => "done",
            _ => "idle",
        };
        agents.push(sample_agent(
            &format!("t{}", i + 1),
            &format!("hero-{}", i + 1),
            &format!("Hero {}", i + 1),
            status,
            (i + 1) as u64,
        ));
    }
    HerdrSnapshot {
        version: 1,
        layout: "star-wars".to_string(),
        agents,
        theme: ThemePalette::default(),
        ..Default::default()
    }
}

#[tokio::test]
async fn pagination_handles_n_pages_and_n_agents_and_off_page_alerts() {
    let state = AppState::new();
    let meta = state.update_snapshot(sample_snapshot(14)).await;
    assert_eq!(meta.total_pages, 3);
    assert_eq!(meta.page, 0);
    assert_eq!(meta.agent_count, 14);
    assert!(meta.connected);

    // Agent #8 (index 7, on page 1) is blocked -> off-page alert count on page 0 must be 1!
    assert_eq!(state.off_page_blocked_count().await, 1);

    // Slot 1 on page 0 is t1; Slot 6 on page 0 is t6.
    assert_eq!(state.agent_for_slot(1).await.unwrap().address, "t1");
    assert_eq!(state.agent_for_slot(6).await.unwrap().address, "t6");

    // Step to page 1 -> t7..t12; off-page blocked drops to 0!
    let meta = state.step_page(1, true).await;
    assert_eq!(meta.page, 1);
    assert_eq!(state.agent_for_slot(1).await.unwrap().address, "t7");
    assert_eq!(state.agent_for_slot(2).await.unwrap().address, "t8");
    assert_eq!(state.off_page_blocked_count().await, 0);

    // Step to page 2 -> t13..t14, slot 3 is empty.
    let meta = state.step_page(1, true).await;
    assert_eq!(meta.page, 2);
    assert_eq!(state.agent_for_slot(2).await.unwrap().address, "t14");
    assert!(state.agent_for_slot(3).await.is_none());

    // Wrap around from last page back to page 0.
    let meta = state.step_page(1, true).await;
    assert_eq!(meta.page, 0);

    // Wrap backwards from page 0 to last page (page 2).
    let meta = state.step_page(-1, true).await;
    assert_eq!(meta.page, 2);

    // Jump directly to urgent agent's page (t8 -> page 1).
    let urgent = state.urgent_agent().await.unwrap();
    assert_eq!(urgent.address, "t8");
    let meta = state.jump_to_agent_page(&urgent.address).await;
    assert_eq!(meta.page, 1);
}

#[test]
fn renderer_embeds_crisp_character_sprites_and_valid_svg() {
    let theme = ThemePalette::default();
    let agent = sample_agent("t1", "vader", "Darth Vader", "blocked", 42);

    let (vb, inner) = extract_nested_sprite(agent.hero.svg.as_deref().unwrap()).unwrap();
    assert_eq!(vb, "0 0 32 32");
    assert!(!inner.contains("<title>"));
    assert!(inner.contains(r##"fill="#ff0000""##));

    let slot_svg = render_agent_slot_svg(Some(&agent), 1, 0, 3, &theme, true);
    assert!(slot_svg.starts_with("<svg"));
    assert!(slot_svg.contains("plutus-i"));
    assert!(slot_svg.contains("Task t1"));
    assert!(slot_svg.contains(r#"width="120" height="120""#));
    assert!(slot_svg.contains(r#"clip-path="url(#card-clip)""#));
    assert!(slot_svg.contains(r#"shape-rendering="crispEdges""#));

    // When an agent has no character sprite, the official provider icon renders large instead.
    let mut no_sprite_agent = agent.clone();
    no_sprite_agent.hero.svg = None;
    no_sprite_agent.program_icon_svg = Some(r##"<svg viewBox="0 0 24 24"><path fill="#D97757" d="M0 0h24v24H0z"/></svg>"##.into());
    let fallback_svg = render_agent_slot_svg(Some(&no_sprite_agent), 1, 0, 1, &theme, true);
    assert!(fallback_svg.contains("#D97757"));
    assert!(fallback_svg.contains(r#"width="68" height="68""#));

    let uri = svg_to_data_uri(&slot_svg);
    assert!(uri.starts_with("data:image/svg+xml;base64,"));

    let nav_svg = render_page_nav_svg("next", 1, 4, 21, 2, &theme, true);
    assert!(nav_svg.contains("2 / 4"));
    assert!(nav_svg.contains("21 AGENTS"));
    assert!(nav_svg.contains("! 2"));

    let urgent_svg = render_urgent_svg(Some(&agent), 2, 1, &theme, true);
    assert!(urgent_svg.contains("CLAUDE"));
    assert!(urgent_svg.contains("plutus-ios"));
    assert!(urgent_svg.contains("! 2"));

    let act_svg = render_action_svg("approve_enter", None, Some(&agent), &theme, true);
    assert!(act_svg.contains("APPROVE"));
    assert!(act_svg.contains("Darth Vader"));
}

async fn raw_http(port: u16, req: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    stream.write_all(req.as_bytes()).await.unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn bridge_http_endpoints_push_state_and_long_poll_commands() {
    let state = AppState::new();
    let addr = spawn_bridge_server(0, state.clone()).await.unwrap();
    let port = addr.port();

    // 1. Push state snapshot over HTTP POST /api/state
    let body = serde_json::to_string(&sample_snapshot(9)).unwrap();
    let post_req = format!(
        "POST /api/state HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let resp = raw_http(port, &post_req).await;
    assert!(resp.starts_with("HTTP/1.1 200 OK"));
    assert!(resp.contains(r#""totalPages":2"#));

    // 2. GET /api/health reports connected=true and agentCount=9
    let health = raw_http(port, "GET /api/health HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await;
    assert!(health.contains(r#""connected":true"#));
    assert!(health.contains(r#""agentCount":9"#));

    // 3. Long-poll wakes immediately when a command is enqueued
    let st_clone = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(40)).await;
        st_clone
            .enqueue_command("agent.focus", json!({ "terminal": "t2" }))
            .await;
    });

    let poll = raw_http(
        port,
        "GET /api/commands/poll?waitMs=2000 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
    )
    .await;
    assert!(poll.starts_with("HTTP/1.1 200 OK"));
    assert!(poll.contains(r#""type":"agent.focus""#));
    assert!(poll.contains(r#""terminal":"t2""#));

    // 4. POST /api/page flips page to 1
    let page_body = r#"{"delta":1}"#;
    let page_req = format!(
        "POST /api/page HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        page_body.len(),
        page_body
    );
    let page_resp = raw_http(port, &page_req).await;
    assert!(page_resp.contains(r#""page":1"#));

    // 5. GET /api/debug returns live diagnostics, log paths, and recent commands
    let debug_resp = raw_http(port, "GET /api/debug HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await;
    assert!(debug_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(debug_resp.contains(r#""ok":true"#));
    assert!(debug_resp.contains(r#""pluginLog""#));
    assert!(debug_resp.contains(r#""crashLog""#));
    assert!(debug_resp.contains(r#""agent.focus""#));

    // 6. GET /api/logs?tail=10 returns structured log payload
    let logs_resp = raw_http(port, "GET /api/logs?tail=10 HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await;
    assert!(logs_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(logs_resp.contains(r#""pluginLog""#));
    assert!(logs_resp.contains(r#""crashLog""#));

    // 7. POST /api/debug/refresh and POST /api/debug/clear-logs return 200 OK
    let refresh_resp = raw_http(port, "POST /api/debug/refresh HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n").await;
    assert!(refresh_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(refresh_resp.contains(r#""ok":true"#));

    let clear_resp = raw_http(port, "POST /api/debug/clear-logs HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n").await;
    assert!(clear_resp.starts_with("HTTP/1.1 200 OK"));
    assert!(clear_resp.contains(r#""ok":true"#));

    // 8. GET /api/providers and POST /api/providers allow filtering & editing providers
    let prov_get = raw_http(port, "GET /api/providers HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").await;
    assert!(prov_get.starts_with("HTTP/1.1 200 OK"));
    assert!(prov_get.contains(r#""onlyAvailable":true"#));
}

#[test]
fn herdr_sync_parses_agents_config_js_cleanly() {
    let sample = r#"// Generated
export const AGENTS_CONFIG = {
  "castKey": "doomsday-agents.cast",
  "spriteDir": "mods/doomsday-agents/sprites/doomsday",
  "heroes": {
    "doom": { "name": "Doctor Doom" },
    "strange": { "name": "Doctor Strange" }
  }
};
"#;
    let parsed = parse_agents_config_js(sample).unwrap();
    assert_eq!(parsed["castKey"], "doomsday-agents.cast");
    assert_eq!(parsed["heroes"]["strange"]["name"], "Doctor Strange");
}

#[tokio::test]
async fn overlays_handle_agent_menu_delete_confirmation_and_new_agent_launcher() {
    let state = AppState::new();
    let mut snap = sample_snapshot(3);
    snap.spaces = vec![SpaceSnapshot {
        id: "sp1".to_string(),
        index: 1,
        name: "plutus-ios".to_string(),
        active: true,
        status: Some("working".to_string()),
    }];
    snap.known_agents = vec![
        KnownAgentInfo {
            key: "claude".into(),
            name: "Claude Code".into(),
            run: vec!["claude".into()],
            installed: true,
            icon_svg: Some(r##"<svg viewBox="0 0 24 24"><path fill="#D97757" d="M0 0h24v24H0z"/></svg>"##.into()),
            tint: false,
        },
        KnownAgentInfo {
            key: "antigravity".into(),
            name: "Antigravity".into(),
            run: vec!["agy".into()],
            installed: true,
            icon_svg: Some(r##"<svg viewBox="0 0 24 24" fill="currentColor"><path d="M12 2L2 22h20z"/></svg>"##.into()),
            tint: true,
        },
    ];
    state.update_snapshot(snap).await;

    // 1. Open Agent Menu and test 2-step delete confirmation rendering
    let agent = state.agent_for_slot(1).await.unwrap();
    state.open_agent_menu(agent.clone()).await;
    assert!(matches!(state.get_overlay().await, DeckOverlay::AgentMenu { confirm_delete: false, .. }));

    let theme = ThemePalette::default();
    let del_svg = render_agent_menu_slot_svg(6, &agent, false, &theme);
    assert!(del_svg.contains("DELETE"));
    state.arm_delete_confirm().await;
    assert!(matches!(state.get_overlay().await, DeckOverlay::AgentMenu { confirm_delete: true, .. }));
    let confirm_svg = render_agent_menu_slot_svg(6, &agent, true, &theme);
    assert!(confirm_svg.contains("CONFIRM?"));

    // 2. Toggle New Agent / New Space Launcher Menu and verify inline New Space toggle
    state.toggle_new_agent_menu().await;
    match state.get_overlay().await {
        DeckOverlay::NewAgentMenu { space_id, space_name, create_new_space, menu_page } => {
            assert_eq!(space_id.as_deref(), Some("sp1"));
            assert_eq!(space_name, "plutus-ios");
            assert_eq!(create_new_space, false);
            assert_eq!(menu_page, 0);
        }
        other => panic!("Expected NewAgentMenu, got {:?}", other),
    }

    let providers = state.launcher_providers().await;
    assert_eq!(providers[0].key, "claude");
    assert_eq!(providers[1].key, "antigravity");

    let slot2_svg = render_new_agent_menu_slot_svg(2, "plutus-ios", false, &providers, 0, 1, &theme);
    assert!(slot2_svg.contains("CLAUDE"));
    assert!(slot2_svg.contains("plutus-ios"));
    assert!(slot2_svg.contains("#D97757"));

    // Flip target to New Space inside the launcher -> cards now show NEW SPACE!
    state.flip_new_agent_target().await;
    let slot2_new_space_svg = render_new_agent_menu_slot_svg(2, "plutus-ios", true, &providers, 0, 1, &theme);
    assert!(slot2_new_space_svg.contains("NEW SPACE"));

    let slot3_svg = render_new_agent_menu_slot_svg(3, "plutus-ios", false, &providers, 0, 1, &theme);
    assert!(slot3_svg.contains("AGY"));
    assert!(!slot3_svg.contains("currentColor"));

    let btn_svg = render_new_agent_button_svg("picker", None, false, "plutus-ios", false, false, &theme, true);
    assert!(btn_svg.contains("NEW AGENT"));
    assert!(btn_svg.contains("plutus-ios"));

    let new_space_btn = render_new_agent_button_svg("claude", None, false, "plutus-ios", true, false, &theme, true);
    assert!(new_space_btn.contains("CLAUDE"));
    assert!(new_space_btn.contains("NEW SPACE"));

    // 3. Space Switcher menu + Active Space Filter
    state.toggle_space_menu().await;
    assert!(matches!(state.get_overlay().await, DeckOverlay::SpaceMenu { menu_page: 0 }));
    let spaces = state.spaces_list().await;
    let space_slot_svg = render_space_menu_slot_svg(2, &spaces, 0, 1, &theme);
    assert!(space_slot_svg.contains("plutus-ios"));
    assert!(space_slot_svg.contains("ACTIVE"));

    let sw_svg = render_space_switcher_button_svg("plutus-ios", 1, true, false, &theme, true);
    assert!(sw_svg.contains("FILTERED"));
    assert!(sw_svg.contains("plutus-ios"));

    assert_eq!(state.toggle_space_filter().await, true);
    assert_eq!(state.is_space_filter_active().await, true);

    // 4. Optional Browse Mode: single space automatically stays in Agents mode; 2+ spaces enable Space drill-down!
    state.set_browse_mode(BrowseMode::Spaces).await;
    assert_eq!(state.browse_mode().await, BrowseMode::Spaces);
    assert_eq!(state.should_group_by_spaces().await, false);

    // Add a 2nd space -> Space grouping activates automatically!
    let mut snap2 = sample_snapshot(3);
    snap2.agents[0].space = Some("sp1".to_string());
    snap2.agents[1].space = Some("sp2".to_string());
    snap2.agents[2].space = Some("sp2".to_string());
    snap2.spaces = vec![
        SpaceSnapshot { id: "sp1".into(), index: 1, name: "plutus-ios".into(), active: true, status: Some("working".into()) },
        SpaceSnapshot { id: "sp2".into(), index: 2, name: "git".into(), active: false, status: Some("idle".into()) },
    ];
    state.update_snapshot(snap2).await;
    assert_eq!(state.should_group_by_spaces().await, true);

    // Deleting the sole agent in sp1 should close sp1; sp2 has 2 agents so should NOT close sp2.
    assert_eq!(state.is_last_agent_in_space("t1", Some("sp1")).await, true);
    assert_eq!(state.is_last_agent_in_space("t2", Some("sp2")).await, false);

    let (sp, members) = state.space_for_slot(1).await.unwrap();
    let drill_card = render_space_drill_card_svg(Some((&sp, &members)), 1, 0, 1, &theme, true);
    assert!(drill_card.contains("plutus-io"));

    state.enter_space(sp.id.clone()).await;
    assert_eq!(state.drilled_space().await.unwrap().id, "sp1");
    let back_svg = render_back_to_spaces_svg(&sp.name, 1, &theme);
    assert!(back_svg.contains("SPACES"));
    assert!(back_svg.contains("1 AGENTS"));
    state.exit_space().await;
    assert!(state.drilled_space().await.is_none());

    // 5. Space Context Menu (long press on a Space -> Delete All with 2-tap confirm)
    state.open_space_action_menu(sp.clone(), members.clone()).await;
    assert!(matches!(state.get_overlay().await, DeckOverlay::SpaceActionMenu { confirm_delete_all: false, .. }));
    let del_all_svg = render_space_action_menu_slot_svg(6, &sp, members.len(), false, &theme);
    assert!(del_all_svg.contains("DELETE ALL"));
    state.arm_space_delete_confirm().await;
    let confirm_all_svg = render_space_action_menu_slot_svg(6, &sp, members.len(), true, &theme);
    assert!(confirm_all_svg.contains("CONFIRM?"));
    assert!(confirm_all_svg.contains("KILL ALL"));

    // 6. Offline card renders OPEN HERDR launcher!
    let offline_svg = render_agent_slot_svg(None, 1, 0, 1, &theme, false);
    assert!(offline_svg.contains("OPEN HERDR"));

    // 7. Empty slot cards show HOLD: + NEW / HOLD: + SPACE hints and targeted menu open works
    let empty_agent_svg = render_agent_slot_svg(None, 4, 0, 1, &theme, true);
    assert!(empty_agent_svg.contains("HOLD: + NEW"));
    let empty_space_svg = render_space_drill_card_svg(None, 3, 0, 1, &theme, true);
    assert!(empty_space_svg.contains("HOLD: + SPACE"));

    state
        .open_new_agent_menu_for_space(Some("sp2".into()), "git".into(), false)
        .await;
    match state.get_overlay().await {
        DeckOverlay::NewAgentMenu { space_id, space_name, create_new_space, .. } => {
            assert_eq!(space_id.as_deref(), Some("sp2"));
            assert_eq!(space_name, "git");
            assert_eq!(create_new_space, false);
        }
        other => panic!("Expected NewAgentMenu for sp2, got {:?}", other),
    }
}

#[tokio::test]
async fn overlays_paginate_all_providers_and_spaces_across_multiple_pages() {
    let state = AppState::new();
    let mut snap = sample_snapshot(2);
    snap.known_agents = ["claude", "antigravity", "pi", "codex", "gemini", "opencode", "aider"]
        .into_iter()
        .map(|k| KnownAgentInfo {
            key: k.into(),
            name: k.to_uppercase(),
            run: vec![k.into()],
            installed: true,
            icon_svg: None,
            tint: false,
        })
        .collect();
    snap.spaces = (1..=8)
        .map(|i| SpaceSnapshot {
            id: format!("sp{}", i),
            index: i,
            name: format!("space-{}", i),
            active: i == 1,
            status: None,
        })
        .collect();
    state.update_snapshot(snap).await;

    // 1. NewAgentMenu paginates 7 providers across 2 pages (4 per page on 6-key deck)
    state.toggle_new_agent_menu().await;
    let (p0_items, p0, total_p) = state.launcher_providers_page(0).await;
    assert_eq!(total_p, 2);
    assert_eq!(p0, 0);
    assert_eq!(p0_items.len(), 4);
    assert_eq!(p0_items[0].key, "claude");
    assert_eq!(p0_items[3].key, "codex");

    // Step overlay page forward -> page 1 shows remaining 3 providers
    assert!(state.step_overlay_page(1, true).await);
    assert!(matches!(state.get_overlay().await, DeckOverlay::NewAgentMenu { menu_page: 1, .. }));
    let (p1_items, p1, total_p) = state.launcher_providers_page(1).await;
    assert_eq!(p1, 1);
    assert_eq!(total_p, 2);
    assert_eq!(p1_items.len(), 3);
    assert_eq!(p1_items[0].key, "gemini");
    assert_eq!(p1_items[2].key, "aider");

    // Slot 1 shows page indicator P2/2 when > 1 page
    let theme = ThemePalette::default();
    let back_svg = render_new_agent_menu_slot_svg(1, "space-1", false, &p1_items, p1, total_p, &theme);
    assert!(back_svg.contains("P2/2"));

    // Wrap forward back to page 0
    assert!(state.step_overlay_page(1, true).await);
    assert!(matches!(state.get_overlay().await, DeckOverlay::NewAgentMenu { menu_page: 0, .. }));

    // 2. SpaceMenu paginates 8 spaces across 2 pages (5 per page on 6-key deck)
    state.toggle_space_menu().await;
    let (s0_items, s0, total_s) = state.spaces_menu_page(0).await;
    assert_eq!(total_s, 2);
    assert_eq!(s0, 0);
    assert_eq!(s0_items.len(), 5);
    assert_eq!(s0_items[0].id, "sp1");
    assert_eq!(s0_items[4].id, "sp5");

    assert!(state.step_overlay_page(1, true).await);
    assert!(matches!(state.get_overlay().await, DeckOverlay::SpaceMenu { menu_page: 1 }));
    let (s1_items, s1, total_s) = state.spaces_menu_page(1).await;
    assert_eq!(s1, 1);
    assert_eq!(total_s, 2);
    assert_eq!(s1_items.len(), 3);
    assert_eq!(s1_items[0].id, "sp6");
    assert_eq!(s1_items[2].id, "sp8");

    let space_back_svg = render_space_menu_slot_svg(1, &s1_items, s1, total_s, &theme);
    assert!(space_back_svg.contains("SPACES 2/2"));
}

#[tokio::test]
async fn provider_prefs_filter_only_available_reorder_hide_and_add_custom() {
    let state = AppState::new();
    let mut snap = sample_snapshot(1);
    snap.known_agents = vec![
        KnownAgentInfo {
            key: "claude".into(),
            name: "Claude Code".into(),
            run: vec!["claude".into()],
            installed: true,
            icon_svg: Some(r##"<svg viewBox="0 0 24 24"><path fill="#D97757" d="M0 0h24v24H0z"/></svg>"##.into()),
            tint: false,
        },
        KnownAgentInfo {
            key: "codex".into(),
            name: "Codex".into(),
            run: vec!["codex".into()],
            installed: false,
            icon_svg: None,
            tint: false,
        },
        KnownAgentInfo {
            key: "antigravity".into(),
            name: "Antigravity".into(),
            run: vec!["agy".into()],
            installed: true,
            icon_svg: None,
            tint: false,
        },
        KnownAgentInfo {
            key: "gemini".into(),
            name: "Gemini".into(),
            run: vec!["gemini".into()],
            installed: false,
            icon_svg: None,
            tint: false,
        },
    ];
    state.update_snapshot(snap).await;

    // 1. Default prefs: only_available=true -> only claude and antigravity appear
    let defaults = state.launcher_providers().await;
    let keys: Vec<&str> = defaults.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, vec!["claude", "antigravity"]);

    // 2. Reorder + hide + add custom provider (inherits Claude icon via binary match!)
    state
        .set_provider_prefs(
            ProviderLauncherPrefs {
                only_available: true,
                order: vec!["custom-opus".into(), "antigravity".into()],
                hidden: vec!["claude".into()],
                custom: vec![CustomProviderEntry {
                    key: "custom-opus".into(),
                    name: "Claude Opus".into(),
                    run: vec!["claude".into(), "--model".into(), "opus".into()],
                }],
            },
            false,
        )
        .await;

    let edited = state.launcher_providers().await;
    let edited_keys: Vec<&str> = edited.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(edited_keys, vec!["custom-opus", "antigravity"]);
    assert!(edited[0].icon_svg.as_deref().unwrap_or("").contains("#D97757"));

    // 3. Disabling only_available reveals missing providers too (except hidden ones)
    state
        .set_provider_prefs(
            ProviderLauncherPrefs {
                only_available: false,
                order: vec![],
                hidden: vec!["gemini".into()],
                custom: vec![],
            },
            false,
        )
        .await;
    let all_visible = state.launcher_providers().await;
    let all_keys: Vec<&str> = all_visible.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(all_keys, vec!["claude", "antigravity", "codex"]);
}
