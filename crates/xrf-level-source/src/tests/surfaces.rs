//! Shader table resolution, which decides foliage cutout and ground detail.

use xray_level::LevelFile;
use xray_shaders::fixtures::ShaderBlenderFixture;
use xray_thm::{ThmBumpMode, ThmTextureFlag};
use xrf_material_xray_import::fixtures::{FixtureTree, ThmFixture};
use xrf_material_xray_import::{
  XraySurfaceDeclaration, XraySurfaceDescriptor, XraySurfaceDetail, XraySurfaceDraw, XrayTextureScope,
};

use crate::fixtures::{mount_search, new_level};
use crate::parts::LevelSurfacesPart;

const CUT_OUT: XraySurfaceDraw = XraySurfaceDraw::AlphaTested {
  reference: XraySurfaceDraw::DEFERRED_ALPHA_REFERENCE,
};

fn new_resolved(tree: &FixtureTree, level: &LevelFile) -> Vec<XraySurfaceDescriptor> {
  LevelSurfacesPart::resolve(level, &mount_search(tree), &XrayTextureScope::shared())
}

#[test]
fn a_level_takes_its_cut_out_and_its_opaque_surfaces_from_the_library() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_classes").with_shader_library(&[
    ShaderBlenderFixture::tree("levels\\tree").with_alpha_channel(true),
    ShaderBlenderFixture::level_aref("levels\\aref"),
    ShaderBlenderFixture::of(xray_shaders::ShaderBlenderClass::DEFAULT, "levels\\solid"),
  ]);

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(
    &tree,
    &new_level(&[
      "levels\\tree/veg\\veg_leaves",
      "levels\\aref/veg\\veg_grass",
      "levels\\solid/prop\\prop_wall",
    ]),
  );

  // The two classes a marsh is mostly made of; drawn opaque, its reeds would be solid cards.
  assert_eq!(surfaces[0].draw, CUT_OUT);
  assert_eq!(surfaces[1].draw, CUT_OUT);
  assert_eq!(surfaces[2].draw, XraySurfaceDraw::Opaque);
}

// A shader id indexes the answers, so an unresolved row keeps its place.
#[test]
fn every_row_of_the_table_is_answered_for_in_place() {
  let tree: FixtureTree =
    FixtureTree::new("level_surfaces_shared").with_shader_library(&[ShaderBlenderFixture::level_aref("levels\\aref")]);

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(
    &tree,
    &new_level(&[
      "",
      "levels\\aref/veg\\veg_grass",
      "no_delimiter",
      "levels\\aref/veg\\veg_reed",
    ]),
  );

  assert_eq!(surfaces.len(), 4, "one answer per table row, not per shader name");
  assert_eq!(surfaces[0].declaration, XraySurfaceDeclaration::Undeclared);
  assert_eq!(surfaces[1].draw, CUT_OUT);
  assert_eq!(surfaces[2].declaration, XraySurfaceDeclaration::Undeclared);
  assert_eq!(surfaces[3].draw, CUT_OUT);
}

#[test]
fn a_shader_the_library_does_not_define_is_named_as_undefined_rather_than_omitted() {
  // An undefined shader is told apart from one that is really opaque.
  let tree: FixtureTree = FixtureTree::new("level_surfaces_undefined")
    .with_shader_library(&[ShaderBlenderFixture::level_aref("levels\\aref")]);

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(&tree, &new_level(&["levels\\missing/prop\\wall"]));

  assert_eq!(surfaces[0].declaration, XraySurfaceDeclaration::Undefined);
  assert_eq!(surfaces[0].draw, XraySurfaceDraw::Opaque);
}

#[test]
fn a_tree_with_no_library_still_answers_for_every_shader() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_no_library");

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(&tree, &new_level(&["levels\\aref/veg\\veg_grass"]));

  assert_eq!(
    surfaces[0].declaration,
    XraySurfaceDeclaration::NoLibrary,
    "a viewer can say no library was found rather than showing every surface as authored opaque"
  );
}

