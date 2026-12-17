use xrf_error::XrfResult;
use xrf_job::JobHandle;

use crate::decompile::{GamedataDecompileOptions, GamedataDecompileResult, GamedataDecompiler};
use crate::record::RawdataRecord;
use crate::tests::fixtures::Trees;

#[test]
fn seeds_every_file_once_and_writes_nothing_the_second_time() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "seed")?;

  // What a repository or the host keeps beside a tree is no part of it, on either side.
  Trees::write(&trees.gamedata, "README.md", "about")?;
  Trees::write(&trees.gamedata, ".git/config", "git")?;
  Trees::write(&trees.gamedata, "configs/.DS_Store", "finder")?;
  Trees::write(&trees.rawdata, ".gitattributes", "lfs")?;

  let first: GamedataDecompileResult = GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  let record: String = xrf_fs::read_to_string(trees.rawdata.join(RawdataRecord::FILE_NAME))?;
  let second: GamedataDecompileResult =
    GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

  assert_eq!(
    (first.count_written(), first.count_unchanged(), first.count_findings()),
    (3, 0, 0)
  );
  assert_eq!(
    (
      second.count_written(),
      second.count_unchanged(),
      second.count_findings()
    ),
    (0, 3, 0)
  );
  assert_eq!(xrf_fs::read_to_string(trees.rawdata.join("sounds/notes"))?, "to do");
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join(RawdataRecord::FILE_NAME))?,
    record
  );
  assert!(!trees.rawdata.join("readme.md").exists());

  Ok(())
}

#[test]
fn never_writes_over_an_edit_but_where_forced() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "edit")?;
  let decompile = |options: &GamedataDecompileOptions| {
    GamedataDecompiler::decompile_opt(&Trees::search(&trees.gamedata)?, &trees.rawdata, options)
  };

  decompile(&GamedataDecompileOptions::default())?;
  Trees::write(&trees.rawdata, "configs/system.ltx", "[mine]")?;
  xrf_fs::remove_file(trees.rawdata.join("textures/wpn/ak74.dds"))?;

  // The gamedata gives what it gave, so there is nothing to lose by leaving both alone.
  let left: GamedataDecompileResult = decompile(&GamedataDecompileOptions::default())?;

  assert_eq!(
    (left.count_written(), left.count_unchanged(), left.count_findings()),
    (0, 1, 0)
  );
  assert_eq!(
    left.edited,
    [
      Trees::path("configs\\system.ltx"),
      Trees::path("textures\\wpn\\ak74.dds")
    ]
  );

  Trees::write(&trees.gamedata, "configs/system.ltx", "[theirs]")?;
  Trees::write(&trees.gamedata, "textures/wpn/ak74.dds", "new pixels")?;

  let refused: GamedataDecompileResult = decompile(&GamedataDecompileOptions::default())?;

  assert_eq!(refused.refused.len(), 2, "{refused:?}");
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join("configs/system.ltx"))?,
    "[mine]"
  );
  assert!(!trees.rawdata.join("textures/wpn/ak74.dds").exists());

  let forced: GamedataDecompileResult = decompile(&GamedataDecompileOptions {
    forced: vec![Trees::path("configs\\system.ltx")],
    ..GamedataDecompileOptions::default()
  })?;

  assert_eq!((forced.count_written(), forced.refused.len()), (1, 1), "{forced:?}");
  assert_eq!(
    xrf_fs::read_to_string(trees.rawdata.join("configs/system.ltx"))?,
    "[theirs]"
  );
  assert!(
    decompile(&GamedataDecompileOptions {
      forced: vec![Trees::path("configs\\sistem.ltx")],
      ..GamedataDecompileOptions::default()
    })
    .is_err()
  );

  Ok(())
}

#[test]
fn names_a_file_the_gamedata_lost_and_one_authored_where_it_gives_another() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "orphan")?;

  GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;
  xrf_fs::remove_file(trees.gamedata.join("configs/system.ltx"))?;
  Trees::write(&trees.rawdata, "configs/mine.ltx", "[mine]")?;
  Trees::write(&trees.rawdata, "configs/both.ltx", "[mine]")?;
  Trees::write(&trees.gamedata, "configs/both.ltx", "[theirs]")?;

  for _ in 0..2 {
    let result: GamedataDecompileResult =
      GamedataDecompiler::decompile(&Trees::search(&trees.gamedata)?, &trees.rawdata)?;

    assert_eq!(result.orphans, [Trees::path("configs\\system.ltx")]);
    assert_eq!(result.refused.len(), 1, "{result:?}");
    assert_eq!(result.refused[0].path, Trees::path("configs\\both.ltx"));
  }

  Ok(())
}

#[test]
fn leaves_out_what_the_record_says_until_told_otherwise() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "exclude")?;
  let excluding = |excluded: Option<&str>| -> XrfResult<GamedataDecompileOptions> {
    Ok(GamedataDecompileOptions {
      excluded: excluded.map(|text| text.parse().map(|it| vec![it])).transpose()?,
      ..GamedataDecompileOptions::default()
    })
  };
  let decompile = |options: GamedataDecompileOptions| {
    GamedataDecompiler::decompile_opt(&Trees::search(&trees.gamedata)?, &trees.rawdata, &options)
  };

  assert_eq!(decompile(excluding(Some("sounds"))?)?.excluded, 1);

  let again: GamedataDecompileResult = decompile(excluding(None)?)?;

  assert_eq!((again.excluded, again.count_unchanged()), (1, 2));
  assert!(!trees.rawdata.join("sounds").exists());

  Ok(())
}

#[test]
fn writes_into_no_directory_of_anothers_and_nothing_once_cancelled() -> XrfResult {
  let trees: Trees = Trees::new(file!(), "foreign")?;
  let gamedata = Trees::search(&trees.gamedata)?;

  Trees::write(&trees.rawdata, "configs/mine.ltx", "[mine]")?;

  assert!(GamedataDecompiler::decompile(&gamedata, &trees.rawdata).is_err());
  assert!(GamedataDecompiler::decompile(&gamedata, &trees.gamedata.join("rawdata")).is_err());

  let job: JobHandle = JobHandle::inert();

  job.cancel();

  assert!(
    GamedataDecompiler::decompile_opt(
      &gamedata,
      &trees.compiled,
      &GamedataDecompileOptions {
        job,
        ..GamedataDecompileOptions::default()
      },
    )
    .is_err()
  );
  assert_eq!(xrf_fs::read_dir(&trees.compiled)?.count(), 0);

  Ok(())
}
