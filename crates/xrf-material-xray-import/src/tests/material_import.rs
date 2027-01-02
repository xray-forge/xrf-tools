//! Tests of the materials that described surfaces are read into.

use xrf_material::{
  Material, MaterialBlend, MaterialFade, MaterialNormalMap, MaterialParallax, MaterialReflection, NormalMapPacking,
  ParticleMaterial, StandardMaterial, TerrainMaterial, WaterLayers, WaterMaterial, WaterShading,
};
use xrf_vfs::XrayResolution;

use crate::descriptor::{XrayBumpMode, XrayMaterialBump, XrayMaterialBumpInput};
use crate::surface::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XraySurfaceEmission,
  XraySurfaceFade, XraySurfaceSampler, XraySurfaceTerrain, XraySurfaceTerrainLayer,
};
use crate::xray_material_import::XrayMaterialImport;

const BLENDED: XraySurfaceDraw = XraySurfaceDraw::Blended { reference: 0 };

fn of_class(class: &str, draw: XraySurfaceDraw) -> XraySurfaceDescriptor {
  XraySurfaceDescriptor {
    draw,
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Described {
        class: class.to_owned(),
        is_alpha_used: None,
        alpha_reference: None,
        is_strict_sorting: false,
      },
    )
  }
}

fn of_program(program: &str, draw: XraySurfaceDraw) -> XraySurfaceDescriptor {
  XraySurfaceDescriptor {
    draw,
    ..XraySurfaceDescriptor::opaque(
      None,
      XraySurfaceDeclaration::Scripted {
        script: String::from("shaders\\r2\\water.s"),
        function: String::from("normal"),
        program: program.to_owned(),
        is_blended: true,
        is_alpha_tested: false,
        is_depth_written: false,
        is_wallmark: false,
      },
    )
  }
}

fn create_bump(mode: XrayBumpMode, companion: &str) -> XrayMaterialBump {
  let input = |reference: &str| XrayMaterialBumpInput {
    reference: reference.to_owned(),
    resolution: XrayResolution::NoScope,
  };

  XrayMaterialBump {
    mode,
    virtual_height: 0.0,
    bump: input("crete\\crete_bump"),
    companion: input(companion),
  }
}

fn read_standard(surface: &XraySurfaceDescriptor, base: &str) -> StandardMaterial {
  match XrayMaterialImport::read(surface, Some(base)) {
    Material::Standard(material) => material,
    other => panic!("expected a standard material, got {other:?}"),
  }
}

fn read_water(surface: &XraySurfaceDescriptor, base: Option<&str>) -> WaterMaterial {
  match XrayMaterialImport::read(surface, base) {
    Material::Water(water) => water,
    other => panic!("expected water, got {other:?}"),
  }
}

fn create_terrain(draw: XraySurfaceDraw) -> XraySurfaceDescriptor {
  let layer = |reference: &str| XraySurfaceTerrainLayer {
    reference: reference.to_owned(),
    bump: format!("{reference}_bump"),
  };

  XraySurfaceDescriptor {
    terrain: Some(XraySurfaceTerrain {
      mask: String::from("terrain\\terrain_zaton_mask"),
      layers: [
        layer("detail\\detail_grnd_grass"),
        layer("detail\\detail_grnd_asphalt"),
        layer("detail\\detail_grnd_earth"),
        layer("detail\\detail_grnd_yantar"),
      ],
    }),
    detail: Some(XraySurfaceDetail {
      reference: String::from("detail\\detail_grnd_grass"),
      scale: 32.0,
      bump: None,
    }),
    ..of_class("LM_BMM_D", draw)
  }
}

#[test]
fn keeps_the_blend_and_reference_of_each_draw() {
  for (draw, blend) in [
    (XraySurfaceDraw::Opaque, MaterialBlend::Opaque),
    (
      XraySurfaceDraw::AlphaTested { reference: 51 },
      MaterialBlend::Masked { cutoff: 0.2 },
    ),
    (
      XraySurfaceDraw::Blended { reference: 255 },
      MaterialBlend::Alpha { cutoff: 1.0 },
    ),
    (
      XraySurfaceDraw::Added {
        reference: 0,
        is_weighted: true,
      },
      MaterialBlend::Additive {
        cutoff: 0.0,
        is_weighted: true,
      },
    ),
    (
      XraySurfaceDraw::Multiplied { is_doubled: true },
      MaterialBlend::Multiply { is_doubled: true },
    ),
  ] {
    assert_eq!(read_standard(&of_class("LM", draw), "crete\\crete").blend, blend);
  }

  assert_eq!(
    XrayMaterialImport::read(&of_class("LM", XraySurfaceDraw::Invisible), Some("crete\\crete")),
    Material::Invisible
  );
}

