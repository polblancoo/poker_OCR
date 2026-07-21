use super::types::{RegionOfInterest, RoiResult, RoiValue};
use image::DynamicImage;
use std::collections::HashMap;

/// Detects changes in ROIs and processes them.
pub struct RoiDetector {
    /// The list of configured ROIs.
    regions: Vec<RegionOfInterest>,
    /// Cache of previous captured images for each ROI (for change detection).
    previous_images: HashMap<String, DynamicImage>,
}

impl RoiDetector {
    /// Create a new RoiDetector with the given list of ROIs.
    pub fn new(regions: Vec<RegionOfInterest>) -> Self {
        Self {
            regions,
            previous_images: HashMap::new(),
        }
    }

    /// Process a list of captured ROI images.
    /// Returns a list of `RoiResult` for each ROI that has changed.
    pub fn process_captures(
        &mut self,
        captures: Vec<(String, DynamicImage)>,
    ) -> Vec<RoiResult> {
        let mut results = Vec::new();

        for (id, image) in captures {
            // Check if the image has changed since last capture
            let changed = match self.previous_images.get(&id) {
                Some(prev) => !images_equal(prev, &image),
                None => true, // First capture — always process
            };

            if changed {
                // Find the ROI config for this ID
                if let Some(roi) = self.regions.iter().find(|r| r.id == id) {
                    let value = match roi.roi_type {
                        super::types::RoiType::Text => {
                            // TODO: Call OCR engine
                            RoiValue::Text(String::new())
                        }
                        super::types::RoiType::Image => {
                            // TODO: Call template matcher
                            RoiValue::Image(String::new())
                        }
                    };
                    results.push(RoiResult { id: id.clone(), value });
                }

                // Update the cache
                self.previous_images.insert(id, image);
            }
        }

        results
    }
}

/// Simple image equality check by comparing raw bytes.
fn images_equal(a: &DynamicImage, b: &DynamicImage) -> bool {
    a.to_rgb8().as_raw() == b.to_rgb8().as_raw()
}
