use std::path::PathBuf;

use xray_chunk::ChunkWriter;
use xray_editable_level::EditableDetailObjectTool;
use xray_level::{DetailModel, DetailVertex, LevelDetailsFile, LevelDetailsHeader, LevelDetailsSlot};
use xray_object_rawdata::ObjectDecompiler;
use xrf_dds::{DdsEncoding, DdsFile, DdsMipChain, DdsMipmaps, ImageFormat, Quality};
use xrf_error::XrfResult;
use xrf_fs::DirectorySource;
use xrf_image::{Rgba, RgbaImage};
use xrf_job::JobHandle;
use xrf_math::{Vector2d, Vector3d};
use xrf_testing::GeneratedResources;

use crate::build::level_build_atlas::LevelBuildAtlas;
use crate::build::level_build_atlas_place::LevelBuildAtlasPlace;
use crate::build::level_build_details::LevelBuildDetails;
use crate::build::level_build_library::LevelBuildLibrary;
use crate::build::level_build_textures::LevelBuildTextures;
use crate::details::level_detail_atlas::LevelDetailAtlas;
use crate::details::level_detail_conversion::LevelDetailConversion;
use crate::details::level_detail_decompile::LevelDetailDecompile;
use crate::details::level_detail_library::LevelDetailLibrary;
use crate::details::level_detail_source::LevelDetailSource;
use crate::details::level_detail_sources::LevelDetailSources;
use crate::scene::level_decompile_report::LevelDecompileReport;
use crate::scene::level_decompile_request::LevelDecompileRequest;
use crate::scene::level_scene_decompiler::LevelSceneDecompiler;
use crate::scene::level_scene_object_file::LevelSceneObjectFile;

fn quad(size: f32, uv: impl Fn(f32, f32) -> (f32, f32)) -> DetailModel {
  DetailModel {
    shader: String::from("details\\blend"),
    texture: String::from("detail\\detail_grass"),
    flags: 0,
    min_scale: 0.5,
    max_scale: 2.0,
    vertices: [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
      .into_iter()
      .map(|(x, y)| {
        let (u, v) = uv(x, y);

        DetailVertex {
          position: Vector3d::new(x * size, y * size, 0.0),
          u,
          v,
        }
      })
      .collect(),
    indices: vec![0, 1, 2, 0, 2, 3],
  }
}

fn slot(corners: [u8; 4]) -> [u32; 4] {
  let objects: u64 = corners
    .iter()
    .enumerate()
    .fold(0, |word, (corner, id)| word | (u64::from(*id) << (20 + 6 * corner)));
  let word: u64 = 1000 | (12 << 12) | objects | (0xFFFFF << 44);

  [word as u32, (word >> 32) as u32, 0x1234, 0x5678]
}

fn details(objects: Vec<DetailModel>, slots: Vec<[u32; 4]>) -> LevelDetailsFile {
  LevelDetailsFile {
    header: LevelDetailsHeader {
      version: LevelDetailsFile::CURRENT_VERSION,
      object_count: objects.len() as u32,
      offset_x: 4,
      offset_z: 2,
      size_x: slots.len() as u32,
      size_z: 1,
    },
    objects,
    slots,
  }
}

fn library() -> LevelDetailLibrary {
  LevelDetailLibrary::new(vec![
    LevelDetailSource {
      reference: String::from("detail\\small"),
      path: PathBuf::new(),
      model: quad(1.0, |u, v| (u, v)),
    },
    LevelDetailSource {
      reference: String::from("detail\\grass"),
      path: PathBuf::new(),
      model: quad(2.0, |u, v| (u, v)),
    },
  ])
}

fn sources<'a>(
  file: &'a LevelDetailsFile,
  library: &'a LevelDetailLibrary,
  atlas: Option<&'a LevelDetailAtlas>,
) -> LevelDetailSources<'a> {
  LevelDetailSources {
    file,
    library,
    atlas,
    restored_name: None,
  }
}

