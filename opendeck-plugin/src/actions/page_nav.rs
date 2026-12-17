use crate::actions::UUID_PAGE_NAV;
use crate::renderer::{render_page_nav_svg, svg_to_data_uri};
use crate::state::{AppState, ThemePalette};
use async_trait::async_trait;
use openaction::{Action, Instance, OpenActionResult};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PageNavSettings {
    /// "next" | "prev" | "indicator"
    pub direction: String,
    /// Wrap from last page back to page 1 (and vice versa).
    pub wrap: bool,
    /// 0 = auto-detect from visible Agent Slots on any deck, or explicit 1..32 override.
    pub page_size: usize,
}

impl Default for PageNavSettings {
    fn default() -> Self {
        Self {
            direction: "next".to_string(),
            wrap: true,
            page_size: 0,
        }
    }
}

pub async fn render_instance(
    instance: &Instance,
    settings: &PageNavSettings,
    state: &Arc<AppState>,
) -> OpenActionResult<()> {
    let (snapshot, meta) = state.snapshot_and_meta().await;
    let theme = snapshot.as_ref().map(|s| s.theme.clone()).unwrap_or_else(ThemePalette::default);
    let off_page_blocked = state.off_page_blocked_count().await;
    let svg = render_page_nav_svg(
        &settings.direction,
        meta.page,
        meta.total_pages,
        meta.agent_count,
        off_page_blocked,
        &theme,
        meta.connected,
    );
    instance.set_title(Some(""), None).await?;
    instance.set_image(Some(svg_to_data_uri(&svg)), None).await
}

pub struct PageNavAction {
    pub state: Arc<AppState>,
}

#[async_trait]
impl Action for PageNavAction {
    const UUID: &'static str = UUID_PAGE_NAV;
    type Settings = PageNavSettings;

    async fn will_appear(&self, instance: &Instance, settings: &Self::Settings) -> OpenActionResult<()> {
        if settings.page_size > 0 {
            self.state.set_page_size(settings.page_size).await;
        } else {
            self.state.clear_explicit_page_size().await;
        }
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
        if settings.page_size > 0 {
            self.state.set_page_size(settings.page_size).await;
        } else {
            self.state.clear_explicit_page_size().await;
        }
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
        if held_ms >= 550 {
            // Long press closes any menu and resets to Page 1.
            self.state.close_overlay().await;
            self.state.set_page(0).await;
            return Ok(());
        }

        match settings.direction.as_str() {
            "prev" => {
                if !self.state.step_overlay_page(-1, settings.wrap).await {
                    self.state.close_overlay().await;
                    self.state.step_page(-1, settings.wrap).await;
                }
            }
            "indicator" => {
                self.state.close_overlay().await;
                // On an indicator key, tap jumps to the urgent agent's page (or page 1).
                if let Some(urgent) = self.state.urgent_agent().await {
                    if urgent.status == "blocked" || urgent.status == "done" {
                        self.state.jump_to_agent_page(&urgent.address).await;
                        self.state
                            .enqueue_command("agent.focus", json!({ "terminal": urgent.address }))
                            .await;
                        return Ok(());
                    }
                }
                self.state.set_page(0).await;
            }
            _ => {
                if !self.state.step_overlay_page(1, settings.wrap).await {
                    self.state.close_overlay().await;
                    self.state.step_page(1, settings.wrap).await;
                }
            }
        }
        Ok(())
    }
}
