use xrf_material::{
  Material, MaterialBlend, MaterialDetail, MaterialNormalMap, MaterialParallax, MaterialReflection, NormalMapPacking,
  StandardMaterial, TerrainMaterial,
};
use xrf_math::glam::{UVec4, Vec3};
use xrf_renderer_contract::StaticSectorImpostorSurface;

use crate::lighting::material_slice::material_slice;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::build::static_surface_plan::StaticSurfacePlan;
use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::build::static_surface_textures::StaticSurfaceTextures;
use crate::scene::static_scene::surface::build::static_terrain_slots::StaticTerrainSlots;
use crate::scene::static_scene::surface::build::static_water_surface_builder::StaticWaterSurfaceBuilder;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::texture::texture_role::TextureRole;

/// Alpha reference in the row of an opaque surface, whose alpha no pass tests.
const OPAQUE_ALPHA_REFERENCE: f32 = 200.0 / 255.0;

/// Hue step between consecutive surface ids, in degrees: the golden angle, which spreads their colours.
const HUE_STEP: f32 = 137.508;

/// Builder of static surfaces from materials.
pub struct StaticSurfaceBuilder;

impl StaticSurfaceBuilder {
  /// Lighting model of an impostor's material slice.
  pub const IMPOSTOR_MATERIAL: f32 = 0.0;

  /// Builds the surface of a material with its class and material type, and requests its `textures`.
  ///
  /// Returns `None` for an invisible one. A decal is drawn into the G-buffer's albedo instead of over the lit frame.
  pub(crate) fn build(
    request: &StaticSurfaceRequest<'_>,
    textures: &mut StaticSurfaceTextures<'_>,
  ) -> Option<(StaticSurface, StaticClass, StaticMaterialType)> {
    let color: Vec3 = Self::get_surface_color(request.id);

    if let Material::Water(water) = request.material {
      return Some((
        StaticWaterSurfaceBuilder::build(water, textures, color),
        StaticClass::Water,
        StaticMaterialType::Standard,
      ));
    }

    let plan: StaticSurfacePlan<'_> = Self::plan(request)?;
    let mut texture_slots: [u32; 8] = [0; 8];

    for (slot, named) in texture_slots.iter_mut().zip(plan.slots) {
      *slot = named.map_or(0, |(reference, role)| textures.request(reference, role));
    }

    let terrain: StaticTerrainSlots = plan.terrain.map_or_else(StaticTerrainSlots::default, |terrain| {
      Self::request_terrain(terrain, textures)
    });

    texture_slots[StaticSurface::ENVIRONMENT] = plan
      .environment
      .map_or(0, |reference| textures.cache.get_environments_mut().request(reference));

    let distortion: u32 = plan
      .distortion
      .map_or(0, |reference| textures.request(reference, TextureRole::Distortion));

    Some((
      StaticSurface {
        tiling: 1.0,
        detail_scale: plan.detail_scale,
        alpha_reference: plan.alpha_reference,
        slice: material_slice(plan.lighting_model),
        color,
        flags: plan.flags,
        textures: texture_slots,
        terrain,
        distortion,
        emission: plan.emission,
        gloss_normal_maps: plan.gloss_normal_maps,
        _pad: 0,
      },
      plan.class,
      plan.material_type,
    ))
  }

