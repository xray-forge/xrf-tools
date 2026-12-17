use uuid::uuid;
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_job::JobHandle;
use xrf_level::{LevelAiFile, LevelAiHeader, LevelAiNode, LevelAiNodes, LevelAiVersion};
use xrf_ltx::LtxStandardDialect;
use xrf_math::{Aabb, Vector3d};
use xrf_spawn::{
  AlifeActor, AlifeGraphPoint, AlifeObject, AlifeObjectInherited, AnySpawnFile, ClsId, LevelSpawnFile,
  LevelSpawnObject, SpawnPacketHeader,
};
use xrf_spawn_builder::{GameSpawnGamedata, GameSpawnOptions, GameSpawnRequest};

use crate::tests::fixtures::Trees;
use crate::{
  AssetRule, GamedataComparer, GamedataCompileResult, GamedataCompiler, GamedataDecompileResult, GamedataDecompiler,
};

const RECIPE: &str = "spawns/all.spawn/game_spawn.ltx";

/// The trees of the test `name`, the gamedata holding a level of two nodes and the spawn built from it.
fn trees(name: &str) -> XrfResult<Trees> {
  let trees: Trees = Trees::new(file!(), name)?;

  Trees::write(
    &trees.gamedata,
    "configs/game_levels.ltx",
    "[levels]\nlevel01\n\n[level01]\nname = l01\ncaption = \"l01\"\noffset = 0, 0, 0\nid = 1\n",
  )?;
  write_level(&trees, 1.0)?;
  GameSpawnGamedata::build(
    &GameSpawnRequest {
      gamedata: trees.gamedata.clone(),
      levels_root: None,
      levels: Some(vec![String::from("l01")]),
      destination: None,
      name: String::from("all"),
      options: GameSpawnOptions::default(),
      is_forced: false,
    },
    &LtxStandardDialect,
    &JobHandle::inert(),
  )?;

  Ok(trees)
}

/// Writes the level `l01`, its actor standing at `actor` along x.
fn write_level(trees: &Trees, actor: f32) -> XrfResult {
  let nodes: [LevelAiNode; 2] = [1, 0].map(|neighbour| LevelAiNode {
    links: [neighbour, u32::MAX >> 9, u32::MAX >> 9, u32::MAX >> 9],
    high_cover: [0; 4],
    low_cover: [0; 4],
    plane: Vector3d::new(0.0, 1.0, 0.0).to_compressed_normal(),
    packed_xz: 1 - neighbour,
    packed_y: 0,
    light: 0,
  });
  let mut ai_map: ChunkWriter = ChunkWriter::new();

  LevelAiFile {
    header: LevelAiHeader {
      version: LevelAiVersion::CsCop as u32,
      count: 2,
      size: 1.0,
      size_y: 1.0,
      bounds: Aabb {
        min: Vector3d::new(0.0, 0.0, 0.0),
        max: Vector3d::new(1.0, 1.0, 0.0),
      },
      guid: uuid!("aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"),
    },
  }
  .write(&LevelAiNodes::from_nodes(LevelAiVersion::CsCop, &nodes)?, &mut ai_map)?;

  let actor: Vector3d = Vector3d::new(actor, 0.0, 0.0);
  let mut spawn: ChunkWriter = ChunkWriter::new();

  LevelSpawnFile {
    objects: [
      entity(
        "graph_point",
        Vector3d::ZERO,
        AlifeObjectInherited::CseAlifeGraphPoint(Box::new(AlifeGraphPoint {
          connection_point_name: String::new(),
          connection_level_name: String::new(),
          location0: 0,
          location1: 0,
          location2: 0,
          location3: 0,
        })),
      )?,
      entity(
        "actor",
        actor,
        AlifeObjectInherited::SeActor(Box::new(AlifeActor::new_mock(actor))),
      )?,
    ]
    .iter()
    .enumerate()
    .map(|(index, object)| LevelSpawnObject::from_alife_object(index as u32, object))
    .collect::<XrfResult<_>>()?,
  }
  .write(&mut spawn)?;

  xrf_fs::create_dir_all(trees.gamedata.join("levels/l01"))?;
  xrf_fs::write(trees.gamedata.join("levels/l01/level.ai"), ai_map.buffer)?;
  xrf_fs::write(trees.gamedata.join("levels/l01/level.spawn"), spawn.buffer)?;

  Ok(())
}

