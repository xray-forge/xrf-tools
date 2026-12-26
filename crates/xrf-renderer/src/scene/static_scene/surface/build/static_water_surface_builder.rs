use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_material::{XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDraw, XraySurfaceSampler};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderAssetSource;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

/// Water programs of the extended engine (`shaders/r2/water_*.ps` in its gamedata) with the switches each defines:
/// reflecting, specular, transparent, foamed. Any other program is the vanilla engine's.
const EXTENDED_PROGRAMS: [(&str, [bool; 4]); 4] = [
  ("water_regular", [true, true, false, false]),
  ("water_ryaska", [true, true, true, false]),
  ("water_studen", [true, true, false, true]),
  ("water_underground", [false, false, false, false]),
];

/// Builder of water surfaces from water shader table entries.
pub(crate) struct StaticWaterSurfaceBuilder;

impl StaticWaterSurfaceBuilder {
  /// Builds a water surface with its base, normal map, foam and distortion textures, taken from the samplers its script
  /// binds, and the flags of its program. It is soft when its entry draws soft water.
  pub(crate) fn build(
    surface: &SectorSurface,
    descriptor: &XraySurfaceDescriptor,
    textures: &mut TextureCache,
    source: &Arc<dyn RenderAssetSource>,
    sampled: &mut BTreeSet<u32>,
    color: Vec3,
  ) -> StaticSurface {
    let base_sampler = |name: &str| descriptor.find_sampler(XraySurfaceSampler::BASE_ELEMENT, name);
    let base: Option<&str> = base_sampler("s_base").or(surface.texture_name.as_deref());
    let mut texture_slots: [u32; 8] = [0; 8];
    let is_soft: bool = matches!(descriptor.draw, XraySurfaceDraw::Water { is_soft: true });
    let mut flags: u32 = if is_soft { StaticSurface::IS_SOFT_WATER } else { 0 };

    for (reference, slot, role, flag) in [
      (base, StaticSurface::BASE, TextureRole::Base, StaticSurface::HAS_BASE),
      (
        base_sampler("s_nmap"),
        StaticSurface::WATER_NORMAL,
        TextureRole::WaterNormal,
        StaticSurface::HAS_WATER_NORMAL,
      ),
      (
        base_sampler("s_leaves"),
        StaticSurface::FOAM,
        // Neutral without alpha, so there is no foam while it loads or when it is missing.
        TextureRole::BumpCompanion,
        StaticSurface::HAS_FOAM,
      ),
      (
        descriptor.find_sampler(XraySurfaceSampler::DISTORTION_ELEMENT, "s_distort"),
        StaticSurface::DISTORTION,
        TextureRole::Detail,
        StaticSurface::HAS_DISTORTION,
      ),
    ] {
      if let Some(reference) = reference.filter(|it| !it.is_empty()) {
        texture_slots[slot] = textures.request(reference, role, source, sampled);
        flags |= flag;
      }
    }

    if let XraySurfaceDeclaration::Scripted { program, .. } = &descriptor.declaration
      && let Some((_, [is_reflecting, is_specular, is_transparent, is_foamed])) =
        EXTENDED_PROGRAMS.iter().find(|(name, _)| name == program)
    {
      for (is, flag) in [
        (true, StaticSurface::IS_EXTENDED_WATER),
        (*is_reflecting, StaticSurface::IS_REFLECTING),
        (*is_specular, StaticSurface::IS_SPECULAR),
        (*is_transparent, StaticSurface::IS_TRANSPARENT),
        (*is_foamed, StaticSurface::IS_FOAMED),
      ] {
        if is {
          flags |= flag;
        }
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
      _pad: [0; 2],
    }
  }
}
