use std::collections::BTreeMap;
use std::path::PathBuf;

use xrf_chunk::{ChunkWriter, InMemoryChunkDataSource};
use xrf_dds::RgbaImage;
use xrf_editable_level::{EditableObjectTransform, EditableSectorItem};
use xrf_editable_object::EditableObjectFile;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::DirectorySource;
use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_level::{
  LevelCformFace, LevelCformGeometry, LevelFile, LevelGeomFile, LevelGeomSource, LevelHeaderChunk, LevelPortal,
  LevelPortalsChunk, LevelSector, LevelSectorsChunk, LevelShaderEntry, LevelShaderReference, LevelShadersChunk,
  LevelVisual, LevelVisualsChunk, LevelWallmark, LevelWallmarkSlot, LevelWallmarkVertex, LevelWallmarksFile,
};
use xrf_math::{Aabb, Matrix4x4, Sphere, Vector3d};
use xrf_object_rawdata::{ObjectDecompile, SurfaceDress};
use xrf_ogf::{
  OgfFile, OgfGeometryContainerChunk, OgfHeaderChunk, OgfLodDefinitionChunk, OgfTreeColor, OgfTreeDefinitionChunk,
};
use xrf_shaders::{ShaderCompilerFile, ShaderCompilerShader};
use xrf_spawn::{LevelSpawnFile, LevelSpawnObject};
use xrf_testing::GeneratedResources;

use crate::build::level_build_atlas::LevelBuildAtlas;
use crate::build::level_build_textures::LevelBuildTextures;
use crate::geometry::level_collision_index::LevelCollisionIndex;
use crate::geometry::level_decal_index::LevelDecalIndex;
use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::geometry::level_geometry_conversion::LevelGeometryConversion;
use crate::geometry::level_geometry_decompile::LevelGeometryDecompile;
use crate::geometry::level_geometry_sources::LevelGeometrySources;
use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::geometry::level_mesh_merge::LevelMeshMerge;
use crate::geometry::level_mesh_part::LevelMeshPart;
use crate::instance::level_instance_library::LevelInstanceLibrary;
use crate::level_decompile_context::LevelDecompileContext;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;
use crate::surfaces::level_compiler_shader_reason::LevelCompilerShaderReason;
use crate::surfaces::level_shader_pairings::LevelShaderPairings;
use crate::surfaces::level_surface_inference::LevelSurfaceInference;
use crate::surfaces::level_surface_stats::LevelSurfaceStats;
use crate::tests::build::glass_part;
use crate::tests::fixtures::GUID;
use crate::tests::impostor::{bounds, lod as stood_lod, strip};
use crate::tests::ladder::breakable;
use crate::trees::level_lod_strip::LevelLodStrip;
use crate::trees::level_tree_impostor_atlas::LevelTreeImpostorAtlas;

fn square(x: f32) -> [[f32; 3]; 4] {
  [
    [x - 1.0, 0.0, -1.0],
    [x - 1.0, 0.0, 1.0],
    [x + 1.0, 0.0, 1.0],
    [x + 1.0, 0.0, -1.0],
  ]
}

fn chunk(id: u32, payload: &[u8]) -> XrfResult<Vec<u8>> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  writer.buffer = payload.to_vec();

  writer.flush_chunk_into_buffer(id)
}

fn geometry(squares: &[[[f32; 3]; 4]]) -> XrfResult<LevelGeomSource<InMemoryChunkDataSource>> {
  let mut vertices: Vec<u8> = 1u32.to_le_bytes().to_vec();

  // POSITION0:FLOAT3, then `D3DDECL_END`.
  vertices.extend_from_slice(&[0, 0, 0, 0, 2, 0, 0, 0]);
  vertices.extend_from_slice(&[0xFF, 0, 0, 0, 17, 0, 0, 0]);
  vertices.extend_from_slice(&(squares.len() as u32 * 4).to_le_bytes());

  for corner in squares.iter().flatten().flatten() {
    vertices.extend_from_slice(&corner.to_le_bytes());
  }

  let mut indices: Vec<u8> = 1u32.to_le_bytes().to_vec();

  indices.extend_from_slice(&(squares.len() as u32 * 6).to_le_bytes());

  for _ in squares {
    for index in [0u16, 1, 2, 0, 2, 3] {
      indices.extend_from_slice(&index.to_le_bytes());
    }
  }

  let mut bytes: Vec<u8> = chunk(LevelGeomFile::VERTEX_BUFFERS_CHUNK_ID, &vertices)?;

  bytes.extend(chunk(LevelGeomFile::INDEX_BUFFERS_CHUNK_ID, &indices)?);

  LevelGeomSource::open_from_bytes(bytes)
}

fn header(model_type: u8) -> OgfHeaderChunk {
  OgfHeaderChunk {
    version: 4,
    model_type,
    shader_id: 1,
    bounding_box: Aabb {
      min: Vector3d::ZERO,
      max: Vector3d::ZERO,
    },
    bounding_sphere: Sphere {
      center: Vector3d::ZERO,
      radius: 0.0,
    },
  }
}

