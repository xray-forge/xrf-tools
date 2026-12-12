use std::path::PathBuf;

use xrf_editable_level::{
  EditableCustomObject, EditableLevelOptions, EditableObjectTransform, EditablePortalObject, EditableSceneObject,
  EditableSectorItem, EditableSectorObject,
};
use xrf_editable_object::{EditableMesh, EditableObjectFile, EditableSurface, EditableSurfaceFaces};
use xrf_error::XrfResult;
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_level::LevelDynamicLight;
use xrf_math::{Aabb, Affine3d, Vector2d, Vector3d};
use xrf_object_rawdata::{LevelVisualGeometry, ObjectDecompiler, SurfaceDress};
use xrf_ogf::{OgfFile, OgfModelType};
use xrf_shaders::fixtures::{ShaderBlenderFixture, ShaderLibraryFixture};
use xrf_shaders::{ShaderBlenderClass, ShaderLibraryFile};
use xrf_spawn::{AlifeObjectInherited, Shape};
use xrf_testing::GeneratedResources;

use crate::build::level_build_breakable_export::LevelBuildBreakableExport;
use crate::build::level_build_breakables::LevelBuildBreakables;
use crate::build::level_build_climbables::LevelBuildClimbables;
use crate::build::level_build_exporter::LevelBuildExporter;
use crate::build::level_build_geometry::LevelBuildGeometry;
use crate::build::level_build_lights::LevelBuildLights;
use crate::build::level_build_models::LevelBuildModels;
use crate::build::level_build_occluder_files::LevelBuildOccluderFiles;
use crate::build::level_build_occluders::LevelBuildOccluders;
use crate::build::level_build_portal::LevelBuildPortal;
use crate::build::level_build_request::LevelBuildRequest;
use crate::build::level_build_sectors::LevelBuildSectors;
use crate::build::level_build_tables::LevelBuildTables;
use crate::build::level_build_textures::LevelBuildTextures;
use crate::parts::level_breakable_conversion::LevelBreakableConversion;
use crate::parts::level_map_conversion::LevelMapConversion;
use crate::parts::level_occluder_conversion::LevelOccluderConversion;
use crate::provenance::level_scene_finding::LevelSceneFinding;

fn sector(name: &str, is_default: bool, object: &str) -> EditableSectorObject {
  EditableSectorObject {
    object: EditableCustomObject::new(name.to_owned(), EditableObjectTransform::default()),
    color: [255; 4],
    is_default,
    items: vec![EditableSectorItem {
      object: object.to_owned(),
      mesh: String::from("mesh"),
    }],
    map_index: 0,
  }
}

fn sectors() -> LevelBuildSectors {
  LevelBuildSectors::new(
    &[sector("room", false, "room_shell"), sector("hall", false, "hall_shell")],
    |object, _| {
      let offset: f32 = if object == "hall_shell" { 10.0 } else { 0.0 };

      Some(Aabb {
        min: Vector3d::new(offset - 1.0, -1.0, -1.0),
        max: Vector3d::new(offset + 1.0, 1.0, 1.0),
      })
    },
  )
}

#[test]
fn keeps_each_material_once_per_texture_shaders_and_sector() -> XrfResult {
  let mut tables: LevelBuildTables = LevelBuildTables::default();
  let first: u16 = tables.get_material("models\\model", Some("default"), "brick\\wall", 0)?;

  assert_eq!(
    tables.get_material("models\\model", Some("default"), "BRICK\\WALL", 0)?,
    first,
    "textures compare without case"
  );
  assert_eq!(
    tables.get_material("models\\model", Some("default"), "brick\\wall", 1)?,
    1
  );
  assert_eq!(tables.get_material("models\\model", None, "brick\\wall", 0)?, 2);
  assert!(tables.get_material("models\\model", None, "", 0).is_err());

  let records = tables.into_records()?;

  assert_eq!(records.textures.len(), 1);
  assert_eq!(records.compiler_shaders.len(), 1);
  assert_eq!(
    records.materials[2].compiler_shader,
    LevelBuildTables::NO_COMPILER_SHADER
  );

  Ok(())
}

#[test]
fn keeps_a_textures_first_spelling_and_tells_shaders_apart_by_case() -> XrfResult {
  let mut tables: LevelBuildTables = LevelBuildTables::default();

  tables.get_material("models\\model", Some("default"), "Brick\\Wall", 0)?;
  tables.get_material("models\\model", Some("default"), "brick\\wall", 0)?;
  tables.get_material("models\\MODEL", Some("default"), "brick\\wall", 0)?;

  let records = tables.into_records()?;

  assert_eq!(records.textures.len(), 1);
  assert_eq!(records.textures[0].name.value, "Brick\\Wall");
  assert_eq!(records.render_shaders.len(), 2);
  assert_eq!(records.materials.len(), 2);

  Ok(())
}

