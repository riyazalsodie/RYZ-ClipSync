use std::borrow::Cow;
use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use gpui::{AssetSource, RenderImage, Result, SharedString};
use image::{Frame, RgbaImage};
use smallvec::SmallVec;

pub const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
pub const ICON_32_PNG: &[u8] = include_bytes!("../assets/icon-32.png");
pub const INTER_FONT: &[u8] = include_bytes!("../assets/fonts/Inter.woff2");

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "logo.png" => Some(LOGO_PNG),
            "icon-32.png" => Some(ICON_32_PNG),
            "icons/gear.svg" => Some(include_bytes!("../assets/icons/gear.svg")),
            "icons/pin.svg" => Some(include_bytes!("../assets/icons/pin.svg")),
            "icons/minus.svg" => Some(include_bytes!("../assets/icons/minus.svg")),
            "icons/close.svg" => Some(include_bytes!("../assets/icons/close.svg")),
            "icons/search.svg" => Some(include_bytes!("../assets/icons/search.svg")),
            "icons/trash.svg" => Some(include_bytes!("../assets/icons/trash.svg")),
            "icons/pin-tab.svg" => Some(include_bytes!("../assets/icons/pin-tab.svg")),
            "icons/first-page.svg" => Some(include_bytes!("../assets/icons/first-page.svg")),
            "icons/prev-page.svg" => Some(include_bytes!("../assets/icons/prev-page.svg")),
            "icons/next-page.svg" => Some(include_bytes!("../assets/icons/next-page.svg")),
            "icons/last-page.svg" => Some(include_bytes!("../assets/icons/last-page.svg")),
            "icons/clock.svg" => Some(include_bytes!("../assets/icons/clock.svg")),
            "icons/image.svg" => Some(include_bytes!("../assets/icons/image.svg")),
            "icons/clipboard.svg" => Some(include_bytes!("../assets/icons/clipboard.svg")),
            "icons/copy.svg" => Some(include_bytes!("../assets/icons/copy.svg")),
            "icons/paste.svg" => Some(include_bytes!("../assets/icons/paste.svg")),
            "icons/external.svg" => Some(include_bytes!("../assets/icons/external.svg")),
            "icons/check.svg" => Some(include_bytes!("../assets/icons/check.svg")),
            "icons/eye.svg" => Some(include_bytes!("../assets/icons/eye.svg")),
            "icons/eye-off.svg" => Some(include_bytes!("../assets/icons/eye-off.svg")),
            "icons/shield.svg" => Some(include_bytes!("../assets/icons/shield.svg")),
            "icons/zap.svg" => Some(include_bytes!("../assets/icons/zap.svg")),
            "icons/rotate.svg" => Some(include_bytes!("../assets/icons/rotate.svg")),
            "icons/sun.svg" => Some(include_bytes!("../assets/icons/sun.svg")),
            "icons/upload.svg" => Some(include_bytes!("../assets/icons/upload.svg")),
            "icons/download.svg" => Some(include_bytes!("../assets/icons/download.svg")),
            "icons/pause.svg" => Some(include_bytes!("../assets/icons/pause.svg")),
            "icons/play.svg" => Some(include_bytes!("../assets/icons/play.svg")),
            "icons/quit.svg" => Some(include_bytes!("../assets/icons/quit.svg")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        if path.is_empty() {
            return Ok(vec!["logo.png".into(), "icon-32.png".into()]);
        }
        Ok(vec![])
    }
}

/// Convert raw RGBA pixels into BGRA order expected by `gpui::RenderImage`.
pub fn rgba_to_render_image(mut rgba: RgbaImage) -> Arc<RenderImage> {
    for pixel in rgba.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    let mut frames = SmallVec::new();
    frames.push(Frame::new(rgba));
    Arc::new(RenderImage::new(frames))
}

/// Decode a PNG/JPEG file path or `data:...;base64,...` URI into a GPUI RenderImage.
pub fn decode_render_image(source: &str) -> Option<Arc<RenderImage>> {
    let bytes = if let Some(rest) = source.strip_prefix("data:") {
        let comma = rest.find(',')?;
        STANDARD.decode(&rest[comma + 1..]).ok()?
    } else {
        std::fs::read(source).ok()?
    };
    let rgba = image::load_from_memory(&bytes).ok()?.to_rgba8();
    Some(rgba_to_render_image(rgba))
}

/// Decode an embedded PNG into an `Arc<RgbaImage>` for window icons.
pub fn decode_window_icon() -> Option<Arc<RgbaImage>> {
    let img = image::load_from_memory(ICON_32_PNG).ok()?.to_rgba8();
    Some(Arc::new(img))
}
