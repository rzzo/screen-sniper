#[cfg(not(target_os = "macos"))]
use crate::{
    errors::{AppError, AppResult},
    models::{
        CapturePermissionRequestResult, CapturePermissionStatus, CaptureRect, DisplayInfo,
        WindowCandidate,
    },
};

#[cfg(target_os = "macos")]
mod macos {
    use anyhow::Context;
    use core_foundation::{
        base::{CFType, TCFType},
        dictionary::{CFDictionary, CFDictionaryRef},
        number::CFNumber,
        string::CFString,
    };
    use core_graphics::{
        access::ScreenCaptureAccess,
        display::CGDisplay,
        event::CGEvent,
        event_source::{CGEventSource, CGEventSourceStateID},
        geometry::CGRect,
        image::CGImage,
        window as cg_window,
    };
    use image::{imageops, DynamicImage, ImageBuffer};

    use crate::{
        errors::{AppError, AppResult},
        models::{CapturePermissionRequestResult, CapturePermissionStatus, CaptureRect, DisplayInfo, WindowCandidate},
    };

    pub fn permission_status() -> CapturePermissionStatus {
        let access = ScreenCaptureAccess;
        let granted = access.preflight();

        CapturePermissionStatus {
            screen_recording: if granted {
                "granted".to_string()
            } else {
                // macOS does not provide a reliable API distinction between denied and not determined.
                "not_determined".to_string()
            },
        }
    }

    pub fn permission_request() -> CapturePermissionRequestResult {
        let access = ScreenCaptureAccess;
        CapturePermissionRequestResult {
            granted: access.request(),
        }
    }

    pub fn displays() -> AppResult<Vec<DisplayInfo>> {
        let active = CGDisplay::active_displays()
            .map_err(|error| AppError::Operation(format!("failed to read active displays: {error}")))?;
        let primary = CGDisplay::main().id;

        let mut out = Vec::with_capacity(active.len());
        for display_id in active {
            let display = CGDisplay::new(display_id);
            let bounds = display.bounds();

            let scale = if bounds.size.width > 0.0 {
                display.pixels_wide() as f64 / bounds.size.width
            } else {
                1.0
            };

            out.push(DisplayInfo {
                id: display_id,
                x: bounds.origin.x,
                y: bounds.origin.y,
                width: bounds.size.width,
                height: bounds.size.height,
                scale_factor: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
                is_primary: display_id == primary,
            });
        }

        Ok(out)
    }