fn drawable(index: u32) -> LevelVisual {
  LevelVisual {
    header: header(0),
    texture: None,
    geometry: Some(OgfGeometryContainerChunk {
      vertex_buffer_id: 0,
      vertex_base: index * 4,
      vertex_count: 4,
      index_buffer_id: 0,
      index_base: index * 6,
      index_count: 6,
    }),
    fastpath: None,
    children: Vec::new(),
    tree: None,
    lod: None,
    swi: None,
    swi_container: None,
  }
}

fn hierarchy(children: Vec<u32>) -> LevelVisual {
  LevelVisual {
    geometry: None,
    children,
    header: header(1),
    ..drawable(0)
  }
}

// The first sector a hierarchy over the west square, the second the east square as its own root.
fn level(portal_sectors: (u16, u16)) -> LevelFile {
  LevelFile {
    header: LevelHeaderChunk {
      xrlc_version: 14,
      xrlc_quality: 0,
    },
    shaders: Some(LevelShadersChunk {
      entries: vec![
        LevelShaderEntry::Empty,
        LevelShaderEntry::Reference(LevelShaderReference {
          shader: String::from("default"),
          textures: vec![String::from("floor\\floor_tile")],
        }),
      ],
    }),
    sectors: Some(LevelSectorsChunk {
      sectors: vec![
        LevelSector {
          portals: vec![0],
          root: 2,
        },
        LevelSector {
          portals: vec![0],
          root: 1,
        },
      ],
    }),
    portals: Some(LevelPortalsChunk {
      portals: vec![LevelPortal {
        sector_front: portal_sectors.0,
        sector_back: portal_sectors.1,
        vertices: vec![
          Vector3d::new(0.0, 0.0, -1.0),
          Vector3d::new(0.0, 2.0, -1.0),
          Vector3d::new(0.0, 2.0, 1.0),
          Vector3d::new(0.0, 0.0, 1.0),
          Vector3d::ZERO,
          Vector3d::ZERO,
        ],
        vertex_count: 4,
      }],
    }),
    lights: None,
    glows: None,
  }
}

fn decompile(level: &LevelFile) -> XrfResult<LevelGeometryDecompile> {
  decompile_with(level, vec![drawable(0), drawable(1), hierarchy(vec![0])], None, None)
}

// The two squares the sectors draw, then two a tree's subdivisions may draw in its own space.
fn decompile_with(
  level: &LevelFile,
  visuals: Vec<LevelVisual>,
  collision: Option<&mut LevelCollisionIndex>,
  inference: Option<&mut LevelSurfaceInference>,
) -> XrfResult<LevelGeometryDecompile> {
  decompile_from(level, visuals, collision, inference, None, None)
}

fn decompile_from(
  level: &LevelFile,
  visuals: Vec<LevelVisual>,
  collision: Option<&mut LevelCollisionIndex>,
  inference: Option<&mut LevelSurfaceInference>,
  library: Option<&LevelInstanceLibrary>,
  impostors: Option<&LevelTreeImpostorAtlas>,
) -> XrfResult<LevelGeometryDecompile> {
  LevelGeometryConversion::decompile(
    LevelGeometrySources {
      name: "test",
      level,
      visuals: &LevelVisualsChunk { visuals },
      geom: &geometry(&[square(-4.0), square(4.0), square(0.0), square(10.0)])?,
      collision,
      hom: None,
      som: None,
      decals: None,
      spawn: None,
      breakable_parts: &BTreeMap::new(),
      impostors,
      library,
      game_materials: None,
    },
    inference,
    &mut LevelDecompileContext::new(GUID),
  )
}

#[test]
fn decompiles_each_sector_into_a_shell_with_its_sector_and_portals() -> XrfResult {
  let decompiled: LevelGeometryDecompile = decompile(&level((0, 1)))?;

  assert_eq!(
    decompiled
      .objects
      .iter()
      .map(|object| object.reference.as_str())
      .collect::<Vec<_>>(),
    ["levels\\test\\test_sector_0", "levels\\test\\test_sector_1"]
  );
  assert_eq!(
    decompiled.stats,
    LevelGeometryStats {
      static_triangles: 4,
      faces: 4,
      ..LevelGeometryStats::default()
    }
  );

  let points = &decompiled.objects[1]
    .decompile
    .object
    .meshes
    .as_deref()
    .unwrap_or_default()[0]
    .points;

  assert!(
    points.contains(&Vector3d::new(5.0, 0.0, 1.0)),
    "a shell keeps the level's own positions"
  );

  for (placed, object) in decompiled.scene_objects.objects.iter().zip(&decompiled.objects) {
    assert_eq!(placed.object.name, object.reference);
    assert_eq!(placed.reference, object.reference);
    assert_eq!(placed.object.transform, EditableObjectTransform::default());
  }

  let sectors = &decompiled.sectors.objects;

  assert_eq!(
    sectors.iter().map(|it| it.object.name.as_str()).collect::<Vec<_>>(),
    ["sector_0000", "sector_0001"]
  );
  assert_eq!(
    sectors[1].items,
    [EditableSectorItem {
      object: String::from("levels\\test\\test_sector_1"),
      mesh: decompiled.objects[1]
        .decompile
        .object
        .meshes
        .as_deref()
        .unwrap_or_default()[0]
        .name
        .clone(),
    }]
  );
  assert!(sectors.iter().all(|sector| !sector.is_default));

  let portal = &decompiled.portals.objects[0];

  assert_eq!(
    (portal.sector_front.as_str(), portal.sector_back.as_str()),
    ("sector_0000", "sector_0001")
  );
  assert_eq!(portal.vertices.len(), 4, "only the corners the portal spans");

  Ok(())
}

