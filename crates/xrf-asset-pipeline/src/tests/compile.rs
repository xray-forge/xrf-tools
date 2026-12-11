use std::fs;

use xrf_error::XrfResult;
use xrf_testing::TestSkip;

use crate::compile::{GamedataCompileResult, GamedataCompiler};
use crate::decompile::GamedataDecompiler;
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RawdataRecord, RecordPath};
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
    fs::read_to_string(trees.compiled.join("configs/system.ltx"))?,
    "[mine__]"
  );

  let record: BuildRecord = BuildRecord::read(&trees.compiled)?.expect("a record");
  let file: BuildFile = BuildFile {
    path: RecordPath::from(&Trees::path("configs\\system.ltx")),
    sha256: FileDigest::of(b"[mine__]"),
  };

  assert_eq!(record.units.len(), 3);
  assert_eq!(
    record.units["kept:configs/system.ltx"],
    BuildUnit {
      version: 1,
      reads: vec![file.clone()],
      uses: Vec::new(),
      writes: vec![file],
    }
  );

  Ok(())
}

#[test]
fn names_what_no_rule_takes_and_what_no_source_gives() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "findings")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;
  Trees::write(&trees.rawdata, "maps/l01.level", "an SDK source")?;
  fs::remove_file(trees.rawdata.join("configs/system.ltx"))?;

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
    fs::read_to_string(trees.gamedata.join("configs/system.ltx"))?,
    "[system]"
  );

  Ok(())
}

#[test]
fn refuses_a_file_another_name_of_it_hides() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "hidden")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  Trees::write(&trees.rawdata, "configs/System.ltx", "[system]")?;

  if fs::read_dir(trees.rawdata.join("configs"))?.count() < 2 {
    TestSkip::report("the host's names ignore case");

    return Ok(());
  }

  let result: GamedataCompileResult = GamedataCompiler::compile(&trees.rawdata, &trees.compiled)?;

  assert_eq!((result.count_written(), result.refused.len()), (2, 1), "{result:?}");
  assert_eq!(result.refused[0].path, Trees::path("configs\\system.ltx"));
  assert!(!trees.compiled.join("configs/system.ltx").exists());

  Ok(())
}
