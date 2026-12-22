use xrf_error::XrfResult;
use xrf_fs::{FileSource, HostRelativePath};
use xrf_vfs::XrayLogicalPath;

use crate::level::{LevelPaths, LevelTextureSource};
use crate::tests::directory_form::write_spawn;
use crate::tests::fixtures::Trees;
use crate::tree::{AssetReads, AssetTree};
use crate::{
  AssetRule, GamedataCompileOptions, GamedataCompileResult, GamedataCompiler, GamedataDecompileOptions,
  GamedataDecompileResult, GamedataDecompiler, GamedataProfile,
};

/// The trees of the test `name`, the gamedata holding a level whose main file does not read.
fn unreadable(name: &str) -> XrfResult<Trees> {
  let trees: Trees = Trees::new(file!(), name)?;

  for (path, text) in [
    ("levels/l01/level", "geometry"),
    ("levels/l01/level.ltx", "[map_usage]"),
    ("levels/l01/notes/to_do.txt", "to do"),
  ] {
    Trees::write(&trees.gamedata, path, text)?;
  }

  Ok(trees)
}

fn decompile(trees: &Trees) -> XrfResult<GamedataDecompileResult> {
  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)
}

#[test]
fn tells_the_level_a_file_of_either_tree_is_of() {
  let of_source = |path: &str| LevelPaths::find_of_source(&Trees::path(path)).map(|level| level.to_string());
  let level: Option<String> = Some(String::from("levels\\big_town"));

  for path in [
    "levels\\big_town.level",
    "levels\\big_town.level.xrf.json",
    "levels\\big_town\\scene_object.part",
    "levels\\big_town\\textures\\terrain\\terrain_big_town.dds",
    "objects\\levels\\big_town\\big_town_sector_0.object",
    "objects\\levels\\big_town\\big_town_sector_0.object.xrf.json",
    "textures\\lod\\lod_levels_big_town_big_town_tree_0.dds",
  ] {
    assert_eq!(of_source(path), level, "{path}");
  }

  for path in [
    "levels\\big_town\\level",
    "levels\\big_town\\deep\\scene_object.part",
    "levels\\big_town\\textures",
    "levels\\big_town\\terrain\\terrain_big_town.dds",
    "maps\\big_town.level",
    "objects\\levels\\big_town.object",
    "textures\\lod\\lod_trees_fir.dds",
    "textures\\lod\\lod_levels_big_town_tree_0.dds",
  ] {
    assert_eq!(of_source(path), None, "{path}");
  }

  let of_gamedata = |path: &str| LevelPaths::find_of_level_file(&Trees::path(path)).is_some();

  assert!(of_gamedata("levels\\big_town\\level"));
  assert!(!of_gamedata("levels\\big_town\\deep\\level"));
  assert!(!of_gamedata("levels\\big_town\\level.ai"));
}

#[test]
fn finds_a_levels_own_texture_before_the_trees() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "own_textures")?;

  for (path, text) in [
    ("levels/big_town/textures/terrain/terrain_big_town.dds", "own"),
    ("textures/terrain/terrain_big_town.dds", "shared"),
    ("textures/terrain/terrain_big_town.thm", "description"),
  ] {
    Trees::write(&trees.rawdata, path, text)?;
  }

  let tree: AssetTree = AssetTree::open(&trees.rawdata)?;
  let reads: AssetReads<'_> = AssetReads::new(&tree);
  let textures: LevelTextureSource<'_, '_> = LevelTextureSource::new(&reads, &Trees::path("levels\\big_town"));
  let read =
    |path: &str| -> XrfResult<Option<Vec<u8>>> { textures.read(&HostRelativePath::new_file(path, "Texture")?) };

  assert_eq!(read("terrain\\terrain_big_town.dds")?, Some(b"own".to_vec()));
  assert_eq!(read("terrain\\terrain_big_town.thm")?, Some(b"description".to_vec()));
  assert_eq!(read("terrain\\terrain_other.dds")?, None);
  assert_eq!(
    reads.into_reads().into_keys().collect::<Vec<_>>(),
    [
      Trees::path("levels\\big_town\\textures\\terrain\\terrain_big_town.dds"),
      Trees::path("textures\\terrain\\terrain_big_town.thm"),
    ]
  );

  Ok(())
}