#[test]
fn places_library_objects_found_in_the_shells_and_counts_their_triangles() -> XrfResult {
  // The library's square is one of the level's own, decompiled without a library: it stands where both squares do.
  let mut library: LevelInstanceLibrary = LevelInstanceLibrary::default();
  let shell: &EditableObjectFile = &decompile(&level((0, 1)))?.objects[1].decompile.object;

  library.add(
    String::from("statics\\square"),
    PathBuf::from("square.object"),
    shell,
    None,
  );

  let decompiled: LevelGeometryDecompile = decompile_from(
    &level((0, 1)),
    vec![drawable(0), drawable(1), hierarchy(vec![0])],
    None,
    None,
    Some(&library),
    None,
  )?;

  assert_eq!(
    decompiled.stats,
    LevelGeometryStats {
      static_triangles: 4,
      instances: 2,
      instance_objects: 1,
      instance_triangles: 4,
      ..LevelGeometryStats::default()
    }
  );
  assert!(decompiled.objects.is_empty(), "no shell is left to write");
  assert_eq!(
    decompiled
      .scene_objects
      .objects
      .iter()
      .map(|it| it.reference.as_str())
      .collect::<Vec<_>>(),
    ["statics\\square", "statics\\square"]
  );

  // Each sector names the placement standing in it, so the Build keeps each square in its own sector.
  for (sector, placed) in decompiled.sectors.objects.iter().zip(&decompiled.scene_objects.objects) {
    assert_eq!(sector.items.len(), 1);
    assert_eq!(sector.items[0].object, placed.object.name);
  }

  Ok(())
}

#[test]
fn keeps_each_sector_a_library_object_spans_by_the_meshes_it_holds() -> XrfResult {
  // One library object of two meshes, a square in each sector: the editor puts each mesh in a sector of its own, so
  // neither sector draws a shell and each names one mesh of the one placement.
  let shells: Vec<ObjectDecompile> = decompile(&level((0, 1)))?
    .objects
    .into_iter()
    .map(|object| object.decompile)
    .collect();
  let object: ObjectDecompile = LevelMeshMerge::merge(
    ["west", "east"]
      .into_iter()
      .zip(shells)
      .map(|(name, decompile)| LevelMeshPart {
        name: String::from(name),
        decompile,
      })
      .collect(),
  )
  .expect("the shells are two parts");
  let mut library: LevelInstanceLibrary = LevelInstanceLibrary::default();

  library.add(
    String::from("statics\\squares"),
    PathBuf::from("squares.object"),
    &object.object,
    None,
  );

  let decompiled: LevelGeometryDecompile = decompile_from(
    &level((0, 1)),
    vec![drawable(0), drawable(1), hierarchy(vec![0])],
    None,
    None,
    Some(&library),
    None,
  )?;

  assert_eq!(decompiled.stats.instances, 1);
  assert_eq!(decompiled.stats.empty_sectors, 0);
  assert!(decompiled.findings.is_empty(), "{:?}", decompiled.findings);
  assert!(decompiled.objects.is_empty(), "no shell is left to write");

  let placed: &str = decompiled.scene_objects.objects[0].object.name.as_str();
  let sectors = &decompiled.sectors.objects;

  assert_eq!(sectors.len(), 2, "every sector is kept");

  let mut meshes: Vec<&str> = sectors
    .iter()
    .map(|sector| {
      assert_eq!(sector.items.len(), 1, "{sector:?}");
      assert_eq!(sector.items[0].object, placed);

      sector.items[0].mesh.as_str()
    })
    .collect();

  meshes.sort_unstable();

  assert_eq!(meshes, ["east", "west"], "each sector names a mesh of its own");
  assert_eq!(decompiled.portals.objects.len(), 1, "the portal joining them is kept");

  Ok(())
}

