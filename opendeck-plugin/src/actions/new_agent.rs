use crate::actions::UUID_NEW_AGENT;
use crate::renderer::{render_new_agent_button_svg, svg_to_data_uri};
use crate::state::{AppState, DeckOverlay, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NewAgentSettings {
    /// "picker" | "antigravity" | "claude" | "copilot" | "pi" | "codex" | "gemini" | "opencode" | "shell" | "custom"
    pub provider: String,
    /// Custom command string (space-separated argv) when provider == "custom".
    pub custom_command: String,
    /// Bring Herdr window to foreground when launching a new agent.
    pub raise_window: bool,
}

impl Default for NewAgentSettings {
    fn default() -> Self {
        Self {
            provider: "picker".to_string(),
            custom_command: String::new(),
            raise_window: true,
        }
    }
}

pub fn argv_for_provider(provider: &str, custom_command: &str) -> Option<Vec<String>> {
    match provider {
        "antigravity" | "agy" => Some(vec!["agy".to_string()]),
        "claude" | "claude-code" => Some(vec!["claude".to_string()]),
        "copilot" => Some(vec!["copilot".to_string()]),
        "pi" => Some(vec!["pi".to_string()]),
        "codex" => Some(vec!["codex".to_string(), "--no-daemon".to_string()]),
        "gemini" => Some(vec!["gemini".to_string()]),
        "opencode" => Some(vec!["opencode".to_string()]),
        "cursor" => Some(vec!["agent".to_string()]),
        "shell" => None,
        "custom" => {
            let parts: Vec<String> = custom_command
                .split_whitespace()
                .map(str::to_string)
                .collect();
            if parts.is_empty() { None } else { Some(parts) }
        }
        _ => None,
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &NewAgentSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let (_space_id, space_name) = state.active_space().await;
    let menu_open = matches!(state.get_overlay().await, DeckOverlay::NewAgentMenu { .. });
    let (icon_svg, icon_tint) = if settings.provider != "picker" && settings.provider != "shell" && settings.provider != "custom" {
        state.provider_icon(&settings.provider).await
    } else {
        (None, false)
    };
    let svg = render_new_agent_button_svg(
        &settings.provider,
        icon_svg.as_deref(),
        icon_tint,
        &space_name,
        menu_open,
        &theme,
        meta.connected,
    );
    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct NewAgentAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for NewAgentAction {
    const UUID: &'static str = UUID_NEW_AGENT;
    type Settings = NewAgentSettings;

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
        let is_picker = settings.provider.is_empty() || settings.provider == "picker";

        // Picker mode: tap opens/closes the 6-key provider launcher; long press launches default installed agent!
        if is_picker {
            if held_ms >= 550 {
                let (space_id, _) = self.state.active_space().await;
                let providers = self.state.launcher_providers().await;
                let argv = providers.first().map(|p| p.run.clone());
                self.state.close_overlay().await;
                self.state
                    .enqueue_command(
                        "agent.new",
                        json!({
                            "space": space_id,
                            "argv": argv,
                            "raiseWindow": settings.raise_window,
                        }),
                    )
                    .await;
                let _ = instance.show_ok().await;
                return Ok(());
            }
            self.state.toggle_new_agent_menu().await;
            return Ok(());
        }

        // Direct mode: long press still lets you open the picker; tap spawns the chosen provider immediately!
        if held_ms >= 550 {
            self.state.toggle_new_agent_menu().await;
            return Ok(());
        }

        let (space_id, _) = self.state.active_space().await;
        let argv = argv_for_provider(&settings.provider, &settings.custom_command);
        self.state.close_overlay().await;
        self.state
            .enqueue_command(
                "agent.new",
                json!({
                    "space": space_id,
                    "argv": argv,
                    "raiseWindow": settings.raise_window,
                }),
            )
            .await;
        let _ = instance.show_ok().await;
        Ok(())
    }
}