  /// Returns the class, material type, alpha reference, flags and texture names of a material, before any texture is
  /// requested.
  ///
  /// Returns `None` for an invisible one, and for water, which `StaticWaterSurfaceBuilder` builds.
  pub(crate) fn plan<'a>(request: &StaticSurfaceRequest<'a>) -> Option<StaticSurfacePlan<'a>> {
    match request.material {
      Material::Standard(material) => Some(Self::plan_standard(request, material)),
      Material::Terrain(terrain) => Some(Self::plan_terrain(request, terrain)),
      Material::Water(_) | Material::Invisible => None,
    }
  }

  fn plan_standard<'a>(request: &StaticSurfaceRequest<'a>, material: &'a StandardMaterial) -> StaticSurfacePlan<'a> {
    let class: StaticClass = Self::get_class(material);
    let is_laid_by_alpha: bool = class.is_translucent() && matches!(material.blend, MaterialBlend::Alpha { .. });
    // A surface laid by its alpha is lit forward, by its own lightmap if it has one, which takes the detail's slot.
    let lightmap: Option<&'a str> = request.lightmap.filter(|_| is_laid_by_alpha);
    let detail: Option<&'a MaterialDetail> = material.detail.as_ref();
    let normal_map: Option<&'a MaterialNormalMap> = material.normal_map.as_ref();
    let detail_normal_map: Option<&'a MaterialNormalMap> = detail.and_then(|it| it.normal_map.as_ref());
    // The height is in the normal map's correction.
    let has_height: bool = normal_map.is_some_and(|it| it.correction_texture.is_some());
    // Only the translucency pass draws into the distortion target.
    let distortion: Option<&'a str> = material
      .distortion_texture
      .as_deref()
      .filter(|_| class.is_translucent());
    let mut slots: [Option<(&'a str, TextureRole)>; 7] = [None; 7];
    let mut name = |slot: usize, reference: Option<&'a str>, role: TextureRole| {
      slots[slot] = reference.map(|it| (it, role));
    };

    name(
      StaticSurface::BASE,
      material.base_color_texture.as_deref(),
      TextureRole::get_diffuse(material.blend),
    );

    match lightmap {
      Some(lightmap) => name(StaticSurface::LIGHTMAP, Some(lightmap), TextureRole::SkyVisibility),
      None => name(
        StaticSurface::DETAIL,
        detail.map(|it| it.texture.as_str()),
        TextureRole::Detail,
      ),
    }

    for (slot, correction_slot, normal_map) in [
      (StaticSurface::NORMAL_MAP, StaticSurface::NORMAL_CORRECTION, normal_map),
      (
        StaticSurface::DETAIL_NORMAL_MAP,
        StaticSurface::DETAIL_NORMAL_CORRECTION,
        detail_normal_map,
      ),
    ] {
      let Some(normal_map) = normal_map else {
        continue;
      };

      name(
        slot,
        Some(&normal_map.texture),
        TextureRole::get_normal_map(normal_map.packing),
      );
      name(
        correction_slot,
        normal_map.correction_texture.as_deref(),
        TextureRole::NormalCorrection,
      );
    }

    name(
      StaticSurface::SKY_VISIBILITY,
      request.sky_visibility,
      TextureRole::SkyVisibility,
    );

    let flags: u32 = Self::get_blend_flags(material.blend, class)
      | Self::get_fade_flags(material, class)
      | [
        (material.base_color_texture.is_some(), StaticSurface::HAS_BASE),
        (detail.is_some() && lightmap.is_none(), StaticSurface::HAS_DETAIL),
        (lightmap.is_some(), StaticSurface::HAS_LIGHTMAP),
        (normal_map.is_some(), StaticSurface::HAS_NORMAL_MAP),
        (
          normal_map.is_some() && detail_normal_map.is_some(),
          StaticSurface::HAS_DETAIL_NORMAL_MAP,
        ),
        (request.sky_visibility.is_some(), StaticSurface::HAS_SKY_VISIBILITY),
        (material.reflection.is_some(), StaticSurface::IS_ENVIRONMENT_MAPPED),
        (distortion.is_some(), StaticSurface::IS_DISTORTING),
        (material.is_glass && is_laid_by_alpha, StaticSurface::IS_GLASS),
        (material.is_shadowless, StaticSurface::IS_SHADOWLESS),
        (material.is_still, StaticSurface::IS_STILL),
      ]
      .into_iter()
      .filter(|(is_set, _)| *is_set)
      .fold(0, |flags, (_, flag)| flags | flag)
      | match material.parallax.filter(|_| has_height) {
        Some(MaterialParallax::Steep) => StaticSurface::IS_STEEP,
        Some(MaterialParallax::Occlusion) => StaticSurface::HAS_PARALLAX_OCCLUSION,
        None => 0,
      };

    StaticSurfacePlan {
      class,
      // Only the parallax pipeline can march a height; a translucent surface is never marched.
      material_type: if class.is_deferred()
        && flags & (StaticSurface::IS_STEEP | StaticSurface::HAS_PARALLAX_OCCLUSION) != 0
      {
        StaticMaterialType::Parallax
      } else {
        StaticMaterialType::Standard
      },
      alpha_reference: Self::get_alpha_reference(material.blend),
      flags,
      gloss_normal_maps: Self::get_gloss_bits([normal_map, detail_normal_map]),
      slots,
      terrain: None,
      environment: match &material.reflection {
        Some(MaterialReflection::CubeMap(cube)) => Some(cube),
        Some(MaterialReflection::Sky) | None => None,
      },
      distortion,
      detail_scale: detail.map_or(1.0, |it| it.scale),
      lighting_model: material.lighting_model,
      emission: material.emission,
    }
  }

  fn plan_terrain<'a>(request: &StaticSurfaceRequest<'a>, terrain: &'a TerrainMaterial) -> StaticSurfacePlan<'a> {
    let mut slots: [Option<(&'a str, TextureRole)>; 7] = [None; 7];
    let mut flags: u32 = StaticSurface::HAS_BASE | StaticSurface::IS_TERRAIN;

    slots[StaticSurface::BASE] = Some((&terrain.base_color_texture, TextureRole::TerrainBase));

    if let Some(sky_visibility) = request.sky_visibility {
      slots[StaticSurface::SKY_VISIBILITY] = Some((sky_visibility, TextureRole::SkyVisibility));
      flags |= StaticSurface::HAS_SKY_VISIBILITY;
    }

    StaticSurfacePlan {
      class: StaticClass::Opaque,
      material_type: StaticMaterialType::Terrain,
      alpha_reference: OPAQUE_ALPHA_REFERENCE,
      flags,
      gloss_normal_maps: Self::get_gloss_bits(terrain.layers.each_ref().map(|layer| Some(&layer.normal_map))),
      slots,
      terrain: Some(terrain),
      environment: None,
      distortion: None,
      detail_scale: terrain.layer_scale,
      lighting_model: terrain.lighting_model,
      emission: 0.0,
    }
  }

  /// Returns the bit of each normal map packed with its gloss, by its place among them.
  fn get_gloss_bits<const COUNT: usize>(normal_maps: [Option<&MaterialNormalMap>; COUNT]) -> u32 {
    normal_maps
      .into_iter()
      .enumerate()
      .filter(|(_, normal_map)| normal_map.is_some_and(|it| it.packing == NormalMapPacking::GlossZyx))
      .fold(0, |bits, (place, _)| bits | (1 << place))
  }

  fn get_class(material: &StandardMaterial) -> StaticClass {
    match material.blend {
      MaterialBlend::Opaque => StaticClass::Opaque,
      MaterialBlend::Masked { .. } => StaticClass::CutOut,
      MaterialBlend::Alpha { .. } | MaterialBlend::Additive { .. } | MaterialBlend::Multiply { .. } => {
        if material.is_decal {
          StaticClass::Wallmark
        } else if material.is_sorted {
          StaticClass::Sorted
        } else {
          StaticClass::Translucent
        }
      }
    }
  }

  const fn get_alpha_reference(blend: MaterialBlend) -> f32 {
    match blend {
      MaterialBlend::Opaque => OPAQUE_ALPHA_REFERENCE,
      MaterialBlend::Masked { cutoff } | MaterialBlend::Alpha { cutoff } | MaterialBlend::Additive { cutoff, .. } => {
        cutoff
      }
      MaterialBlend::Multiply { .. } => 0.0,
    }
  }

  /// Returns the flags of a surface's blend, and of its alpha test when it has one.
  fn get_blend_flags(blend: MaterialBlend, class: StaticClass) -> u32 {
    let laid: u32 = match blend {
      MaterialBlend::Opaque | MaterialBlend::Masked { .. } | MaterialBlend::Alpha { .. } => 0,
      MaterialBlend::Additive { is_weighted: false, .. } => StaticSurface::IS_ADDED,
      MaterialBlend::Additive { is_weighted: true, .. } => StaticSurface::IS_ADDED | StaticSurface::IS_WEIGHTED,
      MaterialBlend::Multiply { is_doubled: false } => StaticSurface::IS_MULTIPLIED,
      MaterialBlend::Multiply { is_doubled: true } => StaticSurface::IS_MULTIPLIED | StaticSurface::IS_DOUBLED,
    };

    // A translucent surface is alpha tested only when it has its own reference.
    if class == StaticClass::CutOut || (class.is_translucent() && Self::get_alpha_reference(blend) > 0.0) {
      laid | StaticSurface::IS_CUT_OUT
    } else {
      laid
    }
  }

  /// Returns the flags of a surface drawn unlit by its fade, which only a translucent one is.
  fn get_fade_flags(material: &StandardMaterial, class: StaticClass) -> u32 {
    material.fade.filter(|_| class.is_translucent()).map_or(0, |fade| {
      StaticSurface::IS_FADED
        | if fade.is_facing {
          StaticSurface::IS_FADED_FACING
        } else {
          0
        }
        | if fade.is_alpha_only {
          StaticSurface::IS_FADED_ALPHA
        } else {
          0
        }
    })
  }

  /// Requests a terrain's four details, normal maps and heights, and its mask.
  fn request_terrain(terrain: &TerrainMaterial, textures: &mut StaticSurfaceTextures<'_>) -> StaticTerrainSlots {
    StaticTerrainSlots {
      details: UVec4::from_array(
        terrain
          .layers
          .each_ref()
          .map(|layer| textures.request(&layer.detail_texture, TextureRole::Detail)),
      ),
      normal_maps: UVec4::from_array(terrain.layers.each_ref().map(|layer| {
        textures.request(
          &layer.normal_map.texture,
          TextureRole::get_normal_map(layer.normal_map.packing),
        )
      })),
      heights: UVec4::from_array(terrain.layers.each_ref().map(|layer| textures.request_height(layer))),
      mask: textures.request(&terrain.mask_texture, TextureRole::TerrainMask),
      _pad: [0; 3],
    }
  }

  /// Builds the surface of impostors, requesting its textures.
  pub(crate) fn build_impostor(
    surface: &StaticSectorImpostorSurface,
    textures: &mut StaticSurfaceTextures<'_>,
  ) -> StaticSurface {
    let mut texture_slots: [u32; 8] = [0; 8];
    let mut flags: u32 = 0;

    if let Some(base) = &surface.base_texture {
      texture_slots[StaticSurface::BASE] = textures.request(base, TextureRole::Impostor);
      flags |= StaticSurface::HAS_BASE;
    }

    if let Some(normal) = &surface.normal_texture {
      texture_slots[StaticSurface::SKY_VISIBILITY] = textures.request(normal, TextureRole::ImpostorNormal);
      flags |= StaticSurface::HAS_SKY_VISIBILITY;
    }

    StaticSurface {
      tiling: 1.0,
      detail_scale: 1.0,
      alpha_reference: 0.0,
      slice: material_slice(Self::IMPOSTOR_MATERIAL),
      color: Self::get_surface_color(surface.id),
      flags,
      textures: texture_slots,
      terrain: StaticTerrainSlots::default(),
      distortion: 0,
      emission: 0.0,
      gloss_normal_maps: 0,
      _pad: 0,
    }
  }

  /// Returns a flat colour whose hue depends only on the surface's id, so a surface looks the same in every sector.
  fn get_surface_color(id: u16) -> Vec3 {
    let hue: f32 = (f32::from(id) * HUE_STEP) % 360.0;
    let (saturation, lightness): (f32, f32) = (0.45, 0.6);
    let reach: f32 = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f32| -> f32 {
      let turn: f32 = (offset + hue / 30.0) % 12.0;

      lightness - reach * (turn - 3.0).min(9.0 - turn).clamp(-1.0, 1.0)
    };

    Vec3::new(channel(0.0), channel(8.0), channel(4.0))
  }
}
