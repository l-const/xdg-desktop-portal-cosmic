// SPDX-License-Identifier: GPL-3.0-only

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Screenshot {
    pub save_location: ImageSaveLocation,
    pub choice: Choice,
}

#[derive(Default, Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ImageSaveLocation {
    Clipboard,
    #[default]
    Pictures,
    Documents,
    Custom(PathBuf), // TODO
}

// TODO: Use type from screenshot directly?
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub enum Choice {
    Output(Option<String>),
    Rectangle,
    Window,
}

impl From<&mut Choice> for Choice {
    fn from(value: &mut Choice) -> Self {
        // Convenience implementation to move Choice so that the borrow checker doesn't complain
        // about partial moves
        match value {
            Choice::Output(output) => Choice::Output(output.take()),
            Choice::Rectangle => Choice::Rectangle,
            Choice::Window => Choice::Window,
        }
    }
}

impl Default for Choice {
    fn default() -> Self {
        Choice::Output(None)
    }
}

impl From<ImageSaveLocation> for usize {
    fn from(value: ImageSaveLocation) -> Self {
        match value {
            ImageSaveLocation::Pictures => 0,
            ImageSaveLocation::Documents => 1,
            ImageSaveLocation::Clipboard => 2,
            ImageSaveLocation::Custom(_) => 3,
        }
    }
}

impl From<usize> for ImageSaveLocation {
    fn from(value: usize) -> Self {
        match value {
            0 => ImageSaveLocation::Pictures,
            1 => ImageSaveLocation::Documents,
            2 => ImageSaveLocation::Clipboard,
            3 => ImageSaveLocation::Custom(PathBuf::new()), // Placeholder, should be set properly elsewhere
            _ => ImageSaveLocation::Pictures, // Default case
        }
    }
}