#[test]
fn leaves_sectors_and_portals_out_where_a_sector_draws_no_static_geometry() -> XrfResult {
  let mut level: LevelFile = level((0, 1));

  // The second sector's root is a hierarchy over nothing.
  level.sectors.as_mut().expect("the level holds sectors").sectors[1].root = 3;

  let decompiled: LevelGeometryDecompile = decompile_with(
    &level,
    vec![drawable(0), drawable(1), hierarchy(vec![0]), hierarchy(Vec::new())],
    None,
    None,
  )?;

  assert_eq!(
    decompiled.objects.len(),
    1,
    "the drawing sector's shell is still written"
  );
  assert_eq!(decompiled.stats.empty_sectors, 1);
  assert!(decompiled.sectors.objects.is_empty());
  assert!(decompiled.portals.objects.is_empty());
  assert_eq!(decompiled.findings.len(), 1);
  assert_eq!(decompiled.findings[0].object, "sector 1");

  Ok(())
}

fn tree(index: u32, placement: Matrix4x4) -> LevelVisual {
  let color: OgfTreeColor = OgfTreeColor {
    rgb: Vector3d::ZERO,
    hemi: 0.0,
    sun: 0.0,
  };

  LevelVisual {
    tree: Some(OgfTreeDefinitionChunk {
      transform: placement,
      scale: color.clone(),
      bias: color,
    }),
    ..drawable(index)
  }
}

fn lod(children: Vec<u32>) -> LevelVisual {
  LevelVisual {
    lod: Some(Err(XrfError::invalid("no impostor"))),
    ..hierarchy(children)
  }
}

#[test]
fn folds_tree_visuals_into_models_and_their_placements() -> XrfResult {
  let at = |x: f32| Matrix4x4::from_translation(&Vector3d::new(x, 0.0, 20.0));
  let decompiled: LevelGeometryDecompile = decompile_with(
    &level((0, 1)),
    vec![
      drawable(0),
      LevelVisual {
        children: vec![9],
        ..drawable(1)
      },
      hierarchy(vec![0, 5, 6]),
      tree(2, at(1.0)),
      tree(3, at(1.0)),
      lod(vec![3, 4]),
      lod(vec![8, 7]),
      tree(2, at(2.0)),
      tree(3, at(2.0)),
      tree(2, at(3.0)),
    ],
    None,
    None,
  )?;

  assert_eq!(
    (
      decompiled.stats.tree_models,
      decompiled.stats.tree_placements,
      decompiled.stats.tree_triangles
    ),
    (2, 3, 10)
  );

  let models: Vec<_> = decompiled
    .objects
    .iter()
    .filter(|object| object.reference.contains("_tree_"))
    .collect();

  assert_eq!(
    models.iter().map(|model| model.reference.as_str()).collect::<Vec<_>>(),
    ["levels\\test\\test_tree_0", "levels\\test\\test_tree_1"]
  );
  assert!(
    models
      .iter()
      .all(|model| model.decompile.object.flags & EditableObjectFile::MULTIPLE_USAGE_FLAG != 0)
  );

  let points: Vec<Vector3d> = models[0]
    .decompile
    .object
    .meshes
    .iter()
    .flatten()
    .flat_map(|mesh| mesh.points.iter().copied())
    .collect();

  assert!(
    points.contains(&Vector3d::new(-1.0, 0.0, -1.0)) && points.contains(&Vector3d::new(11.0, 0.0, 1.0)),
    "a model keeps both subdivisions in its own space: {points:?}"
  );

  let placed: Vec<(&str, Vector3d)> = decompiled
    .scene_objects
    .objects
    .iter()
    .filter(|object| object.reference.contains("_tree_"))
    .map(|object| (object.reference.as_str(), object.object.transform.position))
    .collect();

  assert_eq!(
    placed,
    [
      ("levels\\test\\test_tree_0", Vector3d::new(1.0, 0.0, 20.0)),
      ("levels\\test\\test_tree_0", Vector3d::new(2.0, 0.0, 20.0)),
      ("levels\\test\\test_tree_1", Vector3d::new(3.0, 0.0, 20.0)),
    ]
  );
  assert_eq!(
    decompiled
      .sectors
      .objects
      .iter()
      .map(|sector| sector.items.len())
      .collect::<Vec<_>>(),
    [3, 2],
    "each sector names its shell and the placements standing in it"
  );

  Ok(())
}

