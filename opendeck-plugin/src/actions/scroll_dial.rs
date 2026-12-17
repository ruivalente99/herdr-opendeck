use crate::actions::UUID_SCROLL_DIAL;
use crate::state::AppState;
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScrollDialSettings {
    /// Terminal lines scrolled per rotary tick.
    pub lines_per_tick: i32,
    /// Invert scroll direction (natural vs traditional).
    pub invert: bool,
    /// Action when rotating while pressed: "fast_scroll" | "app_zoom"
    pub pressed_rotate: String,
    /// Action on short dial press: "bottom" | "zoom" | "top"
    pub press_action: String,
    /// Action on long dial press (>= 550ms): "zoom" | "top" | "zoom_reset"
    pub long_press_action: String,
}

impl Default for ScrollDialSettings {
    fn default() -> Self {
        Self {
            lines_per_tick: 5,
            invert: false,
            pressed_rotate: "app_zoom".to_string(),
            press_action: "bottom".to_string(),
            long_press_action: "zoom".to_string(),
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &ScrollDialSettings,
    _state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let sub = if settings.pressed_rotate == "app_zoom" {
        "Zoom"
    } else {
        "Fast"
    };
    instance.set_title(Some(format!("Scroll\n& {}", sub)), None).await
}

pub struct ScrollDialAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for ScrollDialAction {
    const UUID: &'static str = UUID_SCROLL_DIAL;
    type Settings = ScrollDialSettings;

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
        let signed_ticks = if settings.invert { -(ticks as i32) } else { ticks as i32 };

        if pressed {
            if settings.pressed_rotate == "app_zoom" {
                let cmd = if ticks > 0 { "app.zoom_in" } else { "app.zoom_out" };
                self.state.enqueue_command(cmd, json!({})).await;
            } else {
                let pages = (signed_ticks as f64) * 0.5;
                self.state
                    .enqueue_command("terminal.scroll", json!({ "pages": pages }))
                    .await;
            }
            return Ok(());
        }

        let lines = signed_ticks * settings.lines_per_tick.clamp(1, 30);
        self.state
            .enqueue_command("terminal.scroll", json!({ "lines": lines }))
            .await;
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
            "top" => {
                self.state
                    .enqueue_command("terminal.scroll", json!({ "to": "top" }))
                    .await;
            }
            "zoom" => {
                self.state.enqueue_command("pane.zoom", json!({})).await;
            }
            "zoom_reset" => {
                self.state.enqueue_command("app.zoom_reset", json!({})).await;
            }
            _ => {
                self.state
                    .enqueue_command("terminal.scroll", json!({ "to": "bottom" }))
                    .await;
            }
        }
        Ok(())
    }
}
