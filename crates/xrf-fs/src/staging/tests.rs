use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::{Error as IoError, ErrorKind, Result as IoResult, Write};
use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_testing::GeneratedResources;

use crate::host_path::{HostDestination, HostLinkPolicy, HostRelativePath};
use crate::staging::{StagedBatch, StagedFile, StagedTree};

/// An empty directory of this case's own, since every assertion here is about what a destination holds.
fn get_test_directory(name: &str) -> IoResult<PathBuf> {
  GeneratedResources::create_dir(&format!("staging/{name}"))
}

/// The names a directory holds, for asserting nothing staged was left beside a target.
fn list_names(directory: &Path) -> IoResult<Vec<String>> {
  let mut names: Vec<String> = fs::read_dir(directory)?
    .filter_map(Result::ok)
    .map(|entry| entry.file_name().to_string_lossy().to_string())
    .collect();

  names.sort();

  Ok(names)
}

#[test]
fn creates_a_destination_that_does_not_exist_yet() -> IoResult<()> {
  let path: PathBuf = get_test_directory("creates")?.join("config.json");

  StagedFile::write(&path, b"{}")?;

  assert_eq!(fs::read(&path)?, b"{}");

  Ok(())
}

#[test]
fn replaces_an_existing_destination() -> IoResult<()> {
  let path: PathBuf = get_test_directory("replaces")?.join("config.json");

  fs::write(&path, b"{\"previous\":true}")?;
  StagedFile::write(&path, b"{\"current\":true}")?;

  assert_eq!(fs::read(&path)?, b"{\"current\":true}");

  Ok(())
}

#[test]
fn leaves_no_staging_files_behind() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("leftovers")?;

  StagedFile::write(&directory.join("config.json"), b"{}")?;

  assert_eq!(list_names(&directory)?, vec![String::from("config.json")]);

  Ok(())
}

#[test]
fn replaces_a_destination_that_is_open_for_reading() -> IoResult<()> {
  let path: PathBuf = get_test_directory("open")?.join("config.json");

  fs::write(&path, b"original")?;

  // Windows refuses a plain rename onto a file another handle has open for writing; a shared read handle is what a
  // watcher or an editor holds, and publication must not depend on nobody looking.
  let reader: File = File::open(&path)?;

  StagedFile::write(&path, b"replacement")?;

  drop(reader);

  assert_eq!(fs::read(&path)?, b"replacement");

  Ok(())
}

#[test]
fn keeps_the_previous_file_when_staging_is_refused() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("refused")?;
  let path: PathBuf = directory.join("config.json");

  fs::write(&path, b"{\"previous\":true}")?;

  // A destination inside a directory that does not exist cannot be staged, and must not be created either.
  let unreachable: PathBuf = directory.join("missing").join("config.json");

  assert!(StagedFile::write(&unreachable, b"{}").is_err());
  assert!(!unreachable.exists(), "a refused write must not create the target");
  assert_eq!(fs::read(&path)?, b"{\"previous\":true}");

  Ok(())
}

#[test]
fn creates_the_directories_above_a_new_file() -> IoResult<()> {
  let path: PathBuf = get_test_directory("new")?.join("nested").join("config.json");

  StagedFile::write_creating_directories(&path, b"{}")?;

  assert_eq!(fs::read(&path)?, b"{}");

  Ok(())
}

#[test]
fn names_a_sibling_after_its_target_and_knows_it_again() -> IoResult<()> {
  let target: PathBuf = get_test_directory("siblings")?.join("config.json");
  let sibling: PathBuf = StagedFile::name_sibling(&target, "staged")?;
  let name = sibling.file_name().expect("a sibling has a name");

  assert_eq!(sibling.parent(), target.parent());
  assert!(name.to_string_lossy().starts_with(".config.json.xrf-staged-"));
  assert!(StagedFile::is_sibling(name));
  assert!(!StagedFile::is_sibling(
    target.file_name().expect("a target has a name")
  ));
  assert_ne!(
    sibling,
    StagedFile::name_sibling(&target, "staged")?,
    "two siblings never share a name"
  );

  Ok(())
}

#[test]
fn adopts_a_file_written_elsewhere_beside_its_target() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("adopted")?;
  let path: PathBuf = directory.join("config.json");
  let written: PathBuf = directory.join("written.tmp");

  fs::write(&path, b"{\"previous\":true}")?;
  fs::write(&written, b"{\"current\":true}")?;

  let staged: StagedFile = StagedFile::adopt(&path, &written)?;

  assert!(!written.exists(), "the written file moved beside its target");
  assert_eq!(fs::read(&path)?, b"{\"previous\":true}", "nothing is published yet");

  staged.publish()?;

  assert_eq!(fs::read(&path)?, b"{\"current\":true}");
  assert_eq!(list_names(&directory)?, vec![String::from("config.json")]);

  Ok(())
}

