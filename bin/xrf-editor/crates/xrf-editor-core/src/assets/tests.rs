use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use xrf_testing::{GeneratedResources, GeneratedTree};
use xrf_vfs::{XrayInputRecord, XrayMountMode, XrayRevision, XrayRoots, XraySearch};

use crate::assets::change::{AssetChangeOrder, AssetChangeTicket};
use crate::assets::{AssetMountState, AssetWrites, FileStamp};

/// A ticket dropped undelivered, as a fan-out that failed drops its own, gives its turn up: the events issued after it
/// are heard all the same, in their order.
#[test]
fn a_ticket_given_up_lets_later_changes_be_heard() {
  let order: Arc<AssetChangeOrder> = Arc::new(AssetChangeOrder::default());
  let heard: Arc<Mutex<Vec<u32>>> = Arc::new(Mutex::new(Vec::new()));
  let given_up: AssetChangeTicket = order.issue_next();
  let second: AssetChangeTicket = order.issue_next();
  let third: AssetChangeTicket = order.issue_next();

  for (ticket, number) in [(third, 3), (second, 2)] {
    let heard: Arc<Mutex<Vec<u32>>> = Arc::clone(&heard);

    ticket.deliver(move || heard.lock().unwrap().push(number));
  }

  assert!(
    heard.lock().unwrap().is_empty(),
    "nothing is heard before the first turn"
  );

  drop(given_up);

  assert_eq!(*heard.lock().unwrap(), vec![2, 3]);
}

#[test]
fn a_stamp_tells_a_missing_file_from_an_unreadable_one() {
  let root: PathBuf = GeneratedResources::path("core/assets/stamp");
  let path: PathBuf = root.join("ston_beton05.thm");

  let _ = xrf_fs::remove_dir_all(&root);

  xrf_fs::create_dir_all(&root).expect("case directory");

  assert_eq!(FileStamp::read(&path).expect("absent is not an error"), None);

  xrf_fs::write(&path, b"twelve bytes").expect("file is writable");

  assert_eq!(
    FileStamp::read(&path)
      .expect("present is readable")
      .map(|stamp| stamp.size),
    Some(12)
  );
}

/// Creates a tree of `files` holding `payload`, mounted in a new state, with a search and its root.
fn mounted_tree(name: &str, files: &[&str]) -> (AssetMountState, PathBuf, XraySearch) {
  let root: PathBuf =
    GeneratedTree::fill_with(&format!("core/assets/{name}"), files, "payload").expect("the tree is written");

  let assets: AssetMountState = AssetMountState::new();
  let search: XraySearch = assets
    .search(&XrayRoots::one(root.clone(), XrayMountMode::Directory))
    .expect("the tree mounts");

  (assets, root, search)
}

/// Stages one file for `target` as a run's only write.
fn stage(target: &Path, contents: &str) -> AssetWrites {
  let mut writes: AssetWrites = AssetWrites::default();

  writes
    .stage_bytes(target, contents.as_bytes())
    .expect("the writer stages its file");

  writes
}

/// Lists every file in a directory, staged leftovers included.
fn list_names(directory: &Path) -> Vec<String> {
  let mut names: Vec<String> = xrf_fs::read_dir(directory)
    .expect("the directory lists")
    .map(|entry| entry.expect("an entry").file_name().to_string_lossy().into_owned())
    .collect();

  names.sort();

  names
}

#[test]
fn writes_a_mounted_file_as_a_commit_and_one_outside_every_mount_in_place() {
  let (assets, root, _) = mounted_tree("write_files", &["configs/system.ltx"]);
  let outside: PathBuf = root.with_file_name("write_files_outside");
  let before: XrayRevision = assets.get_vfs().get_revision();

  let _ = xrf_fs::remove_dir_all(&outside);

  xrf_fs::create_dir_all(&outside).expect("the outside directory is made");

  let mut writes: AssetWrites = stage(&outside.join("export.ltx"), "exported");

  writes
    .stage_bytes(&root.join("configs/system.ltx"), b"edited")
    .expect("the writer stages its file");

  let written: Vec<PathBuf> = writes.publish(&assets, None).expect("the files are written");

  assert_eq!(
    written,
    [root.join("configs/system.ltx"), outside.join("export.ltx")],
    "the mounted files first"
  );
  assert_ne!(assets.get_vfs().get_revision(), before, "the mounted write is a commit");
  assert_eq!(
    assets
      .search(&XrayRoots::one(root.clone(), XrayMountMode::Directory))
      .expect("the tree mounts")
      .read("configs\\system.ltx")
      .expect("the file reads"),
    b"edited"
  );
  assert_eq!(
    xrf_fs::read(outside.join("export.ltx")).expect("the export reads"),
    b"exported"
  );
  assert_eq!(list_names(&root.join("configs")), ["system.ltx"]);
  assert_eq!(list_names(&outside), ["export.ltx"]);
}

#[test]
fn refuses_a_write_whose_reads_moved_and_leaves_nothing_staged() {
  let (assets, root, search) = mounted_tree("write_files_stale", &["configs/system.ltx"]);
  let record: XrayInputRecord = XrayInputRecord::new();
  let target: PathBuf = root.join("configs/system.ltx");

  search
    .with_recording(&record)
    .read("configs\\system.ltx")
    .expect("the writer reads the file");
  stage(&target, "someone else")
    .publish(&assets, None)
    .expect("another writer lands first");

  let error: String = stage(&target, "the writer")
    .publish(&assets, Some(&record))
    .expect_err("what the writer read moved");

  assert!(error.contains("stale"), "{error}");
  assert_eq!(xrf_fs::read(&target).expect("the file reads"), b"someone else");
  assert_eq!(list_names(&root.join("configs")), ["system.ltx"]);
}