#[test]
fn a_level_carrying_no_shader_table_names_no_surfaces() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_no_table")
    .with_shader_library(&[ShaderBlenderFixture::level_aref("levels\\aref")]);
  let mut bare: LevelFile = new_level(&[]);

  bare.shaders = None;

  assert!(new_resolved(&tree, &bare).is_empty());
}

// Outdoor ground has a base texture over the whole terrain and a tiled detail texture multiplied over it.
#[test]
fn a_detailed_class_takes_the_texture_its_blender_names_and_the_tiling_its_base_texture_sets() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_declared")
    .with_shader_library(&[ShaderBlenderFixture::level_detailed(
      "levels\\marsh_earth",
      "detail\\detail_grnd_earth",
    )])
    .with_descriptor(
      "terrain\\terrain_marsh",
      &ThmFixture::image().with_detail("detail\\detail_grnd_yantar", 150.0, &[ThmTextureFlag::DiffuseDetail]),
    );

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(
    &tree,
    &new_level(&["levels\\marsh_earth/terrain\\terrain_marsh,terrain\\terrain_marsh_lm"]),
  );

  assert_eq!(
    surfaces[0].detail,
    Some(XraySurfaceDetail {
      // The blender's own name wins over the descriptor's, as `CBlender_BmmD` binds it.
      reference: String::from("detail\\detail_grnd_earth"),
      // The tiling comes only from the descriptor, whichever texture is bound.
      scale: 150.0,
      bump: None,
    })
  );
}

#[test]
fn a_class_with_no_detail_of_its_own_takes_the_one_its_base_texture_associates() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_associated")
    .with_shader_library(&[ShaderBlenderFixture::of(
      xray_shaders::ShaderBlenderClass::DEFAULT,
      "levels\\wall",
    )])
    .with_descriptor(
      "crete\\crete_beton_7",
      &ThmFixture::image().with_detail("detail\\detail_beton_det4", 8.0, &[ThmTextureFlag::DiffuseDetail]),
    );

  let surfaces: Vec<XraySurfaceDescriptor> =
    new_resolved(&tree, &new_level(&["levels\\wall/crete\\crete_beton_7,lmap#1_1"]));

  assert_eq!(
    surfaces[0].detail,
    Some(XraySurfaceDetail {
      reference: String::from("detail\\detail_beton_det4"),
      scale: 8.0,
      bump: None,
    })
  );
}

// `uber_deffer`'s `_db`: a bumped surface with a bumping detail also binds the bump pair of the detail's descriptor.
#[test]
fn a_bumping_detail_of_a_bumped_surface_brings_the_pair_its_own_descriptor_names() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_bump")
    .with_shader_library(&[ShaderBlenderFixture::of(
      xray_shaders::ShaderBlenderClass::VERT,
      "def_shaders\\def_vertex",
    )])
    .with_descriptor(
      "grnd\\grnd_rocks_02",
      &ThmFixture::image()
        .with_bump(ThmBumpMode::Use, "grnd\\grnd_rocks_02_bump")
        .with_detail(
          "detail\\detail_rocks_det1",
          8.0,
          &[ThmTextureFlag::DiffuseDetail, ThmTextureFlag::BumpDetail],
        ),
    )
    .with_descriptor(
      "detail\\detail_rocks_det1",
      &ThmFixture::image().with_bump(ThmBumpMode::Use, "detail\\detail_rocks_det1_bump"),
    );

  let surfaces: Vec<XraySurfaceDescriptor> =
    new_resolved(&tree, &new_level(&["def_shaders\\def_vertex/grnd\\grnd_rocks_02"]));
  let detail: &XraySurfaceDetail = surfaces[0].detail.as_ref().expect("the detail is bound");
  let bump = detail.bump.as_ref().expect("the detail's own pair is bound");

  assert_eq!(detail.reference, "detail\\detail_rocks_det1");
  assert_eq!(bump.bump.reference, "detail\\detail_rocks_det1_bump");
  assert_eq!(bump.companion.reference, "detail\\detail_rocks_det1_bump#");
}

