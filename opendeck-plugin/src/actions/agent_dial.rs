use crate::actions::UUID_AGENT_DIAL;
use crate::renderer::{render_page_nav_svg, svg_to_data_uri};
use crate::state::{AppState, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AgentDialSettings {
    /// "page" | "agents" | "scroll" | "spaces" | "tabs" | "zoom" | "panes"
    pub mode: String,
    /// Lines to scroll per rotary tick when mode == "scroll".
    pub scroll_lines: i32,
    /// Wrap pages when mode == "page".
    pub wrap: bool,
}

impl Default for AgentDialSettings {
    fn default() -> Self {
        Self {
            mode: "page".to_string(),
            scroll_lines: 4,
            wrap: true,
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &AgentDialSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let off_page = state.off_page_blocked_count().await;
    if settings.mode == "page" {
        let svg = render_page_nav_svg(
            "indicator",
            meta.page,
            meta.total_pages,
            meta.agent_count,
            off_page,
            &theme,
            meta.connected,
        );
        let _ = instance.set_image(Some(svg_to_data_uri(&svg)), None).await;
    }
    let title = match settings.mode.as_str() {
        "agents" => format!("Agents\n({})", meta.agent_count),
        "scroll" => "Scroll\nTerminal".to_string(),
        "spaces" => "Spaces".to_string(),
        "tabs" => "Tabs".to_string(),
        "zoom" => "Herdr\nZoom".to_string(),
        "panes" => "Switch\nPanes".to_string(),
        "tuner" => "Model &\nEffort".to_string(),
        _ => format!("Page\n{}/{}", meta.page + 1, meta.total_pages),
    };
    instance.set_title(Some(title), None).await
}

pub struct AgentDialAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for AgentDialAction {
    const UUID: &'static str = UUID_AGENT_DIAL;
    type Settings = AgentDialSettings;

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

    async fn dial_rotate(
        &self,
        _instance: &Instance,
        settings: &Self::Settings,
        ticks: i16,
        pressed: bool,
    ) -> OpenActionResult<()> {
        if ticks == 0 {
            return Ok(());
        }
        let step: isize = if ticks > 0 { 1 } else { -1 };

        match settings.mode.as_str() {
            "agents" => {
                let cmd = if step > 0 { "agent.next" } else { "agent.prev" };
                for _ in 0..ticks.unsigned_abs().min(6) {
                    self.state.enqueue_command(cmd, json!({})).await;
                }
            }
            "scroll" => {
                if pressed {
                    let pages = if step > 0 { 0.5 } else { -0.5 };
                    self.state
                        .enqueue_command("terminal.scroll", json!({ "pages": pages }))
                        .await;
                } else {
                    let lines = (ticks as i32) * settings.scroll_lines.max(1);
                    self.state
                        .enqueue_command("terminal.scroll", json!({ "lines": lines }))
                        .await;
                }
            }
            "spaces" => {
                let cmd = if pressed {
                    if step > 0 { "tab.next" } else { "tab.prev" }
                } else if step > 0 {
                    "space.next"
                } else {
                    "space.prev"
                };
                self.state.enqueue_command(cmd, json!({})).await;
            }
            "tabs" => {
                let cmd = if pressed {
                    if step > 0 { "space.next" } else { "space.prev" }
                } else if step > 0 {
                    "tab.next"
                } else {
                    "tab.prev"
                };
                self.state.enqueue_command(cmd, json!({})).await;
            }
            "zoom" => {
                let cmd = if step > 0 { "app.zoom_in" } else { "app.zoom_out" };
                self.state.enqueue_command(cmd, json!({})).await;
            }
            "panes" => {
                let dir = if step > 0 { "right" } else { "left" };
                self.state.enqueue_command("pane.go", json!({ "direction": dir })).await;
            }
            "tuner" => {
                let cmd = if pressed {
                    if step > 0 { "agent-tuner.preset-deep" } else { "agent-tuner.preset-fast" }
                } else if step > 0 {
                    "agent-tuner.effort-up"
                } else {
                    "agent-tuner.effort-down"
                };
                self.state
                    .enqueue_command("mod.command", json!({ "command": cmd }))
                    .await;
            }
            _ => {
                if pressed {
                    let cmd = if step > 0 { "space.next" } else { "space.prev" };
                    self.state.enqueue_command(cmd, json!({})).await;
                } else if !self.state.step_overlay_page(step, settings.wrap).await {
                    self.state.close_overlay().await;
                    self.state.step_page(step, settings.wrap).await;
                }
            }
        }
        Ok(())
    }

    async fn dial_down(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.record_key_down(&instance.instance_id).await;
        Ok(())
    }

    async fn dial_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        let held_ms = self.state.take_key_held_ms(&instance.instance_id).await;
        match settings.mode.as_str() {
            "agents" => {
                if held_ms >= 550 {
                    self.state.enqueue_command("agent.interrupt", json!({})).await;
                } else {
                    self.state
                        .enqueue_command("agent.approve", json!({ "mode": "enter" }))
                        .await;
                }
            }
            "scroll" => {
                if held_ms >= 550 {
                    self.state.enqueue_command("pane.zoom", json!({})).await;
                } else {
                    self.state
                        .enqueue_command("terminal.scroll", json!({ "to": "bottom" }))
                        .await;
                }
            }
            "spaces" => {
                if held_ms >= 550 {
                    self.state.toggle_space_filter().await;
                } else {
                    self.state.toggle_space_menu().await;
                }
            }
            "tabs" => {
                self.state.toggle_new_agent_menu().await;
            }
            "zoom" => {
                self.state.enqueue_command("app.zoom_reset", json!({})).await;
            }
            "panes" => {
                self.state.enqueue_command("pane.zoom", json!({})).await;
            }
            "tuner" => {
                let mod_name = if held_ms >= 550 { "usage-radar" } else { "agent-tuner" };
                self.state
                    .enqueue_command("mod.open", json!({ "name": mod_name }))
                    .await;
            }
            _ => {
                if held_ms >= 550 {
                    self.state.close_overlay().await;
                    self.state.set_page(0).await;
                } else if let Some(urgent) = self.state.urgent_agent().await {
                    if urgent.status == "blocked" || urgent.status == "done" {
                        self.state.close_overlay().await;
                        self.state.jump_to_agent_page(&urgent.address).await;
                        self.state
                            .enqueue_command("agent.focus", json!({ "terminal": urgent.address, "raiseWindow": true }))
                            .await;
                    } else {
                        self.state.close_overlay().await;
                        self.state.set_page(0).await;
                    }
                } else {
                    self.state.close_overlay().await;
                    self.state.set_page(0).await;
                }
            }
        }
        Ok(())
    }
}
