use serde::Serialize;

/// Family of level object kinds, used for nesting in the Outliner and Show popover.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelObjectGroup {
  /// Spawn objects drawn as models.
  Spawned,
  /// Spawned characters drawn as nothing: actor start, stalkers, creatures, traders and squads.
  Characters,
  /// Logic volumes: smart terrains, restrictors, anomalies, level changers and ladders.
  Volumes,
  /// Smart covers.
  Covers,
  /// Patrol paths and their points.
  Paths,
  /// Game graph points.
  Navigation,
  /// Companion file placements: particles, static sounds, sound environments, fog volumes, environment modifiers and
  /// respawn points.
  Placements,
  /// Static lights.
  Lights,
}
