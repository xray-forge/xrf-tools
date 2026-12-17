//! Exercises how `archive pack` reads a volume-size request, which is the one place the engine's cap can be lifted.

use std::path::{Path, PathBuf};

use xrf_archive_pack::ArchiveVolumeSettings;
use xrf_cli_core::command::command_testing::run_command;
use xrf_cli_core::command::{CommandResult, GenericCommand};
use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::pack::command::PackCommand;

/// A source tree holding one small file, and a destination beside it that packing creates, both under one case root.
fn create_roots(name: &str) -> XrfResult<(PathBuf, PathBuf)> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("archive_pack/{name}"))?;
  let source: PathBuf = root.join("gamedata");

  xrf_fs::create_dir_all(source.join("configs"))?;
  xrf_fs::write(
    source.join("configs").join("system.ltx"),
    "[section]
value = 1
",
  )?;

  Ok((source, root.join("packed")))
}

/// Remove a case's roots, which share the parent [`create_roots`] made.
fn remove_roots(source: &Path) -> CommandResult {
  xrf_fs::remove_dir_all(source.parent().expect("case root"))?;

  Ok(())
}

fn pack(source: &Path, destination: &Path, megabytes: u64, is_oversized_allowed: bool) -> CommandResult {
  let mut arguments: Vec<String> = vec![
    String::from("pack"),
    source.display().to_string(),
    String::from("--dest"),
    destination.display().to_string(),
    String::from("--max-size"),
    megabytes.to_string(),
    String::from("--silent"),
  ];

  if is_oversized_allowed {
    arguments.push(String::from("--oversized-volumes"));
  }

  run_command(&PackCommand, &arguments)
}

/// Megabytes just past a byte bound, which is the unit the flag is entered in.
fn megabytes_past(bytes: u64) -> u64 {
  bytes / xrf_units::BYTES_PER_MEGABYTE + 1
}

#[test]
fn refuses_a_cap_past_what_the_engine_mounts() -> CommandResult {
  let (source, destination) = create_roots("oversized-refused")?;
  let error: String = pack(
    &source,
    &destination,
    megabytes_past(ArchiveVolumeSettings::VOLUME_SIZE_MAX),
    false,
  )
  .expect_err("the engine cap stands unless it is lifted")
  .to_string();

  assert!(error.contains("--oversized-volumes"), "{error}");
  assert!(!destination.exists(), "a refused request writes nothing");

  remove_roots(&source)
}

/// The flag is read before the size, so lifting the cap and naming the size in one invocation works whatever order
/// clap reports them in.
#[test]
fn packs_past_that_cap_when_the_flag_lifts_it() -> CommandResult {
  let (source, destination) = create_roots("oversized-allowed")?;

  pack(
    &source,
    &destination,
    megabytes_past(ArchiveVolumeSettings::VOLUME_SIZE_MAX),
    true,
  )?;

  assert!(destination.join("gamedata.db").is_file(), "the set is published");

  remove_roots(&source)
}

/// The typo guard is not what the flag lifts: a stray digit is refused with the flag on.
#[test]
fn refuses_a_mistyped_cap_even_with_the_flag() -> CommandResult {
  let (source, destination) = create_roots("mistyped-refused")?;
  let error: String = pack(
    &source,
    &destination,
    megabytes_past(ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX),
    true,
  )
  .expect_err("nothing lifts the hard bound")
  .to_string();

  assert!(error.contains("stray digit"), "{error}");
  assert!(!destination.exists(), "a refused request writes nothing");

  remove_roots(&source)
}

/// The engine's maximum is not this format's, so no flag is needed to pass it, and none that speaks of the engine may
/// stand beside it.
#[test]
fn an_xrfdb_set_takes_any_size_and_no_engine_flag() -> CommandResult {
  let (source, destination) = create_roots("xrfdb-any-size")?;
  let arguments: Vec<String> = vec![
    String::from("pack"),
    source.display().to_string(),
    String::from("--dest"),
    destination.display().to_string(),
    String::from("--max-size"),
    megabytes_past(ArchiveVolumeSettings::VOLUME_SIZE_HARD_MAX).to_string(),
    String::from("--silent"),
    String::from("--xrfdb"),
  ];

  for flag in ["--xdb", "--oversized-volumes"] {
    let conflicting: Vec<String> = arguments.iter().cloned().chain([String::from(flag)]).collect();

    assert!(
      PackCommand.init().try_get_matches_from(conflicting).is_err(),
      "{flag} beside --xrfdb"
    );
  }

  run_command(&PackCommand, &arguments)?;

  assert!(destination.join("gamedata.xrfdb").is_file(), "the set is published");

  remove_roots(&source)
}
