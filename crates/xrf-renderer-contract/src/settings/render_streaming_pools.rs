use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// GPU memory budgets for the levels' streamed data.
///
/// Data that no level uses stays in case it is needed again: that of the last level left, and textures while the budget
/// has room. The oldest is released first, once the budget is passed or the GPU runs short. Data in use is never
/// released, so the levels in use may exceed the budget.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderStreamingPools {
  /// GPU memory for the level textures, in MiB; textures in use may exceed it.
  ///
  /// Unset, it is half the memory the GPU's driver budgets, at least 2,048 MiB.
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
  /// Smallest texture budget that can be set, in MiB: about one level's textures, so less could keep nothing released.
  pub const TEXTURES_LEAST: u32 = 1024;
  /// Largest texture budget, in MiB, set or automatic.
  pub const TEXTURES_MOST: u32 = 16 * 1024;
  /// Smallest automatic texture budget, in MiB, also used when the driver reports no memory.
  ///
  /// It holds two levels' textures, about 1.25 GiB with shared ones held once, and a margin. With `GEOMETRY_FLOOR` and
  /// the renderer's own 1.3 GiB at High it fits a 6 GB card and an 8 GB unified machine.
  pub const TEXTURES_FLOOR: u32 = 2 * 1024;
  /// Smallest geometry budget that can be set, in MiB, about two levels' sectors.
  pub const GEOMETRY_LEAST: u32 = 256;
  /// Largest geometry budget, in MiB, set or automatic.
  pub const GEOMETRY_MOST: u32 = 4 * 1024;
  /// Smallest automatic geometry budget, in MiB: two levels' sectors and a margin.
  pub const GEOMETRY_FLOOR: u32 = 512;

  /// Returns the texture budget in bytes; `memory` is the driver's budget in bytes, or `None` when it reports none.
  pub fn get_texture_bytes(&self, memory: Option<u64>) -> u64 {
    Self::size(self.textures, memory, 2, Self::TEXTURES_FLOOR, Self::TEXTURES_MOST)
  }

  /// Returns the geometry budget in bytes; `memory` is the driver's budget in bytes, or `None` when it reports none.
  pub fn get_geometry_bytes(&self, memory: Option<u64>) -> u64 {
    Self::size(self.geometry, memory, 12, Self::GEOMETRY_FLOOR, Self::GEOMETRY_MOST)
  }

  /// Returns a budget in bytes: `set` MiB, else `memory / share` held between `floor` and `most` MiB.
  fn size(set: Option<u32>, memory: Option<u64>, share: u64, floor: u32, most: u32) -> u64 {
    const MEBIBYTE: u64 = 1024 * 1024;

    match set {
      Some(set) => u64::from(set) * MEBIBYTE,
      None => memory
        .map_or(0, |memory| memory / share)
        .clamp(u64::from(floor) * MEBIBYTE, u64::from(most) * MEBIBYTE),
    }
  }
}
