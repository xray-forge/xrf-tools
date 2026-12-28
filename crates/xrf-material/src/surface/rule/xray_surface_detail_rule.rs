use xray_shaders::{ShaderBlender, ShaderBlenderClass};

/// Source of the detail texture that a blender class binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XraySurfaceDetailRule {
  /// The detail of the base texture's descriptor, for classes that bind `C.detail_texture` (`Blender_Recorder.cpp`,
  /// `uber_deffer.cpp`).
  Descriptor,
  /// The texture named by the blender itself, in place of the descriptor's: `B_LmBmmD` and `B_BmmD`, both
  /// `CBlender_BmmD` on the deferred renderers (`blenders/Blender_BmmD_deferred.cpp`).
  Declared,
}

impl XraySurfaceDetailRule {
  /// Marker before the detail properties that `CBlender_BmmD::Save` writes (`blenders/Blender_BmmD.cpp`).
  const DECLARED_MARKER: &'static str = "Detail map";

  /// Returns the rule of a class, or `None` for one the deferred renderers do not detail, whose `canBeDetailed` is
  /// `FALSE` (`r2_blenders.cpp`).
  pub(crate) const fn of(class: ShaderBlenderClass) -> Option<Self> {
    match class {
      ShaderBlenderClass::LM_BMM_D | ShaderBlenderClass::BMM_D_OLD => Some(Self::Declared),
      ShaderBlenderClass::DEFAULT
      | ShaderBlenderClass::DEFAULT_AREF
      | ShaderBlenderClass::VERT
      | ShaderBlenderClass::VERT_AREF
      | ShaderBlenderClass::MODEL
      | ShaderBlenderClass::TREE => Some(Self::Descriptor),
      _ => None,
    }
  }

  /// Returns the detail to bind, given the one the base texture's descriptor names.
  ///
  /// `uber_deffer` takes `oT2_Name[0] ? oT2_Name : 0`, so an empty name on the blender falls back to the descriptor's,
  /// and `$null` binds nothing.
  pub(crate) fn reference<'a>(self, blender: &'a ShaderBlender, associated: &'a str) -> Option<&'a str> {
    match self {
      Self::Declared => match blender.texture(Self::DECLARED_MARKER, ShaderBlender::TEXTURE_NAME_PROPERTY) {
        Some("") => Some(associated),
        Some(ShaderBlender::NULL_TEXTURE) | None => None,
        Some(declared) => Some(declared),
      },
      Self::Descriptor => Some(associated),
    }
  }
}
