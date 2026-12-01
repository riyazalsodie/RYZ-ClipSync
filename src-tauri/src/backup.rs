use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use aes_gcm::aead::Aead;
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use rand::rngs::OsRng;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::model::{now_ms, BackupMetadata, ClipItem, Settings};
use crate::state::Paths;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BackupPayload {
    pub app_version: String,
    pub exported_at: i64,
    pub settings: Option<Settings>,
    pub history: Vec<ClipItem>,
    pub images: BTreeMap<String, String>,
}

/// Build the `.clipsyncbak` value. Encrypted containers use the exact same
/// layout as the Electron build: scrypt (N=16384, r=8, p=1), AES-256-GCM with a
/// 12-byte IV, and hex-encoded ciphertext/tag.
pub fn build_container(
    history: &[ClipItem],
    settings: &Settings,
    images: BTreeMap<String, String>,
    encrypt: bool,
    password: &str,
) -> Result<Value, String> {
    let payload = BackupPayload {
        app_version: APP_VERSION.to_string(),
        exported_at: now_ms(),
        settings: Some(settings.clone()),
        history: history.to_vec(),
        images,
    };

    let metadata = json!({
        "itemCount": history.len(),
        "imageCount": payload.images.len(),
        "createdAt": now_ms(),
        "appVersion": APP_VERSION,
    });

    if encrypt {
        let mut salt = [0_u8; 16];
        let mut iv = [0_u8; 12];
        OsRng.fill_bytes(&mut salt);
        OsRng.fill_bytes(&mut iv);

        let key = derive_key(password, &salt)?;
        let plaintext = serde_json::to_vec(&payload).map_err(|e| e.to_string())?;

        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "Invalid encryption key")?;
        let nonce = Nonce::from_slice(&iv);
        let sealed = cipher
            .encrypt(nonce, plaintext.as_slice())
            .map_err(|_| "Failed to encrypt backup payload")?;

        if sealed.len() < 16 {
            return Err("Encryption produced an invalid payload".to_string());
        }
        let split = sealed.len() - 16;
        let ciphertext = &sealed[..split];
        let tag = &sealed[split..];

        Ok(json!({
            "format": "clipsync-backup",
            "version": 1,
            "encrypted": true,
            "metadata": metadata,
            "crypto": {
                "algorithm": "aes-256-gcm",
                "kdf": "scrypt",
                "salt": to_hex(&salt),
                "iv": to_hex(&iv),
                "authTag": to_hex(tag),
            },
            "payload": to_hex(ciphertext),
        }))
    } else {
        Ok(json!({
            "format": "clipsync-backup",
            "version": 1,
            "encrypted": false,
            "metadata": metadata,
            "payload": payload,
        }))
    }
}

fn derive_key(password: &str, salt: &[u8]) -> Result<[u8; 32], String> {
    let params = scrypt::Params::new(14, 8, 1, 32).map_err(|e| e.to_string())?;
    let mut key = [0_u8; 32];
    scrypt::scrypt(password.as_bytes(), salt, &params, &mut key)
        .map_err(|e| format!("Key derivation failed: {e}"))?;
    Ok(key)
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn from_hex(value: &str) -> Result<Vec<u8>, String> {
    if value.len() % 2 != 0 {
        return Err("Malformed hex value".to_string());
    }
    let mut out = Vec::with_capacity(value.len() / 2);
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let pair = std::str::from_utf8(&bytes[index..index + 2]).map_err(|e| e.to_string())?;
        out.push(u8::from_str_radix(pair, 16).map_err(|_| "Malformed hex value")?);
        index += 2;
    }
    Ok(out)
}

/// Read every referenced image into the backup map. Missing files are skipped,
/// not fatal: a backup of the remaining clips is still useful.
pub fn collect_images(history: &[ClipItem]) -> BTreeMap<String, String> {
    let mut images = BTreeMap::new();
    for item in history {
        if !item.is_image() {
            continue;
        }
        let Some(path) = item.image_path.as_deref() else {
            continue;
        };
        let Some(name) = Path::new(path)
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name.to_string())
        else {
            continue;
        };
        if images.contains_key(&name) {
            continue;
        }
        if let Ok(bytes) = fs::read(path) {
            images.insert(name, STANDARD.encode(bytes));
        }
    }
    images
}