#[test]
fn generates_the_sun_as_the_shipped_editor_does() -> XrfResult {
  let mut lights: LevelBuildLights = LevelBuildLights::default();
  let direction: Vector2d = Vector2d::new(-0.5, 1.7);
  let step: f32 = 3.0_f32.to_radians() / 7.0;
  let (pitch_from, heading_from) = (-0.5 - 3.0_f32.to_radians() / 2.0, 1.7 - 3.0_f32.to_radians() / 2.0);

  lights.add_sun(3, &direction)?;

  assert_eq!(lights.static_lights.len(), 49);
  assert_eq!(lights.dynamic_lights.len(), 1);
  assert!((lights.static_lights[0].diffuse.r - 1.0 / 49.0).abs() < 1e-7);

  // Each sample from the one before: the second heading is the first's taken through the step once more.
  let heading = |light: &LevelDynamicLight| (-light.direction.x).atan2(light.direction.z);

  assert!((heading(&lights.static_lights[0]) - heading_from).abs() < 1e-5);
  assert!((heading(&lights.static_lights[1]) - (heading_from + heading_from * step)).abs() < 1e-5);
  assert!((lights.static_lights[0].direction.y.asin() - pitch_from).abs() < 1e-5);
  assert!(lights.add_sun(4, &direction).is_err());

  Ok(())
}

#[test]
fn places_items_and_spheres_in_the_sectors_holding_them() {
  let sectors: LevelBuildSectors = sectors();

  assert_eq!(sectors.get_number("hall"), Some(1));
  assert_eq!(sectors.find("hall_shell", "mesh"), 1);
  assert_eq!(sectors.find("lamp", "mesh"), 2, "an unlisted mesh goes to the default");
  assert_eq!(sectors.calculate(&Vector3d::new(10.0, 0.0, 0.0), 0.1), 1);
  assert_eq!(sectors.calculate(&Vector3d::new(5.0, 0.0, 0.0), 0.1), 2);
  assert_eq!(
    sectors.get_light_sectors(&Vector3d::new(0.5, 0.0, 0.0), 9.0),
    vec![0, 1]
  );
  assert!(
    sectors
      .get_light_sectors(&Vector3d::new(50.0, 0.0, 0.0), 1.0)
      .is_empty()
  );
}

pub(super) fn quad(material: &str, flags: u32) -> XrfResult<EditableObjectFile> {
  let corner = |x: f32, z: f32| Vector3d::new(x, 0.0, z);

  object_of(
    &[
      [corner(0.0, 0.0), corner(0.0, 1.0), corner(1.0, 1.0)],
      [corner(0.0, 0.0), corner(1.0, 1.0), corner(1.0, 0.0)],
    ],
    material,
    flags,
  )
}

fn object_of(triangles: &[[Vector3d; 3]], material: &str, flags: u32) -> XrfResult<EditableObjectFile> {
  let geometry: Vec<LevelVisualGeometry> = LevelVisualGeometry::of_triangles(
    "floor\\floor_tile",
    "default",
    &SurfaceDress {
      compiler_shader: String::from("default"),
      game_material: material.to_owned(),
    },
    triangles,
  );
  let mut object: EditableObjectFile = ObjectDecompiler::decompile_level_geometry(&geometry)?.object;

  object.flags = flags;

  Ok(object)
}

fn placed_at(x: f32) -> EditableSceneObject {
  EditableSceneObject {
    object: EditableCustomObject::new(
      String::from("placed"),
      EditableObjectTransform {
        position: Vector3d::new(x, 0.0, 0.0),
        ..EditableObjectTransform::default()
      },
    ),
    reference: String::from("placed"),
    flags: 0,
  }
}