fn entity(section: &str, position: Vector3d, inherited: AlifeObjectInherited) -> XrfResult<AlifeObject> {
  Ok(AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: section.to_owned(),
      name: format!("the_{section}"),
      script_game_id: 0,
      script_rp: 254,
      position,
      direction: Vector3d::ZERO,
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 33,
      version: 128,
      game_type: 1,
      script_version: 12,
      client_data: Vec::new(),
      spawn_id: u16::MAX,
    },
    clsid: ClsId::from_section(section)?,
    inherited,
  })
}

fn decompile(trees: &Trees) -> XrfResult<GamedataDecompileResult> {
  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)
}

#[test]
fn holds_a_spawn_as_its_levels_and_builds_it_back() -> XrfResult {
  let trees: Trees = trees("round_trip")?;
  let result: GamedataDecompileResult = decompile(&trees)?;

  assert!(result.unconverted.is_empty(), "{:?}", result.unconverted);
  assert_eq!(result.rules[&AssetRule::GameSpawn].written, 1);
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join(RECIPE))?.replace("\r\n", "\n"),
    "[game_spawn]\nlevels = l01\n"
  );

  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(compiled.count_findings(), 0, "{:?}", compiled.refused);
  assert_eq!(
    xrf_fs::read(trees.compiled.join("spawns/all.spawn"))?,
    xrf_fs::read(trees.gamedata.join("spawns/all.spawn"))?
  );

  let record: String = xrf_fs::read_to_string(trees.compiled.join("build.xrf.json"))?;

  for used in [
    "levels/l01/level.ai",
    "levels/l01/level.spawn",
    "configs/game_levels.ltx",
  ] {
    assert!(record.contains(used), "{used} is not on record");
  }

  Ok(())
}

#[test]
fn keeps_a_spawn_edited_since_its_levels_built_it() -> XrfResult {
  let trees: Trees = trees("edited")?;

  write_level(&trees, 0.0)?;

  let result: GamedataDecompileResult = decompile(&trees)?;

  assert_eq!(result.unconverted.len(), 1);
  assert_eq!(result.unconverted[0].path, Trees::path("spawns\\all.spawn"));
  assert!(
    result.unconverted[0]
      .reason
      .contains("1 entities differ, such as the_actor"),
    "{}",
    result.unconverted[0].reason
  );
  assert!(!trees.rawdata.join(RECIPE).exists());

  // The two spawns differ for a game as they do for the proof.
  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  let spawn: AnySpawnFile = AnySpawnFile::read_from_path(&trees.compiled.join("spawns/all.spawn"))?;

  assert!(matches!(spawn, AnySpawnFile::Game(_)));
  assert_eq!(
    GamedataComparer::compare(&Trees::search(&trees.compiled)?, &Trees::search(&trees.gamedata)?)?.count_findings(),
    0
  );

  Ok(())
}

#[test]
fn refuses_a_spawn_of_a_level_not_compiled_or_held_two_ways() -> XrfResult {
  let trees: Trees = trees("refused")?;

  decompile(&trees)?;
  Trees::write(&trees.rawdata, RECIPE, "[game_spawn]\nlevels = l01, l02\n")?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(result.refused.len(), 1);
  assert_eq!(result.refused[0].path, Trees::path("spawns\\all.spawn"));
  assert!(result.refused[0].reason.contains("levels\\l02\\level.ai"));

  Trees::write(&trees.rawdata, "spawns/all.spawn/header.ltx", "[header]\n")?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(result.refused.len(), 1);
  assert!(
    result.refused[0].reason.contains("in two forms"),
    "{}",
    result.refused[0].reason
  );

  // Nor is a spawn now held as its objects written beside the recipe.
  xrf_fs::remove_file(trees.rawdata.join("spawns/all.spawn/header.ltx"))?;
  write_level(&trees, 0.0)?;

  let result: GamedataDecompileResult = decompile(&trees)?;

  assert!(
    result
      .refused
      .iter()
      .any(|refusal| refusal.path == Trees::path("spawns\\all.spawn") && refusal.reason.contains("game_spawn.ltx")),
    "{:?}",
    result.refused
  );

  Ok(())
}
