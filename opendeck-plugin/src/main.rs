mod actions;
mod bridge;
mod diagnostics;
mod herdr_sync;
mod renderer;
mod state;

#[cfg(test)]
mod tests;

use actions::agent_action::QuickAgentAction;
use actions::agent_dial::AgentDialAction;
use actions::agent_slot::AgentSlotAction;
use actions::control_dial::ControlDialAction;
use actions::new_agent::NewAgentAction;
use actions::page_nav::PageNavAction;
use actions::scroll_dial::ScrollDialAction;
use actions::space_dial::SpaceDialAction;
use actions::space_switcher::SpaceSwitcherAction;
use actions::urgent_agent::UrgentAgentAction;
use log::{error, info};
use openaction::{register_action, run, OpenActionResult};
use state::{AppState, DEFAULT_BRIDGE_PORT};
use std::sync::Arc;
use std::time::Duration;

fn resolve_bridge_port() -> u16 {
    std::env::var("HERDR_DECK_PORT")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|&p| p >= 1024)
        .unwrap_or(DEFAULT_BRIDGE_PORT)
}

#[tokio::main]
async fn main() -> OpenActionResult<()> {
    diagnostics::init_logging_and_crash_handler();

    let state = AppState::new();
    state.load_provider_prefs_from_disk().await;
    let port = resolve_bridge_port();

    if let Err(err) = bridge::spawn_bridge_server(port, Arc::clone(&state)).await {
        let msg = format!("Failed to bind Herdr bridge on 127.0.0.1:{}: {}", port, err);
        error!("{}", msg);
        state.record_error(msg).await;
    }

    // Native background auto-sync: keeps the deck updated automatically even when the
    // Herdr `opendeck-bridge` overlay window is closed.
    herdr_sync::spawn_background_herdr_sync(Arc::clone(&state));

    // Reactive visual refresh loop: updates all visible OpenDeck keys whenever Herdr
    // pushes new state, the user switches pages, or connection staleness changes.
    let render_state = Arc::clone(&state);
    tokio::spawn(async move {
        let mut last_connected = false;
        loop {
            tokio::select! {
                _ = render_state.render_notify.notified() => {
                    actions::refresh_all_visible(&render_state).await;
                    last_connected = render_state.page_meta().await.connected;
                }
                _ = tokio::time::sleep(Duration::from_secs(3)) => {
                    let expired = render_state.expire_overlay_if_needed().await;
                    let now_connected = render_state.page_meta().await.connected;
                    if expired || now_connected != last_connected {
                        last_connected = now_connected;
                        actions::refresh_all_visible(&render_state).await;
                    }
                }
            }
        }
    });

    register_action(AgentSlotAction { state: Arc::clone(&state) }).await;
    register_action(PageNavAction { state: Arc::clone(&state) }).await;
    register_action(UrgentAgentAction { state: Arc::clone(&state) }).await;
    register_action(QuickAgentAction { state: Arc::clone(&state) }).await;
    register_action(AgentDialAction { state: Arc::clone(&state) }).await;
    register_action(NewAgentAction { state: Arc::clone(&state) }).await;
    register_action(SpaceSwitcherAction { state: Arc::clone(&state) }).await;
    register_action(SpaceDialAction { state: Arc::clone(&state) }).await;
    register_action(ScrollDialAction { state: Arc::clone(&state) }).await;
    register_action(ControlDialAction { state: Arc::clone(&state) }).await;

    info!("Starting Herdr OpenDeck plugin v{}", env!("CARGO_PKG_VERSION"));
    run(std::env::args().collect()).await
}
