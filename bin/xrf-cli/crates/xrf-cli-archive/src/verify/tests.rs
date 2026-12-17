use std::path::PathBuf;

use xrf_archive::{ArchiveFileDescriptor, ArchiveProject};
use xrf_cli_core::command::CommandResult;
use xrf_cli_core::command::command_testing::run_command;
use xrf_output::OutputOptions;
use xrf_report::{Finding, Status};
use xrf_testing::GeneratedResources;

use crate::list::ArchiveEntrySelection;
use crate::pack::command::PackCommand;
use crate::verify::command::VerifyCommand;

const CONFIG: &str = "[section]\nvalue = 1\n";

/// A one-file set packed under its own case root with `flags`, as that root and the set's directory.
fn packed_set(name: &str, flags: &[&str]) -> CommandResult<(PathBuf, PathBuf)> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("archive_verify/{name}"))?;
  let source: PathBuf = root.join("gamedata");
  let destination: PathBuf = root.join("packed");

  xrf_fs::create_dir_all(source.join("configs"))?;
  xrf_fs::write(source.join("configs").join("system.ltx"), CONFIG)?;

  let mut arguments: Vec<String> = vec![
    String::from("pack"),
    source.display().to_string(),
    String::from("--dest"),
    destination.display().to_string(),
    String::from("--silent"),
  ];

  arguments.extend(flags.iter().map(ToString::to_string));
  run_command(&PackCommand, &arguments)?;

  Ok((root, destination))
}

/// A packed set read, and then its volume removed, so the set no longer opens.
fn vanished_set(name: &str) -> CommandResult<(PathBuf, ArchiveProject)> {
  let (root, destination) = packed_set(name, &[])?;
  let project: ArchiveProject = ArchiveProject::new(&destination)?;

  xrf_fs::remove_file(destination.join("gamedata.db"))?;

  Ok((root, project))
}

#[test]
fn fails_a_set_that_does_not_open_with_entries() -> CommandResult {
  let (root, project) = vanished_set("vanished-with-entries")?;
  let entries: Vec<&ArchiveFileDescriptor> = ArchiveEntrySelection::Files.select(&project);

  assert!(!entries.is_empty());

  let (status, findings): (Status, Vec<Finding>) = VerifyCommand::judge(&project, &entries, &OutputOptions::default());

  assert_eq!(status, Status::Error);
  assert_eq!(findings.len(), 1);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn fails_a_set_that_does_not_open_with_no_entries() -> CommandResult {
  let (root, project) = vanished_set("vanished-without-entries")?;
  let (status, findings): (Status, Vec<Finding>) = VerifyCommand::judge(&project, &[], &OutputOptions::default());

  assert_eq!(status, Status::Error);
  assert_eq!(findings.len(), 1);

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

/// A stored payload decompresses to itself whatever its bytes are, so only its checksum says it is damaged.
#[test]
fn fails_a_damaged_payload_that_was_stored_as_it_is() -> CommandResult {
  for (name, flags) in [
    ("damaged-db", &["--store"][..]),
    ("damaged-xrfdb", &["--store", "--xrfdb"]),
  ] {
    let (root, destination) = packed_set(name, flags)?;
    let volume: PathBuf = xrf_fs::read_dir(&destination)?
      .next()
      .expect("a volume was written")?
      .path();
    let mut bytes: Vec<u8> = xrf_fs::read(&volume)?;
    let at: usize = bytes
      .windows(CONFIG.len())
      .position(|window| window == CONFIG.as_bytes())
      .expect("the payload is stored as it is");

    bytes[at] ^= 1;
    xrf_fs::write(&volume, bytes)?;

    let project: ArchiveProject = ArchiveProject::new(&destination)?;
    let entries: Vec<&ArchiveFileDescriptor> = ArchiveEntrySelection::Files.select(&project);
    let (status, findings): (Status, Vec<Finding>) =
      VerifyCommand::judge(&project, &entries, &OutputOptions::default());

    assert_eq!(status, Status::Failed, "{name}");
    assert_eq!(findings.len(), 1, "{name}");

    xrf_fs::remove_dir_all(root)?;
  }

  Ok(())
}
