use crate::safety::is_telemetry_or_crash_url;

const TRACKING_PARAMS: &[&str] = &[
    "utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content",
    "fbclid", "gclid", "si", "igshid", "mc_cid", "mc_eid", "ref_src", "spm",
];

pub fn should_block_telemetry_url(url: &str) -> bool {
    is_telemetry_or_crash_url(url)
}

pub fn should_block_typing_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let path_only = lower.split('?').next().unwrap_or(&lower);
    path_only.contains("/channels/") && path_only.ends_with("/typing")
}

pub fn strip_tracking_params(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else { return url.to_string(); };
    let (query_part, fragment) = match query.split_once('#') {
        Some((q, f)) => (q, Some(f)),
        None => (query, None),
    };
    let kept: Vec<&str> = query_part
        .split('&')
        .filter(|pair| {
            let key = pair.split('=').next().unwrap_or("").to_ascii_lowercase();
            !key.is_empty() && !TRACKING_PARAMS.contains(&key.as_str())
        })
        .collect();
    let mut result = String::from(base);
    if !kept.is_empty() {
        result.push('?');
        result.push_str(&kept.join("&"));
    }
    if let Some(frag) = fragment {
        result.push('#');
        result.push_str(frag);
    }
    result
}

pub fn apply_no_reply_mention(payload: &mut serde_json::Value) {
    if payload.get("message_reference").is_some() {
        if let Some(map) = payload.as_object_mut() {
            let entry = map
                .entry("allowed_mentions".to_string())
                .or_insert_with(|| serde_json::json!({}));
            if let Some(am) = entry.as_object_mut() {
                am.entry("replied_user".to_string())
                    .or_insert(serde_json::Value::Bool(false));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_work() {
        assert!(should_block_telemetry_url("https://discord.com/api/v9/science"));
        assert!(should_block_telemetry_url("https://discord.com/api/v9/track"));
        assert!(should_block_typing_url("https://discord.com/api/v9/channels/1/typing"));
        assert!(should_block_typing_url("https://discord.com/api/v9/channels/1/typing?foo=1"));
        assert_eq!(strip_tracking_params("https://youtu.be/x?v=1&si=abc#t=5"), "https://youtu.be/x?v=1#t=5");
    }
}
