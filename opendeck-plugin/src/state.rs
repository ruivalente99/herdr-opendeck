use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Notify, RwLock};

pub const DEFAULT_BRIDGE_PORT: u16 = 47321;
pub const DEFAULT_PAGE_SIZE: usize = 6;
pub const STALE_AFTER: Duration = Duration::from_secs(12);
pub const BRIDGE_FRESH_WINDOW: Duration = Duration::from_secs(2);
pub const OVERLAY_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    #[serde(default = "default_bg")]
    pub background: String,
    #[serde(default = "default_surface")]
    pub surface: String,
    #[serde(default = "default_chrome")]
    pub chrome: String,
    #[serde(default = "default_border")]
    pub border: String,
    #[serde(default = "default_fg")]
    pub foreground: String,
    #[serde(default = "default_muted")]
    pub muted: String,
    #[serde(default = "default_dim")]
    pub dim: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default = "default_working")]
    pub working: String,
    #[serde(default = "default_blocked")]
    pub blocked: String,
    #[serde(default = "default_done")]
    pub done: String,
    #[serde(default = "default_idle")]
    pub idle: String,
}

fn default_bg() -> String { "#0b0f17".into() }
fn default_surface() -> String { "#141a26".into() }
fn default_chrome() -> String { "#0f141e".into() }
fn default_border() -> String { "#263044".into() }
fn default_fg() -> String { "#e6edf7".into() }
fn default_muted() -> String { "#8fa0b8".into() }
fn default_dim() -> String { "#64748b".into() }
fn default_accent() -> String { "#38bdf8".into() }
fn default_working() -> String { "#38bdf8".into() }
fn default_blocked() -> String { "#f43f5e".into() }
fn default_done() -> String { "#22c55e".into() }
fn default_idle() -> String { "#64748b".into() }

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PackInfo {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub dark: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HeroSnapshot {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub sprite_path: Option<String>,
    #[serde(default)]
    pub svg: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AgentSnapshot {
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub pane: Option<String>,
    #[serde(default)]
    pub space: Option<String>,
    #[serde(default)]
    pub space_name: String,
    #[serde(default)]
    pub tab: Option<String>,
    #[serde(default)]
    pub tab_index: u32,
    #[serde(default)]
    pub tab_name: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub mood: String,
    #[serde(default)]
    pub program: String,
    #[serde(default)]
    pub program_icon_svg: Option<String>,
    #[serde(default)]
    pub program_tint: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub ctx: Option<u8>,
    #[serde(default)]
    pub focused: bool,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub seq: u64,
    #[serde(default)]
    pub hero: HeroSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SpaceSnapshot {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub index: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CustomProviderEntry {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub run: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct ProviderLauncherPrefs {
    /// When true (default), only show installed/available providers plus user custom entries.
    pub only_available: bool,
    /// Optional explicit provider key order (unlisted providers append after in default order).
    pub order: Vec<String>,
    /// Provider keys hidden from the deck launcher.
    pub hidden: Vec<String>,
    /// User-defined custom providers (always treated as available).
    pub custom: Vec<CustomProviderEntry>,
}

impl Default for ProviderLauncherPrefs {
    fn default() -> Self {
        Self {
            only_available: true,
            order: Vec::new(),
            hidden: Vec::new(),
            custom: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct KnownAgentInfo {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub run: Vec<String>,
    #[serde(default)]
    pub installed: bool,
    #[serde(default)]
    pub icon_svg: Option<String>,
    #[serde(default)]
    pub tint: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HerdrSnapshot {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub timestamp: u64,
    #[serde(default)]
    pub layout: String,
    #[serde(default)]
    pub pack: PackInfo,
    #[serde(default)]
    pub theme: ThemePalette,
    #[serde(default)]
    pub focused_address: Option<String>,
    #[serde(default)]
    pub agents: Vec<AgentSnapshot>,
    #[serde(default)]
    pub spaces: Vec<SpaceSnapshot>,
    #[serde(default)]
    pub known_agents: Vec<KnownAgentInfo>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowseMode {
    Agents,
    Spaces,
}

#[derive(Debug, Clone)]
pub enum DeckOverlay {
    None,
    AgentMenu {
        agent: AgentSnapshot,
        confirm_delete: bool,
    },
    SpaceActionMenu {
        space: SpaceSnapshot,
        members: Vec<AgentSnapshot>,
        confirm_delete_all: bool,
    },
    NewAgentMenu {
        space_id: Option<String>,
        space_name: String,
        create_new_space: bool,
        menu_page: usize,
    },
    SpaceMenu {
        menu_page: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckCommand {
    pub id: String,
    #[serde(rename = "type")]
    pub cmd_type: String,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageMeta {
    pub page: usize,
    pub page_size: usize,
    pub total_pages: usize,
    pub agent_count: usize,
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DebugCommandLog {
    pub id: String,
    pub cmd_type: String,
    pub via_cli_fallback: bool,
    pub age_ms: u64,
}

#[derive(Debug)]
struct DeckInner {
    started_at: Instant,
    snapshot: Option<HerdrSnapshot>,
    last_state_at: Option<Instant>,
    last_bridge_push_at: Option<Instant>,
    page: usize,
    page_size: usize,
    explicit_page_size: Option<usize>,
    space_filter: bool,
    browse_mode: BrowseMode,
    drilled_space_id: Option<String>,
    overlay: DeckOverlay,
    overlay_opened_at: Option<Instant>,
    pending_commands: VecDeque<DeckCommand>,
    recent_commands: VecDeque<(String, String, bool, Instant)>,
    recent_errors: VecDeque<(String, Instant)>,
    next_cmd_id: u64,
    key_down_times: HashMap<String, Instant>,
    instance_settings: HashMap<String, Value>,
    provider_prefs: ProviderLauncherPrefs,
}

impl Default for DeckInner {
    fn default() -> Self {
        Self {
            started_at: Instant::now(),
            snapshot: None,
            last_state_at: None,
            last_bridge_push_at: None,
            page: 0,
            page_size: DEFAULT_PAGE_SIZE,
            explicit_page_size: None,
            space_filter: false,
            browse_mode: BrowseMode::Agents,
            drilled_space_id: None,
            overlay: DeckOverlay::None,
            overlay_opened_at: None,
            pending_commands: VecDeque::new(),
            recent_commands: VecDeque::new(),
            recent_errors: VecDeque::new(),
            next_cmd_id: 1,
            key_down_times: HashMap::new(),
            instance_settings: HashMap::new(),
            provider_prefs: ProviderLauncherPrefs::default(),
        }
    }
}

pub struct AppState {
    inner: RwLock<DeckInner>,
    pub cmd_notify: Notify,
    pub render_notify: Notify,
}

impl AppState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: RwLock::new(DeckInner::default()),
            cmd_notify: Notify::new(),
            render_notify: Notify::new(),
        })
    }

    pub async fn update_snapshot(&self, snapshot: HerdrSnapshot) -> PageMeta {
        let now = Instant::now();
        let meta = {
            let mut guard = self.inner.write().await;
            guard.snapshot = Some(snapshot);
            guard.last_state_at = Some(now);
            guard.last_bridge_push_at = Some(now);
            clamp_page_locked(&mut guard);
            page_meta_locked(&guard)
        };
        self.render_notify.notify_waiters();
        meta
    }

    pub async fn mark_bridge_closed(&self) {
        let mut guard = self.inner.write().await;
        guard.last_bridge_push_at = None;
    }

    pub async fn is_bridge_mod_fresh(&self) -> bool {
        let guard = self.inner.read().await;
        guard
            .last_bridge_push_at
            .map(|t| t.elapsed() <= BRIDGE_FRESH_WINDOW)
            .unwrap_or(false)
    }

    pub async fn update_snapshot_from_poller(&self, snapshot: HerdrSnapshot, changed: bool) -> PageMeta {
        let (meta, should_notify) = {
            let mut guard = self.inner.write().await;
            let was_connected = is_connected_locked(&guard);
            guard.snapshot = Some(snapshot);
            guard.last_state_at = Some(Instant::now());
            clamp_page_locked(&mut guard);
            (page_meta_locked(&guard), changed || !was_connected)
        };
        if should_notify {
            self.render_notify.notify_waiters();
        }
        meta
    }

    pub async fn get_overlay(&self) -> DeckOverlay {
        let guard = self.inner.read().await;
        if let Some(opened) = guard.overlay_opened_at {
            if opened.elapsed() > OVERLAY_TIMEOUT {
                return DeckOverlay::None;
            }
        }
        guard.overlay.clone()
    }

    pub async fn expire_overlay_if_needed(&self) -> bool {
        let expired = {
            let mut guard = self.inner.write().await;
            let is_expired = !matches!(guard.overlay, DeckOverlay::None)
                && guard
                    .overlay_opened_at
                    .map(|t| t.elapsed() > OVERLAY_TIMEOUT)
                    .unwrap_or(false);
            if is_expired {
                guard.overlay = DeckOverlay::None;
                guard.overlay_opened_at = None;
            }
            is_expired
        };
        if expired {
            self.render_notify.notify_waiters();
        }
        expired
    }

    pub async fn open_agent_menu(&self, agent: AgentSnapshot) {
        {
            let mut guard = self.inner.write().await;
            guard.overlay = DeckOverlay::AgentMenu {
                agent,
                confirm_delete: false,
            };
            guard.overlay_opened_at = Some(Instant::now());
        }
        self.render_notify.notify_waiters();
    }

    pub async fn arm_delete_confirm(&self) {
        {
            let mut guard = self.inner.write().await;
            if let DeckOverlay::AgentMenu { confirm_delete, .. } = &mut guard.overlay {
                *confirm_delete = true;
                guard.overlay_opened_at = Some(Instant::now());
            }
        }
        self.render_notify.notify_waiters();
    }

    pub async fn open_space_action_menu(&self, space: SpaceSnapshot, members: Vec<AgentSnapshot>) {
        {
            let mut guard = self.inner.write().await;
            guard.overlay = DeckOverlay::SpaceActionMenu {
                space,
                members,
                confirm_delete_all: false,
            };
            guard.overlay_opened_at = Some(Instant::now());
        }
        self.render_notify.notify_waiters();
    }

    pub async fn arm_space_delete_confirm(&self) {
        {
            let mut guard = self.inner.write().await;
            if let DeckOverlay::SpaceActionMenu { confirm_delete_all, .. } = &mut guard.overlay {
                *confirm_delete_all = true;
                guard.overlay_opened_at = Some(Instant::now());
            }
        }
        self.render_notify.notify_waiters();
    }

    pub async fn toggle_new_agent_menu(&self) {
        self.toggle_new_agent_menu_with_target(false).await;
    }

    pub async fn toggle_new_agent_menu_with_target(&self, default_new_space: bool) {
        {
            let mut guard = self.inner.write().await;
            if matches!(guard.overlay, DeckOverlay::NewAgentMenu { .. }) {
                guard.overlay = DeckOverlay::None;
                guard.overlay_opened_at = None;
            } else {
                let (space_id, space_name) = active_space_locked(&guard);
                guard.overlay = DeckOverlay::NewAgentMenu {
                    space_id,
                    space_name,
                    create_new_space: default_new_space,
                    menu_page: 0,
                };
                guard.overlay_opened_at = Some(Instant::now());
            }
        }
        self.render_notify.notify_waiters();
    }

    pub async fn open_new_agent_menu_for_space(
        &self,
        space_id: Option<String>,
        space_name: String,
        create_new_space: bool,
    ) {
        {
            let mut guard = self.inner.write().await;
            guard.overlay = DeckOverlay::NewAgentMenu {
                space_id,
                space_name,
                create_new_space,
                menu_page: 0,
            };
            guard.overlay_opened_at = Some(Instant::now());
        }
        self.render_notify.notify_waiters();
    }

    pub async fn flip_new_agent_target(&self) {
        {
            let mut guard = self.inner.write().await;
            if let DeckOverlay::NewAgentMenu { create_new_space, .. } = &mut guard.overlay {
                *create_new_space = !*create_new_space;
                guard.overlay_opened_at = Some(Instant::now());
            }
        }
        self.render_notify.notify_waiters();
    }

    pub async fn toggle_space_menu(&self) {
        {
            let mut guard = self.inner.write().await;
            if matches!(guard.overlay, DeckOverlay::SpaceMenu { .. }) {
                guard.overlay = DeckOverlay::None;
                guard.overlay_opened_at = None;
            } else {
                guard.overlay = DeckOverlay::SpaceMenu { menu_page: 0 };
                guard.overlay_opened_at = Some(Instant::now());
            }
        }
        self.render_notify.notify_waiters();
    }

    /// Steps pagination inside active paginated overlays (`NewAgentMenu` providers or `SpaceMenu` spaces).
    /// Returns true if an overlay consumed the page step, false if normal deck pagination should run.
    pub async fn step_overlay_page(&self, delta: isize, wrap: bool) -> bool {
        let consumed = {
            let mut guard = self.inner.write().await;
            let page_size = guard.page_size.max(6);
            let total_providers = all_launcher_providers_locked(&guard).len();
            let total_spaces = guard.snapshot.as_ref().map(|s| s.spaces.len()).unwrap_or(0);
            let mut stepped = false;
            match &mut guard.overlay {
                DeckOverlay::NewAgentMenu { menu_page, .. } => {
                    let per_page = providers_per_page_for_deck(page_size);
                    let total_pages = total_providers.saturating_sub(1) / per_page + 1;
                    *menu_page = step_index(*menu_page, delta, total_pages, wrap);
                    stepped = true;
                }
                DeckOverlay::SpaceMenu { menu_page } => {
                    let per_page = page_size.saturating_sub(1).max(1);
                    let total_pages = total_spaces.saturating_sub(1) / per_page + 1;
                    *menu_page = step_index(*menu_page, delta, total_pages, wrap);
                    stepped = true;
                }
                _ => {}
            }
            if stepped {
                guard.overlay_opened_at = Some(Instant::now());
            }
            stepped
        };
        if consumed {
            self.render_notify.notify_waiters();
        }
        consumed
    }

    pub async fn record_error(&self, message: impl Into<String>) {
        let mut guard = self.inner.write().await;
        if guard.recent_errors.len() >= 25 {
            guard.recent_errors.pop_front();
        }
        guard.recent_errors.push_back((message.into(), Instant::now()));
    }

    pub async fn clear_errors(&self) {
        let mut guard = self.inner.write().await;
        guard.recent_errors.clear();
    }

    pub async fn debug_report(&self) -> Value {
        let guard = self.inner.read().await;
        let meta = page_meta_locked(&guard);
        let overlay_name = match &guard.overlay {
            DeckOverlay::None => "none",
            DeckOverlay::AgentMenu { .. } => "agent_menu",
            DeckOverlay::SpaceActionMenu { .. } => "space_action_menu",
            DeckOverlay::NewAgentMenu { .. } => "new_agent_menu",
            DeckOverlay::SpaceMenu { .. } => "space_menu",
        };
        let bridge_mod_fresh = guard
            .last_bridge_push_at
            .map(|t| t.elapsed() <= BRIDGE_FRESH_WINDOW)
            .unwrap_or(false);
        let recent_commands: Vec<DebugCommandLog> = guard
            .recent_commands
            .iter()
            .map(|(id, cmd_type, fallback, at)| DebugCommandLog {
                id: id.clone(),
                cmd_type: cmd_type.clone(),
                via_cli_fallback: *fallback,
                age_ms: at.elapsed().as_millis() as u64,
            })
            .collect();
        let recent_errors: Vec<Value> = guard
            .recent_errors
            .iter()
            .map(|(msg, at)| serde_json::json!({ "message": msg, "ageMs": at.elapsed().as_millis() as u64 }))
            .collect();
        let providers_count = all_launcher_providers_locked(&guard).len();
        let space_count = guard.snapshot.as_ref().map(|s| s.spaces.len()).unwrap_or(0);
        let layout = guard.snapshot.as_ref().map(|s| s.layout.clone()).unwrap_or_default();

        serde_json::json!({
            "ok": true,
            "version": env!("CARGO_PKG_VERSION"),
            "pid": std::process::id(),
            "uptimeSec": guard.started_at.elapsed().as_secs(),
            "connected": meta.connected,
            "bridgeModFresh": bridge_mod_fresh,
            "syncSource": if bridge_mod_fresh { "herdr-mod" } else if meta.connected { "native-auto-sync" } else { "offline" },
            "layout": layout,
            "browseMode": match guard.browse_mode { BrowseMode::Agents => "agents", BrowseMode::Spaces => "spaces" },
            "effectiveSpaceGrouping": effective_space_grouping_locked(&guard),
            "spaceFilter": guard.space_filter,
            "drilledSpaceId": guard.drilled_space_id,
            "overlay": overlay_name,
            "page": meta.page,
            "pageSize": meta.page_size,
            "totalPages": meta.total_pages,
            "agentCount": meta.agent_count,
            "spaceCount": space_count,
            "providerCount": providers_count,
            "cachedInstances": guard.instance_settings.len(),
            "paths": {
                "herdrAppBin": crate::herdr_sync::resolve_herdr_app_bin(),
                "hcBin": crate::herdr_sync::resolve_hc_bin(),
                "herdrHome": crate::herdr_sync::resolve_herdr_home(),
                "pluginLog": crate::diagnostics::plugin_log_path(),
                "crashLog": crate::diagnostics::crash_log_path(),
            },
            "recentCommands": recent_commands,
            "recentErrors": recent_errors,
        })
    }

    pub async fn close_overlay(&self) {
        let changed = {
            let mut guard = self.inner.write().await;
            if matches!(guard.overlay, DeckOverlay::None) {
                false
            } else {
                guard.overlay = DeckOverlay::None;
                guard.overlay_opened_at = None;
                true
            }
        };
        if changed {
            self.render_notify.notify_waiters();
        }
    }

    pub async fn toggle_space_filter(&self) -> bool {
        let enabled = {
            let mut guard = self.inner.write().await;
            guard.space_filter = !guard.space_filter;
            guard.page = 0;
            clamp_page_locked(&mut guard);
            guard.space_filter
        };
        self.render_notify.notify_waiters();
        enabled
    }

    pub async fn set_browse_mode(&self, mode: BrowseMode) {
        let changed = {
            let mut guard = self.inner.write().await;
            if guard.browse_mode == mode {
                false
            } else {
                guard.browse_mode = mode;
                guard.drilled_space_id = None;
                guard.page = 0;
                clamp_page_locked(&mut guard);
                true
            }
        };
        if changed {
            self.render_notify.notify_waiters();
        }
    }

    pub async fn toggle_browse_mode(&self) -> BrowseMode {
        let next = {
            let mut guard = self.inner.write().await;
            guard.browse_mode = match guard.browse_mode {
                BrowseMode::Agents => BrowseMode::Spaces,
                BrowseMode::Spaces => BrowseMode::Agents,
            };
            guard.drilled_space_id = None;
            guard.page = 0;
            clamp_page_locked(&mut guard);
            guard.browse_mode.clone()
        };
        self.render_notify.notify_waiters();
        next
    }

    #[cfg(test)]
    pub async fn browse_mode(&self) -> BrowseMode {
        self.inner.read().await.browse_mode.clone()
    }

    /// True only when BrowseMode::Spaces is enabled AND there are 2+ spaces in Herdr.
    /// When only 0 or 1 space exists, the deck automatically displays agents directly.
    pub async fn should_group_by_spaces(&self) -> bool {
        let guard = self.inner.read().await;
        effective_space_grouping_locked(&guard)
    }

    /// Returns true if `address` is the only remaining agent in `space_id`.
    pub async fn is_last_agent_in_space(&self, address: &str, space_id: Option<&str>) -> bool {
        let Some(sid) = space_id.filter(|s| !s.is_empty()) else {
            return false;
        };
        let guard = self.inner.read().await;
        let Some(snap) = &guard.snapshot else {
            return false;
        };
        let others = snap
            .agents
            .iter()
            .filter(|a| a.space.as_deref() == Some(sid) && a.address != address)
            .count();
        others == 0
    }

    /// Launches the Herdr desktop app when a deck key is pressed while Herdr is closed.
    pub fn launch_herdr_app(&self) {
        tokio::spawn(async {
            #[cfg(target_os = "macos")]
            {
                let res = tokio::process::Command::new("/usr/bin/open")
                    .args(["-a", "Herdr"])
                    .output()
                    .await;
                if res.map(|o| o.status.success()).unwrap_or(false) {
                    return;
                }
            }
            let bin = crate::herdr_sync::resolve_herdr_app_bin();
            let _ = tokio::process::Command::new(bin).spawn();
        });
    }

    pub async fn drilled_space(&self) -> Option<SpaceSnapshot> {
        let guard = self.inner.read().await;
        let id = guard.drilled_space_id.as_deref()?;
        guard
            .snapshot
            .as_ref()?
            .spaces
            .iter()
            .find(|s| s.id == id)
            .cloned()
    }

    pub async fn enter_space(&self, space_id: String) {
        {
            let mut guard = self.inner.write().await;
            guard.drilled_space_id = Some(space_id);
            guard.page = 0;
            clamp_page_locked(&mut guard);
        }
        self.render_notify.notify_waiters();
    }

    pub async fn exit_space(&self) {
        let changed = {
            let mut guard = self.inner.write().await;
            if guard.drilled_space_id.take().is_some() {
                guard.page = 0;
                clamp_page_locked(&mut guard);
                true
            } else {
                false
            }
        };
        if changed {
            self.render_notify.notify_waiters();
        }
    }

    /// Returns the space bound to `slot_1_based` when browsing Spaces at root level.
    pub async fn space_for_slot(&self, slot_1_based: usize) -> Option<(SpaceSnapshot, Vec<AgentSnapshot>)> {
        let guard = self.inner.read().await;
        let snap = guard.snapshot.as_ref()?;
        let page = guard.page.min(total_pages_locked(&guard).saturating_sub(1));
        let idx = page * guard.page_size + slot_1_based.saturating_sub(1);
        let space = snap.spaces.get(idx)?.clone();
        let members = snap
            .agents
            .iter()
            .filter(|a| a.space.as_deref() == Some(space.id.as_str()))
            .cloned()
            .collect();
        Some((space, members))
    }

    /// Returns the agent bound to `slot_1_based` when drilled inside a Space (Slot 1 is reserved for `<- SPACES`).
    pub async fn drilled_agent_for_slot(&self, slot_1_based: usize) -> Option<AgentSnapshot> {
        if slot_1_based <= 1 {
            return None;
        }
        let guard = self.inner.read().await;
        let visible = visible_agents_locked(&guard);
        let per_page = guard.page_size.saturating_sub(1).max(1);
        let total = visible.len().saturating_sub(1) / per_page + 1;
        let page = guard.page.min(total.saturating_sub(1));
        let idx = page * per_page + (slot_1_based - 2);
        visible.get(idx).cloned()
    }

    pub async fn set_auto_page_size(&self, visible_slot_count: usize) {
        let changed = {
            let mut guard = self.inner.write().await;
            if guard.explicit_page_size.is_some() || visible_slot_count == 0 {
                false
            } else {
                let next = visible_slot_count.clamp(1, 32);
                if guard.page_size != next {
                    guard.page_size = next;
                    clamp_page_locked(&mut guard);
                    true
                } else {
                    false
                }
            }
        };
        if changed {
            self.render_notify.notify_waiters();
        }
    }

    pub async fn is_space_filter_active(&self) -> bool {
        self.inner.read().await.space_filter
    }

    pub async fn focused_agent(&self) -> Option<AgentSnapshot> {
        let guard = self.inner.read().await;
        let snap = guard.snapshot.as_ref()?;
        snap.agents
            .iter()
            .find(|a| a.focused)
            .or_else(|| {
                let addr = snap.focused_address.as_deref()?;
                snap.agents.iter().find(|a| a.address == addr)
            })
            .or_else(|| snap.agents.first())
            .cloned()
    }

    pub async fn spaces_list(&self) -> Vec<SpaceSnapshot> {
        self.inner
            .read()
            .await
            .snapshot
            .as_ref()
            .map(|s| s.spaces.clone())
            .unwrap_or_default()
    }

    pub async fn active_space(&self) -> (Option<String>, String) {
        let guard = self.inner.read().await;
        active_space_locked(&guard)
    }

    /// Returns all launchable providers ordered with installed Herdr agents first,
    /// followed by remaining known/default providers so pagination can browse all of them.
    pub async fn launcher_providers(&self) -> Vec<KnownAgentInfo> {
        let guard = self.inner.read().await;
        all_launcher_providers_locked(&guard)
    }

    /// Returns `(slice_for_page, safe_page, total_pages)` for the paginated Provider Launcher.
    pub async fn launcher_providers_page(&self, menu_page: usize) -> (Vec<KnownAgentInfo>, usize, usize) {
        let guard = self.inner.read().await;
        let all = all_launcher_providers_locked(&guard);
        let per_page = providers_per_page_for_deck(guard.page_size.max(6));
        let total_pages = all.len().saturating_sub(1) / per_page + 1;
        let safe_page = menu_page.min(total_pages.saturating_sub(1));
        let start = safe_page * per_page;
        let end = (start + per_page).min(all.len());
        (all[start..end].to_vec(), safe_page, total_pages)
    }

    /// Returns `(slice_for_page, safe_page, total_pages)` for the paginated Space Switcher menu.
    pub async fn spaces_menu_page(&self, menu_page: usize) -> (Vec<SpaceSnapshot>, usize, usize) {
        let guard = self.inner.read().await;
        let all = guard
            .snapshot
            .as_ref()
            .map(|s| s.spaces.clone())
            .unwrap_or_default();
        let per_page = guard.page_size.max(6).saturating_sub(1).max(1);
        let total_pages = all.len().saturating_sub(1) / per_page + 1;
        let safe_page = menu_page.min(total_pages.saturating_sub(1));
        let start = safe_page * per_page;
        let end = (start + per_page).min(all.len());
        (all[start..end].to_vec(), safe_page, total_pages)
    }

    pub async fn provider_icon(&self, provider_key: &str) -> (Option<String>, bool) {
        let guard = self.inner.read().await;
        let Some(snap) = &guard.snapshot else {
            return (None, false);
        };
        let norm = provider_key.trim().to_lowercase();
        let canonical = match norm.as_str() {
            "agy" => "antigravity",
            "claude-code" | "claude code" => "claude",
            "openai-codex" => "codex",
            "gemini-cli" => "gemini",
            other => other,
        };
        if let Some(k) = snap.known_agents.iter().find(|k| k.key == canonical || k.key == norm) {
            return (k.icon_svg.clone(), k.tint);
        }
        (None, false)
    }

    pub async fn page_meta(&self) -> PageMeta {
        let guard = self.inner.read().await;
        page_meta_locked(&guard)
    }

    pub async fn snapshot_and_meta(&self) -> (Option<HerdrSnapshot>, PageMeta) {
        let guard = self.inner.read().await;
        (guard.snapshot.clone(), page_meta_locked(&guard))
    }

    pub async fn set_page(&self, page: usize) -> PageMeta {
        let meta = {
            let mut guard = self.inner.write().await;
            guard.page = page;
            clamp_page_locked(&mut guard);
            page_meta_locked(&guard)
        };
        self.render_notify.notify_waiters();
        meta
    }

    pub async fn step_page(&self, delta: isize, wrap: bool) -> PageMeta {
        let meta = {
            let mut guard = self.inner.write().await;
            let total = total_pages_locked(&guard);
            if total <= 1 {
                guard.page = 0;
            } else if wrap {
                let total_i = total as isize;
                let next = ((guard.page as isize + delta) % total_i + total_i) % total_i;
                guard.page = next as usize;
            } else {
                let next = (guard.page as isize + delta).clamp(0, (total - 1) as isize);
                guard.page = next as usize;
            }
            page_meta_locked(&guard)
        };
        self.render_notify.notify_waiters();
        meta
    }

    pub async fn set_page_size(&self, page_size: usize) -> PageMeta {
        let meta = {
            let mut guard = self.inner.write().await;
            let clamped = page_size.clamp(1, 32);
            guard.explicit_page_size = Some(clamped);
            guard.page_size = clamped;
            clamp_page_locked(&mut guard);
            page_meta_locked(&guard)
        };
        self.render_notify.notify_waiters();
        meta
    }

    pub async fn clear_explicit_page_size(&self) {
        let mut guard = self.inner.write().await;
        guard.explicit_page_size = None;
    }

    pub async fn agent_for_slot(&self, slot_1_based: usize) -> Option<AgentSnapshot> {
        let guard = self.inner.read().await;
        let visible = visible_agents_locked(&guard);
        let page = guard.page.min(total_pages_locked(&guard).saturating_sub(1));
        let idx = page * guard.page_size + slot_1_based.saturating_sub(1);
        visible.get(idx).cloned()
    }

    pub async fn urgent_agent(&self) -> Option<AgentSnapshot> {
        let guard = self.inner.read().await;
        let visible = visible_agents_locked(&guard);
        visible
            .iter()
            .filter(|a| a.status == "blocked")
            .max_by_key(|a| a.seq)
            .or_else(|| visible.iter().filter(|a| a.status == "done").max_by_key(|a| a.seq))
            .or_else(|| visible.first())
            .cloned()
    }

    pub async fn jump_to_agent_page(&self, address: &str) -> PageMeta {
        let meta = {
            let mut guard = self.inner.write().await;
            let visible = visible_agents_locked(&guard);
            if let Some(pos) = visible.iter().position(|a| a.address == address) {
                guard.page = pos / guard.page_size.max(1);
            }
            clamp_page_locked(&mut guard);
            page_meta_locked(&guard)
        };
        self.render_notify.notify_waiters();
        meta
    }

    pub async fn off_page_blocked_count(&self) -> usize {
        let guard = self.inner.read().await;
        let visible = visible_agents_locked(&guard);
        let page = guard.page.min(total_pages_locked(&guard).saturating_sub(1));
        let start = page * guard.page_size;
        let end = start + guard.page_size;
        visible
            .iter()
            .enumerate()
            .filter(|(idx, a)| (*idx < start || *idx >= end) && a.status == "blocked")
            .count()
    }

    pub async fn enqueue_command(&self, cmd_type: impl Into<String>, payload: Value) -> DeckCommand {
        let cmd_type = cmd_type.into();
        let (cmd, bridge_active) = {
            let mut guard = self.inner.write().await;
            let id = format!("cmd-{}", guard.next_cmd_id);
            guard.next_cmd_id += 1;
            let cmd = DeckCommand {
                id,
                cmd_type: cmd_type.clone(),
                payload: payload.clone(),
            };
            if guard.pending_commands.len() >= 64 {
                guard.pending_commands.pop_front();
            }
            guard.pending_commands.push_back(cmd.clone());
            let bridge_active = guard
                .last_bridge_push_at
                .map(|t| t.elapsed() <= BRIDGE_FRESH_WINDOW)
                .unwrap_or(false);
            if guard.recent_commands.len() >= 25 {
                guard.recent_commands.pop_front();
            }
            guard.recent_commands.push_back((
                cmd.id.clone(),
                cmd_type.clone(),
                !bridge_active,
                Instant::now(),
            ));
            (cmd, bridge_active)
        };
        self.cmd_notify.notify_waiters();

        // When the in-Herdr JS mod overlay isn't open, execute directly via `herdr-app do`
        // so every physical button & dial works seamlessly in the background!
        if !bridge_active {
            tokio::spawn(async move {
                fallback_cli_dispatch(&cmd_type, &payload).await;
            });
        }

        cmd
    }

    pub async fn drain_commands(&self) -> Vec<DeckCommand> {
        let mut guard = self.inner.write().await;
        guard.pending_commands.drain(..).collect()
    }

    pub async fn record_key_down(&self, instance_id: &str) {
        let mut guard = self.inner.write().await;
        guard.key_down_times.insert(instance_id.to_string(), Instant::now());
    }

    pub async fn take_key_held_ms(&self, instance_id: &str) -> u64 {
        let mut guard = self.inner.write().await;
        guard
            .key_down_times
            .remove(instance_id)
            .map(|t| t.elapsed().as_millis() as u64)
            .unwrap_or(0)
    }

    pub async fn cache_instance_settings(&self, instance_id: &str, settings: Value) {
        let mut guard = self.inner.write().await;
        guard.instance_settings.insert(instance_id.to_string(), settings);
    }

    pub async fn remove_instance_settings(&self, instance_id: &str) {
        let mut guard = self.inner.write().await;
        guard.instance_settings.remove(instance_id);
    }

    pub async fn get_instance_settings(&self, instance_id: &str) -> Option<Value> {
        let guard = self.inner.read().await;
        guard.instance_settings.get(instance_id).cloned()
    }

    pub async fn provider_prefs(&self) -> ProviderLauncherPrefs {
        let guard = self.inner.read().await;
        guard.provider_prefs.clone()
    }

    pub async fn set_provider_prefs(&self, prefs: ProviderLauncherPrefs, persist: bool) {
        let cleaned = sanitize_provider_prefs(prefs);
        {
            let mut guard = self.inner.write().await;
            guard.provider_prefs = cleaned.clone();
            if let DeckOverlay::NewAgentMenu { menu_page, .. } = &mut guard.overlay {
                *menu_page = 0;
            }
        }
        if persist {
            save_provider_prefs_disk(&cleaned);
        }
        self.render_notify.notify_waiters();
    }

    pub async fn load_provider_prefs_from_disk(&self) {
        let path = provider_prefs_path();
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<ProviderLauncherPrefs>(&raw) {
                self.set_provider_prefs(parsed, false).await;
            }
        }
    }

    pub async fn providers_api_payload(&self) -> Value {
        let guard = self.inner.read().await;
        let discovered: Vec<Value> = guard
            .snapshot
            .as_ref()
            .map(|s| s.known_agents.as_slice())
            .unwrap_or(&[])
            .iter()
            .filter(|k| !k.run.is_empty())
            .map(|k| {
                serde_json::json!({
                    "key": k.key,
                    "name": k.name,
                    "run": k.run,
                    "installed": k.installed,
                })
            })
            .collect();
        let effective: Vec<Value> = all_launcher_providers_locked(&guard)
            .into_iter()
            .map(|k| {
                serde_json::json!({
                    "key": k.key,
                    "name": k.name,
                    "run": k.run,
                    "installed": k.installed,
                })
            })
            .collect();
        serde_json::json!({
            "ok": true,
            "prefs": guard.provider_prefs,
            "discovered": discovered,
            "effective": effective,
        })
    }
}

fn provider_prefs_path() -> std::path::PathBuf {
    crate::diagnostics::log_dir().join("providers.json")
}

fn save_provider_prefs_disk(prefs: &ProviderLauncherPrefs) {
    let path = provider_prefs_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(prefs) {
        let _ = std::fs::write(path, json);
    }
}

fn sanitize_provider_prefs(mut prefs: ProviderLauncherPrefs) -> ProviderLauncherPrefs {
    prefs.order.retain(|k| !k.trim().is_empty());
    prefs.hidden.retain(|k| !k.trim().is_empty());
    prefs.custom = prefs
        .custom
        .into_iter()
        .filter_map(|mut c| {
            let name = c.name.trim().to_string();
            c.run.retain(|arg| !arg.trim().is_empty());
            if name.is_empty() || c.run.is_empty() {
                return None;
            }
            let key = if c.key.trim().is_empty() {
                format!(
                    "custom-{}",
                    name.to_lowercase()
                        .chars()
                        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { '-' })
                        .collect::<String>()
                        .trim_matches('-')
                )
            } else {
                c.key.trim().to_lowercase()
            };
            Some(CustomProviderEntry { key, name, run: c.run })
        })
        .collect();
    prefs
}

fn step_index(current: usize, delta: isize, total_pages: usize, wrap: bool) -> usize {
    if total_pages <= 1 {
        return 0;
    }
    if wrap {
        let total_i = total_pages as isize;
        (((current as isize + delta) % total_i + total_i) % total_i) as usize
    } else {
        (current as isize + delta).clamp(0, (total_pages - 1) as isize) as usize
    }
}

fn providers_per_page_for_deck(page_size: usize) -> usize {
    // On 6-key decks: Slot 1 = Back, Slots 2..5 = 4 providers, Slot 6 = New Space toggle.
    // On larger decks (8+, 15+, 32+): Slot 1 = Back, Slot 6 = New Space toggle, Slot 7 = Shell, rest = providers (min 4).
    if page_size <= 6 {
        4
    } else {
        page_size.saturating_sub(3).max(4)
    }
}

fn all_launcher_providers_locked(guard: &DeckInner) -> Vec<KnownAgentInfo> {
    let known = guard
        .snapshot
        .as_ref()
        .map(|s| s.known_agents.as_slice())
        .unwrap_or(&[]);
    let prefs = &guard.provider_prefs;

    // 1. Gather all candidate providers (Herdr discovered + user custom entries)
    let mut pool: Vec<KnownAgentInfo> = known
        .iter()
        .filter(|k| !k.run.is_empty())
        .cloned()
        .collect();

    for custom in &prefs.custom {
        if custom.run.is_empty() || custom.key.is_empty() {
            continue;
        }
        if let Some(existing) = pool.iter_mut().find(|p| p.key == custom.key) {
            existing.name = custom.name.clone();
            existing.run = custom.run.clone();
            existing.installed = true;
        } else {
            let base_bin = custom.run.first().map(String::as_str).unwrap_or("");
            let inherited_icon = known.iter().find(|k| {
                k.run.first().map(String::as_str) == Some(base_bin) && k.icon_svg.is_some()
            });
            pool.push(KnownAgentInfo {
                key: custom.key.clone(),
                name: custom.name.clone(),
                run: custom.run.clone(),
                installed: true,
                icon_svg: inherited_icon.and_then(|k| k.icon_svg.clone()),
                tint: inherited_icon.map(|k| k.tint).unwrap_or(false),
            });
        }
    }

    // Fallback defaults only when Herdr has not reported any known providers yet.
    if pool.is_empty() {
        let defaults = [
            ("claude", "Claude Code", vec!["claude".to_string()]),
            ("antigravity", "Antigravity", vec!["agy".to_string()]),
            ("pi", "Pi", vec!["pi".to_string()]),
            ("codex", "Codex", vec!["codex".to_string(), "--no-daemon".to_string()]),
        ];
        for (key, name, run) in defaults {
            pool.push(KnownAgentInfo {
                key: key.to_string(),
                name: name.to_string(),
                run,
                installed: true,
                icon_svg: None,
                tint: false,
            });
        }
    }

    // 2. Apply "Only available (installed)" filter when enabled
    let has_any_installed = pool.iter().any(|p| p.installed);
    if prefs.only_available && has_any_installed {
        pool.retain(|p| p.installed);
    }

    // 3. Remove user-hidden providers
    if !prefs.hidden.is_empty() {
        pool.retain(|p| !prefs.hidden.iter().any(|h| h.eq_ignore_ascii_case(&p.key)));
    }

    // 4. Sort by user-defined order first, then installed before uninstalled
    let mut ordered: Vec<KnownAgentInfo> = Vec::with_capacity(pool.len());
    for wanted in &prefs.order {
        if let Some(pos) = pool.iter().position(|p| p.key.eq_ignore_ascii_case(wanted)) {
            ordered.push(pool.remove(pos));
        }
    }
    let mut rest_installed: Vec<KnownAgentInfo> = pool.iter().filter(|p| p.installed).cloned().collect();
    let mut rest_other: Vec<KnownAgentInfo> = pool.iter().filter(|p| !p.installed).cloned().collect();
    ordered.append(&mut rest_installed);
    ordered.append(&mut rest_other);
    ordered
}

fn active_space_locked(guard: &DeckInner) -> (Option<String>, String) {
    if let Some(snap) = &guard.snapshot {
        if let Some(space) = snap.spaces.iter().find(|s| s.active).or_else(|| snap.spaces.first()) {
            return (Some(space.id.clone()), space.name.clone());
        }
    }
    (None, "Current".to_string())
}

fn is_connected_locked(guard: &DeckInner) -> bool {
    guard
        .last_state_at
        .map(|t| t.elapsed() <= STALE_AFTER)
        .unwrap_or(false)
}

fn effective_space_grouping_locked(guard: &DeckInner) -> bool {
    if guard.browse_mode != BrowseMode::Spaces {
        return false;
    }
    let space_count = guard
        .snapshot
        .as_ref()
        .map(|s| s.spaces.len())
        .unwrap_or(0);
    space_count > 1
}

fn visible_agents_locked(guard: &DeckInner) -> Vec<AgentSnapshot> {
    let Some(snap) = &guard.snapshot else {
        return Vec::new();
    };
    if effective_space_grouping_locked(guard) {
        if let Some(drilled_id) = guard.drilled_space_id.as_deref() {
            return snap
                .agents
                .iter()
                .filter(|a| a.space.as_deref() == Some(drilled_id))
                .cloned()
                .collect();
        }
    }
    if !guard.space_filter {
        return snap.agents.clone();
    }
    let active_id = snap
        .spaces
        .iter()
        .find(|s| s.active)
        .map(|s| s.id.as_str());
    match active_id {
        Some(id) => snap
            .agents
            .iter()
            .filter(|a| a.space.as_deref() == Some(id))
            .cloned()
            .collect(),
        None => snap.agents.clone(),
    }
}

fn total_pages_locked(guard: &DeckInner) -> usize {
    if effective_space_grouping_locked(guard) {
        if guard.drilled_space_id.is_some() {
            let count = visible_agents_locked(guard).len();
            let per_page = guard.page_size.saturating_sub(1).max(1);
            return count.saturating_sub(1) / per_page + 1;
        }
        let count = guard.snapshot.as_ref().map(|s| s.spaces.len()).unwrap_or(0);
        let size = guard.page_size.max(1);
        return count.saturating_sub(1) / size + 1;
    }
    let count = visible_agents_locked(guard).len();
    let size = guard.page_size.max(1);
    count.saturating_sub(1) / size + 1
}

fn clamp_page_locked(guard: &mut DeckInner) {
    let total = total_pages_locked(guard);
    if guard.page >= total {
        guard.page = total.saturating_sub(1);
    }
}

fn page_meta_locked(guard: &DeckInner) -> PageMeta {
    let total = total_pages_locked(guard);
    let agent_count = visible_agents_locked(guard).len();
    PageMeta {
        page: guard.page.min(total.saturating_sub(1)),
        page_size: guard.page_size,
        total_pages: total,
        agent_count,
        connected: is_connected_locked(guard),
    }
}

async fn run_herdr_do(bin: &std::path::Path, name: &str, json_arg: Option<String>) {
    let mut command = tokio::process::Command::new(bin);
    command.arg("do").arg(name);
    if let Some(arg) = json_arg {
        command.arg(arg);
    }
    let _ = command.output().await;
}

async fn maybe_raise_herdr(payload: &Value) {
    let raise = payload
        .get("raiseWindow")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    if !raise {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        let _ = tokio::process::Command::new("/usr/bin/open")
            .args(["-a", "Herdr"])
            .output()
            .await;
    }
}

async fn fallback_cli_dispatch(cmd_type: &str, payload: &Value) {
    let bin = crate::herdr_sync::resolve_herdr_app_bin();
    let terminal = payload.get("terminal").and_then(Value::as_str);

    match cmd_type {
        "agent.focus" => {
            if let Some(t) = terminal {
                run_herdr_do(&bin, "agent.focus", Some(serde_json::json!({ "terminal": t }).to_string())).await;
                maybe_raise_herdr(payload).await;
            }
        }
        "agent.next" => run_herdr_do(&bin, "agent.next", None).await,
        "agent.prev" => run_herdr_do(&bin, "agent.prev", None).await,
        "space.next" => run_herdr_do(&bin, "space.next", None).await,
        "space.prev" => run_herdr_do(&bin, "space.prev", None).await,
        "space.select" => {
            if let Some(id) = payload.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                run_herdr_do(&bin, "space.select", Some(serde_json::json!({ "id": id }).to_string())).await;
                maybe_raise_herdr(payload).await;
            }
        }
        "tab.next" => run_herdr_do(&bin, "tab.next", None).await,
        "tab.prev" => run_herdr_do(&bin, "tab.prev", None).await,
        "pane.zoom" => run_herdr_do(&bin, "pane.zoom", None).await,
        "pane.go" => {
            if let Some(dir) = payload.get("direction").and_then(Value::as_str) {
                run_herdr_do(&bin, "pane.go", Some(serde_json::json!({ "direction": dir }).to_string())).await;
            }
        }
        "app.zoom_in" => run_herdr_do(&bin, "app.zoom_in", None).await,
        "app.zoom_out" => run_herdr_do(&bin, "app.zoom_out", None).await,
        "app.zoom_reset" => run_herdr_do(&bin, "app.zoom_reset", None).await,
        "agent.new" => {
            let mut args = serde_json::Map::new();
            if let Some(space) = payload.get("space").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                args.insert("space".to_string(), Value::String(space.to_string()));
            }
            if let Some(argv) = payload.get("argv").and_then(Value::as_array).filter(|a| !a.is_empty()) {
                args.insert("argv".to_string(), Value::Array(argv.clone()));
            }
            if let Some(name) = payload.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                args.insert("name".to_string(), Value::String(name.to_string()));
            }
            run_herdr_do(&bin, "tab.new", Some(Value::Object(args).to_string())).await;
            maybe_raise_herdr(payload).await;
        }
        "space.new" => {
            let mut args = serde_json::Map::new();
            if let Some(argv) = payload.get("argv").and_then(Value::as_array).filter(|a| !a.is_empty()) {
                args.insert("argv".to_string(), Value::Array(argv.clone()));
            }
            if let Some(name) = payload.get("name").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                args.insert("name".to_string(), Value::String(name.to_string()));
            }
            if let Some(folder) = payload.get("folder").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                args.insert("folder".to_string(), Value::String(folder.to_string()));
            }
            run_herdr_do(&bin, "space.new", Some(Value::Object(args).to_string())).await;
            maybe_raise_herdr(payload).await;
        }
        "agent.delete" => {
            let pane = payload.get("pane").and_then(Value::as_str).filter(|s| !s.is_empty());
            let close_space = payload.get("closeSpace").and_then(Value::as_bool).unwrap_or(false);
            let space_id = payload.get("space").and_then(Value::as_str).filter(|s| !s.is_empty());

            if close_space {
                if let Some(sid) = space_id {
                    run_herdr_do(
                        &bin,
                        "space.close",
                        Some(serde_json::json!({ "id": sid, "confirmed": true }).to_string()),
                    )
                    .await;
                    return;
                }
            }
            if let Some(p) = pane {
                run_herdr_do(&bin, "pane.close", Some(serde_json::json!({ "pane": p }).to_string())).await;
            } else if let Some(t) = terminal {
                run_herdr_do(&bin, "terminal.kill", Some(serde_json::json!({ "terminal": t }).to_string())).await;
            }
        }
        "space.close" => {
            if let Some(sid) = payload
                .get("id")
                .or_else(|| payload.get("space"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                run_herdr_do(
                    &bin,
                    "space.close",
                    Some(serde_json::json!({ "id": sid, "confirmed": true }).to_string()),
                )
                .await;
            }
        }
        "agent.zoom" => {
            if let Some(t) = terminal {
                run_herdr_do(&bin, "agent.focus", Some(serde_json::json!({ "terminal": t }).to_string())).await;
            }
            run_herdr_do(&bin, "pane.zoom", None).await;
            maybe_raise_herdr(payload).await;
        }
        "agent.approve" => {
            if let Some(t) = terminal {
                run_herdr_do(&bin, "agent.focus", Some(serde_json::json!({ "terminal": t }).to_string())).await;
            }
            let mode = payload.get("mode").and_then(Value::as_str).unwrap_or("enter");
            if mode == "yes" {
                let y_arg = match terminal {
                    Some(t) => serde_json::json!({ "keys": "y", "terminal": t }),
                    None => serde_json::json!({ "keys": "y" }),
                };
                run_herdr_do(&bin, "terminal.send_key", Some(y_arg.to_string())).await;
            }
            let enter_arg = match terminal {
                Some(t) => serde_json::json!({ "keys": "enter", "terminal": t }),
                None => serde_json::json!({ "keys": "enter" }),
            };
            run_herdr_do(&bin, "terminal.send_key", Some(enter_arg.to_string())).await;
        }
        "agent.interrupt" => {
            let arg = match terminal {
                Some(t) => serde_json::json!({ "keys": "ctrl-c", "terminal": t }),
                None => serde_json::json!({ "keys": "ctrl-c" }),
            };
            run_herdr_do(&bin, "terminal.send_key", Some(arg.to_string())).await;
        }
        "agent.escape" => {
            let arg = match terminal {
                Some(t) => serde_json::json!({ "keys": "escape", "terminal": t }),
                None => serde_json::json!({ "keys": "escape" }),
            };
            run_herdr_do(&bin, "terminal.send_key", Some(arg.to_string())).await;
        }
        "agent.send_key" => {
            if let Some(keys) = payload.get("keys").and_then(Value::as_str) {
                let arg = match terminal {
                    Some(t) => serde_json::json!({ "keys": keys, "terminal": t }),
                    None => serde_json::json!({ "keys": keys }),
                };
                run_herdr_do(&bin, "terminal.send_key", Some(arg.to_string())).await;
            }
        }
        "agent.pin" => {
            if let Some(t) = terminal {
                let pinned = payload.get("pinned").and_then(Value::as_bool).unwrap_or(true);
                run_herdr_do(&bin, "terminal.pin", Some(serde_json::json!({ "terminal": t, "pinned": pinned }).to_string())).await;
            }
        }
        "agent.peek" => {
            if let Some(t) = terminal {
                run_herdr_do(&bin, "terminal.peek", Some(serde_json::json!({ "terminal": t }).to_string())).await;
                maybe_raise_herdr(payload).await;
            }
        }
        "terminal.scroll" => {
            run_herdr_do(&bin, "terminal.scroll", Some(payload.to_string())).await;
        }
        "mod.open" => {
            if let Some(n) = payload.get("name").and_then(Value::as_str) {
                run_herdr_do(&bin, "mod.open", Some(serde_json::json!({ "name": n }).to_string())).await;
                maybe_raise_herdr(payload).await;
            }
        }
        _ => {}
    }
}
