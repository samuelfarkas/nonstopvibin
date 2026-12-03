//! The reset time in a Messages 429, where Claude Code's host can read it.
//!
//! Claude Code hands its host only the error message of a 429, so a host that resumes a
//! limited thread reads the reset from that text. The core writes `(reset after 1h14m58s)` at
//! the end, but T3 Code parses a message that starts with the core's cooldown sentence
//! strictly, and the `via provider <name>` the core adds when one provider serves the model
//! breaks that parse. The gateway puts the reset from the core's `Retry-After` first, where a
//! host reads the first `(reset after …)` it finds.

use hyper::HeaderMap;
use hyper::header::{CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, RETRY_AFTER};
use serde_json::Value;

/// The largest error body the gateway reads; the core's are a few hundred bytes.
const MAX_BODY: u64 = 64 * 1024;

/// The seconds of `Retry-After` when a 429's body is uncompressed JSON small enough to read.
pub(crate) fn seconds(headers: &HeaderMap) -> Option<u64> {
    let length: u64 = headers.get(CONTENT_LENGTH)?.to_str().ok()?.parse().ok()?;
    let json = headers
        .get(CONTENT_TYPE)?
        .as_bytes()
        .starts_with(b"application/json");
    (json && length <= MAX_BODY && !headers.contains_key(CONTENT_ENCODING))
        .then(|| headers.get(RETRY_AFTER)?.to_str().ok()?.parse().ok())
        .flatten()
}

/// The error body with `Rate limited (reset after …): ` before its message, in place of the
/// core's own trailing reset; `None` when the body has no `error.message`.
pub(crate) fn with_reset(body: &[u8], seconds: u64) -> Option<Vec<u8>> {
    let mut json: Value = serde_json::from_slice(body).ok()?;
    let message = json.get_mut("error")?.get_mut("message")?;
    let text = message.as_str()?;
    *message = Value::String(format!(
        "Rate limited (reset after {}): {}",
        duration(seconds),
        without_reset(text)
    ));
    serde_json::to_vec(&json).ok()
}

/// `text` without a trailing ` (reset after 1h2m3s)`.
fn without_reset(text: &str) -> &str {
    text.rsplit_once(" (reset after ")
        .filter(|(_, tail)| {
            tail.strip_suffix(')').is_some_and(|time| {
                !time.is_empty()
                    && time
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || b"hms".contains(&byte))
            })
        })
        .map_or(text, |(head, _)| head)
}

/// Whole seconds as Go prints a duration, which is how the core writes its resets.
fn duration(seconds: u64) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    match (hours, minutes) {
        (0, 0) => format!("{seconds}s"),
        (0, _) => format!("{minutes}m{seconds}s"),
        _ => format!("{hours}h{minutes}m{seconds}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cooldown body the pinned core sent Claude Code through the gateway.
    const COOLDOWN: &str = r#"{"type":"error","error":{"type":"rate_limit_error","message":"All credentials for model claude-opus-5-5 are cooling down via provider claude (last error: rate_limit_error: This request would exceed your account's rate limit. Please try again later.) (reset after 1h14m58s)"}}"#;

    #[test]
    fn the_reset_from_retry_after_leads_the_message() {
        let body: Value =
            serde_json::from_slice(&with_reset(COOLDOWN.as_bytes(), 4498).unwrap()).unwrap();
        assert_eq!(
            body["error"]["message"],
            "Rate limited (reset after 1h14m58s): All credentials for model claude-opus-5-5 are cooling down via provider claude (last error: rate_limit_error: This request would exceed your account's rate limit. Please try again later.)"
        );
        assert_eq!(body["error"]["type"], "rate_limit_error");
        assert_eq!(body["type"], "error");
    }

    #[test]
    fn short_resets_print_as_go_durations() {
        let message = |seconds| {
            let body = with_reset(br#"{"error":{"message":"limited"}}"#, seconds).unwrap();
            serde_json::from_slice::<Value>(&body).unwrap()["error"]["message"].clone()
        };
        assert_eq!(message(63), "Rate limited (reset after 1m3s): limited");
        assert_eq!(message(7), "Rate limited (reset after 7s): limited");
        assert_eq!(message(3600), "Rate limited (reset after 1h0m0s): limited");
    }

    #[test]
    fn a_body_without_an_error_message_is_left_alone() {
        assert_eq!(with_reset(br#"{"error":"limited"}"#, 60), None);
        assert_eq!(with_reset(b"limited", 60), None);
    }

    #[test]
    fn only_small_plain_json_with_whole_seconds_is_read() {
        let headers = |pairs: &[(&'static str, &'static str)]| {
            pairs
                .iter()
                .map(|(name, value)| (name.parse().unwrap(), value.parse().unwrap()))
                .collect::<HeaderMap>()
        };
        let base = [
            ("content-type", "application/json"),
            ("content-length", "202"),
            ("retry-after", "4498"),
        ];
        assert_eq!(seconds(&headers(&base)), Some(4498));
        let date = [
            base[0],
            base[1],
            ("retry-after", "Thu, 03 Dec 2026 13:00:00 GMT"),
        ];
        assert_eq!(seconds(&headers(&date)), None);
        assert_eq!(
            seconds(&headers(&[base[0], ("content-length", "70000"), base[2]])),
            None
        );
        assert_eq!(seconds(&headers(&[base[0], base[2]])), None);
        assert_eq!(
            seconds(&headers(&[
                base[0],
                base[1],
                base[2],
                ("content-encoding", "gzip")
            ])),
            None
        );
        assert_eq!(
            seconds(&headers(&[
                ("content-type", "text/plain"),
                base[1],
                base[2]
            ])),
            None
        );
    }
}
