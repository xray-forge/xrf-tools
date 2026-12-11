use std::fs;

use xrf_error::XrfResult;
use xrf_job::JobHandle;

use crate::compile::{GamedataCompileOptions, GamedataCompiler, GamedataProfile, GamedataSurvey, GamedataSurveyRow};
use crate::decompile::GamedataDecompiler;
use crate::rule::AssetRule;
use crate::tests::fixtures::Trees;

#[test]
fn surveys_each_kind_and_level_against_the_last_compile_writing_nothing() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "survey")?;
  let survey = || GamedataCompiler::survey(&trees.rawdata, &trees.compiled, &JobHandle::default());
  let row = |current: usize, stale: usize, unbuilt: usize| GamedataSurveyRow {
    current,
    stale,
    unbuilt,
    first_stale: None,
  };

  for level in ["l01", "l02"] {
    Trees::write(
      &trees.gamedata,
      &format!("levels/{level}/level.ltx"),
      &format!("[{level}]"),
    )?;
  }

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  let unbuilt: GamedataSurvey = survey()?;

  assert_eq!(unbuilt.profile, None);
  assert_eq!(unbuilt.kinds[&AssetRule::Kept], row(0, 0, 5));
  assert_eq!(unbuilt.levels["l01"], row(0, 0, 1));
  assert!(!trees.compiled.exists(), "a survey makes no directory");

  GamedataCompiler::compile_opt(
    &trees.rawdata,
    &trees.compiled,
    &GamedataCompileOptions {
      profile: GamedataProfile::Dev,
      ..GamedataCompileOptions::default()
    },
  )?;
  Trees::write(&trees.rawdata, "levels/l01/level.ltx", "[l01_mine]")?;
  fs::remove_file(trees.rawdata.join("sounds/notes"))?;

  let record: Vec<u8> = fs::read(trees.compiled.join("build.xrf.json"))?;
  let changed: GamedataSurvey = survey()?;

  assert_eq!(changed.profile, Some(GamedataProfile::Dev));
  assert_eq!(
    (
      changed.kinds[&AssetRule::Kept].count(),
      changed.kinds[&AssetRule::Kept].stale
    ),
    (4, 1)
  );
  assert_eq!(
    changed.levels["l01"].first_stale.as_ref().map(ToString::to_string),
    Some(String::from("levels\\l01\\level.ltx: levels/l01/level.ltx changed"))
  );
  assert!(changed.levels["l02"].is_current());
  assert_eq!(changed.orphans, [Trees::path("sounds\\notes")]);
  assert_eq!(
    fs::read(trees.compiled.join("build.xrf.json"))?,
    record,
    "nor writes the record"
  );

  Ok(())
}
