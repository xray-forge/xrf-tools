use xray_shaders::ShaderBlenderClass;

/// Blender classes that bind the bump pair of their base texture.
pub(crate) struct XraySurfaceBumpRule;

impl XraySurfaceBumpRule {
  /// Returns whether a class binds the bump pair its base texture declares.
  ///
  /// Every class compiled by `uber_deffer` does when `bump_exist()` (`uber_deffer.cpp`), except grass, whose
  /// `deffer_detail_*` programs ship only as `_flat`. The forward pass of a blended surface binds none
  /// (`XraySurfaceRule::is_deferred`).
  pub(crate) const fn is_bumped(class: ShaderBlenderClass) -> bool {
    matches!(
      class,
      ShaderBlenderClass::DEFAULT
        | ShaderBlenderClass::DEFAULT_AREF
        | ShaderBlenderClass::VERT
        | ShaderBlenderClass::VERT_AREF
        | ShaderBlenderClass::LM_BMM_D
        | ShaderBlenderClass::BMM_D_OLD
        | ShaderBlenderClass::MODEL
        | ShaderBlenderClass::MODEL_EB_B
        | ShaderBlenderClass::TREE
    )
  }
}