#[cfg(feature = "staging-faults")]
#[test]
fn keeps_the_previous_file_when_the_staged_write_fails() -> IoResult<()> {
  use crate::staging::StagingFaults;

  let directory: PathBuf = get_test_directory("injected")?;
  let path: PathBuf = directory.join("config.json");

  fs::write(&path, b"{\"previous\":true}")?;

  StagingFaults::fail_next_write();

  assert!(StagedFile::write(&path, b"{\"current\":true}").is_err());
  assert_eq!(
    fs::read(&path)?,
    b"{\"previous\":true}",
    "the failed write published nothing"
  );
  assert_eq!(
    list_names(&directory)?,
    vec![String::from("config.json")],
    "the staged file is cleaned up"
  );

  Ok(())
}

#[test]
fn changes_no_file_of_a_batch_before_it_is_published() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("batch")?;
  let nested: PathBuf = directory.join("nested");
  let replaced: PathBuf = directory.join("replaced.txt");
  let created: PathBuf = nested.join("created.txt");
  let batch: StagedBatch = StagedBatch::default();

  fs::create_dir(&nested)?;
  fs::write(&replaced, b"previous")?;
  batch.stage(&replaced, b"current")?;
  batch.stage(&created, b"first")?;
  batch.stage(&created, b"second")?;

  assert_eq!(fs::read(&replaced)?, b"previous");
  assert!(!created.exists());

  batch.publish()?;

  assert_eq!(fs::read(&replaced)?, b"current");
  assert_eq!(fs::read(&created)?, b"second", "the one staged last stays");
  assert_eq!(list_names(&nested)?, vec![String::from("created.txt")]);
  assert_eq!(list_names(&directory)?.len(), 2);

  Ok(())
}

#[test]
fn removes_what_an_unpublished_batch_staged() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("batch-dropped")?;
  let batch: StagedBatch = StagedBatch::default();

  fs::write(directory.join("replaced.txt"), b"previous")?;
  batch.stage(&directory.join("replaced.txt"), b"current")?;
  batch.stage(&directory.join("created.txt"), b"current")?;

  let error: String = batch
    .stage(&directory.join("missing").join("file.txt"), b"current")
    .expect_err("a file in no directory cannot be staged")
    .to_string();

  assert!(error.contains("file.txt"), "{error}");
  drop(batch);
  assert_eq!(list_names(&directory)?, vec![String::from("replaced.txt")]);
  assert_eq!(fs::read(directory.join("replaced.txt"))?, b"previous");

  Ok(())
}

#[test]
fn stages_nothing_of_a_file_whose_writer_fails() -> XrfResult {
  let directory: PathBuf = get_test_directory("batch-streamed")?;
  let path: PathBuf = directory.join("streamed.txt");
  let batch: StagedBatch = StagedBatch::default();

  fs::write(&path, b"previous")?;

  let refused: XrfError = batch
    .stage_with(&path, |file| {
      file.write_all(b"half")?;

      Err(XrfError::invalid("a checksum differs"))
    })
    .expect_err("the writer fails");

  assert!(matches!(&refused, XrfError::Invalid { message } if message == "a checksum differs"));

  let unwritten: XrfError = batch
    .stage_with(&path, |_| {
      Err(XrfError::io("the drive is full", ErrorKind::StorageFull))
    })
    .expect_err("the writer fails");

  assert!(
    matches!(&unwritten, XrfError::Io { message, kind: ErrorKind::StorageFull } if message.contains("streamed.txt")),
    "{unwritten}"
  );
  assert_eq!(list_names(&directory)?, vec![String::from("streamed.txt")]);

  batch.stage_with(&path, |file| Ok(file.write_all(b"current")?))?;
  batch.publish()?;

  assert_eq!(fs::read(&path)?, b"current");

  Ok(())
}

/// A rename refused for a directory would come once the files staged before it are already replaced.
#[test]
fn refuses_a_directory_in_place_of_a_file_as_it_is_staged() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("batch-over-directory")?;
  let taken: PathBuf = directory.join("taken.txt");

  fs::create_dir(&taken)?;

  let error: IoError = StagedBatch::default()
    .stage(&taken, b"current")
    .expect_err("a directory is no file to replace");

  assert_eq!(error.kind(), ErrorKind::IsADirectory);
  assert_eq!(list_names(&directory)?, vec![String::from("taken.txt")]);

  Ok(())
}

#[cfg(feature = "staging-faults")]
#[test]
fn names_the_file_a_batch_could_not_replace_and_keeps_the_rest() -> IoResult<()> {
  use crate::staging::StagingFaults;

  let directory: PathBuf = get_test_directory("batch-refused")?;
  let paths: [PathBuf; 3] = ["a.txt", "b.txt", "c.txt"].map(|name| directory.join(name));
  let batch: StagedBatch = StagedBatch::default();

  for path in &paths {
    fs::write(path, b"previous")?;
    batch.stage(path, b"current")?;
  }

  StagingFaults::fail_publish_after(1);

  let error: String = batch.publish().expect_err("the second is refused").to_string();

  assert!(error.contains("b.txt"), "{error}");
  assert_eq!(fs::read(&paths[0])?, b"current");
  assert_eq!(fs::read(&paths[1])?, b"previous");
  assert_eq!(fs::read(&paths[2])?, b"previous");
  assert_eq!(list_names(&directory)?.len(), 3);

  Ok(())
}

