use xrf_error::XrfResult;
use xrf_testing::TestSkip;

use crate::compile::{
  GamedataCompileOptions, GamedataCompileResult, GamedataCompiler, GamedataProfile, GamedataTargets,
};
use crate::decompile::GamedataDecompiler;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataRecord, RecordPath};
use crate::rule::AssetRule;
use crate::tests::fixtures::Trees;

#[test]
fn writes_only_what_changed_and_records_what_each_file_was_built_from() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "changed")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  let first: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  let second: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  Trees::write(&trees.rawdata, "configs/system.ltx", "[mine__]")?;

  let third: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    (first.count_written(), first.count_unchanged(), first.count_findings()),
    (3, 0, 0)
  );
  assert_eq!((second.count_written(), second.count_unchanged()), (0, 3));
  assert_eq!((third.count_written(), third.count_unchanged()), (1, 2));
  assert_eq!(
    xrf_fs::read_to_string(trees.compiled.join("configs/system.ltx"))?,
    "[mine__]"
  );

  let record: BuildRecord = BuildRecord::read(&trees.compiled)?.expect("a record");
  let file: BuildFile = BuildFile {
    path: RecordPath::from(&Trees::path("configs\\system.ltx")),
    digest: FileDigest::of(b"[mine__]"),
  };

  assert_eq!(record.units.len(), 3);
  assert_eq!(
    record.units["kept:configs/system.ltx"],
    BuildUnit {
      version: 1,
      reads: vec![file.clone()],
      uses: Vec::new(),
      writes: vec![file],
      gives: Vec::new(),
    }
  );

  Ok(())
}

#[test]
fn leaves_at_dev_what_nothing_changed_and_builds_everything_at_release() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "current")?;
  let dev: GamedataCompileOptions = GamedataCompileOptions {
    profile: GamedataProfile::Dev,
    ..GamedataCompileOptions::default()
  };
  let compile = || GamedataCompiler::compile_opt(&trees.rawdata, &trees.compiled, &dev);
  let tally =
    |result: &GamedataCompileResult| (result.count_written(), result.count_unchanged(), result.count_current());

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  let first: GamedataCompileResult = compile()?;
  let record: BuildRecord = BuildRecord::read(&trees.compiled)?.expect("a record");
  let second: GamedataCompileResult = compile()?;

  assert_eq!(tally(&first), (3, 0, 0));
  assert_eq!(tally(&second), (0, 0, 3), "nothing changed, so nothing is built");
  assert_eq!(
    BuildRecord::read(&trees.compiled)?,
    Some(record),
    "and the record stays"
  );

  Trees::write(&trees.rawdata, "configs/system.ltx", "[mine__]")?;

  assert_eq!(tally(&compile()?), (1, 0, 2), "an edited source builds its unit alone");

  Trees::write(&trees.compiled, "configs/system.ltx", "[edited in the gamedata]")?;

  assert_eq!(tally(&compile()?), (1, 0, 2), "so does an edited output");
  assert_eq!(
    xrf_fs::read_to_string(trees.compiled.join("configs/system.ltx"))?,
    "[mine__]"
  );

  let release: GamedataCompileResult =
    GamedataCompiler::compile(&trees.rawdata, &trees.rawdata.parent().expect("a root").join("release"))?;
  let again: GamedataCompileResult =
    GamedataCompiler::compile(&trees.rawdata, &trees.rawdata.parent().expect("a root").join("release"))?;

  assert_eq!(tally(&release), (3, 0, 0));
  assert_eq!(
    tally(&again),
    (0, 3, 0),
    "release builds every unit, writing what changed"
  );

  Ok(())
}

