use image::DynamicImage;

/// Represents a region of interest on the poker client screen.
pub struct RegionOfInterest {
    /// Unique identifier for this ROI (e.g., "player_cards", "pot_amount").
    pub id: String,
    /// The x coordinate of the top-left corner of the ROI.
    pub x: u32,
    /// The y coordinate of the top-left corner of the ROI.
    pub y: u32,
    /// The width of the ROI.
    pub width: u32,
    /// The height of the ROI.
    pub height: u32,
    /// The type of ROI — determines processing method.
    pub roi_type: RoiType,
}

/// The type of ROI — determines how the captured image is processed.
pub enum RoiType {
    /// Text region — apply OCR to extract string value.
    Text,
    /// Image region — apply template matching to identify which reference image matches.
    Image,
}

/// The result of processing an ROI.
pub struct RoiResult {
    /// The ID of the ROI that produced this result.
    pub id: String,
    /// The processed result value.
    pub value: RoiValue,
}

/// The processed value of an ROI.
pub enum RoiValue {
    /// OCR result — a string extracted from text.
    Text(String),
    /// Template match result — the ID of the matched template.
    Image(String),
    /// No change detected since last capture.
    Unchanged,
}
