use std::num::NonZeroUsize;
use std::path::PathBuf;

use xrf_archive::{ARCHIVE_READ_POLICY, ArchiveProject};
use xrf_job::{ExecutionRequest, JobHandle, JobOutcome};

use super::fixtures::{Entry, create_project, create_temporary_directory, list_files};
use crate::unpack::{ArchiveExtractDirectoryResult, ArchiveExtractOptions, ArchiveUnpacker};

const TWO: NonZeroUsize = NonZeroUsize::new(2).expect("a non-zero worker count");

#[test]
fn refuses_a_file_already_there_in_any_case_unless_forced() {
  let directory: PathBuf = create_temporary_directory("existing");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::stored("configs\\game.ltx", b"[game]"),
    ],
  );
  let out: PathBuf = directory.join("out");

  xrf_fs::create_dir_all(&out).expect("the destination");
  xrf_fs::write(out.join("System.LTX"), b"kept").expect("an earlier file");

  let error: String = ArchiveUnpacker::extract_directory(&project, "configs", &out)
    .expect_err("an earlier file is refused")
    .to_string();

  assert!(error.contains("System.LTX"), "{error}");
  assert_eq!(xrf_fs::read(out.join("System.LTX")).expect("the earlier file"), b"kept");
  assert!(!out.join("game.ltx").exists(), "a refusal writes nothing");

  let forced: ArchiveExtractDirectoryResult = ArchiveUnpacker::extract_directory_opt(
    &project,
    "configs",
    &out,
    ArchiveExtractOptions::default().with_forced(true),
  )
  .expect("forced, it writes over");

  assert_eq!(forced.extracted_count, 2);
}

#[test]
fn extract_directory_writes_every_file_under_the_prefix() {
  let directory: PathBuf = create_temporary_directory("directory");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\gameplay\\dialogs.xml", b"<game_dialogs/>"),
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::stored("meshes\\actor.ogf", b"ogf"),
    ],
  );

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult =
    ArchiveUnpacker::extract_directory(&project, "configs", &out).expect("extraction");

  assert_eq!(result.extracted_count, 2);
  // The prefix is not repeated below the destination.
  assert_eq!(
    xrf_fs::read_to_string(out.join("gameplay").join("dialogs.xml")).expect("nested file"),
    "<game_dialogs/>"
  );
  assert_eq!(
    xrf_fs::read_to_string(out.join("system.ltx")).expect("root file"),
    "[section]"
  );
  assert!(!out.join("actor.ogf").exists(), "must not reach outside the prefix");
}

#[test]
fn extract_directory_preserves_empty_files_and_skips_directory_records() {
  let directory: PathBuf = create_temporary_directory("empty");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\gameplay\\", b""),
      Entry::stored("configs\\gameplay\\dialogs.xml", b"<game_dialogs/>"),
      Entry::stored("configs\\empty.ltx", b""),
    ],
  );

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult =
    ArchiveUnpacker::extract_directory(&project, "configs", &out).expect("extraction");

  assert_eq!(result.extracted_count, 2);
  assert!(out.join("gameplay").join("dialogs.xml").exists());
  assert_eq!(xrf_fs::metadata(out.join("empty.ltx")).expect("empty file").len(), 0);
}

#[test]
fn extract_directory_takes_the_whole_archive_for_an_empty_prefix() {
  let directory: PathBuf = create_temporary_directory("root");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::stored("meshes\\actor.ogf", b"ogf"),
    ],
  );

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult =
    ArchiveUnpacker::extract_directory(&project, "", &out).expect("extraction");

  assert_eq!(result.extracted_count, 2);
  assert!(out.join("configs").join("system.ltx").exists());
  assert!(out.join("meshes").join("actor.ogf").exists());
}

#[test]
fn extract_file_writes_to_the_exact_path_it_is_given() {
  let directory: PathBuf = create_temporary_directory("single");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("configs\\system.ltx", b"[section]")]);

  let target: PathBuf = directory.join("chosen").join("renamed.ltx");

  ArchiveUnpacker::extract_file(&project, "configs\\system.ltx", &target).expect("extraction");

  assert_eq!(xrf_fs::read_to_string(&target).expect("written file"), "[section]");
}

#[test]
fn extract_file_finds_a_name_in_any_case_and_with_either_separator() {
  let directory: PathBuf = create_temporary_directory("spelling");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("Configs\\System.LTX", b"[section]")]);

  for (index, name) in ["Configs\\System.LTX", "configs\\system.ltx", "configs/system.ltx"]
    .into_iter()
    .enumerate()
  {
    let target: PathBuf = directory.join(format!("{index}.ltx"));

    ArchiveUnpacker::extract_file(&project, name, &target).unwrap_or_else(|error| panic!("'{name}': {error}"));

    assert_eq!(xrf_fs::read_to_string(&target).expect("written file"), "[section]");
  }
}

