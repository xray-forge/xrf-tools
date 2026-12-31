//! Maps of a level seen from above: planned from a request, received tile by tile and encoded as a picture.

mod picture;
mod request;
#[cfg(test)]
mod tests;

pub use crate::picture::{LevelMapDdsSettings, LevelMapFormat, LevelMapPicture, LevelMapTiles};
pub use crate::request::{
  LEVEL_MAP_DEFAULT_LONG_SIDE, LEVEL_MAP_DEFAULT_SETTLE_FRAMES, LEVEL_MAP_SUPERSAMPLINGS, LEVEL_MAP_WEATHER_CYCLE,
  LevelMapPlan, LevelMapRequest,
};