#[test]
fn decompiles_details_into_the_library_objects_drawing_them() {
  let mut atlas: DetailModel = quad(2.0, |u, v| (0.25 * u + 0.5, 0.5 * v));
  let turned: DetailModel = quad(1.0, |u, v| (0.125 * v, 0.25 * u + 0.75));
  let unknown: DetailModel = quad(3.0, |u, v| (u, v));

  atlas.flags = 1;
  atlas.min_scale = 0.8;

  let file: LevelDetailsFile = details(
    vec![atlas, unknown, turned],
    vec![slot([0, 1, 2, 63]), slot([63, 63, 63, 63])],
  );
  let LevelDetailDecompile { tool, findings, .. } =
    LevelDetailConversion::decompile(sources(&file, &library(), None)).expect("the details decompile");
  let tool: EditableDetailObjectTool = tool.expect("two models found");

  assert_eq!(
    tool
      .objects
      .iter()
      .map(|object| (object.reference.as_str(), object.flags, object.min_scale))
      .collect::<Vec<_>>(),
    [("detail\\grass", 1, 0.8), ("detail\\small", 0, 0.5)]
  );
  assert_eq!(findings.len(), 1);
  assert_eq!(findings[0].object, "detail object 1");
  assert_eq!(
    (0..LevelDetailsSlot::CORNERS)
      .map(|corner| LevelDetailsSlot::get_object(&tool.slots[0], corner))
      .collect::<Vec<_>>(),
    [Some(0), None, Some(1), None]
  );
  assert_eq!(tool.slots[0][1] >> 12, 0, "the light zeroed");
  assert_eq!((tool.slots[0][0] & 0xF_FFFF), 1000 | (12 << 12), "the height kept");
  assert_eq!(
    [tool.slots[0][2], tool.slots[0][3]],
    [0x1234, 0x5678],
    "the densities kept"
  );
  assert_eq!(
    (tool.header.object_count, tool.header.offset_x, tool.header.size_x),
    (2, 4, 2)
  );
}

// The Build refuses a detail tool with nothing to merge into its atlas.
#[test]
fn leaves_the_tool_out_where_no_model_is_found() {
  let file: LevelDetailsFile = details(vec![quad(3.0, |u, v| (u, v))], vec![slot([0, 63, 63, 63])]);
  let decompile: LevelDetailDecompile =
    LevelDetailConversion::decompile(sources(&file, &LevelDetailLibrary::default(), None))
      .expect("the details decompile");

  assert!(decompile.tool.is_none());
  assert_eq!(decompile.findings.len(), 1);
}

#[test]
fn matches_no_model_whose_coordinates_are_no_remap() {
  let bent: DetailModel = quad(2.0, |u, v| (u + 0.3 * v, v));

  assert_eq!(library().find(&bent), None);
  assert_eq!(
    library().find(&quad(2.0, |u, v| (u, v))).map(|found| found.reference),
    Some("detail\\grass")
  );
}

