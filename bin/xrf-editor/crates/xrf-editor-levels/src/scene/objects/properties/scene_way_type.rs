use serde::Serialize;
use xray_editable_level::EditableWayObject;

/// Way type, `EWayType`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum SceneWayType {
  /// `wtPatrolPath`, every way the editor makes.
  PatrolPath,
  /// Type the editor has no name for, kept as the saved number.
  Unknown { value: u32 },
}

impl SceneWayType {
  /// Returns the way type saved as `kind`.
  pub(crate) const fn of(kind: u32) -> Self {
    match kind {
      EditableWayObject::PATROL_PATH => Self::PatrolPath,
      value => Self::Unknown { value },
    }
  }
}
