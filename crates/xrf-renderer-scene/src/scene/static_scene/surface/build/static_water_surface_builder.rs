use xrf_material::{WaterLayers, WaterMaterial, WaterShading};
use xrf_math::glam::Vec3;

use crate::scene::static_scene::surface::build::static_surface_textures::StaticSurfaceTextures;
use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::texture::texture_role::TextureRole;

/// Builder of water surfaces from water materials.
pub(crate) struct StaticWaterSurfaceBuilder;

impl StaticWaterSurfaceBuilder {
  /// Builds a water surface with its base, normal map, foam and distortion textures, and the flags of its shading.
  pub(crate) fn build(water: &WaterMaterial, textures: &mut StaticSurfaceTextures<'_>, color: Vec3) -> StaticSurface {
    let mut texture_slots: [u32; 8] = [0; 8];
    let mut flags: u32 = Self::get_shading_flags(water.shading);

    if water.is_soft {
      flags |= StaticSurface::IS_SOFT_WATER;
    }

    for (reference, slot, role, flag) in [
      (
        &water.base_color_texture,
        StaticSurface::BASE,
        TextureRole::Base,
        StaticSurface::HAS_BASE,
      ),
      (
        &water.normal_map_texture,
        StaticSurface::WATER_NORMAL,
        TextureRole::WaterNormal,
        StaticSurface::HAS_WATER_NORMAL,
      ),
      (
        &water.foam_texture,
        StaticSurface::FOAM,
        // Neutral without alpha, so there is no foam while it loads or when it is missing.
        TextureRole::NormalCorrection,
        StaticSurface::HAS_FOAM,
      ),
      (
        &water.distortion_texture,
        StaticSurface::DISTORTION,
        TextureRole::Detail,
        StaticSurface::HAS_DISTORTION,
      ),
    ] {
      if let Some(reference) = reference {
        texture_slots[slot] = textures.request_limited(reference, role);
        flags |= flag;
      }
    }

    StaticSurface {
      tiling: 1.0,
      detail_scale: 1.0,
      alpha_reference: 0.0,
      slice: 0.0,
      color,
      flags,
      textures: texture_slots,
      terrain: StaticTerrainSlots::default(),
      distortion: 0,
      emission: 0.0,
      gloss_normal_maps: 0,
      _pad: 0,
    }
  }

  fn get_shading_flags(shading: WaterShading) -> u32 {
    let WaterShading::Layered(WaterLayers {
      is_reflecting,
      is_specular,
      is_transparent,
      is_foamed,
    }) = shading
    else {
      return 0;
    };

    [
      (is_reflecting, StaticSurface::IS_REFLECTING),
      (is_specular, StaticSurface::IS_SPECULAR),
      (is_transparent, StaticSurface::IS_TRANSPARENT),
      (is_foamed, StaticSurface::IS_FOAMED),
    ]
    .into_iter()
    .filter(|(is_set, _)| *is_set)
    .fold(StaticSurface::IS_LAYERED_WATER, |flags, (_, flag)| flags | flag)
  }
}
