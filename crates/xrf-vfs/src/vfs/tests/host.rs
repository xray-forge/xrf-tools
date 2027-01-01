//! Snapshots of the host: mounting beside searches, failed sources, and files changed on disk.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::asset::XrayAsset;
use crate::change::{XrayChangeKind, XrayChangeSet, XrayDiskReading, XrayTransaction};
use crate::mount::{XrayMountMode, XrayRoot, XrayRoots};
use crate::search::XraySearch;
use crate::vfs::{XrayCachePolicy, XrayVfs, XrayVfsHost};

fn install(name: &str, files: &[&str]) -> PathBuf {
  let root: PathBuf = GeneratedResources::create_dir(&format!("xray_vfs_host/{name}")).expect("install root");

  xrf_fs::write(
    root.join("fsgame.ltx"),
    "$arch_dir$  = false | false | $fs_root$ | db\\\n$game_data$ = true  | true  | $fs_root$ | gamedata\\\n",
  )
  .expect("fsgame written");

  for file in files {
    write(&root, file);
  }

  root
}

fn write(root: &Path, file: &str) {
  let path: PathBuf = root.join(file);

  xrf_fs::create_dir_all(path.parent().expect("a file sits in a directory")).expect("directory created");
  xrf_fs::write(&path, b"payload").expect("file written");
}

fn roots(root: &Path) -> XrayRoots {
  XrayRoots::one(root.to_path_buf(), XrayMountMode::Installation)
}

fn holds(search: &XraySearch, logical_path: &str) -> bool {
  search.find(logical_path).is_ok_and(|found| found.is_some())
}

#[test]
fn a_search_finds_the_files_of_an_unlisted_directory_and_lists_none() {
  let root: PathBuf = install("unlisted", &["textures/wood.dds"]);
  let host: XrayVfsHost = XrayVfsHost::default();

  host.mount_unlisted(&root).expect("the directory mounts");

  let search: XraySearch = host
    .search(&XrayRoots::one(root, XrayMountMode::Directory))
    .expect("the root is mounted already");

  assert!(holds(&search, "textures\\wood.dds"));
  assert!(!holds(&search, "textures\\stone.dds"));
  assert!(search.list_entries().is_empty());
  assert_eq!(host.get_vfs().get_mounts().len(), 1);
}

#[test]
fn mounts_a_search_asked_for_while_another_is_held() {
  let first: PathBuf = install("nested_first", &["gamedata/configs/system.ltx"]);
  let second: PathBuf = install("nested_second", &["gamedata/configs/game.ltx"]);
  let host: XrayVfsHost = XrayVfsHost::default();

  let outer: XraySearch = host.search(&roots(&first)).expect("the outer roots mount");
  let inner: XraySearch = host.search(&roots(&second)).expect("the inner roots mount");

  assert!(holds(&inner, "configs\\game.ltx"));
  assert!(holds(&outer, "configs\\system.ltx"));
  assert!(
    !holds(&outer, "configs\\game.ltx"),
    "the held search keeps the snapshot it was made over"
  );
  assert!(holds(
    &host
      .search(&roots(&second))
      .expect("the second roots are found mounted"),
    "configs\\game.ltx"
  ));
}

#[test]
fn reads_mounted_roots_while_others_mount() {
  let mounted: PathBuf = install("concurrent_mounted", &["gamedata/configs/system.ltx"]);
  let others: Vec<PathBuf> = (0..4)
    .map(|index| install(&format!("concurrent_other_{index}"), &["gamedata/configs/game.ltx"]))
    .collect();
  let host: XrayVfsHost = XrayVfsHost::default();

  host.search(&roots(&mounted)).expect("the roots mount");

  thread::scope(|scope| {
    let readers: Vec<thread::ScopedJoinHandle<'_, bool>> = (0..4)
      .map(|_| {
        scope.spawn(|| {
          (0..50).all(|_| {
            holds(
              &host.search(&roots(&mounted)).expect("the mounted roots are found"),
              "configs\\system.ltx",
            )
          })
        })
      })
      .collect();
    let mounters: Vec<thread::ScopedJoinHandle<'_, bool>> = others
      .iter()
      .map(|other| {
        scope.spawn(|| {
          holds(
            &host.search(&roots(other)).expect("the other roots mount"),
            "configs\\game.ltx",
          )
        })
      })
      .collect();

    for handle in readers.into_iter().chain(mounters) {
      assert!(handle.join().expect("no thread panics"));
    }
  });

  for other in &others {
    assert!(holds(
      &host.search(&roots(other)).expect("every mount was published"),
      "configs\\game.ltx"
    ));
  }
}

