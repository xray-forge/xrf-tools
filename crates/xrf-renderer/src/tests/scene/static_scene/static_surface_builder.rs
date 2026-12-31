use std::sync::Arc;

use xrf_material::{
  XrayBumpMode, XrayMaterialBump, XrayMaterialBumpInput, XraySurfaceDeclaration, XraySurfaceDescriptor,
  XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission, XraySurfaceFade, XraySurfaceTerrain,
  XraySurfaceTerrainLayer,
};
use xrf_renderer_contract::RenderAssetSource;
use xrf_vfs::XrayResolution;
use xrf_visual::SectorSurface;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::build::static_surface_builder::StaticSurfaceBuilder;
use crate::scene::static_scene::surface::build::static_surface_plan::StaticSurfacePlan;
use crate::scene::static_scene::surface::build::static_surface_request::StaticSurfaceRequest;
use crate::scene::static_scene::surface::static_surface::StaticSurface;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;
use crate::scene::static_scene::surface::static_surfaces::StaticSurfaces;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

fn create_surface(texture: &str) -> SectorSurface {
  SectorSurface {
    shader_id: 1,
    shader_name: None,
    texture_name: Some(texture.to_string()),
    hemi: None,
  }
}

fn create_descriptor(shader: &str, class: &str, draw: XraySurfaceDraw) -> XraySurfaceDescriptor {
  XraySurfaceDescriptor {
    shader: Some(shader.to_string()),
    draw,
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Described {
        class: class.to_string(),
        is_alpha_used: None,
        alpha_reference: None,
        is_strict_sorting: false,
      },
    )
  }
}

fn create_bump(mode: XrayBumpMode) -> XrayMaterialBump {
  let input = |reference: &str| XrayMaterialBumpInput {
    reference: reference.to_string(),
    resolution: XrayResolution::NoScope,
  };

  XrayMaterialBump {
    mode,
    virtual_height: 0.0,
    bump: input("crete\\crete_bump"),
    companion: input("crete\\crete_bump#"),
  }
}

fn build(cases: &[(SectorSurface, XraySurfaceDescriptor)]) -> Vec<(u32, StaticClass)> {
  cases
    .iter()
    .map(|(surface, descriptor)| {
      let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(surface, Some(descriptor)).unwrap();

      (plan.flags, plan.class)
    })
    .collect()
}

fn build_typed(cases: &[(SectorSurface, XraySurfaceDescriptor)]) -> Vec<(u32, StaticClass, StaticMaterialType)> {
  cases
    .iter()
    .map(|(surface, descriptor)| {
      let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(surface, Some(descriptor)).unwrap();

      (plan.flags, plan.class, plan.material_type)
    })
    .collect()
}

#[test]
fn takes_a_blended_glass_shader_for_glass_only_on_a_panes_base() {
  let glass = || {
    create_descriptor(
      "def_shaders\\def_trans",
      "LM_AREF",
      XraySurfaceDraw::Blended { reference: 0 },
    )
  };
  let built: Vec<(u32, StaticClass)> = build(&[
    (create_surface("glas\\glas_window_01"), glass()),
    (create_surface("wind\\wind_frame"), glass()),
    (create_surface("fence\\fence_wire"), glass()),
  ]);

  assert!(
    built[0].0 & StaticSurface::IS_GLASS != 0,
    "a base in the glass directory"
  );
  assert!(
    built[1].0 & StaticSurface::IS_GLASS != 0,
    "a base in the window directory"
  );
  assert!(
    built[2].0 & StaticSurface::IS_GLASS == 0,
    "wire shares the shader but is no pane"
  );
  assert!(built.iter().all(|(_, class)| *class == StaticClass::Translucent));
}

#[test]
fn takes_the_material_and_not_the_picture_of_a_model_for_glass() {
  let of = |texture: &str| XraySurfaceDescriptor {
    textures: vec![texture.to_owned()],
    ..create_descriptor(
      "def_shaders\\def_trans",
      "LM_AREF",
      XraySurfaceDraw::Blended { reference: 0 },
    )
  };
  let built: Vec<(u32, StaticClass)> = build(&[
    (create_surface("models\\box.glb#image0"), of("glas\\pane")),
    (create_surface("models\\glass_case.glb#image0"), of("wood\\planks")),
  ]);

  assert_ne!(built[0].0 & StaticSurface::IS_GLASS, 0);
  assert_eq!(built[1].0 & StaticSurface::IS_GLASS, 0);
}

