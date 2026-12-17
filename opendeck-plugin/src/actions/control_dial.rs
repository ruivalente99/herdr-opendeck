use crate::actions::UUID_CONTROL_DIAL;
use crate::state::AppState;
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ControlDialSettings {
    /// Short press action on focused agent: "approve_enter" | "approve_yes" | "open_menu" | "new_agent_menu"
    pub press_action: String,
    /// Long press action (>= 550ms) on focused agent: "open_menu" | "interrupt" | "escape" | "zoom"
    pub long_press_action: String,
}

impl Default for ControlDialSettings {
    fn default() -> Self {
        Self {
            press_action: "approve_enter".to_string(),
            long_press_action: "open_menu".to_string(),
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    _settings: &ControlDialSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let meta = state.page_meta().await;
    instance
        .set_title(Some(format!("Agents\n({})", meta.agent_count)), None)
        .await
}

pub struct ControlDialAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for ControlDialAction {
    const UUID: &'static str = UUID_CONTROL_DIAL;
    type Settings = ControlDialSettings;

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
        _settings: &Self::Settings,
        ticks: i16,
        pressed: bool,
    ) -> OpenActionResult<()> {
        if ticks == 0 {
            return Ok(());
        }
        if pressed {
            let cmd = if ticks > 0 { "app.zoom_in" } else { "app.zoom_out" };
            self.state.enqueue_command(cmd, json!({})).await;
            return Ok(());
        }
        let cmd = if ticks > 0 { "agent.next" } else { "agent.prev" };
        for _ in 0..ticks.unsigned_abs().min(6) {
            self.state.enqueue_command(cmd, json!({})).await;
        }
        Ok(())
    }

    async fn dial_down(&self, instance: &Instance, _settings: &Self::Settings) -> OpenActionResult<()> {
        self.state.record_key_down(&instance.instance_id).await;
        Ok(())
    }

    async fn dial_up(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        let held_ms = self.state.take_key_held_ms(&instance.instance_id).await;
        let act = if held_ms >= 550 {
            settings.long_press_action.as_str()
        } else {
            settings.press_action.as_str()
        };

        match act {
            "open_menu" => {
                if let Some(agent) = self.state.focused_agent().await {
                    self.state.open_agent_menu(agent).await;
                }
            }
            "new_agent_menu" => {
                self.state.toggle_new_agent_menu().await;
            }
            "approve_yes" => {
                self.state
                    .enqueue_command("agent.approve", json!({ "mode": "yes" }))
                    .await;
                let _ = instance.show_ok().await;
            }
            "interrupt" => {
                self.state.enqueue_command("agent.interrupt", json!({})).await;
                let _ = instance.show_ok().await;
            }
            "escape" => {
                self.state.enqueue_command("agent.escape", json!({})).await;
            }
            "zoom" => {
                self.state.enqueue_command("pane.zoom", json!({})).await;
            }
            _ => {
                self.state
                    .enqueue_command("agent.approve", json!({ "mode": "enter" }))
                    .await;
                let _ = instance.show_ok().await;
            }
        }
        Ok(())
    }
}
