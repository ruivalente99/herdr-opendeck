use crate::actions::UUID_URGENT_AGENT;
use crate::renderer::{render_urgent_svg, svg_to_data_uri};
use crate::state::{AppState, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UrgentAgentSettings {
    pub raise_window: bool,
    pub sync_page: bool,
    pub long_press_approve: bool,
}

impl Default for UrgentAgentSettings {
    fn default() -> Self {
        Self {
            raise_window: true,
            sync_page: true,
            long_press_approve: true,
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    _settings: &UrgentAgentSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let (blocked_count, done_count) = snapshot
        .as_ref()
        .map(|s| {
            let b = s.agents.iter().filter(|a| a.status == "blocked").count();
            let d = s.agents.iter().filter(|a| a.status == "done").count();
            (b, d)
        })
        .unwrap_or((0, 0));
    let urgent = state.urgent_agent().await;
    let svg = render_urgent_svg(urgent.as_ref(), blocked_count, done_count, &theme, meta.connected);
    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct UrgentAgentAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for UrgentAgentAction {
    const UUID: &'static str = UUID_URGENT_AGENT;
    type Settings = UrgentAgentSettings;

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
        let Some(urgent) = self.state.urgent_agent().await else {
            self.state
                .enqueue_command("agent.urgent", json!({ "raiseWindow": settings.raise_window }))
                .await;
            return Ok(());
        };

        if settings.sync_page {
            self.state.jump_to_agent_page(&urgent.address).await;
        }

        if settings.long_press_approve && held_ms >= 550 {
            self.state
                .enqueue_command("agent.approve", json!({ "terminal": urgent.address, "mode": "enter" }))
                .await;
            let _ = instance.show_ok().await;
            return Ok(());
        }

        self.state
            .enqueue_command(
                "agent.focus",
                json!({ "terminal": urgent.address, "raiseWindow": settings.raise_window }),
            )
            .await;
        Ok(())
    }
}