#[test]
fn takes_occluders_from_flagged_objects_and_occluder_surfaces_and_sound_occluders_with_their_factor() -> XrfResult {
  let mut stone: GameMtlMaterial = GameMtlMaterial::new(3, "materials\\stone");

  stone.sound_occlusion_factor = 0.25;

  let library: GameMtlFile = GameMtlFile::new(vec![stone], Vec::new());
  let mut occluders: LevelBuildOccluders = LevelBuildOccluders::default();

  occluders.add_object(&placed_at(0.0), &quad("materials\\stone", 0)?, &library)?;
  occluders.add_object(
    &placed_at(10.0),
    &quad(LevelOccluderConversion::OCCLUDER_GAME_MATERIAL, 0)?,
    &library,
  )?;
  occluders.add_object(
    &placed_at(20.0),
    &quad("materials\\stone", EditableObjectFile::HOM_FLAG)?,
    &library,
  )?;
  occluders.add_object(
    &placed_at(30.0),
    &quad("materials\\stone", EditableObjectFile::SOUND_OCCLUDER_FLAG)?,
    &library,
  )?;

  let LevelBuildOccluderFiles { hom, som } = occluders.into_files();
  let hom = hom.expect("an occluder surface and a flagged object occlude");
  let som = som.expect("a sound occluder occludes sound");

  assert_eq!(
    hom.polygons.len(),
    4,
    "two faces of each occluder, none of the plain object"
  );
  assert!(hom.polygons.iter().all(|polygon| polygon.vertices[0].x >= 10.0));
  assert_eq!(
    som
      .polygons
      .iter()
      .map(|polygon| (polygon.vertices[0].x >= 30.0, polygon.occlusion))
      .collect::<Vec<_>>(),
    [(true, 0.25), (true, 0.25)],
    "placed, with the factor of their game material"
  );

  let mut occluders: LevelBuildOccluders = LevelBuildOccluders::default();

  assert!(
    occluders
      .add_object(
        &placed_at(0.0),
        &quad("materials\\unknown", EditableObjectFile::SOUND_OCCLUDER_FLAG)?,
        &library
      )
      .is_err(),
    "a sound occluder of a game material the library lacks"
  );
  assert_eq!(
    LevelBuildOccluders::default().into_files(),
    LevelBuildOccluderFiles::default()
  );

  Ok(())
}

#[test]
fn walks_a_meshs_face_groups_in_the_order_of_the_objects_surfaces_not_the_files() -> XrfResult {
  let mut stone: GameMtlMaterial = GameMtlMaterial::new(3, "materials\\stone");
  let mut wood: GameMtlMaterial = GameMtlMaterial::new(4, "materials\\wood");

  stone.sound_occlusion_factor = 0.25;
  wood.sound_occlusion_factor = 0.75;

  // The quad's two faces split between a stone and a wood surface, the file storing the wood group first.
  let mut object: EditableObjectFile = quad("materials\\stone", EditableObjectFile::SOUND_OCCLUDER_FLAG)?;
  let surfaces: &mut Vec<EditableSurface> = object.surfaces.as_mut().expect("a decompiled object has surfaces");
  let mut wooden: EditableSurface = surfaces[0].clone();

  wooden.name = String::from("wooden");
  wooden.game_material = String::from("materials\\wood");

  let stony: String = surfaces[0].name.clone();

  surfaces.push(wooden);

  let mesh: &mut EditableMesh = object.meshes.iter_mut().flatten().next().expect("a quad has a mesh");

  mesh.surface_faces = vec![
    EditableSurfaceFaces {
      surface: String::from("wooden"),
      faces: vec![1],
    },
    EditableSurfaceFaces {
      surface: stony,
      faces: vec![0],
    },
  ];

  let mut occluders: LevelBuildOccluders = LevelBuildOccluders::default();

  occluders.add_object(
    &placed_at(0.0),
    &object,
    &GameMtlFile::new(vec![stone, wood], Vec::new()),
  )?;

  let som = occluders.into_files().som;

  assert_eq!(
    som
      .expect("a sound occluder occludes sound")
      .polygons
      .iter()
      .map(|polygon| polygon.occlusion)
      .collect::<Vec<_>>(),
    [0.25, 0.75],
    "the stone surface first, as the object holds it, though the file stores its faces second"
  );

  Ok(())
}

#[test]
fn writes_the_maps_settings_as_the_build_writes_them() {
  let mut options: EditableLevelOptions = EditableLevelOptions::new("test_level", (1 << 1) | (1 << 3));
  let mut first: EditableSectorObject = sector("room", false, "room_shell");
  let second: EditableSectorObject = sector("hall", false, "hall_shell");
  let bounds: Aabb = Aabb {
    min: Vector3d::new(-1.5, -10.0, 2.0),
    max: Vector3d::new(3.25, 10.0, 4.0),
  };

  first.map_index = EditableSectorObject::NO_MAP;

  assert_eq!(
    String::from_utf8_lossy(
      &LevelMapConversion::export(&options, &bounds, &[first.clone(), second.clone()]).expect("ASCII text")
    ),
    "[map_usage]\r\nver=1.0\r\ndeathmatch\r\nartefacthunt\r\n;\r\n[level_map]\r\n\
     bound_rect = -1.500000,2.000000,3.250000,4.000000\r\ntexture = map\\map_test_level\r\n;\r\n;\r\n\
     [sub_level_map]\r\n0 = 255\r\n1 = 0\r\n"
  );

  options.build_options = String::from("[extra]\r\nkey = value");

  let written: Vec<u8> = LevelMapConversion::export(&options, &bounds, &[first, second]).expect("ASCII text");

  assert!(
    written.windows(14).any(|window| window == b"key = value\0;\r"),
    "the build options' text ended by a zero byte, as `w_stringZ` writes it"
  );
}

