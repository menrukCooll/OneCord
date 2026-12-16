use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct SafetyPolicy {
    pub enforce_no_track: bool,
    pub block_selfbot_endpoints: bool,
    pub block_unsolicited_gateway_send: bool,
    pub redact_tokens_in_logs: bool,
    pub max_plugin_requests_per_window: usize,
    pub rate_limit_window: Duration,
}

impl Default for SafetyPolicy {
    fn default() -> Self {
        Self {
            enforce_no_track: true,
            block_selfbot_endpoints: true,
            block_unsolicited_gateway_send: true,
            redact_tokens_in_logs: true,
            max_plugin_requests_per_window: 5,
            rate_limit_window: Duration::from_secs(10),
        }
    }
}

pub fn is_telemetry_or_crash_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("/science")
        || lower.contains("/metrics")
        || lower.contains("/track")
        || lower.contains("/error-reporting-proxy")
        || lower.contains("sentry.io")
        || lower.contains("sentry-cdn.com")
        || lower.contains("bugsnag.com")
        || lower.contains("/logging/")
}

pub fn is_forbidden_plugin_endpoint(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    const FORBIDDEN: &[&str] = &[
        "/auth/",
        "/login",
        "/mfa/",
        "/users/@me/tokens",
        "/users/@me/billing",
        "/billing/",
        "/payments",
        "/messages/bulk-delete",
        "/prune",
        "/webhooks",
        "/invites",
    ];
    FORBIDDEN.iter().any(|needle| lower.contains(needle))
}

pub fn is_safe_fake_nitro_media_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://cdn.discordapp.com/emojis/")
        || lower.starts_with("https://media.discordapp.net/stickers/")
        || lower.starts_with("https://cdn.discordapp.com/stickers/")
}

pub fn validate_plugin_http_request(policy: &SafetyPolicy, url: &str) -> Result<(), &'static str> {
    if policy.enforce_no_track && is_telemetry_or_crash_url(url) {
        return Err("Blocked by NoTrack policy.");
    }
    if policy.block_selfbot_endpoints && is_forbidden_plugin_endpoint(url) {
        return Err("Blocked by OneCord anti-selfbot policy.");
    }
    Ok(())
}

pub fn redact_sensitive_log(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for token in input.split_inclusive(char::is_whitespace) {
        let trimmed = token.trim();
        let trailing = &token[trimmed.len()..];
        let lower = trimmed.to_ascii_lowercase();
        let looks_like_discord_token = trimmed.starts_with("mfa.")
            || (trimmed.len() >= 50 && trimmed.matches('.').count() == 2 && !trimmed.contains('/'));
        let looks_like_auth_header = lower.starts_with("authorization:")
            || lower.starts_with("bearer")
            || lower.starts_with("cookie:");

        if looks_like_discord_token || looks_like_auth_header {
            out.push_str("[REDACTED]");
            out.push_str(trailing);
        } else {
            out.push_str(token);
        }
    }
    out
}

#[derive(Debug, Default)]
pub struct PluginRateLimiter {
    history: HashMap<String, VecDeque<Instant>>,
}

impl PluginRateLimiter {
    pub fn check_and_record(&mut self, plugin_id: &str, policy: &SafetyPolicy, now: Instant) -> bool {
        let queue = self.history.entry(plugin_id.to_string()).or_default();
        while let Some(&front) = queue.front() {
            if now.duration_since(front) >= policy.rate_limit_window {
                queue.pop_front();
            } else {
                break;
            }
        }
        if queue.len() >= policy.max_plugin_requests_per_window {
            return false;
        }
        queue.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_telemetry_and_selfbot_endpoints() {
        let policy = SafetyPolicy::default();
        assert!(is_telemetry_or_crash_url("https://discord.com/api/v9/science"));
        assert!(is_telemetry_or_crash_url("https://o123.ingest.sentry.io/api/1/envelope/"));
        assert!(is_telemetry_or_crash_url("https://discord.com/error-reporting-proxy/web"));
        assert!(validate_plugin_http_request(&policy, "https://discord.com/api/v9/auth/login").is_err());
        assert!(validate_plugin_http_request(&policy, "https://discord.com/api/v9/channels/1/messages/bulk-delete").is_err());
        assert!(validate_plugin_http_request(&policy, "https://discord.com/api/v9/channels/1/messages/2").is_ok());
    }

    #[test]
    fn rate_limiter_stops_bursts() {
        let mut limiter = PluginRateLimiter::default();
        let policy = SafetyPolicy::default();
        let t0 = Instant::now();
        for _ in 0..5 {
            assert!(limiter.check_and_record("TestPlugin", &policy, t0));
        }
        assert!(!limiter.check_and_record("TestPlugin", &policy, t0));
        assert!(limiter.check_and_record("TestPlugin", &policy, t0 + Duration::from_secs(11)));
    }

    #[test]
    fn redacts_tokens_from_logs() {
        let fake_tok = "mfa.abcdef1234567890abcdef1234567890abcdef1234567890";
        let line = format!("Authorization: {fake_tok} ok");
        let clean = redact_sensitive_log(&line);
        assert!(!clean.contains("mfa."));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn validates_safe_fake_nitro_urls() {
        assert!(is_safe_fake_nitro_media_url("https://cdn.discordapp.com/emojis/12345.webp?size=48"));
        assert!(!is_safe_fake_nitro_media_url("https://evil.example/emojis/12345.png"));
    }
}
