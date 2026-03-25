// Library module for frontend
// This allows testing of internal modules

use serde::{Deserialize, Serialize};

pub mod text_capacity;

/// Character-level formatting data
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharFormat {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[u8; 4]>,  // RGBA as [r, g, b, a], None = use default
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<f32>,       // None = use default text size
}

impl Default for CharFormat {
    fn default() -> Self {
        Self {
            color: None,
            size: None,
        }
    }
}