#[test]
fn simplifies_a_portal_of_more_corners_to_six_on_its_plane_wound_as_it_was() {
  // A regular octagon of radius 2 on the plane x + z = 4, centred at (2, 1, 2).
  let corner = |index: usize| {
    let angle: f32 = std::f32::consts::TAU * index as f32 / 8.0;
    let (along, height) = (2.0 * angle.cos(), 2.0 * angle.sin());

    Vector3d::new(
      2.0 + along * std::f32::consts::FRAC_1_SQRT_2,
      1.0 + height,
      2.0 - along * std::f32::consts::FRAC_1_SQRT_2,
    )
  };
  let octagon: Vec<Vector3d> = (0..8).map(corner).collect();
  let simplified: Vec<Vector3d> = LevelBuildPortal::simplify(&octagon).expect("a polygon");
  let winding = |vertices: &[Vector3d]| (&vertices[1] - &vertices[0]).cross(&(&vertices[2] - &vertices[0]));

  assert_eq!(simplified.len(), 6);
  assert!(
    simplified.iter().all(|vertex| (vertex.x + vertex.z - 4.0).abs() < 1e-4),
    "every corner on the portal's plane: {simplified:?}"
  );
  assert!(
    simplified
      .iter()
      .all(|vertex| vertex.distance(&Vector3d::new(2.0, 1.0, 2.0)) < 2.7),
    "a collapsed edge's corner where its neighbours meet, 2.61 from the centre: {simplified:?}"
  );
  assert!(
    winding(&simplified).dot(&winding(&octagon)) > 0.0,
    "wound as the portal was"
  );

  let mut reversed: Vec<Vector3d> = octagon;

  reversed.reverse();

  let simplified: Vec<Vector3d> = LevelBuildPortal::simplify(&reversed).expect("a polygon");

  assert!(
    winding(&simplified).dot(&winding(&reversed)) > 0.0,
    "the other way round too"
  );
  assert_eq!(
    LevelBuildPortal::simplify(&[Vector3d::ZERO; 7]),
    None,
    "corners holding no plane"
  );
}

#[test]
fn refuses_a_portal_of_fewer_than_three_corners_naming_it() {
  let portal = |corners: usize| EditablePortalObject {
    object: EditableCustomObject::new(String::from("portal_0007"), EditableObjectTransform::default()),
    sector_front: String::from("room"),
    sector_back: String::from("hall"),
    vertices: (0..corners)
      .map(|index| Vector3d::new(index as f32, (index % 2) as f32, 0.0))
      .collect(),
  };

  let error = LevelBuildExporter::get_portal(&portal(2), &sectors()).expect_err("two corners hold no polygon");

  assert!(error.to_string().contains("'portal_0007'"), "{error}");
  assert!(LevelBuildExporter::get_portal(&portal(3), &sectors()).is_ok());
}

fn exported(vertices: Vec<Vector3d>) -> Vec<Vector3d> {
  let portal: EditablePortalObject = EditablePortalObject {
    object: EditableCustomObject::new(String::from("portal_0001"), EditableObjectTransform::default()),
    sector_front: String::from("room"),
    sector_back: String::from("hall"),
    vertices,
  };
  let exported = LevelBuildExporter::get_portal(&portal, &sectors()).expect("a polygon");

  exported.vertex_slots[..exported.vertex_count as usize].to_vec()
}

#[test]
fn keeps_to_the_bit_a_portal_already_as_the_build_leaves_one() {
  // Corners a plane fit gives back only within rounding: 0.1 is no float, nor its sum with the plane's offset.
  let square: Vec<Vector3d> = vec![
    Vector3d::new(0.1, 0.0, 3.7),
    Vector3d::new(0.1, 2.3, 3.7),
    Vector3d::new(2.9, 2.3, 3.7),
    Vector3d::new(2.9, 0.0, 3.7),
  ];

  assert_eq!(exported(square.clone()), square);
}

#[test]
fn simplifies_a_portal_of_few_corners_too_dropping_one_on_an_edge_and_flattening_one_off_the_plane() {
  let on_an_edge: Vec<Vector3d> = exported(vec![
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(0.0, 2.0, 0.0),
    Vector3d::new(1.0, 2.0, 0.0),
    Vector3d::new(2.0, 2.0, 0.0),
    Vector3d::new(2.0, 0.0, 0.0),
  ]);

  assert_eq!(on_an_edge.len(), 4, "the corner on the top edge goes: {on_an_edge:?}");

  let off_the_plane: Vec<Vector3d> = exported(vec![
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(0.0, 2.0, 0.0),
    Vector3d::new(2.0, 2.0, 0.2),
    Vector3d::new(2.0, 0.0, 0.0),
    Vector3d::new(1.0, -1.0, 0.0),
  ]);
  let normal: Vector3d = (&off_the_plane[1] - &off_the_plane[0]).cross(&(&off_the_plane[2] - &off_the_plane[0]));

  assert_eq!(off_the_plane.len(), 5);
  assert!(
    off_the_plane
      .iter()
      .all(|vertex| (vertex - &off_the_plane[0]).dot(&normal).abs() < 1e-4),
    "every corner on one plane: {off_the_plane:?}"
  );
}