#[test]
fn cuts_the_found_objects_textures_from_the_level_atlas() -> XrfResult {
  const RED: Rgba<u8> = Rgba([255, 0, 0, 255]);
  const BLUE: Rgba<u8> = Rgba([0, 0, 255, 255]);
  const GREEN: Rgba<u8> = Rgba([0, 255, 0, 255]);

  // One DXT1 block per colour, which it keeps exactly.
  let wide: RgbaImage = RgbaImage::from_fn(64, 32, |x, y| if x < 32 && y < 16 { RED } else { GREEN });
  let turned: RgbaImage = RgbaImage::from_fn(32, 16, |x, _| if x < 16 { RED } else { BLUE });
  let wide_place: LevelBuildAtlasPlace = LevelBuildAtlasPlace {
    offset: Vector2d::new(0.0, 0.0),
    scale: Vector2d::new(0.5, 0.5),
    is_rotated: false,
  };
  let turned_place: LevelBuildAtlasPlace = LevelBuildAtlasPlace {
    offset: Vector2d::new(0.5, 0.0),
    scale: Vector2d::new(0.125, 0.5),
    is_rotated: true,
  };
  let mut image: RgbaImage = RgbaImage::from_pixel(128, 64, Rgba([0, 0, 0, 255]));

  for (x, y, pixel) in wide.enumerate_pixels() {
    image.put_pixel(x, y, *pixel);
  }

  for (x, y, pixel) in turned.enumerate_pixels() {
    image.put_pixel(64 + y, x, *pixel);
  }

  let atlas: LevelDetailAtlas = LevelDetailAtlas::read_from_bytes(LevelBuildDetails::encode(&image)?)?;
  let source = |size: f32, texture: &str| DetailModel {
    texture: String::from(texture),
    ..quad(size, |u, v| (u, v))
  };
  let stored = |size: f32, place: LevelBuildAtlasPlace| DetailModel {
    texture: String::from(LevelBuildDetails::ATLAS_TEXTURE),
    ..quad(size, |u, v| place.remap(u, v))
  };
  let library: LevelDetailLibrary = LevelDetailLibrary::new(vec![
    LevelDetailSource {
      reference: String::from("detail\\wide"),
      path: PathBuf::new(),
      model: source(1.0, "det\\det_wide"),
    },
    LevelDetailSource {
      reference: String::from("detail\\turned"),
      path: PathBuf::new(),
      model: source(2.0, "det\\det_turned"),
    },
    LevelDetailSource {
      reference: String::from("detail\\wide_too"),
      path: PathBuf::new(),
      model: source(3.0, "det\\det_wide"),
    },
    LevelDetailSource {
      reference: String::from("detail\\between"),
      path: PathBuf::new(),
      model: source(4.0, "det\\det_between"),
    },
  ]);
  let between: DetailModel = DetailModel {
    texture: String::from(LevelBuildDetails::ATLAS_TEXTURE),
    ..quad(4.0, |u, v| (0.25 * u + 0.3 / 128.0, 0.25 * v))
  };
  let file: LevelDetailsFile = details(
    vec![
      stored(1.0, wide_place),
      stored(2.0, turned_place),
      stored(3.0, wide_place),
      between,
    ],
    vec![slot([0, 1, 2, 3])],
  );
  let LevelDetailDecompile {
    tool,
    textures,
    findings,
    ..
  } = LevelDetailConversion::decompile(sources(&file, &library, Some(&atlas)))?;
  let cut = |index: usize| -> XrfResult<RgbaImage> { DdsFile::read_from_bytes(&textures[index].bytes)?.decode_rgba(0) };

  assert_eq!(tool.expect("all found").objects.len(), 4);
  assert_eq!(
    textures
      .iter()
      .map(|texture| (texture.name.as_str(), texture.is_stand_in))
      .collect::<Vec<_>>(),
    [("det\\det_wide", true), ("det\\det_turned", true)],
    "a texture two objects draw cut once"
  );
  assert_eq!(cut(0)?, wide, "cut at its own size where it stands");
  assert_eq!(cut(1)?, turned, "turned back as it was before it went in");
  assert_eq!(findings.len(), 1);
  assert_eq!(findings[0].object, "det\\det_between");
  assert_eq!(
    library.find(&file.objects[1]).and_then(|found| found.place),
    Some(turned_place),
    "the place fitted is the one the remap used"
  );
  assert!(
    atlas
      .cut(
        "det\\det_past",
        &LevelBuildAtlasPlace {
          offset: Vector2d::new(0.75, 0.5),
          scale: Vector2d::new(0.5, 0.5),
          is_rotated: false,
        }
      )
      .is_err(),
    "a place past the atlas's edge cuts nothing"
  );

  Ok(())
}