#[test]
fn takes_a_glass_shader_for_a_pane_only_with_a_glass_texture() {
  let is_glass = |shader: &str, base: &str| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      shader: Some(shader.to_owned()),
      ..of_class("LM_AREF", BLENDED)
    };

    read_standard(&surface, base).is_glass
  };

  assert!(is_glass("def_shaders\\def_trans", "glas\\glas_window_01"));
  assert!(is_glass("DEF_SHADERS\\DEF_TRANS", "Wind\\wind_frame"));
  assert!(is_glass("models\\window", "veh\\veh_glass"));
  assert!(!is_glass("def_shaders\\def_trans", "fence\\fence_wire"));
  assert!(!is_glass("def_shaders\\def_trans", "prop\\glas\\frame"));
  assert!(!is_glass("default", "glas\\glas_window_01"));
}

#[test]
fn takes_the_surfaces_own_texture_and_not_a_models_picture_for_glass() {
  let of = |texture: &str| XraySurfaceDescriptor {
    shader: Some(String::from("def_shaders\\def_trans")),
    textures: vec![texture.to_owned()],
    ..of_class("LM_AREF", BLENDED)
  };
  let pane: StandardMaterial = read_standard(&of("glas\\pane"), "models\\box.glb#image0");

  assert!(pane.is_glass);
  assert_eq!(pane.base_color_texture.as_deref(), Some("models\\box.glb#image0"));
  assert!(!read_standard(&of("wood\\planks"), "models\\glass_case.glb#image0").is_glass);
}

#[test]
fn marches_a_bump_steeply_by_its_class_and_mode_and_others_only_on_an_opaque_class() {
  let parallax = |class: &str, mode: XrayBumpMode| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      bump: Some(create_bump(mode, "crete\\crete_bump#")),
      ..of_class(class, XraySurfaceDraw::Opaque)
    };

    read_standard(&surface, "crete\\crete").parallax
  };

  assert_eq!(parallax("LM", XrayBumpMode::Parallax), Some(MaterialParallax::Steep));
  assert_eq!(
    parallax("LM_AREF", XrayBumpMode::Parallax),
    Some(MaterialParallax::Steep)
  );
  assert_eq!(parallax("LM", XrayBumpMode::Use), Some(MaterialParallax::Occlusion));
  assert_eq!(parallax("LM_AREF", XrayBumpMode::Use), None);
  assert_eq!(parallax("MODEL", XrayBumpMode::Parallax), None);
  assert_eq!(
    read_standard(&of_class("LM", XraySurfaceDraw::Opaque), "crete\\crete").parallax,
    None,
    "a surface without a bump has no height"
  );
}

#[test]
fn binds_a_bump_only_when_both_of_its_textures_are_named() {
  let normal_map = |companion: &str| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      bump: Some(create_bump(XrayBumpMode::Use, companion)),
      ..of_class("LM", XraySurfaceDraw::Opaque)
    };

    read_standard(&surface, "crete\\crete").normal_map
  };

  assert_eq!(
    normal_map("crete\\crete_bump#"),
    Some(MaterialNormalMap {
      texture: String::from("crete\\crete_bump"),
      packing: NormalMapPacking::GlossZyx,
      correction_texture: Some(String::from("crete\\crete_bump#")),
    })
  );
  assert_eq!(normal_map(""), None);
}

#[test]
fn leaves_out_a_detail_whose_scale_is_no_number() {
  let detail = |scale: f32| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      detail: Some(XraySurfaceDetail {
        reference: String::from("detail\\detail_grnd_grass"),
        scale,
        bump: None,
      }),
      ..of_class("LM", XraySurfaceDraw::Opaque)
    };

    read_standard(&surface, "crete\\crete").detail.map(|it| it.scale)
  };

  assert_eq!(detail(4.0), Some(4.0));
  assert_eq!(detail(f32::NAN), None);
}

#[test]
fn reflects_the_cube_of_an_environment_mapped_class_or_the_sky_without_one() {
  let reflection = |class: &str, environment: Option<&str>| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      environment: environment.map(str::to_owned),
      ..of_class(class, BLENDED)
    };

    read_standard(&surface, "veh\\veh_glass").reflection
  };

  assert_eq!(
    reflection("MODELEbB", Some("sky\\sky_5_cube")),
    Some(MaterialReflection::CubeMap(String::from("sky\\sky_5_cube")))
  );
  assert_eq!(reflection("MODELEbB", None), Some(MaterialReflection::Sky));
  assert_eq!(reflection("MODEL", Some("sky\\sky_5_cube")), None);
}

