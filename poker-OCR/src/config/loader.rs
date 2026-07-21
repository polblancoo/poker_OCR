use super::types::{AppConfig, CaptureConfig, OcrConfig, RoiConfig};
use std::path::Path;

/// Errors that can occur when loading configuration.
#[derive(Debug)]
pub enum ConfigError {
    /// Failed to read the config file.
    FileReadError(String),
    /// Failed to parse the TOML content.
    ParseError(String),
    /// A required field is missing.
    MissingField(String),
}

/// Load the application configuration from a TOML file.
pub fn load_config(path: &Path) -> Result<AppConfig, ConfigError> {
    // TODO: Implement TOML loading using `toml` crate
    // For now, return a default config
    Ok(default_config())
}

/// Return a default configuration.
fn default_config() -> AppConfig {
    AppConfig {
        rois: Vec::new(),
        ocr: OcrConfig {
            tesseract_path: None,
            language: "eng".into(),
        },
        capture: CaptureConfig {
            fps: 2,
            monitor: 0,
        },
    }
}
