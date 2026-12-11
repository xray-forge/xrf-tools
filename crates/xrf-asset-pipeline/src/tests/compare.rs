use std::fs;

use xrf_error::XrfResult;

use crate::compare::{GamedataCompareOptions, GamedataComparer, GamedataComparison, GamedataDifference};
use crate::compile::GamedataCompiler;
use crate::decompile::GamedataDecompiler;
use crate::rule::AssetExclusion;
use crate::tests::fixtures::Trees;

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