#[test]
fn extract_file_prefers_the_exact_name_and_then_the_later_copy() {
  let directory: PathBuf = create_temporary_directory("spelled-twice");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\system.ltx", b"[earlier]"),
      Entry::stored("Configs\\system.ltx", b"[later]"),
    ],
  );
  let target: PathBuf = directory.join("out.ltx");

  for (name, content) in [("configs\\system.ltx", "[earlier]"), ("configs/system.ltx", "[later]")] {
    ArchiveUnpacker::extract_file(&project, name, &target).unwrap_or_else(|error| panic!("'{name}': {error}"));

    assert_eq!(
      xrf_fs::read_to_string(&target).expect("written file"),
      content,
      "{name}"
    );
  }
}

#[test]
fn extract_file_refuses_a_directory_record() {
  let directory: PathBuf = create_temporary_directory("directory-record");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("configs\\", b"")]);

  assert!(ArchiveUnpacker::extract_file(&project, "configs\\", directory.join("out")).is_err());
}

#[test]
fn read_file_bytes_returns_the_stored_contents() {
  let directory: PathBuf = create_temporary_directory("bytes");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::stored("textures\\wall.dds", b"\x44\x44\x53\x20not-a-real-dds"),
    ],
  );

  // Reads are by offset, so one entry must not run into the next.
  assert_eq!(
    project.read_file_bytes("configs\\system.ltx").expect("bytes"),
    b"[section]"
  );
  assert_eq!(
    project.read_file_bytes("textures\\wall.dds").expect("bytes"),
    b"\x44\x44\x53\x20not-a-real-dds"
  );
}

#[test]
fn read_file_bytes_reports_an_unknown_name() {
  let directory: PathBuf = create_temporary_directory("bytes-missing");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("configs\\system.ltx", b"[section]")]);

  assert!(project.read_file_bytes("configs\\other.ltx").is_err());
}

/// Text that LZO shrinks, so `size_compressed` differs from the real size.
const COMPRESSIBLE: &[u8] = b"[section]\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\nvalue = 1\n";

#[test]
fn read_file_bytes_decompresses_a_compressed_entry() {
  let directory: PathBuf = create_temporary_directory("compressed-bytes");
  let project: ArchiveProject = create_project(&directory, &[Entry::compressed("configs\\system.ltx", COMPRESSIBLE)]);

  let descriptor = project.find_file("configs\\system.ltx").expect("descriptor");

  assert!(
    descriptor.size_compressed < descriptor.size_real,
    "the fixture has to be genuinely compressed for this to test anything"
  );

  // Also checks the CRC, which is computed over the decompressed bytes.
  assert_eq!(
    project.read_file_bytes("configs\\system.ltx").expect("bytes"),
    COMPRESSIBLE
  );
}

#[test]
fn read_file_as_string_accepts_a_compressed_entry() {
  let directory: PathBuf = create_temporary_directory("compressed-string");
  let project: ArchiveProject = create_project(&directory, &[Entry::compressed("configs\\system.ltx", COMPRESSIBLE)]);

  let result = project
    .read_file_as_string("configs\\system.ltx", &ARCHIVE_READ_POLICY)
    .expect("read");

  assert_eq!(result.content, String::from_utf8_lossy(COMPRESSIBLE));
  assert_eq!(result.size, COMPRESSIBLE.len() as u64);
}

#[test]
fn read_file_as_string_decodes_windows_1251_text() {
  // `Прицел` in Windows-1251, the encoding of archive text, which is not valid UTF-8.
  const CYRILLIC_W1251: &[u8] = b"[wpn]\r\nname = \xCF\xF0\xE8\xF6\xE5\xEB\r\n";

  let directory: PathBuf = create_temporary_directory("w1251-string");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("configs\\weapon.ltx", CYRILLIC_W1251)]);

  let result = project
    .read_file_as_string("configs\\weapon.ltx", &ARCHIVE_READ_POLICY)
    .expect("read");

  assert_eq!(result.content, "[wpn]\r\nname = Прицел\r\n");
  assert!(!result.content.contains('\u{FFFD}'), "no replacement characters");
}

#[test]
fn extract_file_writes_a_compressed_entry_decompressed() {
  let directory: PathBuf = create_temporary_directory("compressed-extract");
  let project: ArchiveProject = create_project(&directory, &[Entry::compressed("configs\\system.ltx", COMPRESSIBLE)]);

  let target: PathBuf = directory.join("out").join("system.ltx");

  ArchiveUnpacker::extract_file(&project, "configs\\system.ltx", &target).expect("extraction");

  assert_eq!(xrf_fs::read(&target).expect("written file"), COMPRESSIBLE);
}

