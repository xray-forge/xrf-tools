use serde::{Deserialize, Serialize};
use xrf_renderer_derive::RenderSettingSchema;

/// How fine the reflection probe is, the level around the camera a reflection reads where it meets nothing on the
/// screen: texels a side of each of its six faces. Finer is sharper far reflections for more memory and a larger face
/// drawn and resolved each frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Hash, PartialEq, RenderSettingSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderReflectionProbeResolution {
  /// 256 texels a side: 12 MB, a soft probe.
  R256,
  /// 512 texels a side: 50 MB, a seventh of the frame's detail at the default field of view.
  #[default]
  R512,
  /// 1,024 texels a side: 200 MB, a planar reflection's spend.
  R1024,
}

impl RenderReflectionProbeResolution {
  /// Every size, coarsest first.
  pub const ALL: [Self; 3] = [Self::R256, Self::R512, Self::R1024];

  /// Texels a side of a face.
  pub const fn get_size(self) -> u32 {
    match self {
      Self::R256 => 256,
      Self::R512 => 512,
      Self::R1024 => 1024,
    }
  }

  /// Mips the prefiltered cube holds, the first the faces as drawn, the last four texels a side at roughness one.
  pub const fn get_levels(self) -> u32 {
    match self {
      Self::R256 => 7,
      Self::R512 => 8,
      Self::R1024 => 9,
    }
  }
}