pub fn parse_metadata(raw: &str) -> Result<(bool, BackupMetadata), String> {
    let value: Value =
        serde_json::from_str(raw).map_err(|e| format!("Could not read backup file: {e}"))?;

    let encrypted = value
        .get("encrypted")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    if encrypted {
        let metadata = value
            .get("metadata")
            .cloned()
            .and_then(|meta| serde_json::from_value(meta).ok())
            .unwrap_or_default();
        return Ok((true, metadata));
    }

    let payload = value.get("payload").unwrap_or(&value);
    let history = payload
        .get("history")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())
        .unwrap_or_default();
    let image_count = payload
        .get("images")
        .and_then(Value::as_object)
        .map(|map| map.len())
        .or_else(|| {
            value
                .get("metadata")
                .and_then(|meta| meta.get("imageCount"))
                .and_then(Value::as_u64)
                .map(|count| count as usize)
        })
        .unwrap_or(0);

    let mut metadata = BackupMetadata {
        item_count: history.len(),
        image_count,
        created_at: value
            .get("metadata")
            .and_then(|meta| meta.get("createdAt"))
            .and_then(Value::as_i64)
            .or_else(|| payload.get("exportedAt").and_then(Value::as_i64)),
        app_version: None,
    };
    if metadata.item_count == 0 {
        if let Some(meta) = value.get("metadata") {
            metadata.item_count = meta
                .get("itemCount")
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize;
        }
    }

    Ok((false, metadata))
}

pub fn read_payload(raw: &str, password: &str) -> Result<BackupPayload, String> {
    let value: Value =
        serde_json::from_str(raw).map_err(|_| "Invalid backup file format (not valid JSON).")?;

    if value
        .get("encrypted")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        let crypto = value
            .get("crypto")
            .ok_or("Encrypted backup is missing its crypto header.")?;

        let salt = crypto
            .get("salt")
            .and_then(Value::as_str)
            .ok_or("Encrypted backup is missing its salt.")?;
        let iv = crypto
            .get("iv")
            .and_then(Value::as_str)
            .ok_or("Encrypted backup is missing its IV.")?;
        let tag = crypto
            .get("authTag")
            .and_then(Value::as_str)
            .ok_or("Encrypted backup is missing its auth tag.")?;
        let ciphertext = value
            .get("payload")
            .and_then(Value::as_str)
            .ok_or("Encrypted backup is missing its payload.")?;

        let salt = from_hex(salt)?;
        let iv = from_hex(iv)?;
        let tag = from_hex(tag)?;
        let mut sealed = from_hex(ciphertext)?;
        sealed.extend_from_slice(&tag);

        if iv.len() != 12 {
            return Err("Incorrect password or corrupted backup file.".to_string());
        }

        let key = derive_key(password, &salt)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| "Invalid encryption key")?;
        let nonce = Nonce::from_slice(&iv);
        let plaintext = cipher
            .decrypt(nonce, sealed.as_slice())
            .map_err(|_| "Incorrect password or corrupted backup file.")?;

        return serde_json::from_slice::<BackupPayload>(&plaintext)
            .map_err(|_| "Incorrect password or corrupted backup file.".to_string());
    }

    if let Some(payload) = value.get("payload") {
        if payload.get("history").is_some() {
            return serde_json::from_value::<BackupPayload>(payload.clone())
                .map_err(|e| format!("Unrecognized backup structure: {e}"));
        }
        if payload.is_array() {
            return serde_json::from_value::<Vec<ClipItem>>(payload.clone())
                .map(|history| BackupPayload {
                    history,
                    ..Default::default()
                })
                .map_err(|e| format!("Unrecognized backup structure: {e}"));
        }
    }

    if value.get("history").is_some() {
        return serde_json::from_value::<BackupPayload>(value.clone())
            .map_err(|e| format!("Unrecognized backup structure: {e}"));
    }

    if value.is_array() {
        return serde_json::from_value::<Vec<ClipItem>>(value)
            .map(|history| BackupPayload {
                history,
                ..Default::default()
            })
            .map_err(|e| format!("Unrecognized backup structure: {e}"));
    }

    Err("Unrecognized backup structure.".to_string())
}

/// Write bundled images back into the images folder. Returns how many new files
/// were created.
pub fn restore_images(paths: &Paths, images: &BTreeMap<String, String>) -> usize {
    let mut restored = 0;
    for (name, encoded) in images {
        let Some(name) = Path::new(name)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
        else {
            continue;
        };
        if encoded.is_empty() {
            continue;
        }
        let destination = paths.images.join(name);
        if destination.exists() {
            continue;
        }
        let Ok(bytes) = STANDARD.decode(encoded) else {
            continue;
        };
        if fs::write(&destination, bytes).is_ok() {
            restored += 1;
        }
    }
    restored
}

