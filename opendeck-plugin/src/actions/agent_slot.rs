use crate::actions::UUID_AGENT_SLOT;
use crate::renderer::{
    render_agent_menu_slot_svg, render_agent_slot_svg, render_new_agent_menu_slot_svg,
    render_space_menu_slot_svg, svg_to_data_uri,
};
use crate::state::{AppState, DeckOverlay, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AgentSlotSettings {
    /// 0 = auto-detect from physical grid coordinates (3x2 on Ajazz AKP03E => 1..6), else 1-based slot index.
    pub slot: usize,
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
            long_press_action: "open_menu".to_string(),
            long_press_ms: 550,
            raise_window: true,
        }
    }
}

pub fn resolve_slot_number(settings: &AgentSlotSettings, instance: &Instance) -> usize {
    if settings.slot > 0 {
        return settings.slot;
    }
    if let Some(coords) = instance.coordinates {
        // Ajazz AKP03E has 3 columns x 2 rows of LCD keys => row * 3 + col + 1 => 1..6.
        return (coords.row as usize) * 3 + (coords.column as usize) + 1;
    }
    1
}

pub async fn render_instance(
    instance: &Instance,
    settings: &AgentSlotSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let slot_num = resolve_slot_number(settings, instance);
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let overlay = state.get_overlay().await;

    let svg = match overlay {
        DeckOverlay::AgentMenu { agent, confirm_delete } => {
            render_agent_menu_slot_svg(slot_num, &agent, confirm_delete, &theme)
        }
        DeckOverlay::NewAgentMenu { space_name, .. } => {
            let providers = state.launcher_providers().await;
            render_new_agent_menu_slot_svg(slot_num, &space_name, &providers, &theme)
        }
        DeckOverlay::SpaceMenu => {
            let spaces = state.spaces_list().await;
            render_space_menu_slot_svg(slot_num, &spaces, &theme)
        }
        DeckOverlay::None => {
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
        render_instance(instance, settings, &self.state).await
    }

    async fn will_disappear(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.remove_instance_settings(&instance.instance_id).await;
        Ok(())
    }

    async fn did_receive_settings(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        if let Ok(val) = serde_json::to_value(settings) {
            self.state.cache_instance_settings(&instance.instance_id, val).await;
        }
        render_instance(instance, settings, &self.state).await
    }

    async fn key_down(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.record_key_down(&instance.instance_id).await;
        Ok(())
    }

    async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        let held_ms = self.state.take_key_held_ms(&instance.instance_id).await;
        let slot_num = resolve_slot_number(settings, instance);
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
                        self.state
                            .enqueue_command(
                                "agent.delete",
                                json!({ "terminal": agent.address, "pane": agent.pane }),
                            )
                            .await;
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

        // 2. Handle interactive New Agent Launcher Menu (opened via New Agent key)
        if let DeckOverlay::NewAgentMenu { space_id, .. } = overlay {
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                2..=5 => {
                    let providers = self.state.launcher_providers().await;
                    if let Some(provider) = providers.get(slot_num - 2) {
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
                        let _ = instance.show_ok().await;
                    }
                    self.state.close_overlay().await;
                }
                6 => {
                    self.state
                        .enqueue_command(
                            "agent.new",
                            json!({
                                "space": space_id,
                                "raiseWindow": settings.raise_window,
                            }),
                        )
                        .await;
                    self.state.close_overlay().await;
                    let _ = instance.show_ok().await;
                }
                _ => {
                    self.state.close_overlay().await;
                }
            }
            return Ok(());
        }

        // 2b. Handle interactive Space / Fleet Switcher Menu
        if matches!(overlay, DeckOverlay::SpaceMenu) {
            match slot_num {
                1 => {
                    self.state.close_overlay().await;
                }
                2..=6 => {
                    let spaces = self.state.spaces_list().await;
                    if let Some(space) = spaces.get(slot_num - 2) {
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

        // 3. Normal Agent Slot mode
        let Some(agent) = self.state.agent_for_slot(slot_num).await else {
            return Ok(());
        };

        let threshold = settings.long_press_ms.max(250);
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
                    self.state
                        .enqueue_command("agent.delete", json!({ "terminal": agent.address, "pane": agent.pane }))
                        .await;
                }
                _ => {}
            }
            let _ = instance.show_ok().await;
            return Ok(());
        }

        // Short press: focus this agent in Herdr.
        self.state
            .enqueue_command(
                "agent.focus",
                json!({ "terminal": agent.address, "raiseWindow": settings.raise_window }),
            )
            .await;
        Ok(())
    }
}