#[test]
fn restores_the_models_no_library_object_draws_and_builds_them_again() -> XrfResult {
  const COLORS: [Rgba<u8>; 4] = [
    Rgba([255, 0, 0, 255]),
    Rgba([0, 255, 0, 255]),
    Rgba([0, 0, 255, 255]),
    Rgba([255, 255, 0, 255]),
  ];

  // A colour for each quarter, and the first eighth of the first quarter's rows in the last colour.
  let image: RgbaImage = RgbaImage::from_fn(256, 256, |x, y| match (x < 128, y < 128) {
    (true, true) if y < 16 => COLORS[3],
    (true, true) => COLORS[0],
    (false, true) => COLORS[1],
    (true, false) => COLORS[2],
    (false, false) => Rgba([0, 0, 0, 255]),
  });
  let atlas: LevelDetailAtlas = LevelDetailAtlas::read_from_bytes(LevelBuildDetails::encode(&image)?)?;
  let model = |size: f32, uv: &dyn Fn(f32, f32) -> (f32, f32)| DetailModel {
    texture: String::from(LevelBuildDetails::ATLAS_TEXTURE),
    ..quad(size, uv)
  };
  let found_place: LevelBuildAtlasPlace = LevelBuildAtlasPlace {
    offset: Vector2d::new(0.0, 0.5),
    scale: Vector2d::new(0.5, 0.5),
    is_rotated: true,
  };
  let library: LevelDetailLibrary = LevelDetailLibrary::new(vec![LevelDetailSource {
    reference: String::from("detail\\found"),
    path: PathBuf::new(),
    model: DetailModel {
      texture: String::from("det\\det_found"),
      ..quad(1.0, |u, v| (u, v))
    },
  }]);
  let file: LevelDetailsFile = details(
    vec![
      model(2.0, &|u, v| (0.1 + 0.3 * u, 0.4 * v)),
      model(1.0, &|u, v| found_place.remap(u, v)),
      model(3.0, &|u, v| (0.02 + 0.1 * u, 0.1 + 0.05 * v)),
      model(4.0, &|u, v| (0.75 + 0.125 * u, 0.25 * v)),
      model(5.0, &|u, v| (0.1 * u, 0.6 + 0.1 * v)),
    ],
    vec![slot([0, 1, 2, 3]), slot([4, 63, 63, 63])],
  );
  let LevelDetailDecompile {
    tool,
    objects,
    textures,
    findings,
    library: planted,
  } = LevelDetailConversion::decompile(LevelDetailSources {
    restored_name: Some("test_level"),
    ..sources(&file, &library, Some(&atlas))
  })?;
  let tool: EditableDetailObjectTool = tool.expect("every model came back");

  assert_eq!(findings, []);
  assert_eq!(planted.keys().collect::<Vec<_>>(), ["detail\\found"]);
  assert_eq!(
    tool
      .objects
      .iter()
      .map(|object| object.reference.as_str())
      .collect::<Vec<_>>(),
    [
      "levels\\test_level\\test_level_detail_0",
      "detail\\found",
      "levels\\test_level\\test_level_detail_2",
      "levels\\test_level\\test_level_detail_3",
      "levels\\test_level\\test_level_detail_4",
    ],
    "in the level's order"
  );
  assert_eq!(
    textures
      .iter()
      .map(|texture| {
        Ok((
          texture.name.as_str(),
          texture.is_stand_in,
          DdsFile::read_from_bytes(&texture.bytes)?.decode_rgba(0)?.dimensions(),
        ))
      })
      .collect::<XrfResult<Vec<_>>>()?,
    [
      ("det\\det_found", true, (128, 128)),
      ("det\\det_levels_test_level_test_level_detail_0", false, (128, 128)),
      ("det\\det_levels_test_level_test_level_detail_3", false, (32, 64)),
    ],
    "models drawing from one part share a texture, and one inside the found object's takes that"
  );

  let mut held: Vec<LevelSceneObjectFile> = objects
    .into_iter()
    .map(|object| LevelSceneObjectFile {
      provenance: object.decompile.get_provenance(),
      reference: object.reference,
      object: object.decompile.object,
    })
    .collect();
  let found =
    ObjectDecompiler::decompile_detail(&library.find(&file.objects[1]).expect("the found one").source.clone())?;

  held.push(LevelSceneObjectFile {
    reference: String::from("detail\\found"),
    provenance: found.get_provenance(),
    object: found.object,
  });

  let built: LevelBuildDetails = LevelBuildDetails::export(
    &tool,
    &mut LevelBuildLibrary::new(None, &held),
    &LevelBuildTextures::new(None, &textures),
  )?;
  let built_atlas: RgbaImage = DdsFile::read_from_bytes(&built.atlas)?.decode_rgba(0)?;
  let sample = |atlas: &RgbaImage, model: &DetailModel| -> Vec<Rgba<u8>> {
    let (width, height) = atlas.dimensions();
    let (u, v) = model
      .vertices
      .iter()
      .fold((0.0, 0.0), |(u, v), vertex| (u + vertex.u / 4.0, v + vertex.v / 4.0));

    // A point near each corner, moved a little to the middle.
    model
      .vertices
      .iter()
      .map(|vertex| {
        *atlas.get_pixel(
          ((vertex.u * 0.9 + u * 0.1) * width as f32) as u32,
          ((vertex.v * 0.9 + v * 0.1) * height as f32) as u32,
        )
      })
      .collect()
  };

  assert_eq!(built.file.objects.len(), file.objects.len());

  for (built, stored) in built.file.objects.iter().zip(&file.objects) {
    assert_eq!(
      built.vertices.iter().map(|vertex| vertex.position).collect::<Vec<_>>(),
      stored.vertices.iter().map(|vertex| vertex.position).collect::<Vec<_>>()
    );
    assert_eq!(
      sample(&built_atlas, built),
      sample(&image, stored),
      "draws the same pixels"
    );
  }

  Ok(())
}

