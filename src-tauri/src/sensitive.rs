use std::sync::OnceLock;

use md5::{Digest, Md5};
use regex::Regex;

/// High-confidence credential shapes. Deliberately strict so ordinary prose is
/// never dropped by mistake: a missed clip can be re-copied, a stored password
/// cannot be un-leaked.
fn patterns() -> &'static [(&'static str, Regex)] {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let raw: &[(&str, &str)] = &[
            (
                "Private key",
                r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----",
            ),
            ("AWS access key", r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b"),
            (
                "JWT",
                r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}",
            ),
            ("GitHub token", r"\bgh[pousr]_[A-Za-z0-9]{16,}"),
            ("Slack token", r"\bxox[baprs]-[A-Za-z0-9-]{10,}"),
            ("Google API key", r"\bAIza[0-9A-Za-z_-]{35}\b"),
            ("Stripe key", r"\b[sr]k_(?:live|test)_[A-Za-z0-9]{16,}"),
            ("OpenAI key", r"\bsk-[A-Za-z0-9_-]{20,}"),
            ("npm token", r"\bnpm_[A-Za-z0-9]{30,}"),
            ("Bearer token", r"\bBearer\s+[A-Za-z0-9._~+/-]{20,}=*"),
            (
                "Database credentials",
                r"(?i)\b(?:mongodb(?:\+srv)?|postgres(?:ql)?|mysql|redis|amqp)://[^\s:@/]+:[^\s:@/]+@",
            ),
        ];

        raw.iter()
            .filter_map(|(name, pattern)| Regex::new(pattern).ok().map(|re| (*name, re)))
            .collect()
    })
}

/// Case-insensitive patterns are compiled separately with an inline flag.
fn ci_patterns() -> &'static [(&'static str, Regex)] {
    static PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        let raw: &[(&str, &str)] = &[(
            "AWS secret key",
            r#"\baws_secret_access_key\s*[=:]\s*["']?[A-Za-z0-9/+=]{40}"#,
        )];
        raw.iter()
            .filter_map(|(name, pattern)| {
                Regex::new(&format!("(?i){}", pattern))
                    .ok()
                    .map(|re| (*name, re))
            })
            .collect()
    })
}

/// Returns the matched secret type, or `None` when the text looks safe.
pub fn detect(text: &str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    // Very large payloads are documents, not credentials. Skipping the scan
    // keeps the one-second clipboard poll cheap.
    if text.len() > 20_000 {
        return None;
    }

    for (name, re) in patterns() {
        if re.is_match(text) {
            return Some(name);
        }
    }
    for (name, re) in ci_patterns() {
        if re.is_match(text) {
            return Some(name);
        }
    }
    None
}

/// Strip the secret itself, keeping only enough context to recognise the clip
/// (e.g. `AWS_ACCESS_KEY_ID = [AWS access key detected — not saved]`).
pub fn redact(text: &str, label: &str) -> String {
    let key = text
        .split(|c: char| c == '=' || c == ':' || c.is_whitespace())
        .next()
        .unwrap_or("");
    let prefix: String = if !key.is_empty() && key.chars().count() <= 40 {
        key.chars().take(40).collect()
    } else {
        "value".to_string()
    };
    format!("{} = [{} detected — not saved]", prefix, label)
}

/// Badge text shown next to a redacted item in the list.
pub fn badge(label: &str) -> String {
    let label = if label.is_empty() { "Secret" } else { label };
    format!("{} — not saved", label)
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    let mut hasher = Md5::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}