#[test]
fn tries_the_roots_again_when_they_are_opened_afresh() {
  let root: PathBuf = install("fresh", &["db/textures.db0"]);
  let host: XrayVfsHost = XrayVfsHost::default();

  assert_eq!(
    host
      .search(&roots(&root))
      .expect("the roots mount")
      .list_skipped_sources()
      .len(),
    1
  );

  // The volume goes and the loose tree arrives, as when a mod manager finishes installing.
  xrf_fs::remove_file(root.join("db/textures.db0")).expect("volume removed");
  write(&root, "gamedata/configs/system.ltx");

  let settled: XraySearch = host.search(&roots(&root)).expect("the roots are found");

  assert_eq!(
    settled.list_skipped_sources().len(),
    1,
    "a plain read keeps what it settled"
  );
  assert!(!holds(&settled, "configs\\system.ltx"));

  let fresh: XraySearch = host.search_fresh(&roots(&root)).expect("the roots mount afresh");

  assert!(fresh.list_skipped_sources().is_empty());
  assert!(holds(&fresh, "configs\\system.ltx"));
}

// The other roots' volume keeps its first failure reason even after its file is gone.
#[test]
fn leaves_other_roots_failures_settled_when_one_is_opened_afresh() {
  let opened: PathBuf = install("fresh_opened", &["db/textures.db0"]);
  let other: PathBuf = install("fresh_other", &["db/textures.db0"]);
  let host: XrayVfsHost = XrayVfsHost::default();
  let reasons = |search: XraySearch| -> Vec<String> {
    search
      .list_skipped_sources()
      .iter()
      .map(|skipped| skipped.reason.clone())
      .collect()
  };

  host.search(&roots(&opened)).expect("the roots mount");

  let first: Vec<String> = reasons(host.search(&roots(&other)).expect("the other roots mount"));

  xrf_fs::remove_file(other.join("db/textures.db0")).expect("volume removed");
  host.search_fresh(&roots(&opened)).expect("the roots mount afresh");

  assert_eq!(first.len(), 1);
  assert_eq!(
    reasons(host.search(&roots(&other)).expect("the other roots are found")),
    first
  );
}

fn parse(search: &XraySearch, logical_path: &str, parses: &AtomicUsize) -> String {
  let asset: XrayAsset = search
    .find(logical_path)
    .expect("the lookup succeeds")
    .expect("the config is there");

  search
    .read_parsed(&asset, |bytes| {
      parses.fetch_add(1, Ordering::Relaxed);

      Ok(String::from_utf8_lossy(&bytes).into_owned())
    })
    .expect("the config parses")
    .to_string()
}

fn look(host: &XrayVfsHost, search: &XraySearch) -> XrfResult<XrayChangeSet> {
  let reading: XrayDiskReading = host.read_again(&host.get_vfs(), search);

  host.apply_changed_on_disk(search, reading)
}

#[test]
fn applies_a_retained_file_changed_on_disk_and_keeps_an_unchanged_one() {
  let root: PathBuf = install(
    "changed_on_disk",
    &["gamedata/configs/system.ltx", "gamedata/configs/game.ltx"],
  );
  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new().with_cache_policy(XrayCachePolicy::configs()));
  let parses: AtomicUsize = AtomicUsize::new(0);
  let search: XraySearch = host.search_fresh(&roots(&root)).expect("the roots mount");

  parse(&search, "configs\\system.ltx", &parses);
  parse(&search, "configs\\game.ltx", &parses);

  let unchanged: Arc<XrayVfs> = host.get_vfs();

  assert!(look(&host, &search).expect("the files are looked at").is_empty());
  assert!(
    Arc::ptr_eq(&unchanged, &host.get_vfs()),
    "nothing changed publishes nothing"
  );

  xrf_fs::write(root.join("gamedata/configs/system.ltx"), b"edited behind the app").expect("file rewritten");

  let changes: XrayChangeSet = look(&host, &search).expect("the change applies");
  let after: XraySearch = host.search(&roots(&root)).expect("the roots are found");

  assert_eq!(changes.get_changes().len(), 1);
  assert_eq!(changes.get_changes()[0].get_kind(), XrayChangeKind::Modified);
  assert_eq!(changes.get_changes()[0].get_path().as_str(), "configs\\system.ltx");
  assert_eq!(after.get_vfs().get_revision(), changes.get_revision());
  assert_eq!(parse(&after, "configs\\system.ltx", &parses), "edited behind the app");
  assert_eq!(parse(&after, "configs\\game.ltx", &parses), "payload");
  assert_eq!(
    parses.load(Ordering::Relaxed),
    3,
    "the changed file is parsed again and the unchanged one is served"
  );
  assert!(
    look(&host, &after).expect("looked at again").is_empty(),
    "a file read again is not changed again"
  );
}

