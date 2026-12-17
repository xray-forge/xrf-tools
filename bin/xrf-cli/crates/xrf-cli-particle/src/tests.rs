use std::path::{Path, PathBuf};

use serde_json::Value;
use xrf_cli_core::command::command_testing::{run_command, run_command_for_result};
use xrf_cli_core::command::{CommandResult, GenericCommand};
use xrf_cli_core::packed_file::{PackCommand, UnpackCommand, VerifyCommand};
use xrf_error::XrfResult;
use xrf_particles::ParticlesFile;
use xrf_testing::GeneratedResources;

use crate::fixtures::create_library;
use crate::particles_file_format::ParticlesFileFormat;

fn run<T: GenericCommand>(command: &T, path: &Path, extra: &[&str]) -> CommandResult {
  let mut arguments: Vec<String> = vec![
    String::from(command.operation()),
    path.display().to_string(),
    String::from("--silent"),
  ];

  arguments.extend(extra.iter().map(|it| String::from(*it)));

  run_command(command, &arguments)
}

#[test]
fn packing_requires_a_destination() -> XrfResult {
  let library: PathBuf = create_library("packed_file_dest_required")?;

  assert!(
    run(
      &PackCommand::<ParticlesFileFormat>::default(),
      &library.with_file_name("unpacked"),
      &[]
    )
    .is_err()
  );

  Ok(())
}

#[test]
fn packing_refuses_a_destination_that_is_there_and_keeps_it() -> XrfResult {
  let library: PathBuf = create_library("packed_file_refused")?;
  let unpacked: PathBuf = library.with_file_name("unpacked");

  xrf_fs::write(&library, b"previous")?;

  let refused = run(
    &PackCommand::<ParticlesFileFormat>::default(),
    &unpacked,
    &["--dest", &library.display().to_string()],
  );

  assert!(refused.is_err());
  assert_eq!(xrf_fs::read(&library)?, b"previous");

  run(
    &PackCommand::<ParticlesFileFormat>::default(),
    &unpacked,
    &["--dest", &library.display().to_string(), "--force"],
  )
  .expect("a forced pack replaces it");

  assert!(ParticlesFile::read_from_path(&library).is_ok());

  Ok(())
}

/// The old directory stands until the new one is complete, so a source that cannot be read costs nothing.
#[test]
fn a_forced_unpack_of_a_bad_source_keeps_the_old_directory() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("packed_file/unpack_bad_source")?;
  let source: PathBuf = root.join("broken.xr");
  let dest: PathBuf = root.join("unpacked");

  xrf_fs::write(&source, b"not a particles file")?;
  xrf_fs::create_dir_all(&dest)?;
  xrf_fs::write(dest.join("kept.ltx"), b"kept")?;

  assert!(
    run(
      &UnpackCommand::<ParticlesFileFormat>::default(),
      &source,
      &["--dest", &dest.display().to_string(), "--force"],
    )
    .is_err()
  );
  assert_eq!(xrf_fs::read(dest.join("kept.ltx"))?, b"kept");

  Ok(())
}

#[test]
fn a_forced_unpack_replaces_the_old_directory_whole() -> XrfResult {
  let library: PathBuf = create_library("packed_file_unpack_replaces")?;
  let dest: PathBuf = library.with_file_name("replaced");

  xrf_fs::create_dir_all(&dest)?;
  xrf_fs::write(dest.join("stale.ltx"), b"stale")?;

  run(
    &UnpackCommand::<ParticlesFileFormat>::default(),
    &library,
    &["--dest", &dest.display().to_string(), "--force"],
  )
  .expect("the unpack");

  assert!(!dest.join("stale.ltx").exists());
  assert!(dest.join("effects.ltx").exists());

  Ok(())
}

#[test]
fn reports_an_unpack_of_a_format_saying_nothing_more_as_the_conversion() -> CommandResult {
  let library: PathBuf = create_library("packed_file_unpack_report")?;
  let dest: PathBuf = library.with_file_name("reported");
  let command: UnpackCommand<ParticlesFileFormat> = UnpackCommand::default();
  let report: Value = run_command_for_result(
    &command,
    &[
      String::from(command.operation()),
      library.display().to_string(),
      String::from("--dest"),
      dest.display().to_string(),
      String::from("--force"),
      String::from("--silent"),
      String::from("--json"),
    ],
  )?
  .expect("a result was asked for");
  let mut keys: Vec<&String> = report.as_object().expect("an object").keys().collect();

  keys.sort();

  assert_eq!(keys, ["destination", "readDuration", "source", "writeDuration"]);

  Ok(())
}

#[test]
fn verifies_a_library_packed_or_unpacked_and_judges_a_broken_one() -> XrfResult {
  let library: PathBuf = create_library("packed_file_verify")?;
  let broken: PathBuf = library.with_file_name("broken.xr");

  xrf_fs::write(&broken, b"not a particles file")?;

  assert!(run(&VerifyCommand::<ParticlesFileFormat>::default(), &library, &[]).is_ok());
  assert!(
    run(
      &VerifyCommand::<ParticlesFileFormat>::default(),
      &library.with_file_name("unpacked"),
      &["--unpacked"],
    )
    .is_ok()
  );
  assert_eq!(
    run(&VerifyCommand::<ParticlesFileFormat>::default(), &broken, &[])
      .expect_err("a broken file is judged")
      .exit_code(),
    3
  );

  Ok(())
}
