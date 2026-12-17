use crate::actions::UUID_AGENT_ACTION;
use crate::renderer::{render_action_svg, svg_to_data_uri};
use crate::state::{AppState, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AgentActionSettings {
    /// approve_enter | approve_yes | interrupt | escape | pin | zoom | new_agent | theme_toggle | bomb_run | doom_scroll | open_bridge | custom_key
    pub action: String,
    /// Optional custom key string (e.g. "ctrl-l", "enter") when action == "custom_key".
    pub custom_key: String,
    /// Optional custom label rendered on the LCD button.
    pub label: String,
}

impl Default for AgentActionSettings {
    fn default() -> Self {
        Self {
            action: "approve_enter".to_string(),
            custom_key: String::new(),
            label: String::new(),
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &AgentActionSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let focused_agent = snapshot
        .as_ref()
        .and_then(|s| s.agents.iter().find(|a| a.focused).cloned());
    let custom_label = if settings.label.trim().is_empty() {
        None
    } else {
        Some(settings.label.as_str())
    };
    let svg = render_action_svg(
        &settings.action,
        custom_label,
        focused_agent.as_ref(),
        &theme,
        meta.connected,
    );
    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct QuickAgentAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for QuickAgentAction {
    const UUID: &'static str = UUID_AGENT_ACTION;
    type Settings = AgentActionSettings;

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

    async fn key_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        if !self.state.page_meta().await.connected {
            self.state.launch_herdr_app();
            let _ = instance.show_ok().await;
            return Ok(());
        }
        match settings.action.as_str() {
            "approve_enter" => {
                self.state
                    .enqueue_command("agent.approve", json!({ "mode": "enter" }))
                    .await;
            }
            "approve_yes" => {
                self.state
                    .enqueue_command("agent.approve", json!({ "mode": "yes" }))
                    .await;
            }
            "interrupt" => {
                self.state.enqueue_command("agent.interrupt", json!({})).await;
            }
            "escape" => {
                self.state.enqueue_command("agent.escape", json!({})).await;
            }
            "pin" => {
                self.state.enqueue_command("agent.pin", json!({})).await;
            }
            "zoom" => {
                self.state.enqueue_command("pane.zoom", json!({})).await;
            }
            "new_agent" => {
                self.state.enqueue_command("agent.new", json!({})).await;
            }
            "new_space" => {
                self.state.enqueue_command("space.new", json!({})).await;
            }
            "theme_toggle" => {
                self.state.enqueue_command("app.theme.toggle", json!({})).await;
            }
            "space_filter" => {
                self.state.toggle_space_filter().await;
            }
            "browse_mode" => {
                self.state.toggle_browse_mode().await;
            }
            "bomb_run" => {
                self.state
                    .enqueue_command("mod.open", json!({ "name": "bomb-run" }))
                    .await;
            }
            "doom_scroll" => {
                self.state
                    .enqueue_command("mod.open", json!({ "name": "doom-scroll" }))
                    .await;
            }
            "open_bridge" => {
                self.state
                    .enqueue_command("mod.open", json!({ "name": "opendeck-bridge" }))
                    .await;
            }
            "usage_radar" => {
                self.state
                    .enqueue_command("mod.open", json!({ "name": "usage-radar" }))
                    .await;
            }
            "agent_tuner" => {
                self.state
                    .enqueue_command("mod.open", json!({ "name": "agent-tuner" }))
                    .await;
            }
            "tuner_fast" => {
                self.state
                    .enqueue_command("mod.command", json!({ "command": "agent-tuner.preset-fast" }))
                    .await;
            }
            "tuner_balanced" => {
                self.state
                    .enqueue_command("mod.command", json!({ "command": "agent-tuner.preset-balanced" }))
                    .await;
            }
            "tuner_deep" => {
                self.state
                    .enqueue_command("mod.command", json!({ "command": "agent-tuner.preset-deep" }))
                    .await;
            }
            "tuner_max" => {
                self.state
                    .enqueue_command("mod.command", json!({ "command": "agent-tuner.preset-max" }))
                    .await;
            }
            "compact_context" => {
                self.state
                    .enqueue_command("terminal.send_text", json!({ "text": "/compact" }))
                    .await;
            }
            "cycle_mode" => {
                self.state
                    .enqueue_command("agent.send_key", json!({ "keys": "shift-tab" }))
                    .await;
            }
            "custom_key" => {
                let k = settings.custom_key.trim();
                if !k.is_empty() {
                    self.state.enqueue_command("agent.send_key", json!({ "keys": k })).await;
                }
            }
            _ => {}
        }
        let _ = instance.show_ok().await;
        Ok(())
    }
}