#[test]
fn a_retained_file_deleted_on_disk_gives_way_to_the_copy_it_hid() {
  let name: &str = "configs\\system.ltx";
  let base: PathBuf = install("deleted_base", &["gamedata/configs/system.ltx"]);
  let patch: PathBuf = install("deleted_patch", &["gamedata/configs/system.ltx"]);
  let layered: XrayRoots = XrayRoots {
    asset: None,
    roots: [&patch, &base]
      .map(|root| XrayRoot::new(root.clone(), XrayMountMode::Installation))
      .to_vec(),
  };
  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new().with_cache_policy(XrayCachePolicy::configs()));
  let parses: AtomicUsize = AtomicUsize::new(0);
  let file: PathBuf = patch.join("gamedata/configs/system.ltx");

  xrf_fs::write(&file, b"patched").expect("file rewritten");

  let search: XraySearch = host.search_fresh(&layered).expect("the roots mount");

  assert_eq!(parse(&search, name, &parses), "patched");

  xrf_fs::remove_file(&file).expect("file deleted");

  let changes: XrayChangeSet = look(&host, &search).expect("the change applies");
  let after: XraySearch = host.search(&layered).expect("the roots are found");

  assert_eq!(changes.get_changes().len(), 1);
  assert_eq!(changes.get_changes()[0].get_kind(), XrayChangeKind::Deleted);
  assert_eq!(parse(&after, name, &parses), "payload");
  assert!(
    look(&host, &after).expect("looked at again").is_empty(),
    "a deleted file is not found deleted again"
  );
}

#[test]
fn files_created_and_deleted_on_disk_are_found_without_being_read() {
  let root: PathBuf = install(
    "moved_on_disk",
    &["gamedata/configs/system.ltx", "gamedata/textures/act/act_face.dds"],
  );
  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new());
  let search: XraySearch = host.search_fresh(&roots(&root)).expect("the roots mount");

  xrf_fs::write(root.join("gamedata/configs/New.ltx"), b"new").expect("file created");
  xrf_fs::remove_dir_all(root.join("gamedata/textures")).expect("directory removed");

  let changes: XrayChangeSet = look(&host, &search).expect("the changes apply");
  let after: XraySearch = host.search(&roots(&root)).expect("the roots are found");

  assert_eq!(
    changes
      .get_changes()
      .iter()
      .map(|it| (it.get_kind(), it.get_path().as_str()))
      .collect::<Vec<(XrayChangeKind, &str)>>(),
    vec![
      (XrayChangeKind::Created, "configs\\new.ltx"),
      (XrayChangeKind::Deleted, "textures\\act\\act_face.dds"),
    ]
  );
  // Its name on disk has a capital, which a host with a case-sensitive file system must open it by.
  assert_eq!(after.read("configs\\new.ltx").expect("the new file is read"), b"new");
  assert!(
    after
      .find("textures\\act\\act_face.dds")
      .expect("the path is valid")
      .is_none()
  );
  assert!(look(&host, &after).expect("looked at again").is_empty());
}

#[cfg(unix)]
#[test]
fn files_of_a_directory_that_cannot_be_read_are_not_taken_for_deleted() {
  use std::os::unix::fs::PermissionsExt;

  let root: PathBuf = install("unreadable_on_disk", &["gamedata/textures/act/act_face.dds"]);
  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new());
  let search: XraySearch = host.search_fresh(&roots(&root)).expect("the roots mount");
  let directory: PathBuf = root.join("gamedata/textures/act");
  let set_mode = |mode: u32| xrf_fs::set_permissions(&directory, xrf_fs::Permissions::from_mode(mode));

  set_mode(0o000).expect("the directory is closed");

  let changes: XrfResult<XrayChangeSet> = look(&host, &search);

  // Opened again before the assertion, so a failure leaves a tree that can be cleared.
  set_mode(0o755).expect("the directory is opened");

  assert!(changes.expect("looked at").is_empty());
}

