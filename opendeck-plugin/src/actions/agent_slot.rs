use crate::actions::UUID_AGENT_SLOT;
use crate::renderer::{
    render_agent_menu_slot_svg, render_agent_slot_svg, render_back_to_spaces_svg,
    render_new_agent_menu_slot_svg, render_space_action_menu_slot_svg, render_space_drill_card_svg,
    render_space_menu_slot_svg, svg_to_data_uri,
};
use crate::state::{AppState, BrowseMode, DeckOverlay, ThemePalette};
use async_trait::async_trait;
use openaction::{get_connected_devices, visible_instances, Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AgentSlotSettings {
    /// 0 = auto-detect from physical deck grid coordinates (works on any OpenDeck device: 3x2, 5x3, 8x4, etc.).
    pub slot: usize,
    /// Optional browse mode: "" (keep current) | "agents" (flat list) | "spaces" (group by Space/Fleet, tap to drill in).
    pub browse_mode: String,
    /// Secondary action triggered on long press:
    /// open_menu | approve_enter | approve_yes | interrupt | escape | pin | peek | delete | none
    pub long_press_action: String,
    /// Threshold in milliseconds to treat a key hold as a long press.
    pub long_press_ms: u64,
    /// Bring Herdr window to foreground on focus.
    pub raise_window: bool,
}

impl Default for AgentSlotSettings {
    fn default() -> Self {
        Self {
            slot: 0,
            browse_mode: String::new(),
            long_press_action: "open_menu".to_string(),
            long_press_ms: 550,
            raise_window: true,
        }
    }
}

/// Resolves 1-based slot number dynamically for any OpenDeck / Stream Deck controller size.
pub async fn resolve_slot_number(settings: &AgentSlotSettings, instance: &Instance) -> usize {
    if settings.slot > 0 {
        return settings.slot;
    }
    if let Some(coords) = instance.coordinates {
        let devices = get_connected_devices().await;
        let columns = devices
            .get(&instance.device_id)
            .map(|d| d.size.columns as usize)
            .filter(|&c| c > 0)
            .unwrap_or(3);
        return (coords.row as usize) * columns + (coords.column as usize) + 1;
    }
    1
}

async fn sync_auto_page_size(state: &Arc<AppState>) {
    let count = visible_instances(UUID_AGENT_SLOT).await.len();
    if count > 0 {
        state.set_auto_page_size(count).await;
    }
}

async fn apply_browse_mode_setting(settings: &AgentSlotSettings, state: &Arc<AppState>) {
    match settings.browse_mode.as_str() {
        "spaces" => state.set_browse_mode(BrowseMode::Spaces).await,
        "agents" => state.set_browse_mode(BrowseMode::Agents).await,
        _ => {}
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &AgentSlotSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let slot_num = resolve_slot_number(settings, instance).await;
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let overlay = state.get_overlay().await;

    let svg = match overlay {
        DeckOverlay::AgentMenu { agent, confirm_delete } => {
            render_agent_menu_slot_svg(slot_num, &agent, confirm_delete, &theme)
        }
        DeckOverlay::SpaceActionMenu { space, members, confirm_delete_all } => {
            render_space_action_menu_slot_svg(slot_num, &space, members.len(), confirm_delete_all, &theme)
        }
        DeckOverlay::NewAgentMenu { space_name, create_new_space, menu_page, .. } => {
            let (providers, safe_page, total_pages) = state.launcher_providers_page(menu_page).await;
            render_new_agent_menu_slot_svg(
                slot_num,
                &space_name,
                create_new_space,
                &providers,
                safe_page,
                total_pages,
                &theme,
            )
        }
        DeckOverlay::SpaceMenu { menu_page } => {
            let (spaces, safe_page, total_pages) = state.spaces_menu_page(menu_page).await;
            render_space_menu_slot_svg(slot_num, &spaces, safe_page, total_pages, &theme)
        }
        DeckOverlay::None => {
            if !meta.connected {
                render_agent_slot_svg(None, slot_num, meta.page, meta.total_pages, &theme, false)
            } else if state.should_group_by_spaces().await {
                if let Some(drilled) = state.drilled_space().await {
                    if slot_num == 1 {
                        render_back_to_spaces_svg(&drilled.name, meta.agent_count, &theme)
                    } else {
                        let agent = state.drilled_agent_for_slot(slot_num).await;
                        render_agent_slot_svg(
                            agent.as_ref(),
                            slot_num - 1,
                            meta.page,
                            meta.total_pages,
                            &theme,
                            meta.connected,
                        )
                    }
                } else {
                    let space_entry = state.space_for_slot(slot_num).await;
                    let borrowed = space_entry.as_ref().map(|(s, m)| (s, m.as_slice()));
                    render_space_drill_card_svg(
                        borrowed,
                        slot_num,
                        meta.page,
                        meta.total_pages,
                        &theme,
                        meta.connected,
                    )
                }
            } else {
                let agent = state.agent_for_slot(slot_num).await;
                render_agent_slot_svg(
                    agent.as_ref(),
                    slot_num,
                    meta.page,
                    meta.total_pages,
                    &theme,
                    meta.connected,
                )
            }
        }
    };

    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct AgentSlotAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for AgentSlotAction {
    const UUID: &'static str = UUID_AGENT_SLOT;
    type Settings = AgentSlotSettings;

    async fn will_appear(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        if let Ok(val) = serde_json::to_value(settings) {
            self.state.cache_instance_settings(&instance.instance_id, val).await;
        }
        apply_browse_mode_setting(settings, &self.state).await;
        sync_auto_page_size(&self.state).await;
        render_instance(instance, settings, &self.state).await
    }

    async fn will_disappear(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.remove_instance_settings(&instance.instance_id).await;
        sync_auto_page_size(&self.state).await;
        Ok(())
    }

    async fn did_receive_settings(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        if let Ok(val) = serde_json::to_value(settings) {
            self.state.cache_instance_settings(&instance.instance_id, val).await;
        }
        apply_browse_mode_setting(settings, &self.state).await;
        render_instance(instance, settings, &self.state).await
    }

    async fn key_down(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.record_key_down(&instance.instance_id).await;
        Ok(())
    }

    async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        let held_ms = self.state.take_key_held_ms(&instance.instance_id).await;
        if !self.state.page_meta().await.connected {
            self.state.launch_herdr_app();
            let _ = instance.show_ok().await;
            return Ok(());
        }
        let slot_num = resolve_slot_number(settings, instance).await;
        let overlay = self.state.get_overlay().await;

        // 1. Handle interactive Agent Context Menu (opened via long press)
        if let DeckOverlay::AgentMenu { agent, confirm_delete } = overlay {
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                2 => {
                    self.state
                        .enqueue_command("agent.approve", json!({ "terminal": agent.address, "mode": "enter" }))
                        .await;
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                3 => {
                    self.state
                        .enqueue_command("agent.interrupt", json!({ "terminal": agent.address }))
                        .await;
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                4 => {
                    self.state
                        .enqueue_command("agent.pin", json!({ "terminal": agent.address, "pinned": !agent.pinned }))
                        .await;
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                5 => {
                    self.state
                        .enqueue_command(
                            "agent.zoom",
                            json!({ "terminal": agent.address, "raiseWindow": settings.raise_window }),
                        )
                        .await;
                    self.state.close_overlay().await;
                }
                6 => {
                    if !confirm_delete {
                        self.state.arm_delete_confirm().await;
                    } else {
                        let close_space = self
                            .state
                            .is_last_agent_in_space(&agent.address, agent.space.as_deref())
                            .await;
                        self.state
                            .enqueue_command(
                                "agent.delete",
                                json!({
                                    "terminal": agent.address,
                                    "pane": agent.pane,
                                    "space": agent.space,
                                    "closeSpace": close_space,
                                }),
                            )
                            .await;
                        if close_space {
                            self.state.exit_space().await;
                        }
                        self.state.close_overlay().await;
                        let _ = instance.show_ok().await;
                    }
                }
                _ => {
                    self.state.close_overlay().await;
                }
            }
            return Ok(());
        }

        // 1b. Handle interactive Space Context Menu (opened via long press on a Space card)
        if let DeckOverlay::SpaceActionMenu { space, members, confirm_delete_all } = overlay {
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                2 => {
                    self.state
                        .enqueue_command(
                            "space.select",
                            json!({ "id": space.id, "raiseWindow": settings.raise_window }),
                        )
                        .await;
                    self.state.close_overlay().await;
                    self.state.toggle_new_agent_menu_with_target(false).await;
                }
                3 => {
                    for agent in members.iter().filter(|a| a.status == "blocked") {
                        self.state
                            .enqueue_command("agent.approve", json!({ "terminal": agent.address, "mode": "enter" }))
                            .await;
                    }
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                4 => {
                    for agent in &members {
                        self.state
                            .enqueue_command("agent.interrupt", json!({ "terminal": agent.address }))
                            .await;
                    }
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                5 => {
                    self.state
                        .enqueue_command(
                            "space.select",
                            json!({ "id": space.id, "raiseWindow": settings.raise_window }),
                        )
                        .await;
                    self.state.close_overlay().await;
                    self.state.enter_space(space.id).await;
                }
                6 => {
                    if !confirm_delete_all {
                        self.state.arm_space_delete_confirm().await;
                    } else {
                        self.state
                            .enqueue_command("space.close", json!({ "id": space.id }))
                            .await;
                        self.state.exit_space().await;
                        self.state.close_overlay().await;
                        let _ = instance.show_ok().await;
                    }
                }
                _ => {
                    self.state.close_overlay().await;
                }
            }
            return Ok(());
        }

        // 2. Handle interactive New Agent / New Space Launcher Menu (paginated across all providers!)
        if let DeckOverlay::NewAgentMenu { space_id, create_new_space, menu_page, .. } = overlay {
            let threshold = settings.long_press_ms.max(250);
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                2..=5 | 8..=32 => {
                    let (providers, _, _) = self.state.launcher_providers_page(menu_page).await;
                    let idx = if slot_num >= 8 { slot_num - 4 } else { slot_num - 2 };
                    if let Some(provider) = providers.get(idx) {
                        if create_new_space {
                            self.state
                                .enqueue_command(
                                    "space.new",
                                    json!({
                                        "argv": provider.run,
                                        "raiseWindow": settings.raise_window,
                                    }),
                                )
                                .await;
                        } else {
                            self.state
                                .enqueue_command(
                                    "agent.new",
                                    json!({
                                        "space": space_id,
                                        "argv": provider.run,
                                        "raiseWindow": settings.raise_window,
                                    }),
                                )
                                .await;
                        }
                        let _ = instance.show_ok().await;
                    }
                    self.state.close_overlay().await;
                }
                6 => {
                    if held_ms >= threshold {
                        // Long press on Slot 6 spawns an empty shell (in New Space or Current Space).
                        if create_new_space {
                            self.state
                                .enqueue_command("space.new", json!({ "raiseWindow": settings.raise_window }))
                                .await;
                        } else {
                            self.state
                                .enqueue_command(
                                    "agent.new",
                                    json!({ "space": space_id, "raiseWindow": settings.raise_window }),
                                )
                                .await;
                        }
                        self.state.close_overlay().await;
                        let _ = instance.show_ok().await;
                    } else {
                        // Short press toggles between Current Space and New Space right inside the launcher!
                        self.state.flip_new_agent_target().await;
                    }
                }
                7 => {
                    if create_new_space {
                        self.state
                            .enqueue_command("space.new", json!({ "raiseWindow": settings.raise_window }))
                            .await;
                    } else {
                        self.state
                            .enqueue_command(
                                "agent.new",
                                json!({ "space": space_id, "raiseWindow": settings.raise_window }),
                            )
                            .await;
                    }
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                _ => {
                    self.state.close_overlay().await;
                }
            }
            return Ok(());
        }

        // 2b. Handle interactive Space / Fleet Switcher Menu (paginated across N spaces!)
        if let DeckOverlay::SpaceMenu { menu_page } = overlay {
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                slot if slot >= 2 => {
                    let threshold = settings.long_press_ms.max(250);
                    let (spaces, _, _) = self.state.spaces_menu_page(menu_page).await;
                    if let Some(space) = spaces.get(slot - 2).cloned() {
                        if held_ms >= threshold {
                            let snap = self.state.snapshot_and_meta().await.0;
                            let members = snap
                                .map(|s| {
                                    s.agents
                                        .into_iter()
                                        .filter(|a| a.space.as_deref() == Some(space.id.as_str()))
                                        .collect()
                                })
                                .unwrap_or_default();
                            self.state.open_space_action_menu(space, members).await;
                            return Ok(());
                        }
                        self.state
                            .enqueue_command(
                                "space.select",
                                json!({ "id": space.id, "raiseWindow": settings.raise_window }),
                            )
                            .await;
                        let _ = instance.show_ok().await;
                    }
                    self.state.close_overlay().await;
                }
                _ => {
                    self.state.close_overlay().await;
                }
            }
            return Ok(());
        }

        // 3. Handle Space / Fleet Drill-Down Mode (only when 2+ spaces exist; single space opens directly in Agents mode)
        let threshold = settings.long_press_ms.max(250);
        if self.state.should_group_by_spaces().await {
            if let Some(drilled) = self.state.drilled_space().await {
                if slot_num == 1 {
                    if held_ms >= threshold {
                        let snap = self.state.snapshot_and_meta().await.0;
                        let members = snap
                            .map(|s| {
                                s.agents
                                    .into_iter()
                                    .filter(|a| a.space.as_deref() == Some(drilled.id.as_str()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        self.state.open_space_action_menu(drilled, members).await;
                    } else {
                        self.state.exit_space().await;
                    }
                    return Ok(());
                }
                let Some(agent) = self.state.drilled_agent_for_slot(slot_num).await else {
                    if held_ms >= threshold {
                        self.state
                            .open_new_agent_menu_for_space(Some(drilled.id), drilled.name, false)
                            .await;
                    }
                    return Ok(());
                };
                return self
                    .handle_agent_press(instance, settings, agent, held_ms, threshold)
                    .await;
            }

            // Root Spaces list: tap drills into that Space (and selects it in Herdr);
            // long press opens the Space Context Menu (New Agent / Approve All / Stop All / Delete All & Close Space).
            // Long press on an empty Space slot opens the New Agent / New Space launcher defaulting to NEW SPACE!
            let Some((space, members)) = self.state.space_for_slot(slot_num).await else {
                if held_ms >= threshold {
                    self.state.toggle_new_agent_menu_with_target(true).await;
                }
                return Ok(());
            };
            if held_ms >= threshold {
                self.state.open_space_action_menu(space, members).await;
            } else {
                self.state
                    .enqueue_command(
                        "space.select",
                        json!({ "id": space.id, "raiseWindow": settings.raise_window }),
                    )
                    .await;
                self.state.enter_space(space.id).await;
            }
            return Ok(());
        }

        // 4. Normal flat Agent Slot mode (long press on an empty slot opens New Agent / New Space launcher!)
        let Some(agent) = self.state.agent_for_slot(slot_num).await else {
            if held_ms >= threshold {
                self.state.toggle_new_agent_menu_with_target(false).await;
            }
            return Ok(());
        };
        self.handle_agent_press(instance, settings, agent, held_ms, threshold)
            .await
    }
}

impl AgentSlotAction {
    async fn handle_agent_press(
        &self,
        instance: &Instance,
        settings: &AgentSlotSettings,
        agent: crate::state::AgentSnapshot,
        held_ms: u64,
        threshold: u64,
    ) -> OpenActionResult<()> {
        if held_ms >= threshold && settings.long_press_action != "none" {
            match settings.long_press_action.as_str() {
                "open_menu" => {
                    self.state.open_agent_menu(agent).await;
                    return Ok(());
                }
                "approve_enter" => {
                    self.state
                        .enqueue_command("agent.approve", json!({ "terminal": agent.address, "mode": "enter" }))
                        .await;
                }
                "approve_yes" => {
                    self.state
                        .enqueue_command("agent.approve", json!({ "terminal": agent.address, "mode": "yes" }))
                        .await;
                }
                "interrupt" => {
                    self.state
                        .enqueue_command("agent.interrupt", json!({ "terminal": agent.address }))
                        .await;
                }
                "escape" => {
                    self.state
                        .enqueue_command("agent.escape", json!({ "terminal": agent.address }))
                        .await;
                }
                "pin" => {
                    self.state
                        .enqueue_command("agent.pin", json!({ "terminal": agent.address }))
                        .await;
                }
                "peek" => {
                    self.state
                        .enqueue_command("agent.peek", json!({ "terminal": agent.address, "raiseWindow": settings.raise_window }))
                        .await;
                }
                "delete" => {
                    let close_space = self
                        .state
                        .is_last_agent_in_space(&agent.address, agent.space.as_deref())
                        .await;
                    self.state
                        .enqueue_command(
                            "agent.delete",
                            json!({
                                "terminal": agent.address,
                                "pane": agent.pane,
                                "space": agent.space,
                                "closeSpace": close_space,
                            }),
                        )
                        .await;
                    if close_space {
                        self.state.exit_space().await;
                    }
                }
                _ => {}
            }
            let _ = instance.show_ok().await;
            return Ok(());
        }

        self.state
            .enqueue_command(
                "agent.focus",
                json!({ "terminal": agent.address, "raiseWindow": settings.raise_window }),
            )
            .await;
        Ok(())
    }
}