#[test]
fn keeps_the_lighting_model_and_what_neither_casts_a_shadow_nor_sways() {
  let material: StandardMaterial = read_standard(
    &XraySurfaceDescriptor {
      material: 2.5,
      is_shadowless: true,
      is_object_lod: true,
      ..of_class("LM", XraySurfaceDraw::Opaque)
    },
    "prop\\prop_bus",
  );

  assert_eq!(material.lighting_model, 2.5);
  assert!(material.is_shadowless);
  assert!(material.is_still);
}

// `models\selflight` fills sixteen and `models\selflightl` one, which keeps a self-lit artefact's colour.
#[test]
fn reads_the_light_and_the_fade_a_script_gives() {
  let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
    emission: Some(XraySurfaceEmission::Bright),
    fade: Some(XraySurfaceFade {
      is_facing: true,
      is_alpha_only: false,
    }),
    ..of_class("MODEL", BLENDED)
  };
  let lit: StandardMaterial = read_standard(&surface, "artifact\\artifact_electra");
  let dim: XraySurfaceDescriptor = XraySurfaceDescriptor {
    emission: Some(XraySurfaceEmission::Dim),
    ..surface
  };

  assert_eq!(lit.emission, 16.0);
  assert_eq!(
    lit.fade,
    Some(MaterialFade {
      is_facing: true,
      is_alpha_only: false
    })
  );
  assert_eq!(read_standard(&dim, "artifact\\artifact_electra").emission, 1.0);
}

#[test]
fn sorts_a_strictly_sorted_blender_and_lays_a_scripted_wall_mark_as_a_decal() {
  let mut sorted: XraySurfaceDescriptor = of_class("MODEL", BLENDED);
  let mut mark: XraySurfaceDescriptor = of_program("wmark", BLENDED);

  if let XraySurfaceDeclaration::Described { is_strict_sorting, .. } = &mut sorted.declaration {
    *is_strict_sorting = true;
  }

  if let XraySurfaceDeclaration::Scripted { is_wallmark, .. } = &mut mark.declaration {
    *is_wallmark = true;
  }

  let (sorted, mark): (StandardMaterial, StandardMaterial) = (
    read_standard(&sorted, "fx\\smoke"),
    read_standard(&mark, "wm\\wm_blood"),
  );

  assert!(sorted.is_sorted && !sorted.is_decal);
  assert!(mark.is_decal && !mark.is_sorted);
}

#[test]
fn distorts_by_the_special_passs_texture_only_where_the_surface_distorts() {
  let distortion = |is_distorting: bool| {
    let surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
      samplers: vec![XraySurfaceSampler {
        element: String::from(XraySurfaceSampler::DISTORTION_ELEMENT),
        name: String::from("s_distort"),
        texture: String::from("pfx\\pfx_dist_glass"),
      }],
      is_distorting,
      ..of_program("model_def_lq", BLENDED)
    };

    read_standard(&surface, "glas\\glas_1").distortion_texture
  };

  assert_eq!(distortion(true).as_deref(), Some("pfx\\pfx_dist_glass"));
  assert_eq!(distortion(false), None);
}

#[test]
fn a_sprite_without_a_colour_pass_keeps_its_distortion_alone() {
  let sprite = |draw: XraySurfaceDraw| {
    XrayMaterialImport::read_particle(&XraySurfaceDescriptor {
      textures: vec![String::from("pfx\\pfx_smoke"), String::from("pfx\\pfx_other")],
      samplers: vec![XraySurfaceSampler {
        element: String::from(XraySurfaceSampler::DISTORTION_ELEMENT),
        name: String::from("s_distort"),
        texture: String::from("pfx\\pfx_dist"),
      }],
      is_texture_clamped: true,
      ..of_program("particle", draw)
    })
  };
  let distorting: ParticleMaterial = ParticleMaterial {
    distortion_texture: Some(String::from("pfx\\pfx_dist")),
    is_clamped: true,
    ..ParticleMaterial::default()
  };

  assert_eq!(sprite(XraySurfaceDraw::Invisible), distorting);
  // Its reference is not read where it is laid over the scene.
  assert_eq!(
    sprite(XraySurfaceDraw::Blended { reference: 50 }),
    ParticleMaterial {
      blend: Some(MaterialBlend::Alpha { cutoff: 0.0 }),
      base_color_texture: Some(String::from("pfx\\pfx_smoke")),
      ..distorting
    }
  );
}