#[test]
fn writes_the_library_objects_it_plants_beside_those_it_restores() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "details_written"))?;
  let (level, library, output) = (root.join("test_level"), root.join("library"), root.join("output"));
  let object: Vec<u8> = ObjectDecompiler::decompile_detail(&quad(1.0, |u, v| (u, v)))?
    .object
    .write_to_bytes()?;
  let file: LevelDetailsFile = details(
    vec![
      quad(1.0, |u, v| (0.5 * u, 0.5 * v)),
      quad(2.0, |u, v| (0.5 + 0.5 * u, 0.5 * v)),
    ],
    vec![slot([0, 1, 63, 63])],
  );
  let mut writer: ChunkWriter = ChunkWriter::new();

  file.write(&mut writer)?;
  xrf_fs::create_dir_all(&level)?;
  xrf_fs::create_dir_all(library.join("detail"))?;
  xrf_fs::write(level.join(LevelDetailsFile::FILE_NAME), writer.buffer)?;
  xrf_fs::write(
    level.join(LevelBuildDetails::ATLAS_FILE_NAME),
    LevelBuildDetails::encode(&RgbaImage::from_pixel(64, 64, Rgba([10, 200, 10, 255])))?,
  )?;
  xrf_fs::write(library.join("detail/grass.object"), &object)?;

  let report: LevelDecompileReport = LevelSceneDecompiler::decompile_to_path(
    &LevelDecompileRequest {
      source: level,
      destination: output.join("levels").join("test_level.level"),
      textures: Some(output.join("textures")),
      libraries: vec![library],
      ..LevelDecompileRequest::default()
    },
    &JobHandle::inert(),
  )?;

  assert_eq!(report.findings, []);
  assert_eq!(report.textures, 2);
  assert_eq!(xrf_fs::read(output.join("objects/detail/grass.object"))?, object);

  for written in [
    "objects/levels/test_level/test_level_detail_1.object",
    "textures/detail/detail_grass.dds",
    "textures/det/det_levels_test_level_test_level_detail_1.dds",
  ] {
    assert!(output.join(written).is_file(), "{written}");
  }

  Ok(())
}

#[test]
fn takes_the_whole_atlas_for_a_model_that_reaches_past_it() -> XrfResult {
  let image: RgbaImage = RgbaImage::from_pixel(64, 32, Rgba([10, 200, 10, 255]));
  let atlas: LevelDetailAtlas = LevelDetailAtlas::read_from_bytes(LevelBuildDetails::encode(&image)?)?;
  let file: LevelDetailsFile = details(
    vec![quad(3.0, |u, v| (u * 1.5, v)), quad(4.0, |u, v| (u * 0.1, v * 0.1))],
    vec![slot([0, 1, 63, 63])],
  );
  let LevelDetailDecompile { objects, textures, .. } = LevelDetailConversion::decompile(LevelDetailSources {
    restored_name: Some("test_level"),
    ..sources(&file, &LevelDetailLibrary::default(), Some(&atlas))
  })?;

  assert_eq!(objects.len(), 2);
  assert_eq!(textures.len(), 1, "every other part lies inside it");
  assert_eq!(
    DdsFile::read_from_bytes(&textures[0].bytes)?
      .decode_rgba(0)?
      .dimensions(),
    (64, 32)
  );

  Ok(())
}

#[test]
fn keeps_the_cell_of_a_model_that_reaches_a_little_past_the_atlas() -> XrfResult {
  let image: RgbaImage = RgbaImage::from_pixel(1024, 32, Rgba([10, 200, 10, 255]));
  let atlas: LevelDetailAtlas = LevelDetailAtlas::read_from_bytes(LevelBuildDetails::encode(&image)?)?;
  let file: LevelDetailsFile = details(
    vec![quad(3.0, |u, v| (-0.002 + 0.06 * u, v))],
    vec![slot([0, 0, 63, 63])],
  );
  let LevelDetailDecompile { textures, .. } = LevelDetailConversion::decompile(LevelDetailSources {
    restored_name: Some("test_level"),
    ..sources(&file, &LevelDetailLibrary::default(), Some(&atlas))
  })?;

  assert_eq!(
    DdsFile::read_from_bytes(&textures[0].bytes)?
      .decode_rgba(0)?
      .dimensions(),
    (64, 32)
  );

  Ok(())
}