    pub fn windows(displays: &[DisplayInfo]) -> AppResult<Vec<WindowCandidate>> {
        let key_window_number = unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowNumber) };
        let key_window_name = unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowName) };
        let key_window_owner_name =
            unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowOwnerName) };
        let key_window_layer = unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowLayer) };
        let key_window_bounds = unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowBounds) };
        let key_window_alpha = unsafe { CFString::wrap_under_get_rule(cg_window::kCGWindowAlpha) };

        let option = cg_window::kCGWindowListOptionOnScreenOnly | cg_window::kCGWindowListExcludeDesktopElements;
        let Some(list) = CGDisplay::window_list_info(option, None) else {
            return Ok(Vec::new());
        };

        let mut out = Vec::new();
        for item in &list {
            let dict_ref = *item as CFDictionaryRef;
            if dict_ref.is_null() {
                continue;
            }

            let dict: CFDictionary<CFString, CFType> = unsafe { TCFType::wrap_under_get_rule(dict_ref) };

            let Some(window_id) = find_number_i64(&dict, &key_window_number).map(|v| v as u32) else {
                continue;
            };

            let layer = find_number_i64(&dict, &key_window_layer).unwrap_or_default() as i32;
            let alpha = find_number_f64(&dict, &key_window_alpha).unwrap_or(1.0);
            if layer != 0 || alpha <= 0.01 {
                continue;
            }

            let owner_name = find_string(&dict, &key_window_owner_name).unwrap_or_default();
            if owner_name.trim().is_empty() || owner_name == "Window Server" {
                continue;
            }

            let title = find_string(&dict, &key_window_name).unwrap_or_else(|| owner_name.clone());

            let Some(bounds) = find_bounds(&dict, &key_window_bounds) else {
                continue;
            };
            if bounds.size.width < 36.0 || bounds.size.height < 24.0 {
                continue;
            }

            let center_x = bounds.origin.x + (bounds.size.width / 2.0);
            let center_y = bounds.origin.y + (bounds.size.height / 2.0);

            let display = displays.iter().find(|candidate| {
                center_x >= candidate.x
                    && center_x <= candidate.x + candidate.width
                    && center_y >= candidate.y
                    && center_y <= candidate.y + candidate.height
            });

            let (display_id, local_x, local_y) = match display {
                Some(candidate) => (
                    Some(candidate.id),
                    bounds.origin.x - candidate.x,
                    bounds.origin.y - candidate.y,
                ),
                None => (None, bounds.origin.x, bounds.origin.y),
            };

            out.push(WindowCandidate {
                id: window_id,
                title,
                owner_name,
                layer,
                x: local_x,
                y: local_y,
                width: bounds.size.width,
                height: bounds.size.height,
                display_id,
            });
        }

        Ok(out)
    }

    pub fn cursor_position() -> AppResult<(f64, f64)> {
        let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState).map_err(|_| {
            AppError::Operation(
                "failed to create CoreGraphics event source for cursor position".to_string(),
            )
        })?;
        let event = CGEvent::new(source).map_err(|_| {
            AppError::Operation("failed to create CoreGraphics event for cursor position".to_string())
        })?;
        let location = event.location();
        Ok((location.x, location.y))
    }

    pub fn capture_fullscreen(display_id: Option<u32>) -> AppResult<DynamicImage> {
        let target = display_id.unwrap_or_else(|| CGDisplay::main().id);
        capture_display(target)
    }

    pub fn capture_rect(display_id: u32, rect: &CaptureRect) -> AppResult<DynamicImage> {
        let full = capture_display(display_id)?;
        let scale = display_scale(display_id)?;

        let mut x = (rect.x.max(0.0) * scale).round();
        let mut y = (rect.y.max(0.0) * scale).round();
        let mut width = (rect.width.max(1.0) * scale).round();
        let mut height = (rect.height.max(1.0) * scale).round();

        if !x.is_finite() || !y.is_finite() || !width.is_finite() || !height.is_finite() {
            return Err(AppError::InvalidInput("selection rect contains non-finite values".to_string()));
        }

        x = x.max(0.0);
        y = y.max(0.0);

        let x = x as u32;
        let y = y as u32;
        let max_width = full.width().saturating_sub(x);
        let max_height = full.height().saturating_sub(y);

        width = width.min(max_width as f64);
        height = height.min(max_height as f64);

        let width = width.max(1.0) as u32;
        let height = height.max(1.0) as u32;

        if x >= full.width() || y >= full.height() {
            return Err(AppError::InvalidInput("selection rectangle is outside display bounds".to_string()));
        }

        let cropped = imageops::crop_imm(&full, x, y, width, height).to_image();
        Ok(DynamicImage::ImageRgba8(cropped))
    }

    pub fn capture_window(window_id: u32) -> AppResult<DynamicImage> {
        let bounds = unsafe { core_graphics::display::CGRectNull };
        let options = cg_window::kCGWindowListOptionIncludingWindow;
        let image_options =
            cg_window::kCGWindowImageBoundsIgnoreFraming | cg_window::kCGWindowImageBestResolution;

        let Some(image) = cg_window::create_image(bounds, options, window_id, image_options) else {
            return Err(AppError::Operation(format!(
                "failed to capture window image for window id {window_id}"
            )));
        };

        cg_image_to_dynamic(&image)
    }

    fn capture_display(display_id: u32) -> AppResult<DynamicImage> {
        let display = CGDisplay::new(display_id);
        let image = display.image().ok_or_else(|| {
            AppError::Operation(format!(
                "failed to capture display image for display id {display_id}; verify Screen Recording permission"
            ))
        })?;

        cg_image_to_dynamic(&image)
    }

    fn display_scale(display_id: u32) -> AppResult<f64> {
        let display = CGDisplay::new(display_id);
        let bounds = display.bounds();

        if bounds.size.width <= 0.0 {
            return Ok(1.0);
        }

        let scale = display.pixels_wide() as f64 / bounds.size.width;
        if scale.is_finite() && scale > 0.0 {
            Ok(scale)
        } else {
            Ok(1.0)
        }
    }

    fn cg_image_to_dynamic(image: &CGImage) -> AppResult<DynamicImage> {
        let width = image.width() as usize;
        let height = image.height() as usize;
        let bytes_per_row = image.bytes_per_row() as usize;
        let bits_per_pixel = image.bits_per_pixel();

        if bits_per_pixel < 32 {
            return Err(AppError::Operation(format!(
                "unsupported image format from CoreGraphics: {bits_per_pixel} bpp"
            )));
        }

        let data = image.data();
        let raw = data.bytes();

        if raw.len() < bytes_per_row.saturating_mul(height) {
            return Err(AppError::Operation(
                "CoreGraphics image buffer smaller than expected".to_string(),
            ));
        }

        let mut rgba = vec![0u8; width.saturating_mul(height).saturating_mul(4)];

        for row in 0..height {
            let src = &raw[row * bytes_per_row..row * bytes_per_row + bytes_per_row];
            for col in 0..width {
                let src_i = col * 4;
                let dst_i = (row * width + col) * 4;

                // Quartz usually provides BGRA byte order for screenshot buffers.
                rgba[dst_i] = src[src_i + 2];
                rgba[dst_i + 1] = src[src_i + 1];
                rgba[dst_i + 2] = src[src_i];
                rgba[dst_i + 3] = src[src_i + 3];
            }
        }

        let image = ImageBuffer::from_raw(width as u32, height as u32, rgba)
            .context("failed to construct RGBA image from CoreGraphics buffer")?;

        Ok(DynamicImage::ImageRgba8(image))
    }

    fn find_number_i64(dict: &CFDictionary<CFString, CFType>, key: &CFString) -> Option<i64> {
        let value = dict.find(key)?;
        let number = value.downcast::<CFNumber>()?;
        number.to_i64().or_else(|| number.to_f64().map(|v| v as i64))
    }

    fn find_number_f64(dict: &CFDictionary<CFString, CFType>, key: &CFString) -> Option<f64> {
        let value = dict.find(key)?;
        let number = value.downcast::<CFNumber>()?;
        number.to_f64().or_else(|| number.to_i64().map(|v| v as f64))
    }

    fn find_string(dict: &CFDictionary<CFString, CFType>, key: &CFString) -> Option<String> {
        let value = dict.find(key)?;
        value.downcast::<CFString>().map(|text| text.to_string())
    }

    fn find_bounds(dict: &CFDictionary<CFString, CFType>, key: &CFString) -> Option<CGRect> {
        let value = dict.find(key)?;
        let bounds_dict = value.downcast::<CFDictionary>()?;
        CGRect::from_dict_representation(&bounds_dict)
    }
}

#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(target_os = "macos"))]
pub fn permission_status() -> CapturePermissionStatus {
    CapturePermissionStatus {
        screen_recording: "denied".to_string(),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn permission_request() -> CapturePermissionRequestResult {
    CapturePermissionRequestResult { granted: false }
}

#[cfg(not(target_os = "macos"))]
pub fn displays() -> AppResult<Vec<DisplayInfo>> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn windows(_displays: &[DisplayInfo]) -> AppResult<Vec<WindowCandidate>> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn cursor_position() -> AppResult<(f64, f64)> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn capture_fullscreen(_display_id: Option<u32>) -> AppResult<DynamicImage> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn capture_rect(_display_id: u32, _rect: &CaptureRect) -> AppResult<DynamicImage> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}

#[cfg(not(target_os = "macos"))]
pub fn capture_window(_window_id: u32) -> AppResult<DynamicImage> {
    Err(AppError::Operation(
        "native capture is only supported on macOS".to_string(),
    ))
}
