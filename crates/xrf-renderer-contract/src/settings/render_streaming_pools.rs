use serde::{Deserialize, Serialize};
use xrf_setting_schema::SettingSchema;

/// How much GPU memory the levels' streamed data may hold, as texture streaming pools size it: what no level uses any
/// more is kept within it for a level asked again, the oldest let go first once it is passed or the GPU runs short.
/// What a level shown or kept loaded uses is never let go, so the levels in use may hold more.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize, SettingSchema)]
#[serde(rename_all = "camelCase")]
pub struct RenderStreamingPools {
  /// Mebibytes the level textures may hold, or none to size it from the GPU: half the memory its driver
  /// budgets, at least `TEXTURES_FLOOR`.
  #[setting(
    min = RenderStreamingPools::TEXTURES_LEAST,
    max = RenderStreamingPools::TEXTURES_MOST,
    none = "sized from the GPU"
  )]
  pub textures: Option<u32>,
  /// Mebibytes the levels' sector geometry may hold, or none to size it from the GPU: a twelfth of the memory its
  /// driver budgets, at least `GEOMETRY_FLOOR`.
  #[setting(
    min = RenderStreamingPools::GEOMETRY_LEAST,
    max = RenderStreamingPools::GEOMETRY_MOST,
    none = "sized from the GPU"
  )]
  pub geometry: Option<u32>,
}

impl RenderStreamingPools {
  /// The least texture pool set, about one level's textures: below it nothing released could be kept.
  pub const TEXTURES_LEAST: u32 = 1024;
  /// The most texture pool set or sized, past two levels' textures many times over.
  pub const TEXTURES_MOST: u32 = 16 * 1024;
  /// The least texture pool sized from the GPU, and its size where the driver tells nothing: two levels' textures, about
  /// 1.25 GiB with those both sample held once, and a margin. With the geometry floor and the renderer's own 1.3 GiB at
  /// High it leaves room on the 6 GB card and the 8 GB unified machine the defaults are sized for.
  pub const TEXTURES_FLOOR: u32 = 2 * 1024;
  /// The least geometry pool set, about two levels' sectors.
  pub const GEOMETRY_LEAST: u32 = 256;
  /// The most geometry pool set or sized.
  pub const GEOMETRY_MOST: u32 = 4 * 1024;
  /// The least geometry pool sized from the GPU: two levels' sectors and a margin.
  pub const GEOMETRY_FLOOR: u32 = 512;

  /// Bytes the texture pool holds on a GPU whose driver budgets `memory` bytes, none where it tells nothing.
  pub fn get_texture_bytes(&self, memory: Option<u64>) -> u64 {
    Self::size(self.textures, memory, 2, Self::TEXTURES_FLOOR, Self::TEXTURES_MOST)
  }

  /// Bytes the geometry pool holds on a GPU whose driver budgets `memory` bytes, none where it tells nothing.
  pub fn get_geometry_bytes(&self, memory: Option<u64>) -> u64 {
    Self::size(self.geometry, memory, 12, Self::GEOMETRY_FLOOR, Self::GEOMETRY_MOST)
  }

  /// Bytes of a pool `set` in mebibytes, else of the `share`th part of `memory` held between `floor` and `most`.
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