#[test]
fn a_reading_older_than_a_commit_does_not_undo_it() {
  let root: PathBuf = install("stale_reading", &["gamedata/configs/system.ltx"]);
  let host: XrayVfsHost = XrayVfsHost::new(XrayVfs::new());
  let search: XraySearch = host.search_fresh(&roots(&root)).expect("the roots mount");
  let reading: XrayDiskReading = host.read_again(&host.get_vfs(), &search);

  host
    .commit(&XrayTransaction::new(&search).with_file_write(root.join("gamedata/configs/saved.ltx"), "saved"))
    .expect("the file is committed");

  assert!(
    host
      .apply_changed_on_disk(&search, reading)
      .expect("looked at")
      .is_empty()
  );
  assert!(
    host
      .search(&roots(&root))
      .expect("the roots are found")
      .find("configs\\saved.ltx")
      .expect("the path is valid")
      .is_some()
  );
}

fn write_volume(path: &Path, name: &str, payload: &[u8]) {
  let mut descriptors: Vec<u8> = Vec::new();
  let header: u16 = 16 + u16::try_from(name.len()).expect("a short name");
  let size: u32 = u32::try_from(payload.len()).expect("a short payload");

  descriptors.extend_from_slice(&header.to_le_bytes());
  descriptors.extend_from_slice(&size.to_le_bytes());
  descriptors.extend_from_slice(&size.to_le_bytes());
  descriptors.extend_from_slice(&0u32.to_le_bytes());
  descriptors.extend_from_slice(name.as_bytes());

  // The payload is in a data chunk ahead of the table, after that chunk's id and size of 4 bytes each.
  descriptors.extend_from_slice(&8u32.to_le_bytes());

  let mut bytes: Vec<u8> = Vec::new();

  bytes.extend_from_slice(&0u32.to_le_bytes());
  bytes.extend_from_slice(&size.to_le_bytes());
  bytes.extend_from_slice(payload);
  bytes.extend_from_slice(&1u32.to_le_bytes());
  bytes.extend_from_slice(&u32::try_from(descriptors.len()).expect("a short table").to_le_bytes());
  bytes.extend_from_slice(&descriptors);

  xrf_fs::create_dir_all(path.parent().expect("a volume sits in a directory")).expect("directory created");
  xrf_fs::write(path, bytes).expect("volume written");
}

fn answers_loose(search: &XraySearch, logical_path: &str) -> bool {
  search
    .find(logical_path)
    .expect("the lookup succeeds")
    .expect("the path is there")
    .to_physical_path()
    .is_some()
}

// Opening `db` alone mounts the volumes ahead of gamedata, and the installation reuses that mount. Its search path must
// keep its own order, or the archived copy would win.
#[test]
fn searches_an_installation_in_its_own_order_after_its_archives_were_opened_alone() {
  let root: PathBuf = install("plan_order", &["gamedata/configs/system.ltx"]);

  write_volume(&root.join("db/configs.db0"), "configs\\system.ltx", b"archived");

  let host: XrayVfsHost = XrayVfsHost::default();
  let archives: XraySearch = host
    .search(&XrayRoots::one(root.join("db"), XrayMountMode::Auto))
    .expect("the archives mount");

  assert!(!answers_loose(&archives, "configs\\system.ltx"));

  let installation: XraySearch = host.search(&roots(&root)).expect("the installation mounts");

  assert_eq!(
    host.get_vfs().get_mounts().len(),
    2,
    "the installation reuses the archive mount opened first"
  );
  assert!(answers_loose(&installation, "configs\\system.ltx"));

  let fresh: XrayVfsHost = XrayVfsHost::default();

  fresh.search(&roots(&root)).expect("the installation mounts");

  assert!(answers_loose(
    &fresh
      .search(&XrayRoots::one(root.join("db"), XrayMountMode::Auto))
      .and_then(|_| fresh.search(&roots(&root)))
      .expect("both orders mount"),
    "configs\\system.ltx"
  ));
}

#[test]
fn opening_a_missing_root_afresh_publishes_nothing() {
  let present: PathBuf = install("missing_present", &["gamedata/configs/system.ltx"]);
  let host: XrayVfsHost = XrayVfsHost::default();
  let spec: XrayRoots = XrayRoots::new([
    XrayRoot::new(present.clone(), XrayMountMode::Installation),
    XrayRoot::new(present.with_file_name("missing_absent"), XrayMountMode::Directory),
  ]);

  host.search(&spec).expect("the roots mount");

  let before = host.get_vfs();

  host.search_fresh(&spec).expect("the roots are found afresh");

  assert!(Arc::ptr_eq(&before, &host.get_vfs()));
}
