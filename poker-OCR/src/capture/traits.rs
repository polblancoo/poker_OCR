use image::DynamicImage;

/// Result of capturing a specific region of the screen.
pub struct CaptureResult {
    /// The captured image as a dynamic image (RGB or RGBA).
    pub image: DynamicImage,
    /// The position (x, y) of the capture on the screen.
    pub position: (u32, u32),
}

/// Trait abstracting screen capture for different platforms.
pub trait ScreenCapture {
    /// Capture a specific region of the screen.
    ///
    /// # Arguments
    /// * `x` - The x coordinate of the top-left corner.
    /// * `y` - The y coordinate of the top-left corner.
    /// * `width` - The width of the region to capture.
    /// * `height` - The height of the region to capture.
    ///
    /// # Returns
    /// A `CaptureResult` containing the captured image and position.
    fn capture_region(
        &self,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    ) -> Result<CaptureResult, CaptureError>;
}

/// Errors that can occur during screen capture.
#[derive(Debug)]
pub enum CaptureError {
    /// Failed to capture the screen.
    CaptureFailed(String),
    /// The coordinates are out of bounds.
    OutOfBounds,
    /// Platform-specific error.
    PlatformError(String),
}
