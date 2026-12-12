use std::f32::consts::FRAC_PI_2;
use std::fs;
use std::path::Path;

use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_level::{DetailModel, DetailVertex};
use xrf_math::{Affine3d, Vector3d};
use xrf_object_rawdata::{ObjectCompileSource, ObjectCompiler, ObjectDecompiler};
use xrf_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectBreakable, AlifeObjectDynamicVisual, AlifeObjectInherited, ClsId,
  LevelSpawnFile, LevelSpawnObject, SpawnPacketHeader,
};

use crate::compare::{GamedataCompareOptions, GamedataComparer, GamedataComparison, GamedataDifference};
use crate::compile::GamedataCompiler;
use crate::decompile::GamedataDecompiler;
use crate::rule::AssetExclusion;
use crate::tests::fixtures::Trees;

#[test]
fn takes_a_level_map_laid_out_otherwise_for_the_same() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "level_map")?;
  let compare = |map: &str| -> XrfResult<GamedataComparison> {
    Trees::write(&trees.compiled, "levels/l01/level.ltx", map)?;
    GamedataComparer::compare_opt(
      &Trees::search(&trees.compiled)?,
      &Trees::search(&trees.gamedata)?,
      &GamedataCompareOptions {
        excluded: vec!["configs".parse()?, "sounds".parse()?, "textures".parse()?],
        ..GamedataCompareOptions::default()
      },
    )
  };

  Trees::write(
    &trees.gamedata,
    "levels/l01/level.ltx",
    "[map_usage]\nver = 1.0\n;\n\n[level_map]\nbound_rect = -122.440560,44.614076\ntexture = map\\l01\n",
  )?;

  assert_eq!(
    compare("[map_usage]\nver=1.0\n;\0[level_map]\nbound_rect = -122.440559,44.614075\ntexture = map\\l01\n")?
      .equivalent,
    1
  );
  assert_eq!(
    compare("[map_usage]\nver=1.0\nes\n[level_map]\nbound_rect = -122.5,44.614075\n")?.different[0].reason,
    Some(String::from(
      "the reference has no [map_usage] es; [level_map] bound_rect is -122.5,44.614075, the reference's \
       -122.440560,44.614076; it has no [level_map] texture"
    ))
  );

  Ok(())
}

/// A glass pane of two triangles standing in x and y, its corners carried by `place`, as a build writes a breakable
/// part in the frame of the box it fits.
fn pane(place: impl Fn(Vector3d) -> Vector3d) -> XrfResult<Vec<u8>> {
  let vertex = |x: f32, y: f32| DetailVertex {
    position: place(Vector3d::new(x, y, 0.0)),
    u: x,
    v: 1.0 - y,
  };
  let model: DetailModel = DetailModel {
    shader: String::from("models\\model"),
    texture: String::from("glass\\glass_01"),
    flags: 0,
    min_scale: 1.0,
    max_scale: 1.0,
    vertices: vec![vertex(0.0, 0.0), vertex(1.0, 0.0), vertex(1.0, 1.0), vertex(0.0, 1.0)],
    indices: vec![0, 1, 2, 0, 2, 3],
  };
  let source: ObjectCompileSource = ObjectCompileSource::of_file(Path::new("brkbl#0.object"));

  Ok(ObjectCompiler::compile(&ObjectDecompiler::decompile_detail(&model)?.object, &source)?.bytes)
}

/// A level's spawn of the breakable drawing part `meshes\brkbl#0.ogf` at `position`, turned by `direction`.
fn breakable_spawn(position: Vector3d, direction: Vector3d) -> XrfResult<Vec<u8>> {
  let entity: AlifeObject = AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("breakable_object"),
      name: String::from("meshes\\brkbl#0.ogf"),
      script_game_id: 0,
      script_rp: 0xFE,
      position,
      direction,
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 33,
      version: 128,
      game_type: u16::MAX,
      script_version: 12,
      client_data: Vec::new(),
      spawn_id: u16::MAX,
    },
    clsid: ClsId::OBrkbl,
    inherited: AlifeObjectInherited::CseAlifeObjectBreakable(Box::new(AlifeObjectBreakable {
      base: AlifeObjectDynamicVisual {
        base: AlifeObjectAbstract {
          game_vertex_id: u16::MAX,
          distance: 0.0,
          direct_control: 1,
          level_vertex_id: u32::MAX,
          flags: 0,
          custom_data: String::new(),
          story_id: u32::MAX,
          spawn_story_id: u32::MAX,
        },
        visual_name: String::from("meshes\\brkbl#0"),
        visual_flags: 0,
      },
      health: 1.0,
    })),
  };
  let mut writer: ChunkWriter = ChunkWriter::new();

  LevelSpawnFile {
    objects: vec![LevelSpawnObject::from_alife_object(0, &entity)?],
  }
  .write(&mut writer)?;

  Ok(writer.into_bytes())
}