#[test]
fn refuses_a_model_without_a_place_in_the_atlas_and_writes_it_no_texture() -> XrfResult {
  let image: RgbaImage = RgbaImage::from_pixel(64, 64, Rgba([10, 200, 10, 255]));
  let atlas: LevelDetailAtlas = LevelDetailAtlas::read_from_bytes(LevelBuildDetails::encode(&image)?)?;
  let unread: DetailModel = DetailModel {
    indices: vec![0, 1, 99],
    ..quad(2.0, |u, v| (0.25 * u, 0.25 * v))
  };
  let file: LevelDetailsFile = details(
    vec![quad(1.0, |_, _| (f32::NAN, f32::NAN)), unread],
    vec![slot([0, 1, 63, 63])],
  );
  let LevelDetailDecompile {
    tool,
    textures,
    findings,
    ..
  } = LevelDetailConversion::decompile(LevelDetailSources {
    restored_name: Some("test_level"),
    ..sources(&file, &LevelDetailLibrary::default(), Some(&atlas))
  })?;

  assert!(tool.is_none());
  assert_eq!(textures, []);
  assert_eq!(findings.len(), 2);
  assert!(
    findings[0]
      .reason
      .contains("its texture coordinates give no place in the atlas"),
    "{}",
    findings[0].reason
  );

  Ok(())
}

#[test]
fn packs_an_atlas_past_the_editors_limit_only_where_the_textures_need_it() {
  let image = |side: u32| RgbaImage::from_pixel(side, side, Rgba([200, 100, 50, 255]));
  let size = |textures: &[RgbaImage]| {
    LevelBuildAtlas::merge(
      &textures.iter().map(std::slice::from_ref).collect::<Vec<_>>(),
      &LevelBuildAtlas::DETAIL_SIZES,
    )
    .map(|atlas| atlas.layers[0].dimensions())
  };

  assert_eq!(
    size(&[image(512), image(512), image(512), image(512)]),
    Some((1024, 1024))
  );
  assert_eq!(size(&[image(1024), image(1024)]), Some((2048, 1024)));
  assert_eq!(size(&[image(4096), image(256)]), None);
}

#[test]
fn merges_textures_as_the_editor_packs_its_detail_atlas() {
  let image = |width: u32, height: u32| RgbaImage::from_pixel(width, height, Rgba([200, 100, 50, 255]));
  let at = |x: f32, y: f32| Vector2d::new(x, y);
  let merge = |textures: &[RgbaImage]| {
    LevelBuildAtlas::merge(
      &textures.iter().map(std::slice::from_ref).collect::<Vec<_>>(),
      &LevelBuildAtlas::DETAIL_SIZES,
    )
  };
  let atlas: LevelBuildAtlas = merge(&[image(64, 32), image(256, 256), image(128, 512)]).expect("a fit");

  assert_eq!(atlas.layers[0].dimensions(), (512, 512));
  assert_eq!(
    atlas.places,
    [
      LevelBuildAtlasPlace {
        offset: at(0.75, 0.0),
        scale: at(0.125, 0.0625),
        is_rotated: false,
      },
      LevelBuildAtlasPlace {
        offset: at(0.25, 0.0),
        scale: at(0.5, 0.5),
        is_rotated: false,
      },
      LevelBuildAtlasPlace {
        offset: at(0.0, 0.0),
        scale: at(0.25, 1.0),
        is_rotated: false,
      },
    ],
    "the tall texture first, at the corner, then the square beside it and the small one beside that"
  );
  assert_eq!(atlas.places[0].remap(1.0, 1.0), (0.875, 0.0625));
  assert_eq!(*atlas.layers[0].get_pixel(384, 0), Rgba([200, 100, 50, 255]));
  assert_eq!(
    *atlas.layers[0].get_pixel(511, 511),
    Rgba([0, 0, 0, 0]),
    "the rest left clear"
  );

  let stacked: LevelBuildAtlas = merge(&[image(512, 128), image(512, 384)]).expect("a fit");

  assert_eq!(stacked.layers[0].dimensions(), (512, 512));
  assert_eq!(stacked.places[0].offset, at(0.0, 0.75), "the smaller below the larger");
  assert!(merge(&[image(8192, 16)]).is_none(), "past the largest atlas");

  let turned: LevelBuildAtlas = merge(&[image(256, 512)]).expect("a fit");

  assert_eq!(
    turned.layers[0].dimensions(),
    (512, 256),
    "the atlas widens before it grows tall"
  );
  assert!(turned.places[0].is_rotated);
  assert_eq!(turned.places[0].remap(0.0, 1.0), (1.0, 0.0), "turned, u and v swap");
}