// The Build loads a placement's strips by its object's library name.
#[test]
fn names_the_strips_of_a_library_trees_impostor_for_it() -> XrfResult {
  let placement: Matrix4x4 = Matrix4x4::from_translation(&Vector3d::new(1.0, 0.0, 20.0));
  let strips: [RgbaImage; 2] = [strip(7), strip(8)];
  let merged: LevelBuildAtlas = LevelBuildAtlas::merge(&[&strips], &LevelBuildAtlas::LOD_SIZES).expect("a fit");
  let atlas: LevelTreeImpostorAtlas = LevelTreeImpostorAtlas::new(merged.layers[0].clone(), merged.layers[1].clone())?;
  let impostor: OgfLodDefinitionChunk = stood_lod(
    &merged.places[0],
    &bounds((-1.0, 0.0, -1.0), (1.0, 2.0, 1.0)),
    &placement,
  );
  // The second sector's square, and a tree under its impostor in the first.
  let visuals = || {
    vec![
      drawable(0),
      drawable(1),
      hierarchy(vec![0, 4]),
      tree(2, placement),
      LevelVisual {
        lod: Some(Ok(impostor.clone())),
        ..hierarchy(vec![3])
      },
    ]
  };
  let names = |decompiled: &LevelGeometryDecompile| -> Vec<(String, bool)> {
    decompiled
      .textures
      .iter()
      .map(|texture| (texture.name.clone(), texture.is_library))
      .collect()
  };
  let alone: LevelGeometryDecompile = decompile_from(&level((0, 1)), visuals(), None, None, None, Some(&atlas))?;

  assert_eq!(
    names(&alone),
    [
      (String::from("lod\\lod_levels_test_test_tree_0"), false),
      (String::from("lod\\lod_levels_test_test_tree_0_nm"), false),
    ]
  );

  let model: &EditableObjectFile = &alone
    .objects
    .iter()
    .find(|object| object.reference.contains("_tree_"))
    .expect("a tree model")
    .decompile
    .object;
  let mut library: LevelInstanceLibrary = LevelInstanceLibrary::default();

  library.add(String::from("trees\\pine"), PathBuf::from("pine.object"), model, None);

  let decompiled: LevelGeometryDecompile =
    decompile_from(&level((0, 1)), visuals(), None, None, Some(&library), Some(&atlas))?;

  assert_eq!(
    decompiled
      .trees
      .iter()
      .map(|tree| tree.reference.as_str())
      .collect::<Vec<_>>(),
    ["trees\\pine"]
  );
  assert_eq!(
    (decompiled.stats.library_tree_models, decompiled.stats.tree_impostors),
    (1, 1)
  );
  assert_eq!(
    names(&decompiled),
    [
      (String::from("lod\\lod_trees_pine"), true),
      (String::from("lod\\lod_trees_pine_nm"), true),
    ]
  );
  assert_eq!(
    xrf_dds::DdsFile::read_from_vec(decompiled.textures[0].bytes.clone())?
      .decode_rgba(0)?
      .dimensions(),
    (LevelLodStrip::WIDTH, LevelLodStrip::HEIGHT),
    "a whole strip, as the Build loads it"
  );

  let textures: PathBuf =
    GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "library_tree_strips"))?;
  let path: PathBuf = decompiled.textures[0].get_path(&textures)?;

  assert!(!decompiled.textures[0].is_held_at(&path));

  let own: Vec<u8> = LevelLodStrip::encode(&strip(9))?;
  let read = |bytes: &[u8]| -> XrfResult<RgbaImage> { xrf_dds::DdsFile::read_from_bytes(bytes)?.decode_rgba(0) };
  let name: &str = &decompiled.textures[0].name;

  std::fs::create_dir_all(path.parent().expect("a directory"))?;
  std::fs::write(&path, &own)?;

  assert!(decompiled.textures[0].is_held_at(&path), "the library's own is kept");
  assert_eq!(
    LevelBuildTextures::new(Some(&DirectorySource::new(vec![textures])), &decompiled.textures).read("strip", name)?,
    read(&own)?,
    "a build from the decompile in memory reads the library's own, as one from the written decompile does"
  );
  assert_eq!(
    LevelBuildTextures::new(None, &decompiled.textures).read("strip", name)?,
    read(&decompiled.textures[0].bytes)?,
    "the cut strip stands in without a root"
  );
  assert!(
    !LevelSceneTextureFile {
      is_library: false,
      ..decompiled.textures[0].clone()
    }
    .is_held_at(&path),
    "a model's own strip is written over its earlier decompile"
  );

  Ok(())
}