#[test]
fn registers_a_climbable_surfaces_material_though_its_faces_are_left_out() -> XrfResult {
  let mut ladder: GameMtlMaterial = GameMtlMaterial::new(7, "materials\\fake_ladders");

  ladder.flags |= GameMtlMaterial::FLAG_CLIMABLE;

  let library: GameMtlFile = GameMtlFile::new(vec![ladder], Vec::new());
  let mut tables: LevelBuildTables = LevelBuildTables::default();
  let mut geometry: LevelBuildGeometry = LevelBuildGeometry::default();

  geometry.add_object(
    &placed_at(0.0),
    &quad("materials\\fake_ladders", 0)?,
    &sectors(),
    &mut tables,
    &library,
  )?;

  assert_eq!((geometry.faces.len(), geometry.skipped_faces), (0, 2));
  assert_eq!(
    tables.into_records()?.materials.len(),
    1,
    "the material registered before the game material is looked at, as `BuildMesh` does"
  );

  Ok(())
}

fn ladders() -> GameMtlFile {
  let mut ladder: GameMtlMaterial = GameMtlMaterial::new(7, "materials\\fake_ladders");

  ladder.flags |= GameMtlMaterial::FLAG_CLIMABLE;

  GameMtlFile::new(vec![ladder, GameMtlMaterial::new(3, "materials\\stone")], Vec::new())
}

#[test]
fn makes_a_ladder_of_a_climbable_part_at_its_box_turned_to_face_its_faces() -> XrfResult {
  let mut climbables: LevelBuildClimbables = LevelBuildClimbables::default();

  climbables.add_object(&placed_at(10.0), &quad("materials\\fake_ladders", 0)?, &ladders())?;
  climbables.add_object(&placed_at(20.0), &quad("materials\\stone", 0)?, &ladders())?;

  let export = climbables.into_export();
  let [entity] = export.entities.as_slice() else {
    panic!("one ladder of the climbable quad alone: {:?}", export.entities);
  };
  let AlifeObjectInherited::CseAlifeObjectClimable(climbable) = &entity.inherited else {
    panic!("a climable_object");
  };
  let [Shape::Box(shape)] = climbable.base.shape.as_slice() else {
    panic!("one box");
  };
  let frame: Affine3d = Affine3d::from_xyz(&entity.header.direction);
  let half: [f32; 3] = [shape.x_axis.length(), shape.y_axis.length(), shape.z_axis.length()];
  let thin: usize = (0..3).min_by(|a, b| half[*a].total_cmp(&half[*b])).unwrap_or(0);
  let facing: Vector3d = frame.transform_direction(&[Vector3d::X, Vector3d::Y, Vector3d::Z][thin]);

  assert_eq!(
    (entity.header.section.as_str(), entity.header.name.as_str()),
    ("climable_object", "clmbl#0")
  );
  assert_eq!(climbable.game_material, "materials\\fake_ladders");
  assert!(
    entity.header.position.distance(&Vector3d::new(10.5, 0.0, 0.5)) < 1e-5,
    "{:?}",
    entity.header.position
  );
  assert!(half[thin] < 1e-6, "a flat part's box is flat: {half:?}");
  assert!(facing.y > 0.999, "its thin axis faces up, as the quad does: {facing:?}");
  assert!(export.findings.is_empty());

  Ok(())
}

