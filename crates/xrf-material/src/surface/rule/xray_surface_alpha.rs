use xray_shaders::ShaderBlender;

use crate::surface::rule::XraySurfaceAlphaReference;

/// Alpha properties of a blender that the class rules read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct XraySurfaceAlpha {
  pub(crate) is_used: Option<bool>,
  pub(crate) reference: Option<u8>,
  pub(crate) is_strict_sorting: bool,
}

impl XraySurfaceAlpha {
  /// Reads the properties a rule names.
  ///
  /// A missing switch reads as off and a missing reference as its default, the values each class's constructor sets
  /// before `Load`.
  pub(crate) fn read(
    blender: &ShaderBlender,
    switch: Option<&str>,
    reference: Option<XraySurfaceAlphaReference>,
  ) -> Self {
    Self {
      is_used: switch.map(|property| blender.boolean(property).unwrap_or(false)),
      reference: reference.map(|reference| {
        blender
          .integer(reference.property)
          .map_or(reference.default, Self::clamp_reference)
      }),
      is_strict_sorting: blender.is_strict_sorting(),
    }
  }

  /// Returns whether the class has an alpha switch and it is on.
  pub(crate) fn is_switched_on(self) -> bool {
    self.is_used.unwrap_or(false)
  }

  /// Clamps the authored reference to a render state value.
  fn clamp_reference(authored: i32) -> u8 {
    authored.clamp(0, i32::from(u8::MAX)) as u8
  }
}
