use serde::Serialize;
use xray_level::{LevelLight, LevelLightsChunk};

/// One chunk of a level's compiled light list.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelLightsGroup {
  /// Id of the chunk.
  pub id: u32,
  pub lights: usize,
  /// Number of point lights, the only ones the runtime turns into light sources.
  pub point: usize,
  /// Whether the engine reads this chunk: `CLight_DB::LoadHemi` takes `fsL_HEADER` and ignores the rest.
  pub is_read_by_engine: bool,
  /// Whether the payload holds lights, rather than bytes kept as they are.
  pub is_lights: bool,
}

impl ArchiveLevelLightsGroup {
  /// Describes every chunk of a light list, in file order.
  pub fn of_all(chunks: &[LevelLightsChunk]) -> Vec<Self> {
    chunks.iter().map(Self::of).collect()
  }

  /// Describes one chunk.
  fn of(chunk: &LevelLightsChunk) -> Self {
    let lights: &[LevelLight] = chunk.get_lights();

    Self {
      id: chunk.get_id(),
      lights: lights.len(),
      point: lights.iter().filter(|light| light.is_point()).count(),
      is_read_by_engine: chunk.get_id() == LevelLightsChunk::HEMI_CHUNK_ID,
      is_lights: matches!(chunk, LevelLightsChunk::Lights { .. }),
    }
  }
}