#[test]
fn makes_a_breakable_of_a_breakable_part_in_the_frame_of_its_box() -> XrfResult {
  let mut glass: GameMtlMaterial = GameMtlMaterial::new(9, "materials\\glass");

  glass.flags |= GameMtlMaterial::FLAG_BREAKABLE;

  let library: GameMtlFile = GameMtlFile::new(vec![glass, GameMtlMaterial::new(3, "materials\\stone")], Vec::new());
  // A pane of eight triangles, standing in x and y.
  let corner = |x: f32, y: f32| Vector3d::new(x, y, 0.0);
  let pane: Vec<[Vector3d; 3]> = (0..4)
    .flat_map(|step| {
      let x: f32 = step as f32 * 0.5;

      [
        [corner(x, 0.0), corner(x, 1.0), corner(x + 0.5, 1.0)],
        [corner(x, 0.0), corner(x + 0.5, 1.0), corner(x + 0.5, 0.0)],
      ]
    })
    .collect();
  let mut breakables: LevelBuildBreakables = LevelBuildBreakables::default();

  breakables.add_object(&placed_at(10.0), &object_of(&pane, "materials\\glass", 0)?, &library)?;
  breakables.add_object(&placed_at(20.0), &quad("materials\\stone", 0)?, &library)?;

  let export = breakables.into_export(None)?;
  let ([written], [entity]) = (export.parts.as_slice(), export.entities.as_slice()) else {
    panic!("one breakable of the pane alone: {:?}", export.entities);
  };
  let AlifeObjectInherited::CseAlifeObjectBreakable(breakable) = &entity.inherited else {
    panic!("a breakable_object");
  };
  let part: OgfFile = OgfFile::read_from_bytes(written.write()?)?;
  let ik_data = part.ik_data.as_ref().expect("bones' physics");

  // The file goes where the level's other files are listed, the packet names it as the Build does.
  assert_eq!(
    (
      written.path.as_str(),
      entity.header.name.as_str(),
      breakable.base.visual_name.as_str()
    ),
    ("meshes/brkbl#0.ogf", "meshes\\brkbl#0.ogf", "meshes\\brkbl#0")
  );
  assert_eq!(
    OgfModelType::from_raw(part.header.model_type),
    Some(OgfModelType::SkeletonRigid)
  );
  assert!(
    (1..=4).contains(&ik_data.bones.len()),
    "eight faces in fragments of two or more"
  );
  assert!(
    ik_data
      .bones
      .iter()
      .all(|bone| bone.joint.ik_flags & 1 != 0 && bone.game_material == "materials\\glass")
  );

  let placement: Affine3d = Affine3d::from_xyz(&entity.header.direction).with_translation(entity.header.position);

  for point in ObjectDecompiler::decompile_breakable(&part)?
    .object
    .meshes
    .iter()
    .flatten()
    .flat_map(|mesh| &mesh.points)
  {
    let placed: Vector3d = placement.transform_point(point);

    assert!(
      pane
        .iter()
        .flatten()
        .any(|corner| placed.distance(&Vector3d::new(corner.x + 10.0, corner.y, corner.z)) < 1e-4),
      "{placed:?} is a corner of the pane"
    );
  }

  assert!(export.findings.is_empty());

  Ok(())
}

/// The part a Build cuts of a glass pane placed at `x`, as its file reads.
pub(super) fn glass_part(x: f32) -> XrfResult<OgfFile> {
  let mut breakables: LevelBuildBreakables = LevelBuildBreakables::default();

  breakables.add_object(
    &placed_at(x),
    &object_of(&glass_pane(), "materials\\glass", 0)?,
    &glass_library(),
  )?;

  let export = breakables.into_export(None)?;
  let [written] = export.parts.as_slice() else {
    panic!("one part of the pane: {:?}", export.findings);
  };

  OgfFile::read_from_bytes(written.write()?)
}

fn glass_library() -> GameMtlFile {
  let mut glass: GameMtlMaterial = GameMtlMaterial::new(9, "materials\\glass");

  glass.flags |= GameMtlMaterial::FLAG_BREAKABLE;

  GameMtlFile::new(vec![glass], Vec::new())
}

/// A glass pane of four triangles standing in x and y.
fn glass_pane() -> Vec<[Vector3d; 3]> {
  let corner = |x: f32, y: f32| Vector3d::new(x, y, 0.0);

  (0..2)
    .flat_map(|step| {
      let x: f32 = step as f32 * 0.5;

      [
        [corner(x, 0.0), corner(x, 1.0), corner(x + 0.5, 1.0)],
        [corner(x, 0.0), corner(x + 0.5, 1.0), corner(x + 0.5, 0.0)],
      ]
    })
    .collect()
}

#[test]
fn counts_the_duplicate_faces_a_breakables_skeleton_leaves_out() -> XrfResult {
  let library: GameMtlFile = glass_library();
  let pane: EditableObjectFile = object_of(&glass_pane(), "materials\\glass", 0)?;
  let mut breakables: LevelBuildBreakables = LevelBuildBreakables::default();

  // The same pane placed twice where it stands: every face of the second is a duplicate of one of the first.
  breakables.add_object(&placed_at(10.0), &pane, &library)?;
  breakables.add_object(&placed_at(10.0), &pane, &library)?;

  let export = breakables.into_export(None)?;

  assert_eq!((export.parts.len(), export.findings.len()), (1, 0), "built");
  // A duplicate drops only where it falls in its original's fragment: in another, its corners follow another bone, so
  // pack into vertices of their own, as in the editor.
  assert!(
    (1..=4).contains(&export.dropped_faces),
    "some of the second pane's four faces left out: {}",
    export.dropped_faces
  );

  Ok(())
}

