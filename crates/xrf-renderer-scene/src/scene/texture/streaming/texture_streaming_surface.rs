use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::texture::streaming::texture_streaming_use::TextureStreamingUse;
use crate::scene::texture::texture_cache::TextureCache;

/// Texture slots of a level surface, by how often they repeat across its base coordinate.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TextureStreamingSurface {
  /// Slots of the base, its normal map and correction, and their repeats.
  base: [u32; 3],
  tiling: f32,
  /// Slots of the detail, its normal map and correction, then of a terrain's details, normal maps and heights, and
  /// their repeats.
  details: [u32; 15],
  detail_tiling: f32,
}

impl TextureStreamingSurface {
  /// Takes the slots a `surface` samples by its base coordinate. Which of them are streamed is their slot's policy.
  pub(crate) fn of(surface: &StaticSurface) -> Self {
    let mut details: [u32; 15] = [TextureCache::MISSING_SLOT; 15];
    let detail = [
      StaticSurface::DETAIL,
      StaticSurface::DETAIL_NORMAL_MAP,
      StaticSurface::DETAIL_NORMAL_CORRECTION,
    ]
    .map(|slot| surface.textures[slot]);
    let terrain = [
      surface.terrain.details,
      surface.terrain.normal_maps,
      surface.terrain.heights,
    ]
    .into_iter()
    .flat_map(|slots| slots.to_array());

    for (to, from) in details.iter_mut().zip(detail.into_iter().chain(terrain)) {
      *to = from;
    }

    Self {
      base: [
        StaticSurface::BASE,
        StaticSurface::NORMAL_MAP,
        StaticSurface::NORMAL_CORRECTION,
      ]
      .map(|slot| surface.textures[slot]),
      tiling: surface.tiling,
      details,
      detail_tiling: surface.tiling * surface.detail_scale,
    }
  }

  /// Returns how the surface uses each of its slots.
  pub(crate) fn list_uses(&self) -> impl Iterator<Item = TextureStreamingUse> + '_ {
    let base = self.base.iter().map(|slot| TextureStreamingUse {
      slot: *slot,
      tiling: self.tiling,
    });
    let details = self.details.iter().map(|slot| TextureStreamingUse {
      slot: *slot,
      tiling: self.detail_tiling,
    });

    base
      .chain(details)
      .filter(|texture| texture.slot != TextureCache::MISSING_SLOT)
  }
}
