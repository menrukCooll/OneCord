use onecord_sdk::settings::OneCordSettings;

pub struct PhoenixAnchors;
impl PhoenixAnchors {
    pub const GATEWAY_EVENT_DELETE: &'static str = "MESSAGE_DELETE";
    pub const GATEWAY_EVENT_DELETE_BULK: &'static str = "MESSAGE_DELETE_BULK";
    pub const GATEWAY_EVENT_UPDATE: &'static str = "MESSAGE_UPDATE";
    pub const GATEWAY_EVENT_READY: &'static str = "READY";
    pub const HTTP_TRANSPORT_SYMBOL_HINT: &'static str = "ReqwestTransport";
    pub const GPUI_SETTINGS_SECTION_HINT: &'static str = "USER SETTINGS";
}

#[derive(Debug, Default, Clone)]
pub struct HookStatus {
    pub gateway_table_hooked: bool,
    pub http_transport_hooked: bool,
    pub socket_sink_hooked: bool,
    pub gpui_settings_hooked: bool,
}

pub fn install_all_fail_safe(settings: &OneCordSettings) -> HookStatus {
    let mut status = HookStatus::default();
    if settings.plugins.get("MessageLogger").map(|p| p.enabled).unwrap_or(false) {
        status.gateway_table_hooked = false;
    }
    status.http_transport_hooked = false;
    status.socket_sink_hooked = false;
    status.gpui_settings_hooked = false;
    status
}

pub fn uninstall_all() {}