#[test]
fn refuses_a_breakable_part_whose_faces_of_one_texture_all_drop_out() -> XrfResult {
  let library: GameMtlFile = glass_library();
  // A triangle on the pane's left edge of another texture, every point but its lowest then moved just past the edge's
  // top corner, closer than the skeleton export tells corners apart: whatever faces the decompile made of it collapse.
  let wing = [[
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(-0.5, 0.5, 0.0),
    Vector3d::new(0.0, 1.0, 0.0),
  ]];
  let mut slivered: EditableObjectFile = object_of(&wing, "materials\\glass", 0)?;

  for surface in slivered.surfaces.iter_mut().flatten() {
    surface.texture = String::from("glass\\sliver");
  }

  for point in slivered.meshes.iter_mut().flatten().flat_map(|mesh| &mut mesh.points) {
    if point.y > 0.25 {
      *point = Vector3d::new(0.0, 1.000_005, 0.0);
    }
  }

  let mut breakables: LevelBuildBreakables = LevelBuildBreakables::default();

  breakables.add_object(
    &placed_at(10.0),
    &object_of(&glass_pane(), "materials\\glass", 0)?,
    &library,
  )?;
  // Placed as an object of its own: a build takes a surface by its object's reference and its name.
  breakables.add_object(
    &EditableSceneObject {
      reference: String::from("slivered"),
      ..placed_at(10.0)
    },
    &slivered,
    &library,
  )?;

  let export = breakables.into_export(None)?;
  let [
    LevelSceneFinding {
      object: name, reason, ..
    },
  ] = export.findings.as_slice()
  else {
    panic!("the one part refused: {:?}", export.findings);
  };

  assert_eq!(name, "meshes\\brkbl#0");
  assert!(
    reason.contains("'glass\\sliver'"),
    "names the emptied texture: {reason}"
  );
  assert!(export.parts.is_empty() && export.entities.is_empty());

  Ok(())
}

/// The glass pane built as a breakable, its surfaces taking engine shader `shader`, checked against a library of the
/// level shader `default` and the model shader `models\model`.
fn pane_of_shader(shader: &str) -> XrfResult<LevelBuildBreakableExport> {
  let shaders: ShaderLibraryFile = ShaderLibraryFixture::read(&ShaderLibraryFixture::library(&[
    ShaderBlenderFixture::of(ShaderBlenderClass::DEFAULT, "default"),
    ShaderBlenderFixture::model("models\\model"),
  ])?)?;
  let mut pane: EditableObjectFile = object_of(&glass_pane(), "materials\\glass", 0)?;

  for surface in pane.surfaces.iter_mut().flatten() {
    surface.shader = shader.to_owned();
  }

  let mut breakables: LevelBuildBreakables = LevelBuildBreakables::default();

  breakables.add_object(&placed_at(10.0), &pane, &glass_library())?;
  breakables.into_export(Some(&shaders))
}

#[test]
fn refuses_a_breakable_part_of_a_lightmapped_or_undefined_engine_shader_naming_its_surface() -> XrfResult {
  let built: LevelBuildBreakableExport = pane_of_shader("models\\model")?;

  assert_eq!(
    (built.parts.len(), built.findings.len()),
    (1, 0),
    "a model shader builds"
  );

  for (shader, cited) in [
    ("default", "contain static engine shader"),
    ("models\\undefined", "Can't find engine shader"),
  ] {
    let refused: LevelBuildBreakableExport = pane_of_shader(shader)?;
    let [
      LevelSceneFinding {
        object: name, reason, ..
      },
    ] = refused.findings.as_slice()
    else {
      panic!("the one part refused for '{shader}': {:?}", refused.findings);
    };

    assert_eq!(name, "meshes\\brkbl#0");
    assert!(
      reason.contains(&format!("engine shader '{shader}'"))
        && reason.contains("object 'placed'")
        && reason.contains(cited),
      "names the object and shader and cites the editor: {reason}"
    );
    assert!(refused.parts.is_empty() && refused.entities.is_empty());
  }

  Ok(())
}

#[test]
fn looks_for_the_engine_shaders_in_the_gamedata_holding_the_textures() {
  let request: LevelBuildRequest = LevelBuildRequest {
    source: PathBuf::from("sdk/rawdata/levels/test.level"),
    ..LevelBuildRequest::default()
  };
  let named: LevelBuildRequest = LevelBuildRequest {
    textures: Some(PathBuf::from("game/gamedata/textures")),
    ..request.clone()
  };

  assert_eq!(
    request.get_shaders_path(),
    PathBuf::from("sdk/rawdata/../gamedata/textures/../shaders.xr")
  );
  assert_eq!(
    named.get_shaders_path(),
    PathBuf::from("game/gamedata/textures/../shaders.xr")
  );
}