// GSC hid trees by scaling them to nothing, so no box reads back through the placement; the Build stands a library
// tree's impostor in the library object's own box.
#[test]
fn fits_no_impostor_box_for_a_model_a_library_tree_stands_for() -> XrfResult {
  // Far enough out that the impostor's corners, stored in the level's space, fall within a step of f32 of each other.
  let placement: Matrix4x4 = Matrix4x4::from_translation(&Vector3d::new(118.3, 121.7, 115.9))
    .multiply(&Matrix4x4::from_scale(&Vector3d::new(1e-6, 1e-6, 1e-6)));
  let strips: [RgbaImage; 2] = [strip(7), strip(8)];
  let merged: LevelBuildAtlas = LevelBuildAtlas::merge(&[&strips], &LevelBuildAtlas::LOD_SIZES).expect("a fit");
  let atlas: LevelTreeImpostorAtlas = LevelTreeImpostorAtlas::new(merged.layers[0].clone(), merged.layers[1].clone())?;
  let impostor: OgfLodDefinitionChunk = stood_lod(
    &merged.places[0],
    &bounds((-1.0, -1.0, -1.0), (1.0, 2.0, 1.0)),
    &placement,
  );
  let visuals = || {
    vec![
      drawable(0),
      drawable(1),
      hierarchy(vec![0, 4]),
      tree(2, placement),
      LevelVisual {
        lod: Some(Ok(impostor.clone())),
        ..hierarchy(vec![3])
      },
    ]
  };
  let alone: LevelGeometryDecompile = decompile_from(&level((0, 1)), visuals(), None, None, None, Some(&atlas))?;

  assert_eq!(
    alone
      .findings
      .iter()
      .map(|finding| finding.object.as_str())
      .collect::<Vec<_>>(),
    ["levels\\test\\test_tree_0"],
    "the placement lets no box through"
  );
  assert_eq!((alone.stats.tree_models, alone.stats.tree_impostors), (1, 1));

  let model: &EditableObjectFile = &alone
    .objects
    .iter()
    .find(|object| object.reference.contains("_tree_"))
    .expect("a tree model")
    .decompile
    .object;
  let mut library: LevelInstanceLibrary = LevelInstanceLibrary::default();

  library.add(String::from("trees\\bush"), PathBuf::from("bush.object"), model, None);

  let decompiled: LevelGeometryDecompile =
    decompile_from(&level((0, 1)), visuals(), None, None, Some(&library), Some(&atlas))?;

  assert!(decompiled.findings.is_empty(), "{:?}", decompiled.findings);
  assert_eq!(
    (
      decompiled.stats.library_tree_models,
      decompiled.stats.tree_models,
      decompiled.stats.tree_impostors
    ),
    (1, 0, 1)
  );

  Ok(())
}

const STONE: u16 = 3;
const EARTH: u16 = 5;

// The earth face lies beneath the east square, where only a ray finds it.
fn collision(with_earth: bool, with_wall: bool) -> XrfResult<LevelCollisionIndex> {
  let face = |vertices: [u32; 3], material: u16, sector: u16| LevelCformFace {
    vertices,
    material,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector,
  };
  let [a, b, c, d] = square(-4.0).map(|[x, y, z]| Vector3d::new(x, y, z));
  let mut vertices: Vec<Vector3d> = vec![a, b, c, d];
  let mut faces: Vec<LevelCformFace> = vec![face([0, 2, 1], STONE, 0), face([0, 3, 2], STONE, 0)];

  if with_earth {
    vertices.extend([
      Vector3d::new(2.0, 0.0, -3.0),
      Vector3d::new(2.0, 0.0, 6.0),
      Vector3d::new(11.0, 0.0, -3.0),
    ]);
    faces.push(face([4, 5, 6], EARTH, 1));
  }

  if with_wall {
    let base: u32 = vertices.len() as u32;

    vertices.extend([
      Vector3d::new(20.0, 0.0, 0.0),
      Vector3d::new(20.0, 3.0, 0.0),
      Vector3d::new(24.0, 0.0, 0.0),
    ]);
    faces.push(face([base, base + 1, base + 2], STONE, 1));
  }

  Ok(LevelCollisionIndex::new(LevelCformGeometry::new(vertices, faces)?))
}

fn inference() -> LevelSurfaceInference {
  let shader = |name: &str, flags: u32| ShaderCompilerShader {
    name: String::from(name),
    name_trailing: Vec::new(),
    flags,
    vertex_translucency: 0.0,
    vertex_ambient: 0.0,
    lightmap_density: 1.0,
  };

  LevelSurfaceInference::new(
    GameMtlFile::new(
      vec![
        GameMtlMaterial::new(u32::from(STONE), "materials\\stone"),
        GameMtlMaterial::new(u32::from(EARTH), "materials\\earth"),
      ],
      Vec::new(),
    ),
    ShaderCompilerFile {
      shaders: vec![
        shader("default", 0b0011),
        shader("def_shaders\\def_vertex", 0b1011),
        shader("def_shaders\\def_vertex_ghost", 0b1010),
      ],
    },
    LevelShaderPairings::default(),
  )
}

fn dress_of(decompiled: &LevelGeometryDecompile) -> Vec<Vec<(String, String)>> {
  decompiled
    .objects
    .iter()
    .map(|object| {
      object
        .decompile
        .object
        .surfaces
        .as_deref()
        .unwrap_or_default()
        .iter()
        .map(|surface| (surface.compiler_shader.clone(), surface.game_material.clone()))
        .collect()
    })
    .collect()
}

fn decompile_dressed(
  collision: &mut LevelCollisionIndex,
  inference: &mut LevelSurfaceInference,
) -> XrfResult<LevelGeometryDecompile> {
  decompile_with(
    &level((0, 1)),
    vec![drawable(0), drawable(1), hierarchy(vec![0])],
    Some(collision),
    Some(inference),
  )
}

