use serde::{Deserialize, Serialize};

/// One clipboard entry. Field names and JSON shape intentionally match the
/// Electron 1.1.0 history file so existing data and `.clipsyncbak` archives load
/// without a migration step.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ClipItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// "text" or "image". Serialized as `type` because `type` is reserved in Rust.
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Legacy renderer fallback field. Preserved so older histories still render.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_url: Option<String>,
    #[serde(default)]
    pub timestamp: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub pinned: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub redacted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub badge: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height: Option<u32>,
}

fn is_false(value: &bool) -> bool {
    !*value
}

impl ClipItem {
    pub fn is_image(&self) -> bool {
        self.kind == "image"
    }
}

/// User preferences. `#[serde(default)]` on the struct means a partial or older
/// settings.json fills in the missing fields from `Default`, which is exactly the
/// merge-over-defaults behaviour the Electron build had.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub skip_secrets: bool,
    pub capture_images: bool,
    pub merge_duplicates: bool,
    pub capture_html: bool,
    pub paste_into_previous: bool,
    pub monitor_clipboard: bool,
    pub retention_days: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            skip_secrets: true,
            capture_images: true,
            merge_duplicates: true,
            capture_html: true,
            paste_into_previous: true,
            monitor_clipboard: true,
            retention_days: 0,
        }
    }
}

/// Raw RGBA pixels copied from the system clipboard.
pub struct RawImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub success: bool,
    pub canceled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    pub item_count: usize,
    pub image_count: usize,
    pub encrypted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ExportResult {
    pub fn canceled() -> Self {
        Self {
            success: false,
            canceled: true,
            file_path: None,
            item_count: 0,
            image_count: 0,
            encrypted: false,
            error: None,
        }
    }

    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            success: false,
            canceled: false,
            file_path: None,
            item_count: 0,
            image_count: 0,
            encrypted: false,
            error: Some(error.into()),
        }
    }
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct SelectBackupResult {
    pub success: bool,
    pub canceled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    pub is_encrypted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BackupMetadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub success: bool,
    pub mode: String,
    pub added_count: usize,
    pub total_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl ImportResult {
    pub fn failed(error: impl Into<String>) -> Self {
        Self {
            success: false,
            mode: String::new(),
            added_count: 0,
            total_count: 0,
            error: Some(error.into()),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct BackupMetadata {
    #[serde(default)]
    pub item_count: usize,
    #[serde(default)]
    pub image_count: usize,
    #[serde(default)]
    pub created_at: Option<i64>,
    #[serde(default)]
    pub app_version: Option<String>,
}

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
