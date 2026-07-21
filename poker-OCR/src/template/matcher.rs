use image::DynamicImage;
use std::collections::HashMap;

/// A reference template for image matching.
pub struct Template {
    /// Unique identifier for this template (e.g., "card_ah", "card_ks").
    pub id: String,
    /// The reference image to match against.
    pub image: DynamicImage,
}

/// Template matcher that identifies which reference image best matches a captured ROI.
pub struct TemplateMatcher {
    /// The loaded reference templates.
    templates: Vec<Template>,
    /// Optional: pre-computed feature vectors for faster matching.
    features: HashMap<String, Vec<f32>>,
}

impl TemplateMatcher {
    /// Create a new template matcher with the given list of templates.
    pub fn new(templates: Vec<Template>) -> Self {
        Self {
            templates,
            features: HashMap::new(),
        }
    }

    /// Find the best matching template for a given image.
    /// Returns the ID of the best match and a confidence score.
    pub fn find_match(&self, image: &DynamicImage) -> Option<(String, f32)> {
        // TODO: Implement template matching (pixel comparison, feature matching, etc.)
        // For now, return None — no match
        None
    }
}
