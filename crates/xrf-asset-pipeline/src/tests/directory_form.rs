//! Files held in rawdata as a directory of several.

use std::path::Path;

use xrf_error::XrfResult;
use xrf_math::Vector3d;
use xrf_particles::{ParticleGroup, ParticlesEffectsChunk, ParticlesFile, ParticlesGroupsChunk, ParticlesHeaderChunk};
use xrf_spawn::{LevelSpawnFile, LevelSpawnObject};
use xrf_testing::TestSkip;

use crate::compare::GamedataComparer;
use crate::compile::{GamedataCompileResult, GamedataCompiler};
use crate::decompile::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use crate::record::BuildRecord;
use crate::rule::AssetRule;
use crate::tests::fixtures::Trees;

/// Writes the library of `groups`, in that order.
fn write_particles(gamedata: &Path, groups: &[&str]) -> XrfResult {
  ParticlesFile {
    header: ParticlesHeaderChunk { version: 1 },
    effects: ParticlesEffectsChunk::default(),
    groups: ParticlesGroupsChunk {
      groups: groups
        .iter()
        .map(|name| ParticleGroup {
          version: ParticleGroup::VERSION,
          name: String::from(*name),
          flags: 0,
          time_limit: 0.0,
          effects: Vec::new(),
          description: None,
          effects_old: None,
        })
        .collect(),
    },
  }
  .write_to_path(&gamedata.join("particles.xr"))
}

pub(crate) fn write_spawn(gamedata: &Path) -> XrfResult {
  LevelSpawnFile {
    objects: vec![LevelSpawnObject {
      id: 0,
      net_action: 1,
      section: String::from("graph_point"),
      name: String::from("start"),
      script_game_id: 0,
      script_rp: 0xFF,
      position: Vector3d::new(1.0, 2.0, 3.0),
      direction: Vector3d::ZERO,
      payload: vec![7; 12],
    }],
  }
  .write_to_path(&gamedata.join("levels/l01/level.spawn"))
}

#[test]
fn unpacks_into_directories_that_compile_back_into_the_same_bytes() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "round_trip")?;

  write_particles(&trees.gamedata, &["fire", "smoke"])?;
  write_spawn(&trees.gamedata)?;

  let decompiled: GamedataDecompileResult =
    GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!((decompiled.count_findings(), decompiled.unconverted.len()), (0, 0));
  assert_eq!(decompiled.rules[&AssetRule::Particles].written, 3);
  assert_eq!(decompiled.rules[&AssetRule::Spawn].written, 1);
  assert!(trees.rawdata.join("particles.xr/groups.ltx").is_file());
  assert!(trees.rawdata.join("levels/l01/level.spawn/level_spawns.ltx").is_file());
  assert_eq!((compiled.count_written(), compiled.count_findings()), (5, 0));
  assert_eq!(
    GamedataComparer::compare(&Trees::search(&trees.compiled)?, &Trees::search(&trees.gamedata)?)?.identical,
    5
  );

  let record: BuildRecord = BuildRecord::read(&trees.compiled)?.expect("a record");
  let reads: Vec<&str> = record.units["particles:particles.xr"]
    .reads
    .iter()
    .map(|file| file.path.as_str())
    .collect();

  assert_eq!(
    reads,
    [
      "particles.xr/effects.ltx",
      "particles.xr/groups.ltx",
      "particles.xr/header.ltx"
    ]
  );

  Ok(())
}

#[test]
fn keeps_a_file_whose_directory_would_give_other_bytes() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "inexact")?;

  // A library another tool appended to; packing one sorts it.
  write_particles(&trees.gamedata, &["smoke", "fire"])?;

  let decompiled: GamedataDecompileResult =
    GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(decompiled.count_findings(), 0);
  assert_eq!(decompiled.unconverted.len(), 1);
  assert_eq!(decompiled.unconverted[0].path, Trees::path("particles.xr"));
  assert_eq!(
    xrf_fs::read(trees.compiled.join("particles.xr"))?,
    xrf_fs::read(trees.gamedata.join("particles.xr"))?
  );

  Ok(())
}

#[test]
fn writes_the_files_of_one_directory_all_or_none() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "edited")?;
  let decompile = |forced: &[&str]| {
    GamedataDecompiler::decompile_opt(
      &Trees::search(&trees.gamedata)?,
      &trees.rawdata,
      &GamedataDecompileOptions {
        forced: forced.iter().map(|path| Trees::path(path)).collect(),
        ..GamedataDecompileOptions::default()
      },
    )
  };
  let groups = || xrf_fs::read_to_string(trees.rawdata.join("particles.xr/groups.ltx"));

  write_particles(&trees.gamedata, &["fire"])?;
  decompile(&[])?;

  let seeded: String = groups()?;

  Trees::write(&trees.rawdata, "particles.xr/effects.ltx", "; mine")?;
  xrf_fs::remove_file(trees.rawdata.join("particles.xr/header.ltx"))?;

  let left: GamedataDecompileResult = decompile(&[])?;

  assert_eq!((left.edited.len(), left.count_findings()), (2, 0), "{left:?}");

  // Only the groups change, but neither half alone is a library anybody made.
  write_particles(&trees.gamedata, &["fire", "smoke"])?;

  for forced in [&[][..], &["particles.xr/header.ltx"]] {
    let refused: GamedataDecompileResult = decompile(forced)?;

    assert_eq!(refused.count_written(), 0, "{refused:?}");
    assert_eq!(refused.refused.len(), 2 - forced.len(), "{refused:?}");
    assert!(refused.orphans.is_empty(), "{refused:?}");
    assert_eq!(groups()?, seeded);
  }

  let forced: GamedataDecompileResult = decompile(&["particles.xr"])?;

  assert_eq!((forced.count_written(), forced.count_findings()), (3, 0), "{forced:?}");
  assert!(groups()?.contains("smoke"));

  Ok(())
}

