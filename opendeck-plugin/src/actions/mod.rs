pub mod agent_action;
pub mod agent_dial;
pub mod agent_slot;
pub mod control_dial;
pub mod new_agent;
pub mod page_nav;
pub mod scroll_dial;
pub mod space_dial;
pub mod space_switcher;
pub mod urgent_agent;

use crate::state::AppState;
use openaction::visible_instances;
use std::sync::Arc;

pub const UUID_AGENT_SLOT: &str = "com.ruivalente.herdr-deck.agent-slot";
pub const UUID_PAGE_NAV: &str = "com.ruivalente.herdr-deck.page-nav";
pub const UUID_URGENT_AGENT: &str = "com.ruivalente.herdr-deck.urgent-agent";
pub const UUID_AGENT_ACTION: &str = "com.ruivalente.herdr-deck.agent-action";
pub const UUID_AGENT_DIAL: &str = "com.ruivalente.herdr-deck.agent-dial";
pub const UUID_NEW_AGENT: &str = "com.ruivalente.herdr-deck.new-agent";
pub const UUID_SPACE_SWITCHER: &str = "com.ruivalente.herdr-deck.space-switcher";
pub const UUID_SPACE_DIAL: &str = "com.ruivalente.herdr-deck.space-dial";
pub const UUID_SCROLL_DIAL: &str = "com.ruivalente.herdr-deck.scroll-dial";
pub const UUID_CONTROL_DIAL: &str = "com.ruivalente.herdr-deck.control-dial";

/// Re-renders every currently visible OpenDeck action instance using the latest Herdr snapshot.
pub async fn refresh_all_visible(state: &Arc<AppState>) {
    for instance in visible_instances(UUID_AGENT_SLOT).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<agent_slot::AgentSlotSettings>(v).ok())
            .unwrap_or_default();
        let _ = agent_slot::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_PAGE_NAV).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<page_nav::PageNavSettings>(v).ok())
            .unwrap_or_default();
        let _ = page_nav::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_URGENT_AGENT).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<urgent_agent::UrgentAgentSettings>(v).ok())
            .unwrap_or_default();
        let _ = urgent_agent::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_AGENT_ACTION).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<agent_action::AgentActionSettings>(v).ok())
            .unwrap_or_default();
        let _ = agent_action::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_AGENT_DIAL).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<agent_dial::AgentDialSettings>(v).ok())
            .unwrap_or_default();
        let _ = agent_dial::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_NEW_AGENT).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<new_agent::NewAgentSettings>(v).ok())
            .unwrap_or_default();
        let _ = new_agent::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_SPACE_SWITCHER).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<space_switcher::SpaceSwitcherSettings>(v).ok())
            .unwrap_or_default();
        let _ = space_switcher::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_SPACE_DIAL).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<space_dial::SpaceDialSettings>(v).ok())
            .unwrap_or_default();
        let _ = space_dial::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_SCROLL_DIAL).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<scroll_dial::ScrollDialSettings>(v).ok())
            .unwrap_or_default();
        let _ = scroll_dial::render_instance(&instance, &settings, state).await;
    }

    for instance in visible_instances(UUID_CONTROL_DIAL).await {
        let settings = state
            .get_instance_settings(&instance.instance_id)
            .await
            .and_then(|v| serde_json::from_value::<control_dial::ControlDialSettings>(v).ok())
            .unwrap_or_default();
        let _ = control_dial::render_instance(&instance, &settings, state).await;
    }
}