#[test]
fn marches_a_steep_bump_by_its_class_and_a_plain_one_only_on_an_opaque_class() {
  let bumped = |class: &str, mode: XrayBumpMode| XraySurfaceDescriptor {
    bump: Some(create_bump(mode)),
    ..create_descriptor("default", class, XraySurfaceDraw::Opaque)
  };
  let built: Vec<(u32, StaticClass)> = build(&[
    (create_surface("crete\\crete"), bumped("LM", XrayBumpMode::Parallax)),
    (create_surface("crete\\crete"), bumped("LM", XrayBumpMode::Use)),
    (create_surface("crete\\crete"), bumped("LM_AREF", XrayBumpMode::Use)),
    (create_surface("crete\\crete"), bumped("MODEL", XrayBumpMode::Parallax)),
  ]);
  let marks = |flags: u32| {
    (
      flags & StaticSurface::IS_STEEP != 0,
      flags & StaticSurface::IS_RELIEF_BUMPED != 0,
    )
  };

  assert!(
    built.iter().all(|(flags, _)| flags & StaticSurface::HAS_BUMP != 0),
    "a bump pair binds"
  );
  assert_eq!(
    marks(built[0].0),
    (true, false),
    "parallax on a level class is the engines' steep march"
  );
  assert_eq!(
    marks(built[1].0),
    (false, true),
    "a plain bump on an opaque level class is relief-bumped"
  );
  assert_eq!(
    marks(built[2].0),
    (false, false),
    "an alpha-tested class takes no relief"
  );
  assert_eq!(
    marks(built[3].0),
    (false, false),
    "no engine compiles steep parallax for a model class"
  );
}

#[test]
fn draws_a_marched_surface_by_the_parallax_material_type_alone() {
  let bumped = |class: &str, mode: XrayBumpMode, draw: XraySurfaceDraw| XraySurfaceDescriptor {
    bump: Some(create_bump(mode)),
    ..create_descriptor("default", class, draw)
  };
  let built: Vec<(u32, StaticClass, StaticMaterialType)> = build_typed(&[
    (
      create_surface("crete\\crete"),
      bumped("LM", XrayBumpMode::Parallax, XraySurfaceDraw::Opaque),
    ),
    (
      create_surface("crete\\crete"),
      bumped("LM", XrayBumpMode::Use, XraySurfaceDraw::Opaque),
    ),
    (
      create_surface("crete\\crete"),
      bumped("LM_AREF", XrayBumpMode::Use, XraySurfaceDraw::Opaque),
    ),
    (
      create_surface("crete\\crete"),
      bumped("MODEL", XrayBumpMode::Parallax, XraySurfaceDraw::Opaque),
    ),
    (
      create_surface("crete\\crete"),
      bumped("LM", XrayBumpMode::Parallax, XraySurfaceDraw::Blended { reference: 0 }),
    ),
  ]);
  let types: Vec<StaticMaterialType> = built.iter().map(|(_, _, material_type)| *material_type).collect();

  assert_eq!(
    types,
    [
      StaticMaterialType::Parallax,
      StaticMaterialType::Parallax,
      StaticMaterialType::Standard,
      StaticMaterialType::Standard,
      StaticMaterialType::Standard,
    ],
    "a steep or relief-bumped deferred surface marches; a flat or translucent one does not"
  );
}

#[test]
fn tests_a_translucent_surface_by_its_own_reference_and_lays_a_wall_mark_as_one() {
  let wallmark: XraySurfaceDescriptor = XraySurfaceDescriptor {
    shader: Some("effects\\wallmark".to_string()),
    draw: XraySurfaceDraw::Blended { reference: 0 },
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Scripted {
        script: "gamedata\\shaders\\r1\\effects_wallmark.s".to_string(),
        function: "normal".to_string(),
        program: "wmark".to_string(),
        is_blended: true,
        is_alpha_tested: false,
        is_depth_written: false,
        is_wallmark: true,
      },
    )
  };
  let built: Vec<(u32, StaticClass)> = build(&[
    (
      create_surface("fx\\fx_smoke"),
      create_descriptor("models\\model", "MODEL", XraySurfaceDraw::Blended { reference: 0 }),
    ),
    (
      create_surface("fx\\fx_smoke"),
      create_descriptor("models\\model", "MODEL", XraySurfaceDraw::Blended { reference: 16 }),
    ),
    (
      create_surface("trees\\trees_leaves"),
      create_descriptor("default", "LM_AREF", XraySurfaceDraw::AlphaTested { reference: 200 }),
    ),
    (create_surface("wm\\wm_blood"), wallmark),
  ]);

  assert!(
    built[0].0 & StaticSurface::IS_CUT_OUT == 0,
    "a blend with no reference blends every texel"
  );
  assert!(
    built[1].0 & StaticSurface::IS_CUT_OUT != 0,
    "a blend with a reference tests it"
  );
  assert_eq!(built[2], (built[2].0 | StaticSurface::IS_CUT_OUT, StaticClass::CutOut));
  assert_eq!(built[3].1, StaticClass::Wallmark);
}