fn open_tree(root: &Path) -> StagedTree {
  StagedTree::open(&HostDestination::new(root, HostLinkPolicy::Follow)).expect("a tree")
}

fn write_in(tree: &StagedTree, name: &str, contents: &[u8]) -> XrfResult {
  tree.write_file(&HostRelativePath::new(name, "Entry")?, |file| {
    Ok(file.write_all(contents)?)
  })
}

/// One hidden directory holds it all, whatever a killed run left, so publishing costs a rename a top-level entry.
#[test]
fn a_tree_staged_for_an_empty_directory_appears_whole() -> XrfResult {
  let root: PathBuf = get_test_directory("tree-empty")?;
  let leftover: &str = ".tree.xrf-tmp-1-0";

  fs::create_dir(root.join(leftover))?;

  let tree: StagedTree = open_tree(&root);

  write_in(&tree, "configs\\system.ltx", b"[section]")?;
  write_in(&tree, "configs\\ui\\ui.xml", b"<ui/>")?;
  write_in(&tree, "readme.txt", b"notes")?;

  assert_eq!(list_names(&root)?.len(), 2, "one staged directory beside the leftover");
  assert!(
    list_names(&root)?
      .iter()
      .all(|name| StagedFile::is_sibling(OsStr::new(name)))
  );

  tree.publish()?;

  assert_eq!(list_names(&root)?, [leftover, "configs", "readme.txt"]);
  assert_eq!(fs::read(root.join("configs").join("ui").join("ui.xml"))?, b"<ui/>");

  Ok(())
}

#[test]
fn a_tree_dropped_unpublished_leaves_nothing() -> XrfResult {
  let root: PathBuf = get_test_directory("tree-dropped")?;

  for is_empty in [true, false] {
    if !is_empty {
      fs::write(root.join("kept.txt"), b"earlier")?;
    }

    let tree: StagedTree = open_tree(&root);

    write_in(&tree, "kept.txt", b"next")?;
    drop(tree);
    assert_eq!(list_names(&root)?.len(), usize::from(!is_empty));
  }

  assert_eq!(fs::read(root.join("kept.txt"))?, b"earlier");

  Ok(())
}

/// What the root held when the run began is replaced by a forced run; what appeared since is nobody's to replace.
#[test]
fn a_tree_does_not_replace_what_appeared_while_it_was_written() -> XrfResult {
  let root: PathBuf = get_test_directory("tree-appeared")?;
  let tree: StagedTree = open_tree(&root);

  write_in(&tree, "system.ltx", b"[section]")?;
  fs::write(root.join("system.ltx"), b"theirs")?;

  let error: XrfError = tree.publish().expect_err("the place is taken");

  assert!(error.to_string().contains("system.ltx"), "{error}");
  assert_eq!(fs::read(root.join("system.ltx"))?, b"theirs");
  assert_eq!(list_names(&root)?, ["system.ltx"]);

  Ok(())
}

/// The staged place is gone by the time anyone reads the error, so it names the one the file was meant for.
#[test]
fn a_file_a_tree_cannot_write_is_named_by_its_own_place() -> XrfResult {
  let root: PathBuf = get_test_directory("tree-named")?;
  let error: XrfError = open_tree(&root)
    .write_file(&HostRelativePath::new("configs\\system.ltx", "Entry")?, |_| {
      Err(XrfError::io("disk full", ErrorKind::StorageFull))
    })
    .expect_err("the write fails");

  assert!(error.to_string().contains("disk full"), "{error}");
  assert!(error.to_string().contains("system.ltx"), "{error}");
  assert!(!error.to_string().contains(".xrf-"), "{error}");

  Ok(())
}

#[test]
fn of_two_files_a_tree_writes_to_one_place_the_later_stands() -> XrfResult {
  let root: PathBuf = get_test_directory("tree-same-place")?;
  let tree: StagedTree = open_tree(&root);

  write_in(&tree, "configs\\system.ltx", b"first and longer")?;
  write_in(&tree, "configs\\system.ltx", b"second")?;
  tree.publish()?;

  assert_eq!(fs::read(root.join("configs").join("system.ltx"))?, b"second");
  assert_eq!(list_names(&root.join("configs"))?, ["system.ltx"]);

  Ok(())
}

/// Process ids come round again, in a container every time, so what a killed run left can hold the next name.
#[test]
fn a_sibling_is_not_given_a_name_already_taken() -> IoResult<()> {
  let directory: PathBuf = get_test_directory("sibling-taken")?;
  let target: PathBuf = directory.join("config.json");
  let name: String = StagedFile::name_sibling(&target, "tmp")?.to_string_lossy().into_owned();
  let (stem, sequence): (&str, &str) = name.rsplit_once('-').expect("a numbered name");
  let sequence: u64 = sequence.parse().expect("a number");

  // Other tests draw from the same numbers, so more are taken than they could use up meanwhile.
  for taken in sequence..sequence + 500 {
    fs::write(format!("{stem}-{taken}"), b"left")?;
  }

  let next: PathBuf = StagedFile::name_sibling(&target, "tmp")?;

  assert!(!next.exists(), "{}", next.display());

  Ok(())
}