#[test]
fn merges_layered_strips_as_the_build_packs_its_impostors() {
  let strip = |value: u8| RgbaImage::from_pixel(512, 64, Rgba([value, value, value, 255]));
  let (first, second) = ([strip(10), strip(20)], [strip(30), strip(40)]);
  let atlas: LevelBuildAtlas = LevelBuildAtlas::merge(&[&first, &second], &LevelBuildAtlas::LOD_SIZES).expect("a fit");

  assert_eq!(atlas.layers.len(), 2);
  assert_eq!(
    atlas.layers[1].dimensions(),
    (512, 128),
    "the narrower side, the height, doubles"
  );
  assert_eq!(atlas.places[1].offset, Vector2d::new(0.0, 0.5));
  assert_eq!(*atlas.layers[0].get_pixel(0, 64), Rgba([30, 30, 30, 255]));
  assert_eq!(
    *atlas.layers[1].get_pixel(0, 64),
    Rgba([40, 40, 40, 255]),
    "each layer at its texture's spot"
  );
}

#[test]
fn exports_the_planted_details_with_their_atlas() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "details_export"))?;
  let (objects, textures) = (root.join("objects"), root.join("textures"));

  xrf_fs::create_dir_all(objects.join("detail"))?;
  xrf_fs::create_dir_all(textures.join("detail"))?;

  for (name, size) in [("grass", 2.0), ("small", 1.0)] {
    xrf_fs::write(
      objects.join("detail").join(format!("{name}.object")),
      ObjectDecompiler::decompile_detail(&quad(size, |u, v| (u, v)))?
        .object
        .write_to_bytes()?,
    )?;
  }

  let texture: RgbaImage = RgbaImage::from_pixel(64, 32, Rgba([10, 200, 10, 255]));

  xrf_fs::write(
    textures.join("detail").join("detail_grass.dds"),
    DdsEncoding::new(ImageFormat::Rgba8Unorm, Quality::Fast)
      .encode(&DdsMipChain::build(texture, DdsMipmaps::Disabled)?)?
      .write_to_bytes()?,
  )?;

  // No slot plants the small quad, the tool's second object.
  let file: LevelDetailsFile = details(
    vec![quad(2.0, |u, v| (u, v)), quad(1.0, |u, v| (u, v))],
    vec![slot([0, 63, 0, 63]), slot([63; 4])],
  );
  let tool: EditableDetailObjectTool = LevelDetailConversion::decompile(sources(&file, &library(), None))?
    .tool
    .expect("both found");
  let exported: LevelBuildDetails = LevelBuildDetails::export(
    &tool,
    &mut LevelBuildLibrary::new(Some(&DirectorySource::new(vec![objects])), &[]),
    &LevelBuildTextures::new(Some(&DirectorySource::new(vec![textures])), &[]),
  )?;
  let [model] = exported.file.objects.as_slice() else {
    panic!("the planted object alone: {}", exported.file.objects.len());
  };
  let corners = |model: &DetailModel| -> Vec<(Vector3d, f32, f32)> {
    model
      .vertices
      .iter()
      .map(|vertex| (vertex.position, vertex.u, vertex.v))
      .collect()
  };

  assert_eq!(tool.objects.len(), 2);
  assert_eq!(model.texture, LevelBuildDetails::ATLAS_TEXTURE);
  assert_eq!(
    corners(model),
    corners(&quad(2.0, |u, v| (0.25 * u, 0.125 * v))),
    "the 64 by 32 texture at the corner of a 256 by 256 atlas"
  );
  assert_eq!(
    (
      exported.file.header.object_count,
      exported.atlas_size,
      exported.textures
    ),
    (1, (256, 256), 1)
  );
  assert_eq!(
    (0..LevelDetailsSlot::CORNERS)
      .map(|corner| LevelDetailsSlot::get_object(&exported.file.slots[0], corner))
      .collect::<Vec<_>>(),
    [Some(0), None, Some(0), None]
  );
  assert_eq!(exported.file.slots[0][1] >> 12, 0, "the light zeroed");
  assert_eq!(
    DdsFile::read_from_bytes(&exported.atlas)?.decode_rgba(0)?.dimensions(),
    (256, 256)
  );

  Ok(())
}