#[test]
fn draws_a_terrain_by_its_own_material_type_only_where_its_base_is_named() {
  let layer = |reference: &str| XraySurfaceTerrainLayer {
    reference: reference.to_string(),
    bump: format!("{reference}_bump"),
  };
  let terrain: XraySurfaceDescriptor = XraySurfaceDescriptor {
    terrain: Some(XraySurfaceTerrain {
      mask: String::from("terrain\\terrain_zaton_mask"),
      layers: [
        layer("detail\\detail_grnd_grass"),
        layer("detail\\detail_grnd_asphalt"),
        layer("detail\\detail_grnd_earth"),
        layer("detail\\detail_grnd_yantar"),
      ],
    }),
    ..create_descriptor("levels\\zaton_earth", "LM_BMM_D", XraySurfaceDraw::Opaque)
  };
  let unnamed: SectorSurface = SectorSurface {
    texture_name: None,
    ..create_surface("terrain\\terrain_zaton")
  };
  let built: Vec<(u32, StaticClass, StaticMaterialType)> = build_typed(&[
    (create_surface("terrain\\terrain_zaton"), terrain.clone()),
    (unnamed, terrain),
  ]);

  assert_eq!(
    built[0],
    (
      built[0].0 | StaticSurface::IS_TERRAIN,
      StaticClass::Opaque,
      StaticMaterialType::Terrain
    ),
    "a terrain's own pipeline shades it"
  );
  assert_eq!(
    (built[1].0 & StaticSurface::IS_TERRAIN, built[1].1, built[1].2),
    (0, StaticClass::Opaque, StaticMaterialType::Standard),
    "without a base there is no mask beside it to lay the details by"
  );
}

#[test]
fn lights_a_blended_level_surface_by_the_lightmap_its_entry_names() {
  let lit = |draw: XraySurfaceDraw| XraySurfaceDescriptor {
    textures: vec![String::from("fx\\fx_smoke"), String::from("lmap#3_1")],
    detail: Some(XraySurfaceDetail {
      reference: String::from("detail\\detail_grnd_grass"),
      scale: 4.0,
      bump: None,
    }),
    ..create_descriptor("default", "LM_AREF", draw)
  };
  let surface: SectorSurface = create_surface("fx\\fx_smoke");
  let blended: XraySurfaceDescriptor = lit(XraySurfaceDraw::Blended { reference: 0 });
  let added: XraySurfaceDescriptor = lit(XraySurfaceDraw::Added {
    reference: 0,
    is_weighted: false,
  });
  let blended: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&surface, Some(&blended)).unwrap();
  let added: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&surface, Some(&added)).unwrap();

  assert_eq!(blended.lightmap, Some("lmap#3_1"));
  assert!(blended.flags & StaticSurface::HAS_LIGHTMAP != 0);
  assert_eq!(
    blended.slots[StaticSurface::LIGHTMAP],
    None,
    "the lightmap takes the detail's slot, so no detail is asked for"
  );
  assert_eq!(added.lightmap, None, "an added surface is lit by nothing of its own");
  assert!(added.flags & StaticSurface::HAS_LIGHTMAP == 0);
}

#[test]
fn names_each_texture_at_its_slot_with_the_role_it_is_asked_for_as() {
  let surface: SectorSurface = SectorSurface {
    hemi: Some(String::from("lmap#3_2")),
    ..create_surface("crete\\crete")
  };
  let descriptor: XraySurfaceDescriptor = XraySurfaceDescriptor {
    bump: Some(create_bump(XrayBumpMode::Use)),
    ..create_descriptor("default", "LM", XraySurfaceDraw::Opaque)
  };
  let plan: StaticSurfacePlan<'_> = StaticSurfaceBuilder::plan(&surface, Some(&descriptor)).unwrap();

  assert_eq!(
    plan.slots[StaticSurface::BASE],
    Some(("crete\\crete", TextureRole::Base))
  );
  assert_eq!(plan.slots[StaticSurface::DETAIL], None);
  assert_eq!(
    plan.slots[StaticSurface::BUMP],
    Some(("crete\\crete_bump", TextureRole::Bump))
  );
  assert_eq!(
    plan.slots[StaticSurface::BUMP_COMPANION],
    Some(("crete\\crete_bump#", TextureRole::BumpCompanion))
  );
  assert_eq!(plan.slots[StaticSurface::HEMI], Some(("lmap#3_2", TextureRole::Hemi)));
}