#[test]
fn a_bolt_without_a_colour_pass_is_added() {
  let blend = |draw: XraySurfaceDraw| XrayMaterialImport::read_thunderbolt_blend(&of_program("lightning", draw));
  let added: MaterialBlend = MaterialBlend::Additive {
    cutoff: 0.0,
    is_weighted: false,
  };

  assert_eq!(blend(XraySurfaceDraw::Invisible), added);
  assert_eq!(blend(XraySurfaceDraw::Water { is_soft: true }), added);
  assert_eq!(blend(BLENDED), MaterialBlend::Alpha { cutoff: 0.0 });
}

#[test]
fn cuts_grass_by_its_own_reference_or_by_the_deferred_one() {
  for (draw, cutoff) in [
    (XraySurfaceDraw::AlphaTested { reference: 51 }, 0.2),
    (XraySurfaceDraw::Opaque, 200.0 / 255.0),
    (BLENDED, 200.0 / 255.0),
    (XraySurfaceDraw::Invisible, 200.0 / 255.0),
  ] {
    assert_eq!(
      XrayMaterialImport::read_grass_cutoff(&of_class("DETAIL", draw)),
      cutoff,
      "{draw:?}"
    );
  }
}

#[test]
fn reads_a_terrain_with_its_heights_only_where_its_base_is_named() {
  let surface: XraySurfaceDescriptor = create_terrain(XraySurfaceDraw::Opaque);
  let Material::Terrain(terrain): Material = XrayMaterialImport::read(&surface, Some("terrain\\terrain_zaton")) else {
    panic!("a terrain class with a base is a terrain");
  };
  let TerrainMaterial {
    mask_texture,
    layers: [grass, ..],
    layer_scale,
    ..
  } = *terrain;

  assert_eq!(mask_texture, "terrain\\terrain_zaton_mask");
  assert_eq!(layer_scale, 32.0);
  assert_eq!(grass.detail_texture, "detail\\detail_grnd_grass");
  assert_eq!(
    grass.normal_map,
    MaterialNormalMap {
      texture: String::from("detail\\detail_grnd_grass_bump"),
      packing: NormalMapPacking::GlossZyx,
      correction_texture: None,
    }
  );
  assert_eq!(grass.height_texture, "detail\\detail_grnd_grass_height");
  assert!(
    matches!(XrayMaterialImport::read(&surface, None), Material::Standard(_)),
    "without a base there is no mask beside it to lay the layers by"
  );
}

#[test]
fn reads_a_waters_textures_by_their_samplers_and_its_base_from_the_entry_without_one() {
  let sampler = |element: &str, name: &str, texture: &str| XraySurfaceSampler {
    element: element.to_owned(),
    name: name.to_owned(),
    texture: texture.to_owned(),
  };
  let mut surface: XraySurfaceDescriptor = XraySurfaceDescriptor {
    samplers: vec![
      sampler(XraySurfaceSampler::BASE_ELEMENT, "s_nmap", "water\\water_normal"),
      sampler(XraySurfaceSampler::BASE_ELEMENT, "s_leaves", "water\\water_foam"),
      sampler(XraySurfaceSampler::DISTORTION_ELEMENT, "s_distort", "water\\water_dudv"),
    ],
    ..of_program("water_soft", XraySurfaceDraw::Water { is_soft: true })
  };

  assert_eq!(
    read_water(&surface, Some("water\\water_water")),
    WaterMaterial {
      base_color_texture: Some(String::from("water\\water_water")),
      normal_map_texture: Some(String::from("water\\water_normal")),
      foam_texture: Some(String::from("water\\water_foam")),
      distortion_texture: Some(String::from("water\\water_dudv")),
      is_soft: true,
      shading: WaterShading::Fresnel,
    }
  );

  surface.samplers.push(sampler(
    XraySurfaceSampler::BASE_ELEMENT,
    "s_base",
    "water\\water_ryaska",
  ));

  assert_eq!(
    read_water(&surface, Some("water\\water_water"))
      .base_color_texture
      .as_deref(),
    Some("water\\water_ryaska")
  );
}

#[test]
fn layers_a_water_by_the_program_of_the_extended_engine() {
  let shading = |program: &str| {
    read_water(
      &of_program(program, XraySurfaceDraw::Water { is_soft: true }),
      Some("water\\water_water"),
    )
    .shading
  };
  let layered = |is_shining: bool, is_transparent: bool, is_foamed: bool| {
    WaterShading::Layered(WaterLayers {
      is_reflecting: is_shining,
      is_specular: is_shining,
      is_transparent,
      is_foamed,
    })
  };

  assert_eq!(shading("water_regular"), layered(true, false, false));
  assert_eq!(shading("water_ryaska"), layered(true, true, false));
  assert_eq!(shading("water_studen"), layered(true, false, true));
  assert_eq!(shading("water_underground"), layered(false, false, false));
  assert_eq!(shading("water_soft"), WaterShading::Fresnel);
}