#[test]
fn names_a_directory_that_does_not_compile_and_a_file_no_directory_holds() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "refused")?;

  write_particles(&trees.gamedata, &["fire"])?;
  write_spawn(&trees.gamedata)?;
  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  xrf_fs::remove_file(trees.rawdata.join("particles.xr/header.ltx"))?;
  Trees::write(&trees.rawdata, "levels/l01/level.spawn/notes.txt", "to do")?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    result.refused.iter().map(|refusal| &refusal.path).collect::<Vec<_>>(),
    [
      &Trees::path("levels\\l01\\level.spawn\\notes.txt"),
      &Trees::path("particles.xr")
    ]
  );
  assert!(result.refused[1].reason.contains("header.ltx"), "{result:?}");
  assert_eq!(result.count_unchanged(), 4, "the spawn beside the note is compiled");
  assert!(
    result.orphans.is_empty(),
    "the refusal settles the library built before"
  );

  Ok(())
}

#[test]
fn never_mixes_the_two_forms_of_one_file() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "forms")?;
  let decompile = || GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata);

  write_particles(&trees.gamedata, &["fire", "smoke"])?;
  decompile()?;
  write_particles(&trees.gamedata, &["smoke", "fire"])?;

  let kept: GamedataDecompileResult = decompile()?;

  assert_eq!(kept.refused.len(), 1, "{kept:?}");
  assert!(kept.orphans.is_empty(), "{kept:?}");

  xrf_fs::remove_dir_all(trees.rawdata.join("particles.xr"))?;

  assert_eq!(decompile()?.count_findings(), 0);

  write_particles(&trees.gamedata, &["fire", "smoke"])?;

  let directory: GamedataDecompileResult = decompile()?;

  assert_eq!(directory.refused.len(), 1, "{directory:?}");
  assert!(trees.rawdata.join("particles.xr").is_file());

  Ok(())
}

#[test]
fn compiles_neither_of_two_sources_of_one_file() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "both")?;

  write_particles(&trees.gamedata, &["fire"])?;
  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  // A host whose names ignore case cannot hold the two.
  if trees.rawdata.join("Particles.xr").exists() {
    TestSkip::report("the host's names ignore case");

    return Ok(());
  }

  Trees::write(&trees.rawdata, "Particles.xr", "the library as it is")?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!((result.count_written(), result.refused.len()), (3, 1), "{result:?}");
  assert_eq!(result.refused[0].path, Trees::path("particles.xr"));
  assert!(!trees.compiled.join("particles.xr").exists());

  Ok(())
}

#[test]
fn holds_as_it_is_what_it_is_told_to_keep_until_told_otherwise() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "keep")?;
  let decompile = |kept: Option<&[&str]>| -> XrfResult<GamedataDecompileResult> {
    GamedataDecompiler::decompile_opt(
      &Trees::search(&trees.gamedata)?,
      &trees.rawdata,
      &GamedataDecompileOptions {
        kept: kept
          .map(|texts| texts.iter().map(|text| text.parse()).collect())
          .transpose()?,
        ..GamedataDecompileOptions::default()
      },
    )
  };

  write_particles(&trees.gamedata, &["fire"])?;
  write_spawn(&trees.gamedata)?;

  let kept: GamedataDecompileResult = decompile(Some(&["particles.xr", "levels/*.spawn"]))?;

  assert_eq!((kept.count_findings(), kept.unconverted.len()), (0, 0), "{kept:?}");
  assert!(trees.rawdata.join("particles.xr").is_file());
  assert!(trees.rawdata.join("levels/l01/level.spawn").is_file());

  let again: GamedataDecompileResult = decompile(None)?;

  assert_eq!((again.count_written(), again.count_findings()), (0, 0), "{again:?}");

  let compiled: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(compiled.count_findings(), 0, "{compiled:?}");
  assert_eq!(
    xrf_fs::read(trees.compiled.join("particles.xr"))?,
    xrf_fs::read(trees.gamedata.join("particles.xr"))?
  );

  let unpacked: GamedataDecompileResult = decompile(Some(&[]))?;

  assert_eq!(
    unpacked.refused.len(),
    2,
    "the tree holds both as they are: {unpacked:?}"
  );

  xrf_fs::remove_file(trees.rawdata.join("particles.xr"))?;
  xrf_fs::remove_file(trees.rawdata.join("levels/l01/level.spawn"))?;

  assert_eq!(decompile(Some(&[]))?.count_findings(), 0);

  let refused: GamedataDecompileResult = decompile(Some(&["particles.xr"]))?;

  assert_eq!(refused.refused.len(), 1, "the tree holds its sources: {refused:?}");

  Ok(())
}