// `models\selflight` fills sixteen and `models\selflightl` one, which keeps a self-lit artefact's colour; a normally
// lit surface fills none.
#[test]
fn fills_a_self_lit_surface_with_its_own_emission() {
  let surface: SectorSurface = create_surface("artifact\\artifact_electra");
  let emitting = |emission: Option<XraySurfaceEmission>| XraySurfaceDescriptor {
    emission,
    ..create_descriptor("models\\selflight", "LM", XraySurfaceDraw::Opaque)
  };
  let emissions: Vec<f32> = [Some(XraySurfaceEmission::Bright), Some(XraySurfaceEmission::Dim), None]
    .into_iter()
    .map(|emission| {
      StaticSurfaceBuilder::plan(&surface, Some(&emitting(emission)))
        .unwrap()
        .emission
    })
    .collect();

  assert_eq!(emissions, [16.0, 1.0, 0.0]);
}

fn create_faded(fade: Option<XraySurfaceFade>, draw: XraySurfaceDraw) -> XraySurfaceDescriptor {
  XraySurfaceDescriptor {
    draw,
    fade,
    ..create_descriptor("models\\xdistort", "MODEL", draw)
  }
}

// `models\xdistortcolor*` draws its texel unlit by the rim's fade, `model_distort_inv` by the fade facing the eye, and
// `models\xdistort` its faded alpha as grey. A surface not faded or not translucent has none of it.
#[test]
fn fades_a_distortion_models_colour_pass_unlit() {
  let blended: XraySurfaceDraw = XraySurfaceDraw::Blended { reference: 0 };
  let rim: XraySurfaceFade = XraySurfaceFade {
    is_facing: false,
    is_alpha_only: false,
  };
  let facing: XraySurfaceFade = XraySurfaceFade { is_facing: true, ..rim };
  let alpha_only: XraySurfaceFade = XraySurfaceFade {
    is_alpha_only: true,
    ..rim
  };
  let built: Vec<u32> = build(&[
    (
      create_surface("artifact\\artifact_anim_dist"),
      create_faded(Some(rim), blended),
    ),
    (
      create_surface("artifact\\artifact_anim_dist"),
      create_faded(Some(facing), blended),
    ),
    (
      create_surface("artifact\\artifact_anim_dist"),
      create_faded(Some(alpha_only), blended),
    ),
    (
      create_surface("artifact\\artifact_anim_dist"),
      create_faded(None, blended),
    ),
    (
      create_surface("artifact\\artifact_anim_dist"),
      create_faded(Some(rim), XraySurfaceDraw::Opaque),
    ),
  ])
  .into_iter()
  .map(|(flags, _)| flags & (StaticSurface::IS_FADED | StaticSurface::IS_FADED_FACING | StaticSurface::IS_FADED_ALPHA))
  .collect();

  assert_eq!(
    built,
    [
      StaticSurface::IS_FADED,
      StaticSurface::IS_FADED | StaticSurface::IS_FADED_FACING,
      StaticSurface::IS_FADED | StaticSurface::IS_FADED_ALPHA,
      0,
      0
    ]
  );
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
  let draws: [XraySurfaceDraw; 6] = [
    XraySurfaceDraw::Opaque,
    XraySurfaceDraw::AlphaTested { reference: 100 },
    XraySurfaceDraw::Blended { reference: 0 },
    XraySurfaceDraw::Added {
      reference: 0,
      is_weighted: true,
    },
    XraySurfaceDraw::Water { is_soft: true },
    XraySurfaceDraw::Invisible,
  ];

  for (entry, draw) in draws.into_iter().enumerate() {
    let asked: SectorSurface = SectorSurface {
      shader_id: entry as u16,
      ..create_surface("glas\\glas_window")
    };
    let descriptor: XraySurfaceDescriptor = create_descriptor("effects\\glass", "BmmD", draw);
    let resolved: Option<StaticSurfaceUse> = surfaces.resolve_level(
      StaticSurfaceRequest {
        surface: &asked,
        descriptor: Some(&descriptor),
      },
      &mut textures,
      &source,
    );
    let row: u32 = resolved.map_or(0, |it| it.surface);

    assert_eq!(
      format!("{:?}", StaticSurfaceUse::plan(row, &asked, Some(&descriptor))),
      format!("{resolved:?}"),
      "{draw:?}"
    );
  }
}
