/// Application configuration loaded from TOML files.
pub struct AppConfig {
    /// List of ROI definitions.
    pub rois: Vec<RoiConfig>,
    /// OCR settings.
    pub ocr: OcrConfig,
    /// Capture settings.
    pub capture: CaptureConfig,
}

/// Configuration for a single ROI.
pub struct RoiConfig {
    /// Unique identifier for this ROI.
    pub id: String,
    /// The x coordinate of the top-left corner.
    pub x: u32,
    /// The y coordinate of the top-left corner.
    pub y: u32,
    /// The width of the ROI.
    pub width: u32,
    /// The height of the ROI.
    pub height: u32,
    /// The type of ROI — "text" or "image".
    pub roi_type: String,
}

/// OCR engine configuration.
pub struct OcrConfig {
    /// Path to Tesseract data files (if using system Tesseract).
    pub tesseract_path: Option<String>,
    /// Language to use for OCR.
    pub language: String,
}

/// Screen capture configuration.
pub struct CaptureConfig {
    /// Capture frame rate (frames per second).
    pub fps: u32,
    /// The monitor index to capture from (0 = primary).
    pub monitor: u32,
}