#[test]
fn dresses_surfaces_from_the_collision_faces_they_lie_on() -> XrfResult {
  let mut inference: LevelSurfaceInference = inference();
  let decompiled: LevelGeometryDecompile = decompile_dressed(&mut collision(true, false)?, &mut inference)?;
  let vertex = String::from("def_shaders\\def_vertex");

  assert_eq!(
    dress_of(&decompiled),
    [
      vec![(vertex.clone(), String::from("materials\\stone"))],
      vec![(vertex, String::from("materials\\earth"))]
    ],
    "vertex lit, as their vertices keep no lightmap coordinates, and colliding"
  );

  let stats: LevelSurfaceStats = inference.into_stats();

  assert_eq!(
    (
      stats.exact_triangles,
      stats.traced_triangles,
      stats.uncollided_triangles
    ),
    (2, 2, 0)
  );
  assert_eq!(
    stats.compiler_shaders.len(),
    1,
    "one engine shader, one kind of evidence"
  );
  assert_eq!(
    stats.compiler_shaders[0].reason,
    LevelCompilerShaderReason::CommonestFit
  );

  Ok(())
}

#[test]
fn counts_the_collision_a_trees_triangles_lie_on_as_the_trees_where_surfaces_are_inferred() -> XrfResult {
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: STONE,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let placement: Matrix4x4 = Matrix4x4::from_translation(&Vector3d::new(0.0, 0.0, 20.0));
  // The trunk's collision: the tree's square, placed.
  let trunk: Vec<Vector3d> = square(0.0)
    .iter()
    .map(|[x, y, z]| placement.transform_point(&Vector3d::new(*x, *y, *z)))
    .collect();
  let mut collision: LevelCollisionIndex =
    LevelCollisionIndex::new(LevelCformGeometry::new(trunk, vec![face([0, 2, 1]), face([0, 3, 2])])?);
  let decompiled: LevelGeometryDecompile = decompile_with(
    &level((0, 1)),
    vec![drawable(0), drawable(1), hierarchy(vec![0, 3]), tree(2, placement)],
    Some(&mut collision),
    Some(&mut inference()),
  )?;

  assert_eq!(decompiled.stats.tree_triangles, 2);
  assert_eq!(
    decompiled.stats.tree_collision_faces, 2,
    "the trunk's faces are the tree's, though the tree is dressed from them"
  );

  Ok(())
}

#[test]
fn gives_a_surface_on_no_collision_face_a_compiler_shader_of_no_collision() -> XrfResult {
  let mut inference: LevelSurfaceInference = inference();
  let decompiled: LevelGeometryDecompile = decompile_dressed(&mut collision(false, false)?, &mut inference)?;

  assert_eq!(
    dress_of(&decompiled)[1],
    [(
      String::from("def_shaders\\def_vertex_ghost"),
      String::from(SurfaceDress::DEFAULT_SETTING)
    )]
  );
  assert_eq!(inference.into_stats().uncollided_triangles, 2);

  Ok(())
}

#[test]
fn gathers_collision_no_render_triangle_draws_into_its_own_object_by_sector() -> XrfResult {
  let decompiled: LevelGeometryDecompile = decompile_dressed(&mut collision(true, true)?, &mut inference())?;
  let collision = decompiled.objects.last().expect("the collision object is written last");
  let meshes = collision.decompile.object.meshes.as_deref().unwrap_or_default();

  assert_eq!(collision.reference, "levels\\test\\test_collision");
  assert_eq!(collision.source, "level.cform", "its sidecar names the collision form");
  assert_eq!(decompiled.objects[0].source, "level.geom");
  assert_eq!(
    meshes
      .iter()
      .map(|mesh| (mesh.name.as_str(), mesh.faces.len()))
      .collect::<Vec<_>>(),
    [("collision_1", 2)],
    "the sector's lone collision face, halved for the Level Editor"
  );
  assert_eq!(
    dress_of(&decompiled).last().cloned().unwrap_or_default(),
    [(
      String::from(LevelGeometryConversion::COLLISION_COMPILER_SHADER),
      String::from("materials\\stone")
    )]
  );
  assert_eq!(
    decompiled.sectors.objects[1].items.last(),
    Some(&EditableSectorItem {
      object: collision.reference.clone(),
      mesh: String::from("collision_1"),
    }),
    "the sector its faces lie in names its mesh"
  );
  assert_eq!(
    (decompiled.stats.collision_faces, decompiled.stats.collision_only_faces),
    (4, 1)
  );
  assert!(
    decompiled
      .scene_objects
      .objects
      .iter()
      .any(|placed| placed.reference == collision.reference)
  );

  Ok(())
}