// An unforced rebuild refuses an earlier build's parts, a forced one replaces or removes them; a build of the game
// files alone owns none.
#[test]
fn owns_a_written_breakable_part_where_it_builds_the_geometry() -> XrfResult {
  let directory: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "owned_part"))?;
  let (_, path) = LevelBreakableConversion::get_part_names(0);
  let request = |game_materials: Option<PathBuf>| LevelBuildRequest {
    destination: directory.clone(),
    game_materials,
    ..LevelBuildRequest::default()
  };

  std::fs::create_dir_all(directory.join(LevelBreakableConversion::DIRECTORY))?;
  std::fs::write(directory.join(&path), b"part")?;

  assert_eq!(
    request(Some(PathBuf::from("gamemtl.xr")))
      .get_outputs()
      .find_existing()?,
    [directory
      .join(LevelBreakableConversion::DIRECTORY)
      .join(path.trim_start_matches("meshes/"))]
  );
  assert!(request(None).get_outputs().find_existing()?.is_empty());

  Ok(())
}

#[test]
fn builds_a_multi_use_model_once_and_references_it_per_placement() -> XrfResult {
  let library: GameMtlFile = GameMtlFile::new(vec![GameMtlMaterial::new(3, "materials\\stone")], Vec::new());
  let mut tree: EditableObjectFile = quad("materials\\stone", EditableObjectFile::MULTIPLE_USAGE_FLAG)?;

  for mesh in tree.meshes.iter_mut().flatten() {
    mesh.name = String::from("mesh");
  }

  let place = |name: &str, x: f32| EditableSceneObject {
    object: EditableCustomObject::new(name.to_owned(), placed_at(x).object.transform),
    reference: String::from("levels\\test\\test_tree_0"),
    flags: 0,
  };
  let mut tables: LevelBuildTables = LevelBuildTables::default();
  let mut built: LevelBuildModels = LevelBuildModels::default();

  for placed in [place("hall_shell", 10.0), place("tree_0001", 30.0)] {
    built.add(
      &placed,
      &tree,
      &sectors(),
      &mut tables,
      &library,
      &LevelBuildTextures::default(),
    )?;
  }

  let LevelBuildModels { models, references, .. } = built;
  let [model] = models.as_slice() else {
    panic!("one model for both placements: {}", models.len());
  };

  assert_eq!(model.name, "levels\\test\\test_tree_0");
  assert_eq!((model.faces.len(), model.lod), (2, u16::MAX));
  assert!(
    model.vertices.iter().all(|vertex| (0.0..=1.0).contains(&vertex.x)),
    "the model stays in its own space: {:?}",
    model.vertices
  );
  assert_eq!(
    references
      .iter()
      .map(|reference| (
        reference.model,
        reference.transform.get_translation().x,
        reference.sector
      ))
      .collect::<Vec<_>>(),
    [(0, 10.0, 1), (0, 30.0, 2)],
    "each placement in the sector naming its first mesh, else the default"
  );

  Ok(())
}

#[test]
fn reads_the_objects_beside_a_decompiled_scene_where_no_root_is_named() -> XrfResult {
  let rawdata: PathBuf = GeneratedResources::create_dir("level-build-objects-roots")?;
  let request = |objects: Vec<PathBuf>| LevelBuildRequest {
    source: rawdata.join("levels").join("labx8.level"),
    objects,
    ..LevelBuildRequest::default()
  };

  assert!(
    request(Vec::new()).get_objects_roots().is_empty(),
    "none where the rawdata keeps no objects"
  );

  std::fs::create_dir_all(rawdata.join("objects"))?;

  assert_eq!(request(Vec::new()).get_objects_roots(), [rawdata.join("objects")]);
  assert_eq!(
    request(vec![PathBuf::from("C:/SDK/editors/rawdata/objects")]).get_objects_roots(),
    [PathBuf::from("C:/SDK/editors/rawdata/objects")],
    "the roots named are kept as they are"
  );

  Ok(())
}

#[test]
fn refuses_a_climbable_part_whose_faces_share_no_edge() -> XrfResult {
  let point = |x: f32, z: f32| Vector3d::new(x, 0.0, z);
  let mut climbables: LevelBuildClimbables = LevelBuildClimbables::default();

  climbables.add_object(
    &placed_at(0.0),
    &object_of(
      &[
        [point(0.0, 0.0), point(0.0, 1.0), point(1.0, 1.0)],
        [point(1.0, 1.0), point(2.0, 1.0), point(2.0, 2.0)],
      ],
      "materials\\fake_ladders",
      0,
    )?,
    &ladders(),
  )?;

  let export = climbables.into_export();

  assert!(export.entities.is_empty());
  assert_eq!(
    export
      .findings
      .iter()
      .map(|finding| finding.object.as_str())
      .collect::<Vec<_>>(),
    ["clmbl#0"],
    "the two triangles meet at a point alone, so the part holds faces of no edge shared"
  );

  Ok(())
}
