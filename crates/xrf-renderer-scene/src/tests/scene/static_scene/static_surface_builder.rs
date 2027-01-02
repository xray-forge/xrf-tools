use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_material::{
  Material, MaterialBlend, MaterialDetail, MaterialFade, MaterialNormalMap, MaterialParallax, NormalMapPacking,
  StandardMaterial, TerrainMaterial, TerrainMaterialLayer, WaterLayers, WaterMaterial, WaterShading,
};
use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderAssetSource;

use crate::fixtures::test_context::create_test_context;
use crate::fixtures::test_source::EmptySource;
use crate::fixtures::test_workers::create_workers;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::surface::build::static_surface_plan::StaticSurfacePlan;
use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::build::static_surface_textures::StaticSurfaceTextures;
use crate::scene::static_scene::surface::build::static_water_surface_builder::StaticWaterSurfaceBuilder;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;

const ALPHA: MaterialBlend = MaterialBlend::Alpha { cutoff: 0.0 };

fn ask(material: &Material) -> StaticSurfaceRequest<'_> {
  StaticSurfaceRequest {
    id: 1,
    material,
    sky_visibility: None,
    lightmap: None,
  }
}

fn with_blend(blend: MaterialBlend) -> StandardMaterial {
  StandardMaterial {
    blend,
    base_color_texture: Some(String::from("crate")),
    ..StandardMaterial::DEFAULT
  }
}

fn create_normal_map() -> MaterialNormalMap {
  MaterialNormalMap {
    texture: String::from("crate_normal"),
    packing: NormalMapPacking::GlossZyx,
    correction_texture: Some(String::from("crate_height")),
  }
}

fn create_detail() -> MaterialDetail {
  MaterialDetail {
    texture: String::from("grain"),
    scale: 4.0,
    normal_map: Some(MaterialNormalMap {
      texture: String::from("grain_normal"),
      packing: NormalMapPacking::GlossZyx,
      correction_texture: Some(String::from("grain_height")),
    }),
  }
}

fn create_terrain() -> TerrainMaterial {
  TerrainMaterial {
    base_color_texture: String::from("ground"),
    mask_texture: String::from("ground_mask"),
    layers: ["grass", "asphalt", "earth", "sand"].map(|name| TerrainMaterialLayer {
      detail_texture: name.to_owned(),
      normal_map: MaterialNormalMap {
        texture: format!("{name}_normal"),
        ..MaterialNormalMap::default()
      },
      height_texture: format!("{name}_height"),
    }),
    layer_scale: 8.0,
    lighting_model: 0.0,
  }
}

fn get_flags(material: StandardMaterial) -> u32 {
  StaticSurfaceBuilder::plan(&ask(&Material::Standard(material)))
    .unwrap()
    .flags
}

#[test]
fn draws_glass_only_where_a_pane_is_laid_by_its_alpha() {
  let is_glass = |blend: MaterialBlend| {
    let flags: u32 = get_flags(StandardMaterial {
      is_glass: true,
      ..with_blend(blend)
    });

    flags & StaticSurface::IS_GLASS != 0
  };

  assert!(is_glass(ALPHA));
  assert!(!is_glass(MaterialBlend::Opaque));
  assert!(!is_glass(MaterialBlend::Additive {
    cutoff: 0.0,
    is_weighted: false
  }));
}