#[test]
fn a_diffuse_detail_or_an_unbumped_surface_binds_no_detail_pair() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_no_bump")
    .with_shader_library(&[ShaderBlenderFixture::of(
      xray_shaders::ShaderBlenderClass::VERT,
      "def_shaders\\def_vertex",
    )])
    .with_descriptor(
      "grnd\\grnd_rocks_01",
      &ThmFixture::image()
        .with_bump(ThmBumpMode::Use, "grnd\\grnd_rocks_01_bump")
        .with_detail("detail\\detail_rocks_det1", 8.0, &[ThmTextureFlag::DiffuseDetail]),
    )
    .with_descriptor(
      "grnd\\grnd_rocks_03",
      &ThmFixture::image().with_detail("detail\\detail_rocks_det1", 8.0, &[ThmTextureFlag::BumpDetail]),
    )
    .with_descriptor(
      "detail\\detail_rocks_det1",
      &ThmFixture::image().with_bump(ThmBumpMode::Use, "detail\\detail_rocks_det1_bump"),
    );

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(
    &tree,
    &new_level(&[
      "def_shaders\\def_vertex/grnd\\grnd_rocks_01",
      "def_shaders\\def_vertex/grnd\\grnd_rocks_03",
    ]),
  );

  assert_eq!(surfaces[0].detail.as_ref().and_then(|it| it.bump.as_ref()), None);
  assert_eq!(surfaces[1].detail.as_ref().and_then(|it| it.bump.as_ref()), None);
}

#[test]
fn two_rows_naming_one_shader_are_detailed_by_their_own_base_textures() {
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_per_row")
    .with_shader_library(&[ShaderBlenderFixture::of(
      xray_shaders::ShaderBlenderClass::DEFAULT,
      "levels\\ground",
    )])
    .with_descriptor(
      "grnd\\grnd_dirt",
      &ThmFixture::image().with_detail("detail\\detail_dirt_det1", 8.0, &[ThmTextureFlag::DiffuseDetail]),
    )
    .with_descriptor(
      "grnd\\grnd_grass",
      &ThmFixture::image().with_detail("detail\\detail_grnd_grass", 4.0, &[ThmTextureFlag::DiffuseDetail]),
    );

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(
    &tree,
    &new_level(&["levels\\ground/grnd\\grnd_dirt", "levels\\ground/grnd\\grnd_grass"]),
  );

  assert_eq!(
    surfaces[0].detail.as_ref().map(|it| it.reference.as_str()),
    Some("detail\\detail_dirt_det1")
  );
  assert_eq!(
    surfaces[1].detail.as_ref().map(|it| it.reference.as_str()),
    Some("detail\\detail_grnd_grass")
  );
}

#[test]
fn a_detail_association_with_neither_flag_set_details_nothing() {
  // The engine reads the flags first, so a detail name without a flag binds nothing.
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_unflagged")
    .with_shader_library(&[ShaderBlenderFixture::of(
      xray_shaders::ShaderBlenderClass::DEFAULT,
      "levels\\wall",
    )])
    .with_descriptor(
      "crete\\crete_beton_7",
      &ThmFixture::image().with_detail("detail\\detail_beton_det4", 8.0, &[]),
    );

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(&tree, &new_level(&["levels\\wall/crete\\crete_beton_7"]));

  assert_eq!(surfaces[0].detail, None);
}

#[test]
fn a_class_the_engine_never_details_takes_no_detail_from_its_base_texture() {
  // `B_MODEL_EbB` answers `canBeDetailed` with the base class's `FALSE`, so its texture's detail is never bound.
  let tree: FixtureTree = FixtureTree::new("level_surfaces_detail_undetailable")
    .with_shader_library(&[ShaderBlenderFixture::model_environment("models\\weapons")])
    .with_descriptor(
      "prop\\prop_wall",
      &ThmFixture::image().with_detail("detail\\detail_beton_det4", 8.0, &[ThmTextureFlag::DiffuseDetail]),
    );

  let surfaces: Vec<XraySurfaceDescriptor> = new_resolved(&tree, &new_level(&["models\\weapons/prop\\prop_wall"]));

  assert_eq!(surfaces[0].detail, None);
}
