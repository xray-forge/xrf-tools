//! Maps of a level seen from above: planned from a request, drawn, received tile by tile, annotated
//! and encoded as a picture.

mod annotations;
mod level;
mod picture;
mod renderer;
mod request;
#[cfg(test)]
mod tests;

pub use crate::annotations::{AnnotationCanvas, AnnotationPicture, LevelAnnotations};
pub use crate::level::{LevelMapSource, LevelMapTree, LevelMapVolume};
pub use crate::picture::{LevelMapDdsSettings, LevelMapFormat, LevelMapPicture, LevelMapTiles};
pub use crate::renderer::{LevelMapDrawing, LevelMapLook, LevelMapRenderer};
pub use crate::request::{
  LEVEL_MAP_DEFAULT_LONG_SIDE, LEVEL_MAP_DEFAULT_SETTLE_FRAMES, LEVEL_MAP_SUPERSAMPLINGS, LEVEL_MAP_WEATHER_CYCLE,
  LevelMapPlan, LevelMapRequest, LevelMapSupersampling,
};
