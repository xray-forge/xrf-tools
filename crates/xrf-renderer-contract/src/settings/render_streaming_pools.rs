use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// GPU memory budgets for the levels' streamed data.
///
/// Data that no level uses stays in case it is needed again: that of the last level left, and textures while the budget
/// has room. The oldest is released first, once the budget is passed or the GPU runs short. Data in use is never
/// released, so the levels in use may exceed the budget; their streamed textures then drop their largest mips.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderStreamingPools {
  /// GPU memory for the level textures, in MiB. Past it, streamed textures are drawn with fewer mips.
  ///
  /// Unset, it is nine tenths of what the GPU's driver budgets beyond everything else in use, at least 1,024 MiB.
  #[setting(
    min = RenderStreamingPools::TEXTURES_LEAST,
    max = RenderStreamingPools::TEXTURES_MOST,
    none = "sized from the GPU"
  )]
  pub textures: Option<u32>,
  /// GPU memory for the geometry of the levels' sectors, in MiB; geometry in use may exceed it.
  ///
  /// Unset, it is a twelfth of the memory the GPU's driver budgets, at least 512 MiB.
  #[setting(
    min = RenderStreamingPools::GEOMETRY_LEAST,
    max = RenderStreamingPools::GEOMETRY_MOST,
    none = "sized from the GPU"
  )]
  pub geometry: Option<u32>,
}

impl RenderStreamingPools {
  const MEBIBYTE: u64 = 1024 * 1024;

  /// Smallest texture budget, in MiB, set or automatic: about one level's streamed textures.
  pub const TEXTURES_LEAST: u32 = 1024;
  /// Largest texture budget, in MiB, set or automatic.
  pub const TEXTURES_MOST: u32 = 16 * 1024;
  /// Texture budget, in MiB, where the driver reports no memory. With `GEOMETRY_FLOOR` and the renderer's own 1.3 GiB at
  /// High it fits a 6 GB card and an 8 GB unified machine.
  pub const TEXTURES_UNREPORTED: u32 = 2 * 1024;
  /// Smallest geometry budget that can be set, in MiB, about two levels' sectors.
  pub const GEOMETRY_LEAST: u32 = 256;
  /// Largest geometry budget, in MiB, set or automatic.
  pub const GEOMETRY_MOST: u32 = 4 * 1024;
  /// Smallest automatic geometry budget, in MiB: two levels' sectors and a margin.
  pub const GEOMETRY_FLOOR: u32 = 512;

  /// Returns the texture budget in bytes; `available` is what the driver budgets beyond everything but the textures, in
  /// bytes, or `None` when it reports none.
  pub fn get_texture_bytes(&self, available: Option<u64>) -> u64 {
    match (self.textures, available) {
      (Some(set), _) => Self::to_bytes(set),
      (None, Some(available)) => (available / 10 * 9).clamp(
        Self::to_bytes(Self::TEXTURES_LEAST),
        Self::to_bytes(Self::TEXTURES_MOST),
      ),
      (None, None) => Self::to_bytes(Self::TEXTURES_UNREPORTED),
    }
  }

  /// Returns the geometry budget in bytes; `memory` is the driver's budget in bytes, or `None` when it reports none.
  pub fn get_geometry_bytes(&self, memory: Option<u64>) -> u64 {
    match self.geometry {
      Some(set) => Self::to_bytes(set),
      None => memory.map_or(0, |memory| memory / 12).clamp(
        Self::to_bytes(Self::GEOMETRY_FLOOR),
        Self::to_bytes(Self::GEOMETRY_MOST),
      ),
    }
  }

  const fn to_bytes(mebibytes: u32) -> u64 {
    mebibytes as u64 * Self::MEBIBYTE
  }
}