#[test]
fn builds_the_targets_alone_and_names_what_it_leaves_stale() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "targets")?;
  let compile = |targets: GamedataTargets, check: bool| {
    GamedataCompiler::compile_opt(
      &trees.rawdata,
      &trees.compiled,
      &GamedataCompileOptions {
        profile: GamedataProfile::Dev,
        targets,
        check,
        ..GamedataCompileOptions::default()
      },
    )
  };
  let levels = |names: &[&str]| GamedataTargets {
    rules: Vec::new(),
    levels: names.iter().map(|name| (*name).to_owned()).collect(),
  };
  let stale =
    |result: &GamedataCompileResult| -> Vec<String> { result.stale.iter().map(ToString::to_string).collect() };

  for level in ["l01", "l02"] {
    Trees::write(
      &trees.gamedata,
      &format!("levels/{level}/level.ltx"),
      &format!("[{level}]"),
    )?;
  }

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  assert!(
    compile(levels(&["l01"]), true).is_err(),
    "nothing was compiled to check"
  );

  compile(GamedataTargets::default(), false)?;

  for (path, text) in [
    ("configs/system.ltx", "[mine__]"),
    ("levels/l01/level.ltx", "[l01_mine]"),
    ("levels/l02/level.ltx", "[l02_mine]"),
  ] {
    Trees::write(&trees.rawdata, path, text)?;
  }

  let targeted: GamedataCompileResult = compile(levels(&["l01"]), false)?;

  assert_eq!((targeted.count_written(), targeted.count_current()), (1, 2));
  assert_eq!(
    stale(&targeted),
    [
      "configs\\system.ltx: configs/system.ltx changed",
      "levels\\l02\\level.ltx: levels/l02/level.ltx changed"
    ]
  );
  assert_eq!(
    Vec::from_iter(
      targeted
        .timings
        .rules
        .iter()
        .map(|(rule, timing)| (*rule, timing.units))
    ),
    [(AssetRule::Kept, 3)],
    "it times what it built or found up to date, never what it leaves stale"
  );
  assert_eq!(
    xrf_fs::read_to_string(trees.compiled.join("configs/system.ltx"))?,
    "[system]",
    "what it leaves stale stays as it was"
  );
  assert_eq!(
    BuildRecord::read(&trees.compiled)?.expect("a record").units.len(),
    5,
    "and so does its record"
  );
  assert!(compile(levels(&["l03"]), false).is_err(), "the rawdata holds no l03");

  let checked: GamedataCompileResult = compile(GamedataTargets::default(), true)?;

  assert_eq!((checked.count_written(), checked.count_current()), (0, 3));
  assert_eq!(stale(&checked), stale(&targeted), "a check builds nothing");

  let full: GamedataCompileResult = compile(GamedataTargets::default(), false)?;

  assert_eq!(
    (full.count_written(), full.count_current(), full.stale.len()),
    (2, 3, 0)
  );
  assert_eq!(compile(GamedataTargets::default(), true)?.count_findings(), 0);

  Ok(())
}

#[test]
fn names_what_no_rule_takes_and_what_no_source_gives() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "findings")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  Trees::write(&trees.rawdata, "maps/l01.level", "an SDK source")?;
  xrf_fs::remove_file(trees.rawdata.join("configs/system.ltx"))?;

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!(
    result.count_unchanged(),
    2,
    "what is refused keeps no other file from being compiled"
  );
  assert_eq!(result.refused.len(), 1);
  assert_eq!(result.refused[0].path, Trees::path("maps\\l01.level"));
  assert_eq!(result.orphans, [Trees::path("configs\\system.ltx")]);
  assert!(trees.compiled.join("configs/system.ltx").exists());

  let cleaned: GamedataCompileResult = GamedataCompiler::compile_opt(
    &trees.rawdata,
    &trees.compiled,
    &GamedataCompileOptions {
      clean: true,
      ..GamedataCompileOptions::default()
    },
  )?;

  assert_eq!(
    (cleaned.orphans.len(), cleaned.removed.as_slice()),
    (0, [Trees::path("configs\\system.ltx")].as_slice())
  );
  assert!(
    !trees.compiled.join("configs").exists(),
    "the directory it leaves empty goes too"
  );
  assert!(trees.compiled.join("textures/wpn/ak74.dds").exists());

  Ok(())
}

#[test]
fn compiles_no_tree_but_a_decompiles_and_into_no_directory_of_anothers() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "foreign")?;

  assert!(GamedataCompiler::compile(&trees.gamedata, &trees.compiled).is_err());

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  // A game's own gamedata holds files and no record of a build.
  assert!(GamedataCompiler::compile(&trees.rawdata, &trees.gamedata).is_err());
  assert!(GamedataCompiler::compile(&trees.rawdata, &trees.rawdata.join("out")).is_err());

  // Nor is a tree of a later version, whose record may say what this one would not honour.
  Trees::write(&trees.rawdata, RawdataRecord::FILE_NAME, r#"{"schema":9}"#)?;

  assert!(GamedataCompiler::compile(&trees.rawdata, &trees.compiled).is_err());
  assert_eq!(
    xrf_fs::read_to_string(trees.gamedata.join("configs/system.ltx"))?,
    "[system]"
  );

  Ok(())
}

#[test]
fn refuses_a_file_another_name_of_it_hides() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "hidden")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  Trees::write(&trees.rawdata, "configs/System.ltx", "[system]")?;

  if xrf_fs::read_dir(trees.rawdata.join("configs"))?.count() < 2 {
    TestSkip::report("the host's names ignore case");

    return Ok(());
  }

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!((result.count_written(), result.refused.len()), (2, 1), "{result:?}");
  assert_eq!(result.refused[0].path, Trees::path("configs\\system.ltx"));
  assert!(!trees.compiled.join("configs/system.ltx").exists());

  Ok(())
}
