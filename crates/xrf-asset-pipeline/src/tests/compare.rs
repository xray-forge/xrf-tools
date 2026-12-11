use std::fs;

use xrf_error::XrfResult;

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
