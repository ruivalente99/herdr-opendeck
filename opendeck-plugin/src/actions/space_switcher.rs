use crate::actions::UUID_SPACE_SWITCHER;
use crate::renderer::{render_space_switcher_button_svg, svg_to_data_uri};
use crate::state::{AppState, DeckOverlay, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SpaceSwitcherSettings {
    /// "menu" | "next" | "filter"
    pub tap_action: String,
    /// "filter" | "next" | "menu"
    pub long_press_action: String,
    pub raise_window: bool,
}

impl Default for SpaceSwitcherSettings {
    fn default() -> Self {
        Self {
            tap_action: "menu".to_string(),
            long_press_action: "filter".to_string(),
            raise_window: true,
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    _settings: &SpaceSwitcherSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let (_space_id, space_name) = state.active_space().await;
    let space_count = state.spaces_list().await.len();
    let filter_active = state.is_space_filter_active().await;
    let menu_open = matches!(state.get_overlay().await, DeckOverlay::SpaceMenu { .. });
    let svg = render_space_switcher_button_svg(
        &space_name,
        space_count,
        filter_active,
        menu_open,
        &theme,
        meta.connected,
    );
    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct SpaceSwitcherAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for SpaceSwitcherAction {
    const UUID: &'static str = UUID_SPACE_SWITCHER;
    type Settings = SpaceSwitcherSettings;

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
        if !self.state.page_meta().await.connected {
            self.state.launch_herdr_app();
            let _ = instance.show_ok().await;
            return Ok(());
        }
        let action = if held_ms >= 550 {
            settings.long_press_action.as_str()
        } else {
            settings.tap_action.as_str()
        };

        match action {
            "filter" => {
                self.state.close_overlay().await;
                self.state.toggle_space_filter().await;
                let _ = instance.show_ok().await;
            }
            "next" => {
                self.state.close_overlay().await;
                self.state
                    .enqueue_command("space.next", json!({ "raiseWindow": settings.raise_window }))
                    .await;
            }
            _ => {
                self.state.toggle_space_menu().await;
            }
        }
        Ok(())
    }
}
