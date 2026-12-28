use serde::Serialize;
use xray_editable_level::EditableLightObject;

/// Light type, `ELight::EType`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum SceneLightType {
  /// `ltPoint`, the only type the build exports.
  Point,
  /// `ltSpot`.
  Spot,
  /// `ltDirect`.
  Directional,
  /// Type the editor has no name for, kept as the saved number.
  Unknown { value: u32 },
}

impl SceneLightType {
  /// `ltSpot`, `D3DLIGHT_SPOT`.
  const SPOT: u32 = 2;
  /// `ltDirect`, `D3DLIGHT_DIRECTIONAL`.
  const DIRECTIONAL: u32 = 3;

  /// Returns the light type saved as `kind`.
  pub(crate) const fn of(kind: u32) -> Self {
    match kind {
      EditableLightObject::POINT => Self::Point,
      Self::SPOT => Self::Spot,
      Self::DIRECTIONAL => Self::Directional,
      value => Self::Unknown { value },
    }
  }
}