#[test]
fn marches_a_surface_by_the_parallax_material_type_only_where_it_is_deferred_and_has_a_height() {
  let plan = |blend: MaterialBlend, parallax: Option<MaterialParallax>, normal_map: Option<MaterialNormalMap>| {
    let material: Material = Material::Standard(StandardMaterial {
      normal_map,
      parallax,
      ..with_blend(blend)
    });
    let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&ask(&material)).unwrap();

    (
      plan.flags & (StaticSurface::IS_STEEP | StaticSurface::HAS_PARALLAX_OCCLUSION),
      plan.material_type,
    )
  };
  let (steep, occlusion) = (Some(MaterialParallax::Steep), Some(MaterialParallax::Occlusion));

  assert_eq!(
    plan(MaterialBlend::Opaque, steep, Some(create_normal_map())),
    (StaticSurface::IS_STEEP, StaticMaterialType::Parallax)
  );
  assert_eq!(
    plan(MaterialBlend::Opaque, occlusion, Some(create_normal_map())),
    (StaticSurface::HAS_PARALLAX_OCCLUSION, StaticMaterialType::Parallax)
  );
  assert_eq!(
    plan(MaterialBlend::Opaque, None, Some(create_normal_map())),
    (0, StaticMaterialType::Standard)
  );
  assert_eq!(
    plan(MaterialBlend::Opaque, steep, None),
    (0, StaticMaterialType::Standard),
    "the height is in the normal map's correction"
  );
  assert_eq!(
    plan(ALPHA, steep, Some(create_normal_map())).1,
    StaticMaterialType::Standard,
    "a translucent surface is never marched"
  );
}

#[test]
fn tests_a_translucent_surface_by_its_own_cutoff_and_classes_it_by_how_it_is_laid() {
  let plan = |material: StandardMaterial| {
    let material: Material = Material::Standard(material);
    let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&ask(&material)).unwrap();

    (
      plan.flags & StaticSurface::IS_CUT_OUT != 0,
      plan.alpha_reference,
      plan.class,
    )
  };

  assert_eq!(
    plan(with_blend(ALPHA)),
    (false, 0.0, StaticClass::Translucent),
    "a blend with no cutoff blends every texel"
  );
  assert_eq!(
    plan(with_blend(MaterialBlend::Alpha { cutoff: 0.25 })),
    (true, 0.25, StaticClass::Translucent)
  );
  assert_eq!(
    plan(with_blend(MaterialBlend::Masked { cutoff: 0.5 })),
    (true, 0.5, StaticClass::CutOut)
  );
  assert_eq!(
    plan(StandardMaterial {
      is_decal: true,
      ..with_blend(ALPHA)
    })
    .2,
    StaticClass::Wallmark
  );
  assert_eq!(
    plan(StandardMaterial {
      is_sorted: true,
      ..with_blend(ALPHA)
    })
    .2,
    StaticClass::Sorted
  );
  assert_eq!(
    plan(StandardMaterial {
      is_sorted: true,
      ..with_blend(MaterialBlend::Opaque)
    })
    .2,
    StaticClass::Opaque,
    "only a translucent surface needs an order"
  );
}

#[test]
fn draws_a_terrain_by_its_own_material_type_and_its_layers() {
  let terrain: Material = Material::from(create_terrain());
  let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&StaticSurfaceRequest {
    sky_visibility: Some("sky"),
    ..ask(&terrain)
  })
  .unwrap();

  assert_eq!(
    plan.flags,
    StaticSurface::HAS_BASE | StaticSurface::HAS_SKY_VISIBILITY | StaticSurface::IS_TERRAIN
  );
  assert_eq!(
    plan.slots[StaticSurface::SKY_VISIBILITY],
    Some(("sky", TextureRole::SkyVisibility))
  );
  assert_eq!(
    (plan.class, plan.material_type),
    (StaticClass::Opaque, StaticMaterialType::Terrain)
  );
  assert_eq!(
    plan.slots[StaticSurface::BASE],
    Some(("ground", TextureRole::TerrainBase))
  );
  assert_eq!(plan.detail_scale, 8.0);
  assert!(plan.terrain.is_some());
}