#[test]
fn drops_the_static_copies_of_wall_marks() -> XrfResult {
  let corner = |[x, y, z]: [f32; 3]| LevelWallmarkVertex {
    position: Vector3d::new(x, y, z),
    color: 0,
    u: 0.0,
    v: 0.0,
  };
  let east: [[f32; 3]; 4] = square(4.0);
  // The Build adds each decal to the static faces too: here one triangle of the east square, a slot of its texture.
  let wallmarks: LevelWallmarksFile = LevelWallmarksFile {
    slots: vec![LevelWallmarkSlot {
      shader: String::from("default"),
      texture: String::from("floor\\floor_tile"),
      marks: vec![LevelWallmark {
        center: Vector3d::new(4.0, 0.0, 0.0),
        radius: 1.5,
        vertices: vec![corner(east[0]), corner(east[1]), corner(east[2])],
      }],
    }],
  };
  let decompiled: LevelGeometryDecompile = LevelGeometryConversion::decompile(
    LevelGeometrySources {
      name: "test",
      level: &level((0, 1)),
      visuals: &LevelVisualsChunk {
        visuals: vec![drawable(0), drawable(1), hierarchy(vec![0])],
      },
      geom: &geometry(&[square(-4.0), east])?,
      collision: None,
      hom: None,
      som: None,
      decals: Some(&LevelDecalIndex::new(&wallmarks)),
      spawn: None,
      breakable_parts: &BTreeMap::new(),
      impostors: None,
      library: None,
      game_materials: None,
    },
    None,
    &mut LevelDecompileContext::new(GUID),
  )?;

  assert_eq!(
    (
      decompiled.stats.static_triangles,
      decompiled.stats.faces,
      decompiled.stats.decal_triangles
    ),
    (4, 3, 1),
    "the decal's copy is counted, not written"
  );

  Ok(())
}

#[test]
fn decompiles_a_part_no_breakable_places_into_an_object_the_scene_does_not_place() -> XrfResult {
  let parts: BTreeMap<String, OgfFile> = BTreeMap::from([
    (String::from("meshes/brkbl#0.ogf"), glass_part(10.0)?),
    (String::from("meshes/brkbl#3.ogf"), glass_part(20.0)?),
  ]);
  let spawn: LevelSpawnFile = LevelSpawnFile {
    objects: vec![LevelSpawnObject::from_alife_object(
      0,
      &breakable(Vector3d::new(10.0, 0.5, 0.0)),
    )?],
  };
  let decompiled: LevelGeometryDecompile = LevelGeometryConversion::decompile(
    LevelGeometrySources {
      name: "test",
      level: &level((0, 1)),
      visuals: &LevelVisualsChunk {
        visuals: vec![drawable(0), drawable(1), hierarchy(vec![0])],
      },
      geom: &geometry(&[square(-4.0), square(4.0)])?,
      collision: None,
      hom: None,
      som: None,
      decals: None,
      spawn: Some(&spawn),
      breakable_parts: &parts,
      impostors: None,
      library: None,
      game_materials: None,
    },
    None,
    &mut LevelDecompileContext::new(GUID),
  )?;
  let unplaced: &LevelDecompiledObject = decompiled
    .objects
    .iter()
    .find(|object| object.source == "meshes/brkbl#3.ogf")
    .expect("the part no breakable places comes back");

  assert_eq!(
    (decompiled.stats.breakables, decompiled.stats.unplaced_breakables),
    (1, 1)
  );
  assert_eq!(unplaced.reference, "levels\\test\\test_unplaced_breakable_3");
  assert_eq!(
    unplaced.transform,
    EditableObjectTransform::default(),
    "in its box's frame"
  );
  assert!(
    decompiled
      .scene_objects
      .objects
      .iter()
      .any(|object| object.reference == "levels\\test\\test_breakable_0"),
    "the placed part's object is placed"
  );
  assert!(
    !decompiled
      .scene_objects
      .objects
      .iter()
      .any(|object| object.reference == unplaced.reference),
    "the unplaced part's is not"
  );

  Ok(())
}

#[test]
fn takes_a_triangle_xrlc_measures_no_area_in_for_a_needle() {
  // One of the faces of `labx8`'s compiled geometry xrLC refused: 11 m long, about 2 mm across.
  assert!(LevelGeometryConversion::is_needle(&[
    Vector3d::new(-75.476135, 2.162382, 99.757_22),
    Vector3d::new(-75.4795, -1.505456, 99.757_22),
    Vector3d::new(-75.4795, -8.841132, 99.757_22),
  ]));
  assert!(LevelGeometryConversion::is_needle(&[Vector3d::ZERO; 3]));
  // A sliver a centimetre across holds area enough.
  assert!(!LevelGeometryConversion::is_needle(&[
    Vector3d::new(0.0, 0.0, 0.0),
    Vector3d::new(5.0, 0.01, 0.0),
    Vector3d::new(10.0, 0.0, 0.0),
  ]));
}

#[test]
fn refuses_a_portal_joining_a_sector_the_level_does_not_hold() -> XrfResult {
  let error = decompile(&level((0, 5))).expect_err("a portal past the sectors is refused");

  assert!(error.to_string().contains("joins sector 5"), "{error}");

  Ok(())
}
