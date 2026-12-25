use image::{DynamicImage, RgbaImage};
use xcap::Monitor;

/// A screen capture stored in memory along with the monitor's geometry.
pub struct Capture {
    pub image: DynamicImage,
    pub width: u32,
    pub height: u32,
    /// Bounds of the captured monitor in xcap's screen coordinates
    /// (logical points on macOS, physical pixels elsewhere). Used to place the
    /// overlay on exactly the display that was captured.
    pub monitor_bounds: (i32, i32, u32, u32),
}

/// Capture the monitor containing the point `(x, y)`.
///
/// The point must be in xcap's screen coordinate space: logical points with a
/// top-left origin on macOS (CoreGraphics global display space), physical
/// pixels on Windows/Linux.
///
/// On multi-monitor setups we capture the display under the cursor so the
/// overlay appears where the user is actually looking. Falls back to the
/// primary monitor (then the first enumerated) if no monitor contains the point.
pub fn capture_monitor_at(x: i32, y: i32) -> Result<Capture, String> {
    let monitors = Monitor::all().map_err(|e| format!("enumerate monitors: {e}"))?;

    let monitor = Monitor::from_point(x, y)
        .ok()
        .or_else(|| monitors.iter().find(|m| m.is_primary().unwrap_or(false)).cloned())
        .or_else(|| monitors.first().cloned())
        .ok_or_else(|| "no monitors detected".to_string())?;

    capture_monitor(&monitor)
}

/// Capture the primary monitor as a `DynamicImage`.
///
/// Fallback used when the cursor position is unavailable.
pub fn capture_primary_monitor() -> Result<Capture, String> {
    let monitors = Monitor::all().map_err(|e| format!("enumerate monitors: {e}"))?;

    let monitor = monitors
        .iter()
        .find(|m| m.is_primary().unwrap_or(false))
        .or_else(|| monitors.first())
        .ok_or_else(|| "no monitors detected".to_string())?
        .clone();

    capture_monitor(&monitor)
}

/// Capture a single monitor into memory.
fn capture_monitor(monitor: &Monitor) -> Result<Capture, String> {
    let buffer: RgbaImage = monitor
        .capture_image()
        .map_err(|e| format!("capture: {e}"))?;

    // Use the actual captured image's dimensions (physical pixels).
    // xcap's `monitor.width()/height()` return logical points, which mismatches
    // the physical-pixel image on HiDPI displays and breaks coord scaling.
    let width = buffer.width();
    let height = buffer.height();

    let monitor_bounds = (
        monitor.x().map_err(|e| format!("monitor x: {e}"))?,
        monitor.y().map_err(|e| format!("monitor y: {e}"))?,
        monitor.width().map_err(|e| format!("monitor width: {e}"))?,
        monitor.height().map_err(|e| format!("monitor height: {e}"))?,
    );

    Ok(Capture {
        image: DynamicImage::ImageRgba8(buffer),
        width,
        height,
        monitor_bounds,
    })
}

/// Crop a capture to the given region (in physical pixels).
/// Coordinates are clamped to the image bounds defensively.
pub fn crop(capture: &Capture, x: u32, y: u32, w: u32, h: u32) -> DynamicImage {
    let max_w = capture.width.saturating_sub(x);
    let max_h = capture.height.saturating_sub(y);
    let w = w.min(max_w).max(1);
    let h = h.min(max_h).max(1);
    capture.image.crop_imm(x, y, w, h)
}