#[test]
fn lights_a_surface_laid_by_its_alpha_by_its_lightmap_in_the_details_slot() {
  let plan = |blend: MaterialBlend| {
    let material: Material = Material::Standard(StandardMaterial {
      detail: Some(create_detail()),
      ..with_blend(blend)
    });
    let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&StaticSurfaceRequest {
      lightmap: Some("light"),
      ..ask(&material)
    })
    .unwrap();

    (
      plan.slots[StaticSurface::LIGHTMAP].map(|(name, role)| (name.to_owned(), role)),
      plan.flags & (StaticSurface::HAS_LIGHTMAP | StaticSurface::HAS_DETAIL),
    )
  };

  assert_eq!(
    plan(ALPHA),
    (
      Some((String::from("light"), TextureRole::SkyVisibility)),
      StaticSurface::HAS_LIGHTMAP
    )
  );
  assert_eq!(
    plan(MaterialBlend::Additive {
      cutoff: 0.0,
      is_weighted: false
    }),
    (
      Some((String::from("grain"), TextureRole::Detail)),
      StaticSurface::HAS_DETAIL
    ),
    "an added surface is lit by nothing of its own"
  );
}

#[test]
fn names_each_texture_at_its_slot_with_the_role_it_is_asked_for_as() {
  let material: Material = Material::Standard(StandardMaterial {
    detail: Some(create_detail()),
    normal_map: Some(create_normal_map()),
    ..with_blend(MaterialBlend::Opaque)
  });
  let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&StaticSurfaceRequest {
    sky_visibility: Some("sky"),
    ..ask(&material)
  })
  .unwrap();

  assert_eq!(
    plan.slots,
    [
      Some(("crate", TextureRole::Base)),
      Some(("grain", TextureRole::Detail)),
      Some(("crate_normal", TextureRole::GlossNormalMap)),
      Some(("crate_height", TextureRole::NormalCorrection)),
      Some(("grain_normal", TextureRole::GlossNormalMap)),
      Some(("grain_height", TextureRole::NormalCorrection)),
      Some(("sky", TextureRole::SkyVisibility)),
    ]
  );
}

#[test]
fn marks_each_normal_map_that_is_packed_with_its_gloss() {
  let plain = || MaterialNormalMap {
    texture: String::from("plain_normal"),
    ..MaterialNormalMap::default()
  };
  let standard: Material = Material::Standard(StandardMaterial {
    detail: Some(create_detail()),
    normal_map: Some(plain()),
    parallax: Some(MaterialParallax::Steep),
    ..with_blend(MaterialBlend::Opaque)
  });
  let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&ask(&standard)).unwrap();

  assert_eq!(plan.gloss_normal_maps, 0b10, "the detail's alone");
  assert_eq!(
    plan.slots[StaticSurface::NORMAL_MAP],
    Some(("plain_normal", TextureRole::NormalMap))
  );
  assert_eq!(plan.slots[StaticSurface::NORMAL_CORRECTION], None);
  assert_eq!(plan.flags & StaticSurface::IS_STEEP, 0, "a map alone brings no height");

  let mut terrain: TerrainMaterial = create_terrain();

  terrain.layers[2].normal_map = create_normal_map();

  let terrain: Material = Material::from(terrain);

  assert_eq!(
    StaticSurfaceBuilder::plan(&ask(&terrain)).unwrap().gloss_normal_maps,
    0b100
  );
}

#[test]
fn adds_a_details_normals_only_to_a_surface_with_its_own() {
  let has_detail_normals = |normal_map: Option<MaterialNormalMap>| {
    let flags: u32 = get_flags(StandardMaterial {
      detail: Some(create_detail()),
      normal_map,
      ..with_blend(MaterialBlend::Opaque)
    });

    flags & StaticSurface::HAS_DETAIL_NORMAL_MAP != 0
  };

  assert!(has_detail_normals(Some(create_normal_map())));
  assert!(!has_detail_normals(None));
}

#[test]
fn fades_only_a_translucent_surface() {
  let rim: MaterialFade = MaterialFade::default();
  let fade = |fade: Option<MaterialFade>, blend: MaterialBlend| {
    let flags: u32 = get_flags(StandardMaterial {
      fade,
      ..with_blend(blend)
    });

    flags & (StaticSurface::IS_FADED | StaticSurface::IS_FADED_FACING | StaticSurface::IS_FADED_ALPHA)
  };

  assert_eq!(fade(Some(rim), ALPHA), StaticSurface::IS_FADED);
  assert_eq!(
    fade(Some(MaterialFade { is_facing: true, ..rim }), ALPHA),
    StaticSurface::IS_FADED | StaticSurface::IS_FADED_FACING
  );
  assert_eq!(
    fade(
      Some(MaterialFade {
        is_alpha_only: true,
        ..rim
      }),
      ALPHA
    ),
    StaticSurface::IS_FADED | StaticSurface::IS_FADED_ALPHA
  );
  assert_eq!(fade(None, ALPHA), 0);
  assert_eq!(fade(Some(rim), MaterialBlend::Opaque), 0);
}

