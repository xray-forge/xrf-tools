use std::path::PathBuf;

use xray_asset_pipeline::{AssetRule, GamedataProfile, GamedataTargets};
use xrf_error::XrfResult;
use xrf_job::{JobHandle, JobOutcome};
use xrf_testing::GeneratedResources;

use crate::request::{GamedataCompileRequest, GamedataDecompileRequest};
use crate::round_trip::{GamedataCompileSummary, GamedataDecompileSummary};

#[test]
fn decompiles_a_gamedata_and_compiles_it_back() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "round_trip"))?;
  let gamedata: PathBuf = root.join("gamedata");
  let rawdata: PathBuf = root.join("rawdata");
  let compiled: PathBuf = root.join("compiled");

  xrf_fs::create_dir_all(gamedata.join("configs"))?;
  xrf_fs::write(gamedata.join("configs/system.ltx"), "[system]")?;

  let decompile: GamedataDecompileSummary = GamedataDecompileSummary::run(
    &GamedataDecompileRequest {
      gamedata,
      rawdata: rawdata.clone(),
    },
    String::from("test"),
    &JobHandle::inert(),
  )?;

  assert_eq!(decompile.outcome, JobOutcome::Completed);
  assert_eq!(decompile.result.map(|result| result.count_written()), Some(1));

  let compile: GamedataCompileSummary = GamedataCompileSummary::run(
    GamedataCompileRequest {
      rawdata,
      gamedata: compiled.clone(),
      profile: GamedataProfile::Dev,
      targets: GamedataTargets::default(),
      is_clean: false,
    },
    String::from("test"),
    None,
    &JobHandle::inert(),
  )?;

  assert_eq!(compile.outcome, JobOutcome::Completed);
  assert_eq!(
    compile
      .result
      .and_then(|result| result.rules.get(&AssetRule::Kept).map(|tally| tally.written)),
    Some(1)
  );
  assert_eq!(xrf_fs::read(compiled.join("configs/system.ltx"))?, b"[system]");

  Ok(())
}

#[test]
fn ends_a_decompile_cancelled_before_it_starts_as_stopped() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir(&GeneratedResources::sample_name(file!(), "cancelled"))?;
  let job: JobHandle = JobHandle::inert();

  xrf_fs::create_dir_all(root.join("gamedata/configs"))?;
  xrf_fs::write(root.join("gamedata/configs/system.ltx"), "[system]")?;
  job.cancel();

  let summary: GamedataDecompileSummary = GamedataDecompileSummary::run(
    &GamedataDecompileRequest {
      gamedata: root.join("gamedata"),
      rawdata: root.join("rawdata"),
    },
    String::from("test"),
    &job,
  )?;

  assert_eq!(summary.outcome, JobOutcome::Cancelled);
  assert!(summary.result.is_none());

  Ok(())
}
