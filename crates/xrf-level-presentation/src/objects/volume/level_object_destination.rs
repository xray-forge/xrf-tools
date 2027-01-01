use serde::Serialize;
use xray_spawn::SpawnLevelGraph;
use xrf_math::Vector3d;

use crate::objects::{LevelObject, LevelObjectSources};

/// Level that a level changer leads to.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelObjectDestination {
  pub level: String,
  /// Horizontal unit direction toward the level in renderer space, when the graph places both levels apart.
  pub direction: Option<Vector3d>,
}

impl LevelObjectDestination {
  /// Creates the destination `level`, with its direction from the level of `sources` in the graph's world.
  pub(crate) fn of(level: &str, sources: &LevelObjectSources<'_>) -> Self {
    Self {
      level: level.to_owned(),
      direction: sources
        .graph
        .zip(sources.level)
        .and_then(|(graph, from)| Self::get_direction(graph, from, level)),
    }
  }

  /// Returns the direction from one level to another, or `None` when the graph lacks either or places them at one
  /// point.
  fn get_direction(graph: &SpawnLevelGraph, from: &str, to: &str) -> Option<Vector3d> {
    let (from, to): (&Vector3d, &Vector3d) = (&graph.get_level(from)?.offset, &graph.get_level(to)?.offset);
    let (x, z): (f32, f32) = (to.x - from.x, to.z - from.z);
    let length: f32 = x.hypot(z);

    (length > f32::EPSILON).then(|| LevelObject::convert_to_renderer_space(&Vector3d::new(x / length, 0.0, z / length)))
  }
}