#[test]
fn draws_a_water_by_its_shading_and_the_textures_it_names() {
  let Some(context) = create_test_context("to request textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut get_flags = |water: WaterMaterial| -> u32 {
    StaticWaterSurfaceBuilder::build(
      &water,
      &mut StaticSurfaceTextures {
        cache: &mut cache,
        source: &source,
        sampled: &mut BTreeSet::new(),
        is_streamed: true,
      },
      Vec3::ZERO,
    )
    .flags
  };

  assert_eq!(get_flags(WaterMaterial::default()), 0);
  assert_eq!(
    get_flags(WaterMaterial {
      base_color_texture: Some(String::from("pond")),
      foam_texture: Some(String::from("foam")),
      is_soft: true,
      ..WaterMaterial::default()
    }),
    StaticSurface::HAS_BASE | StaticSurface::HAS_FOAM | StaticSurface::IS_SOFT_WATER
  );

  for (layers, flag) in [
    (WaterLayers::default(), 0),
    (
      WaterLayers {
        is_reflecting: true,
        ..WaterLayers::default()
      },
      StaticSurface::IS_REFLECTING,
    ),
    (
      WaterLayers {
        is_specular: true,
        ..WaterLayers::default()
      },
      StaticSurface::IS_SPECULAR,
    ),
    (
      WaterLayers {
        is_transparent: true,
        ..WaterLayers::default()
      },
      StaticSurface::IS_TRANSPARENT,
    ),
    (
      WaterLayers {
        is_foamed: true,
        ..WaterLayers::default()
      },
      StaticSurface::IS_FOAMED,
    ),
  ] {
    assert_eq!(
      get_flags(WaterMaterial {
        shading: WaterShading::Layered(layers),
        ..WaterMaterial::default()
      }),
      StaticSurface::IS_LAYERED_WATER | flag,
      "{layers:?}"
    );
  }
}

// A sector's records are built from the plan on a loader thread, and the scene resolves the surface itself later. Were
// they to differ, the surface would be drawn in one batch and lit as another's.
#[test]
fn plans_the_use_of_a_surface_as_the_scene_resolves_it() {
  let Some(context) = create_test_context("to resolve surfaces on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut surfaces: StaticSurfaces = StaticSurfaces::new(&context.device);
  let materials: [Material; 8] = [
    Material::Standard(with_blend(MaterialBlend::Opaque)),
    Material::Standard(with_blend(MaterialBlend::Masked { cutoff: 0.4 })),
    Material::Standard(with_blend(ALPHA)),
    Material::Standard(with_blend(MaterialBlend::Additive {
      cutoff: 0.0,
      is_weighted: true,
    })),
    Material::Standard(StandardMaterial {
      normal_map: Some(create_normal_map()),
      parallax: Some(MaterialParallax::Steep),
      ..with_blend(MaterialBlend::Opaque)
    }),
    Material::from(create_terrain()),
    Material::Water(WaterMaterial::default()),
    Material::Invisible,
  ];

  for (index, material) in materials.iter().enumerate() {
    let request: StaticSurfaceRequest<'_> = StaticSurfaceRequest {
      id: index as u16,
      ..ask(material)
    };
    let resolved: Option<StaticSurfaceUse> = surfaces.resolve_level(&request, &mut textures, &source);
    let row: u32 = resolved.map_or(0, |it| it.surface);

    assert_eq!(
      format!("{:?}", StaticSurfaceUse::plan(row, &request)),
      format!("{resolved:?}"),
      "{material:?}"
    );
  }
}
