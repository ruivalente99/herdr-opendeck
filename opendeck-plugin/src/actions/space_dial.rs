use crate::actions::UUID_SPACE_DIAL;
use crate::state::AppState;
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SpaceDialSettings {
    /// "spaces" (rotate spaces, hold+rotate tabs) | "tabs" (rotate tabs, hold+rotate spaces)
    pub primary_axis: String,
    /// "space_menu" | "new_agent_menu" | "zoom" | "space_filter"
    pub press_action: String,
    /// "space_filter" | "new_agent_menu" | "zoom" | "space_menu"
    pub long_press_action: String,
}

impl Default for SpaceDialSettings {
    fn default() -> Self {
        Self {
            primary_axis: "spaces".to_string(),
            press_action: "space_menu".to_string(),
            long_press_action: "space_filter".to_string(),
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &SpaceDialSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (_id, space_name) = state.active_space().await;
    let filtered = state.is_space_filter_active().await;
    let label = if space_name.chars().count() > 10 {
        format!("{}…", space_name.chars().take(9).collect::<String>())
    } else {
        space_name
    };
    let top = if filtered {
        "FILTER"
    } else if settings.primary_axis == "tabs" {
        "TABS"
    } else {
        "SPACES"
    };
    instance.set_title(Some(format!("{}\n{}", top, label)), None).await
}

pub struct SpaceDialAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for SpaceDialAction {
    const UUID: &'static str = UUID_SPACE_DIAL;
    type Settings = SpaceDialSettings;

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
        let forward = ticks > 0;
        let tabs_axis = (settings.primary_axis == "tabs") ^ pressed;
        let cmd = match (tabs_axis, forward) {
            (true, true) => "tab.next",
            (true, false) => "tab.prev",
            (false, true) => "space.next",
            (false, false) => "space.prev",
        };
        for _ in 0..ticks.unsigned_abs().min(5) {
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
            "space_filter" => {
                self.state.close_overlay().await;
                self.state.toggle_space_filter().await;
                let _ = instance.show_ok().await;
            }
            "new_agent_menu" => {
                self.state.toggle_new_agent_menu().await;
            }
            "zoom" => {
                self.state.enqueue_command("pane.zoom", json!({})).await;
            }
            _ => {
                self.state.toggle_space_menu().await;
            }
        }
        Ok(())
    }
}