#[test]
fn takes_a_breakable_placed_from_another_frame_for_the_same_glass() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "breakable")?;
  let write = |root: &Path, path: &str, bytes: &[u8]| -> XrfResult {
    Trees::write(root, path, "")?;
    fs::write(root.join(path), bytes)?;

    Ok(())
  };
  let (position, direction) = (Vector3d::new(10.0, 2.0, -5.0), Vector3d::new(0.0, FRAC_PI_2, 0.0));
  // The compiled part stands in a frame turned a right angle about y and moved, its corners carried into it.
  let into_frame = |point: Vector3d| {
    Affine3d::from_xyz(&Vector3d::new(0.0, -FRAC_PI_2, 0.0)).transform_direction(&(&point - &position))
  };
  let compare = |position: Vector3d| -> XrfResult<GamedataComparison> {
    write(
      &trees.compiled,
      "levels/l01/level.spawn",
      &breakable_spawn(position, direction)?,
    )?;
    GamedataComparer::compare_opt(
      &Trees::search(&trees.compiled)?,
      &Trees::search(&trees.gamedata)?,
      &GamedataCompareOptions {
        excluded: vec!["configs".parse()?, "sounds".parse()?, "textures".parse()?],
        ..GamedataCompareOptions::default()
      },
    )
  };

  write(
    &trees.gamedata,
    "levels/l01/level.spawn",
    &breakable_spawn(Vector3d::ZERO, Vector3d::ZERO)?,
  )?;
  write(&trees.gamedata, "levels/l01/meshes/brkbl#0.ogf", &pane(|point| point)?)?;
  write(&trees.compiled, "levels/l01/meshes/brkbl#0.ogf", &pane(into_frame)?)?;
  // A part an earlier Build left behind, which no breakable places.
  write(&trees.gamedata, "levels/l01/meshes/brkbl#1.ogf", &pane(|point| point)?)?;

  let placed: GamedataComparison = compare(position)?;

  assert_eq!((placed.equivalent, placed.different.as_slice()), (2, &[][..]));
  assert_eq!(
    (placed.missing.as_slice(), placed.unread.as_slice()),
    (&[][..], &[Trees::path("levels\\l01\\meshes\\brkbl#1.ogf")][..]),
    "the game never reads the part no breakable places"
  );

  // A centimetre off, the glass stands elsewhere, and the breakable's placement is held as any entity's.
  let moved: GamedataComparison = compare(&position + &Vector3d::new(0.0, 0.01, 0.0))?;
  let reasons: Vec<(&str, Option<&str>)> = moved
    .different
    .iter()
    .map(|difference| (difference.path.as_str(), difference.reason.as_deref()))
    .collect();

  assert_eq!(moved.equivalent, 0);
  assert_eq!(reasons.len(), 2, "{reasons:?}");
  assert!(
    reasons[0].0 == "levels\\l01\\level.spawn"
      && reasons[0]
        .1
        .is_some_and(|reason| reason.starts_with("1 entities differ, such as meshes\\brkbl#0.ogf: its ")),
    "{reasons:?}"
  );
  assert!(
    reasons[1].0 == "levels\\l01\\meshes\\brkbl#0.ogf"
      && reasons[1]
        .1
        .is_some_and(|reason| reason.contains("its glass stands otherwise: glass\\glass_01 / ")),
    "{reasons:?}"
  );

  Ok(())
}

#[test]
fn finds_a_round_trip_the_same_and_names_each_difference() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "round_trip")?;
  let compare = |excluded: &[AssetExclusion]| -> XrfResult<GamedataComparison> {
    GamedataComparer::compare_opt(
      &Trees::search(&trees.compiled)?,
      &Trees::search(&trees.gamedata)?,
      &GamedataCompareOptions {
        excluded: excluded.to_vec(),
        ..GamedataCompareOptions::default()
      },
    )
  };

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    compare(&[])?,
    GamedataComparison {
      identical: 3,
      ..GamedataComparison::default()
    }
  );

  Trees::write(&trees.compiled, "configs/system.ltx", "[changed]")?;
  Trees::write(&trees.compiled, "configs/extra.ltx", "[extra]")?;
  fs::remove_file(trees.compiled.join("textures/wpn/ak74.dds"))?;

  let differing: GamedataComparison = GamedataComparison {
    identical: 1,
    equivalent: 0,
    drawn_whole: 0,
    excluded: 0,
    different: vec![GamedataDifference {
      path: Trees::path("configs\\system.ltx"),
      size: 9,
      reference_size: 8,
      reason: None,
    }],
    missing: vec![Trees::path("textures\\wpn\\ak74.dds")],
    unread: Vec::new(),
    extra: vec![Trees::path("configs\\extra.ltx")],
  };

  assert_eq!(differing.count_findings(), 3);
  assert_eq!(compare(&[])?, differing);
  assert_eq!(
    compare(&["configs".parse()?, "textures".parse()?])?,
    GamedataComparison {
      identical: 1,
      excluded: 4,
      ..GamedataComparison::default()
    }
  );

  Ok(())
}
