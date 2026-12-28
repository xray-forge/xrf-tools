use serde::Serialize;
use xray_editable_level::EditableShape;

/// Usage of a shape, `eShapeUsage`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum SceneShapeUsage {
  /// `eShapeCommon`.
  Common,
  /// `eShapeLevelBound`, the box the build takes for the level's map.
  LevelBound,
  /// Usage the editor has no name for, kept as the saved number.
  Unknown { value: u8 },
}

impl SceneShapeUsage {
  /// `eShapeCommon`.
  const COMMON: u8 = 0;

  /// Returns the usage saved as `shape_type`.
  pub(crate) const fn of(usage: u8) -> Self {
    match usage {
      Self::COMMON => Self::Common,
      EditableShape::LEVEL_BOUND_USAGE => Self::LevelBound,
      value => Self::Unknown { value },
    }
  }
}