#[test]
fn extract_directory_writes_every_entry_across_several_workers() {
  let directory: PathBuf = create_temporary_directory("directory-parallel");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\gameplay\\", b""),
      Entry::stored("configs\\gameplay\\dialogs.xml", b"<game_dialogs/>"),
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::compressed("configs\\alife.ltx", COMPRESSIBLE),
      Entry::stored("meshes\\actor.ogf", b"ogf"),
    ],
  );

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult = ExecutionRequest::Workers(TWO)
    .resolve()
    .install(|| ArchiveUnpacker::extract_directory(&project, "configs", &out))
    .expect("the pool starts")
    .expect("extraction");

  assert_eq!(result.outcome, JobOutcome::Completed);
  assert_eq!(result.extracted_count, 3, "the directory record is not a file");
  assert_eq!(
    result.size,
    (b"<game_dialogs/>".len() + b"[section]".len() + COMPRESSIBLE.len()) as u64
  );
  assert_eq!(
    xrf_fs::read_to_string(out.join("gameplay").join("dialogs.xml")).expect("nested file"),
    "<game_dialogs/>"
  );
  assert_eq!(
    xrf_fs::read(out.join("alife.ltx")).expect("decompressed file"),
    COMPRESSIBLE
  );
  assert!(!out.join("actor.ogf").exists(), "must not reach outside the prefix");
}

#[test]
fn extract_directory_stops_between_entries_when_cancelled() {
  let directory: PathBuf = create_temporary_directory("directory-cancelled");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\system.ltx", b"[section]"),
      Entry::stored("configs\\game.ltx", b"[game]"),
    ],
  );

  let job: JobHandle = JobHandle::inert();

  job.cancel();

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult = ArchiveUnpacker::extract_directory_opt(
    &project,
    "configs",
    &out,
    ArchiveExtractOptions::default().with_job(job),
  )
  .expect("a cancelled run still answers");

  assert_eq!(result.outcome, JobOutcome::Cancelled);
  assert_eq!(result.extracted_count, 0);
  assert!(!out.join("system.ltx").exists());
}

/// Names that differ only by case are one file to the engine, which takes the later one.
#[test]
fn extract_directory_writes_a_file_the_engine_names_twice_once() {
  let directory: PathBuf = create_temporary_directory("directory-case");
  let project: ArchiveProject = create_project(
    &directory,
    &[
      Entry::stored("configs\\System.ltx", b"[upper]"),
      Entry::stored("configs\\system.ltx", b"[lower]"),
    ],
  );

  let out: PathBuf = directory.join("out");
  let result: ArchiveExtractDirectoryResult = ExecutionRequest::Workers(TWO)
    .resolve()
    .install(|| ArchiveUnpacker::extract_directory(&project, "configs", &out))
    .expect("the pool starts")
    .expect("extraction");

  assert_eq!(result.outcome, JobOutcome::Completed);
  assert_eq!(result.extracted_count, 1);
  assert_eq!(
    xrf_fs::read_to_string(out.join("system.ltx")).expect("the file"),
    "[lower]",
    "the later row wins, as the engine registers it"
  );
}

#[test]
fn extract_directory_reports_a_prefix_that_matches_nothing() {
  let directory: PathBuf = create_temporary_directory("missing");
  let project: ArchiveProject = create_project(&directory, &[Entry::stored("configs\\system.ltx", b"[section]")]);

  assert!(ArchiveUnpacker::extract_directory(&project, "meshes", directory.join("out")).is_err());
}

#[test]
fn a_file_extracted_failing_its_checksum_is_removed() {
  let directory: PathBuf = create_temporary_directory("extract-damaged");
  let project: ArchiveProject = create_project(
    &directory,
    &[Entry::damaged("configs\\system.ltx", b"[section]\r\nvalue = 1\r\n")],
  );
  let target: PathBuf = directory.join("system.ltx");

  let error: String = ArchiveUnpacker::extract_file(&project, "configs\\system.ltx", &target)
    .expect_err("the damaged entry fails the extract")
    .to_string();

  assert!(error.contains("CRC"), "{error}");
  assert_eq!(list_files(&directory), ["files.db0"], "{error}");

  xrf_fs::write(&target, b"earlier").expect("an earlier file");

  assert!(ArchiveUnpacker::extract_file(&project, "configs\\system.ltx", &target).is_err());
  assert_eq!(xrf_fs::read(&target).expect("the earlier file"), b"earlier");
  assert_eq!(list_files(&directory), ["files.db0", "system.ltx"]);
}
