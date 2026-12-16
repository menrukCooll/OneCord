pub mod config_store;
pub mod discovery;
pub mod error;
pub mod hooks;
pub mod message_logger;
pub mod pattern;
pub mod plugins_native;
pub mod settings_ui;
pub mod updater;

use error::CoreResult;
use onecord_sdk::settings::OneCordSettings;
use onecord_sdk::theme::BannerStyleMode;
use std::sync::{OnceLock, RwLock};

static GLOBAL_STATE: OnceLock<RwLock<OneCordState>> = OnceLock::new();

#[derive(Debug)]
pub struct OneCordState {
    pub settings: OneCordSettings,
    pub safe_mode: bool,
    pub phoenix_build: Option<String>,
    pub active_hooks: hooks::HookStatus,
    pub message_cache: message_logger::BoundedMessageCache,
}

pub fn initialize_in_process(safe_mode: bool) -> CoreResult<()> {
    let settings = config_store::load_or_create()?;
    let max_entries = settings.message_logger_max_entries;
    let effective_safe = safe_mode || settings.safe_mode;

    let active_hooks = if effective_safe {
        tracing::info!("OneCord: безопасный режим (без плагинов и хуков).");
        hooks::HookStatus::default()
    } else {
        hooks::install_all_fail_safe(&settings)
    };

    let state = OneCordState {
        settings,
        safe_mode: effective_safe,
        phoenix_build: discovery::detect_current_build_from_exe(),
        active_hooks,
        message_cache: message_logger::BoundedMessageCache::new(max_entries),
    };

    let _ = GLOBAL_STATE.set(RwLock::new(state));
    Ok(())
}

pub fn shutdown_in_process() {
    hooks::uninstall_all();
}

pub fn toggle_banner_style() -> CoreResult<BannerStyleMode> {
    let lock = GLOBAL_STATE.get().ok_or(error::CoreError::NotInitialized)?;
    let mut guard = lock.write().map_err(|_| error::CoreError::LockPoisoned)?;
    let next = guard.settings.banner_style.toggle();
    guard.settings.banner_style = next;
    config_store::save(&guard.settings)?;
    Ok(next)
}