#[test]
fn refuses_inside_the_commit_a_mounted_file_changed_since_it_was_read() {
  let (assets, root, _) = mounted_tree("write_unchanged", &["configs/system.ltx"]);
  let target: PathBuf = root.join("configs/system.ltx");
  let read: Option<FileStamp> = FileStamp::read(&target).expect("the stamp reads");
  let mut writes: AssetWrites = AssetWrites::default();

  writes.stage_bytes(&target, b"the author").expect("the file is staged");
  writes.expect_unchanged(&target, read);

  // Another writer, after the author read the file and before it publishes.
  xrf_fs::write(&target, b"someone else, and longer").expect("another writer");

  let error: String = writes.publish(&assets, None).expect_err("the file moved");

  assert!(error.contains("changed on disk"), "{error}");
  assert_eq!(
    xrf_fs::read(&target).expect("the file reads"),
    b"someone else, and longer"
  );
  assert_eq!(
    list_names(&root.join("configs")),
    ["system.ltx"],
    "nothing staged is left"
  );
}

#[test]
fn writes_a_streamed_file_where_its_writer_names_it() {
  let (assets, root, _) = mounted_tree("write_staged_file", &["configs/system.ltx"]);
  let target: PathBuf = root.join("configs/system.ltx");

  let mut writes: AssetWrites = AssetWrites::default();

  writes
    .stage_written(&target, |staging| {
      assert_ne!(staging, target, "the writer writes beside the target");

      Ok(xrf_fs::write(staging, b"streamed")?)
    })
    .expect("the file is staged");

  let written: Vec<PathBuf> = writes.publish(&assets, None).expect("the file is written");

  assert_eq!(written, std::slice::from_ref(&target));
  assert_eq!(xrf_fs::read(&target).expect("the file reads"), b"streamed");
  assert_eq!(list_names(&root.join("configs")), ["system.ltx"]);
}

#[test]
fn writes_a_streamed_tree_into_a_mount_as_one_commit() {
  let (assets, root, _) = mounted_tree("write_staged_tree", &["spawns/all/header"]);
  let destination: PathBuf = root.join("spawns/all");
  let before: XrayRevision = assets.get_vfs().get_revision();

  let mut writes: AssetWrites = AssetWrites::default();

  writes
    .stage_written(&destination, |staging| {
      xrf_fs::create_dir_all(staging.join("graphs"))?;
      xrf_fs::write(staging.join("header"), b"header")?;

      Ok(xrf_fs::write(staging.join("graphs/level"), b"level")?)
    })
    .expect("the tree is staged");

  assert_eq!(
    assets.get_vfs().get_revision(),
    before,
    "nothing is published while staged"
  );

  let written: Vec<PathBuf> = writes.publish(&assets, None).expect("the tree is written");

  assert_eq!(written, [destination.join("graphs/level"), destination.join("header")]);
  assert_eq!(
    assets.get_vfs().get_revision(),
    before.next(),
    "the whole tree is one commit"
  );
  assert_eq!(
    xrf_fs::read(destination.join("header")).expect("the header reads"),
    b"header"
  );
  assert_eq!(list_names(&destination), ["graphs", "header"]);
  assert_eq!(list_names(&root.join("spawns")), ["all"], "nothing staged is left");
}

#[test]
fn a_failed_streamed_write_publishes_nothing_and_leaves_nothing() {
  let (_, root, _) = mounted_tree("write_staged_failed", &["configs/system.ltx"]);
  let target: PathBuf = root.join("configs/system.ltx");

  let error: String = AssetWrites::default()
    .stage_written(&target, |staging| {
      xrf_fs::write(staging, b"partial")?;

      Err(std::io::Error::other("the writer gave up").into())
    })
    .expect_err("the writer failed");

  assert!(error.contains("the writer gave up"), "{error}");
  assert_eq!(xrf_fs::read(&target).expect("the file reads"), b"payload");
  assert_eq!(list_names(&root.join("configs")), ["system.ltx"]);
}

#[test]
fn writes_dropped_unpublished_leave_nothing_staged() {
  let (assets, root, _) = mounted_tree("write_dropped", &["configs/system.ltx"]);
  let before: XrayRevision = assets.get_vfs().get_revision();

  drop(stage(&root.join("configs/system.ltx"), "abandoned"));

  assert_eq!(assets.get_vfs().get_revision(), before);
  assert_eq!(
    xrf_fs::read(root.join("configs/system.ltx")).expect("the file reads"),
    b"payload"
  );
  assert_eq!(list_names(&root.join("configs")), ["system.ltx"]);
}

#[test]
fn a_stamp_is_the_size_and_the_modification_time_together() {
  // Both, because a rewrite that happens to land on the same length is exactly the change a size alone would miss.
  let stamp: FileStamp = FileStamp {
    size: 12,
    modified_ms: 1_700_000_000_000,
  };

  assert_ne!(stamp, FileStamp { size: 13, ..stamp });
  assert_ne!(
    stamp,
    FileStamp {
      modified_ms: 1_700_000_000_001,
      ..stamp
    }
  );
}
