#![doc = include_str!("../README.md")]

pub(crate) mod ppe_color;
pub(crate) mod ppe_color_channel;
pub(crate) mod ppe_color_map;
pub(crate) mod ppe_file;
pub(crate) mod ppe_file_evaluation;
pub(crate) mod ppe_file_keys;
pub(crate) mod ppe_named_color;
pub(crate) mod ppe_parameter;
pub(crate) mod ppe_refused_noise_granularity;
pub(crate) mod ppe_screen;

#[cfg(test)]
mod tests;

pub use crate::ppe_color::PpeColor;
pub use crate::ppe_color_channel::PpeColorChannel;
pub use crate::ppe_color_map::PpeColorMap;
pub use crate::ppe_file::PpeFile;
pub use crate::ppe_named_color::PpeNamedColor;
pub use crate::ppe_parameter::PpeParameter;
pub use crate::ppe_refused_noise_granularity::PpeRefusedNoiseGranularity;
pub use crate::ppe_screen::PpeScreen;