#[test]
fn keeps_a_level_no_scene_gives_back_whole_and_says_why() -> XrfResult {
  let trees: Trees = unreadable("kept")?;
  let result: GamedataDecompileResult = decompile(&trees)?;

  assert_eq!(result.count_findings(), 0);
  assert_eq!(result.rules.keys().collect::<Vec<_>>(), [&AssetRule::Kept]);
  assert_eq!(result.rules[&AssetRule::Kept].written, 6);
  assert_eq!(result.unconverted.len(), 1);
  assert_eq!(result.unconverted[0].path, Trees::path("levels\\l01\\level"));
  assert!(
    result.unconverted[0].reason.contains("gamemtl.xr"),
    "{}",
    result.unconverted[0].reason
  );
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join("levels/l01/notes/to_do.txt"))?,
    "to do"
  );

  // With the libraries there, the level itself is what does not read; a library that does not stops no run.
  for library in ["gamemtl.xr", "shaders.xr", "shaders_xrlc.xr"] {
    Trees::write(&trees.gamedata, library, "library")?;
  }

  assert_ne!(decompile(&trees)?.unconverted[0].reason, result.unconverted[0].reason);

  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(compiled.count_findings(), 0);
  assert_eq!(
    xrf_fs::read_to_string(trees.compiled.join("levels/l01/level"))?,
    "geometry"
  );

  Ok(())
}

#[test]
fn holds_a_file_of_a_level_kept_whole_as_it_is_where_told_to() -> XrfResult {
  for (name, kept, is_held) in [
    ("kept_file", "levels/l01/level.spawn", true),
    ("kept_none", "particles.xr", false),
  ] {
    let trees: Trees = unreadable(name)?;

    write_spawn(&trees.gamedata)?;

    let result: GamedataDecompileResult = GamedataDecompiler::decompile_opt(
      &Trees::search(&trees.gamedata)?,
      &trees.rawdata,
      &GamedataDecompileOptions {
        kept: Some(vec![kept.parse()?]),
        ..GamedataDecompileOptions::default()
      },
    )?;

    assert_eq!(result.count_findings(), 0, "{result:?}");
    assert_eq!(
      trees.rawdata.join("levels/l01/level.spawn").is_file(),
      is_held,
      "{name}"
    );
  }

  Ok(())
}

#[test]
fn refuses_a_level_held_both_ways_or_without_its_scene() -> XrfResult {
  let trees: Trees = unreadable("both")?;

  decompile(&trees)?;
  Trees::write(&trees.rawdata, "levels/l01.level", "a scene")?;
  Trees::write(&trees.rawdata, "levels/l02/spawn.part", "a part")?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  let refused: Vec<(&XrayLogicalPath, bool)> = result
    .refused
    .iter()
    .map(|refusal| (&refusal.path, refusal.reason.contains("both as it is and as its scene")))
    .collect();

  assert_eq!(
    refused,
    [
      (&Trees::path("levels\\l01"), true),
      (&Trees::path("levels\\l02"), false)
    ]
  );
  // A refusal of the level settles what stands in its directory.
  assert!(result.orphans.is_empty());

  // The level as it is would stand under its own scene.
  Trees::write(&trees.gamedata, "levels/l01/level.ltx", "[changed]")?;
  xrf_fs::remove_file(trees.rawdata.join("levels/l01/level"))?;

  let seeded: GamedataDecompileResult = decompile(&trees)?;

  assert_eq!(seeded.refused.len(), 1);
  assert_eq!(seeded.refused[0].path, Trees::path("levels\\l01\\level"));
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join("levels/l01/level.ltx"))?,
    "[map_usage]"
  );

  Ok(())
}

#[test]
fn refuses_a_file_of_the_gamedata_where_a_scene_of_rawdata_would_stand() -> XrfResult {
  let trees: Trees = unreadable("blocked")?;

  Trees::write(&trees.gamedata, "levels/l01/spawn.part", "a part")?;

  let result: GamedataDecompileResult = decompile(&trees)?;

  assert_eq!(result.refused.len(), 1);
  assert_eq!(result.refused[0].path, Trees::path("levels\\l01\\spawn.part"));
  assert!(result.unconverted[0].reason.contains("spawn.part"));
  assert!(trees.rawdata.join("levels/l01/level").is_file());

  Ok(())
}

#[test]
fn compiles_no_gamedata_by_two_profiles() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "profiles")?;
  let of_profile = |profile: GamedataProfile| GamedataCompileOptions {
    profile,
    ..GamedataCompileOptions::default()
  };

  decompile(&trees)?;
  GamedataCompiler::compile_opt(&trees.rawdata, &trees.compiled, &of_profile(GamedataProfile::Dev))?;
  GamedataCompiler::compile_opt(&trees.rawdata, &trees.compiled, &of_profile(GamedataProfile::Dev))?;

  let error: String =
    GamedataCompiler::compile_opt(&trees.rawdata, &trees.compiled, &of_profile(GamedataProfile::Release))
      .unwrap_err()
      .to_string();

  assert!(error.contains("profile dev"), "{error}");

  Ok(())
}