/// Repoint imported image entries at the local images folder and make sure every
/// item has a type and a timestamp.
pub fn normalize_items(items: Vec<ClipItem>, images_dir: &Path) -> Vec<ClipItem> {
    let now = now_ms();
    let mut normalized = Vec::with_capacity(items.len());

    for mut item in items {
        if item.kind.is_empty() {
            item.kind = if item.image_path.is_some() || item.thumbnail.is_some() {
                "image".to_string()
            } else {
                "text".to_string()
            };
        }

        if item.is_image() {
            let file_name = item
                .image_path
                .as_deref()
                .and_then(|path| Path::new(path).file_name())
                .and_then(|name| name.to_str())
                .map(|name| name.to_string())
                .or_else(|| item.id.as_ref().map(|id| format!("{id}.png")))
                .unwrap_or_else(|| format!("{now}.png"));
            item.image_path = Some(images_dir.join(file_name).to_string_lossy().to_string());
        }

        if item.timestamp == 0 {
            item.timestamp = now;
        }

        normalized.push(item);
    }

    normalized
}

pub fn write_container(path: &Path, container: &Value) -> Result<(), String> {
    let json = serde_json::to_string_pretty(container).map_err(|e| e.to_string())?;
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn default_backup_name() -> String {
    format!(
        "clipsync-backup-{}.clipsyncbak",
        chrono::Local::now().format("%Y-%m-%d")
    )
}

pub fn merge_items(history: &mut Vec<ClipItem>, imported: Vec<ClipItem>) -> usize {
    let mut added = 0;
    for item in imported {
        let duplicate = if item.is_image() {
            history.iter().any(|existing| {
                existing.is_image()
                    && ((existing.hash.is_some()
                        && item.hash.is_some()
                        && existing.hash == item.hash)
                        || (existing.id.is_some()
                            && item.id.is_some()
                            && existing.id == item.id))
            })
        } else {
            history
                .iter()
                .any(|existing| !existing.is_image() && existing.text == item.text)
        };

        if !duplicate {
            history.push(item);
            added += 1;
        }
    }

    history.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    added
}

pub fn image_path_for(name: &str) -> Option<std::path::PathBuf> {
    Path::new(name)
        .file_name()
        .and_then(|name| name.to_str())
        .map(std::path::PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ClipItem;

    fn sample_history() -> Vec<ClipItem> {
        vec![
            ClipItem {
                kind: "text".to_string(),
                text: Some("hello clipboard".to_string()),
                timestamp: 1_700_000_000_000,
                ..Default::default()
            },
            ClipItem {
                id: Some("img_1".to_string()),
                kind: "image".to_string(),
                hash: Some("abc".to_string()),
                image_path: Some("C:\\images\\img_1.png".to_string()),
                width: Some(1920),
                height: Some(1080),
                timestamp: 1_700_000_000_001,
                ..Default::default()
            },
        ]
    }

    #[test]
    fn encrypted_container_roundtrips() {
        let mut images = BTreeMap::new();
        images.insert("img_1.png".to_string(), "aGVsbG8=".to_string());
        let container = build_container(
            &sample_history(),
            &Settings::default(),
            images,
            true,
            "correct horse battery staple",
        )
        .expect("container");

        let raw = serde_json::to_string(&container).expect("json");
        let payload = read_payload(&raw, "correct horse battery staple").expect("decrypt");

        assert_eq!(payload.history.len(), 2);
        assert_eq!(
            payload.history[0].text.as_deref(),
            Some("hello clipboard")
        );
        assert_eq!(
            payload.images.get("img_1.png").map(String::as_str),
            Some("aGVsbG8=")
        );
    }

    #[test]
    fn wrong_password_is_rejected() {
        let container = build_container(
            &sample_history(),
            &Settings::default(),
            BTreeMap::new(),
            true,
            "right-password",
        )
        .expect("container");
        let raw = serde_json::to_string(&container).expect("json");
        assert!(read_payload(&raw, "wrong-password").is_err());
    }

    #[test]
    fn plain_container_roundtrips() {
        let container = build_container(
            &sample_history(),
            &Settings::default(),
            BTreeMap::new(),
            false,
            "",
        )
        .expect("container");
        let raw = serde_json::to_string(&container).expect("json");
        let payload = read_payload(&raw, "").expect("parse");
        assert_eq!(payload.history.len(), 2);
        assert!(payload.settings.is_some());
    }
}
