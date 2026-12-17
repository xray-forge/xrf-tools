//! What the host opens of a plan before its mount lock: served as opened where nothing on disk changed since, opened
//! again where a change ran meanwhile, published or not, and never settling a commit's journal outside the lock.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_job::parallel::ThreadPool;
use xrf_job::parallel::prelude::*;
use xrf_job::testing::create_test_pool;

use crate::change::{XrayDiskJournal, XrayTransaction};
use crate::mount::{XrayMountMode, XrayRoots};
use crate::search::{XraySearch, XraySearchPath, XraySearchPlan};
use crate::vfs::tests::fixtures::directory;
use crate::vfs::{XrayHostOpening, XrayVfs, XrayVfsHost};

fn plan(root: &Path) -> XraySearchPlan {
  roots(root).to_search_plan().expect("the root plans")
}

fn roots(root: &Path) -> XrayRoots {
  XrayRoots::one(root.to_path_buf(), XrayMountMode::Directory)
}

fn mount(host: &XrayVfsHost, plan: &XraySearchPlan, opening: XrayHostOpening) -> XraySearch {
  let (vfs, search_paths): (Arc<XrayVfs>, Vec<XraySearchPath>) =
    host.mount_opened(plan, opening, false).expect("the plan mounts");

  XraySearch::new(vfs).with_search_paths(search_paths)
}

fn list(search: &XraySearch) -> Vec<String> {
  search
    .list_files()
    .iter()
    .map(|asset| asset.get_logical_path().to_string())
    .collect()
}

/// A host with `root` mounted, whose `inner` directory is then opened as a root of its own.
fn open_inner(root: &Path) -> (XrayVfsHost, XraySearchPlan, XrayHostOpening) {
  let host: XrayVfsHost = XrayVfsHost::default();

  host.search(&roots(root)).expect("the outer root mounts");

  let inner: XraySearchPlan = plan(&root.join("inner"));
  let opening: XrayHostOpening = host.open(&inner, false);

  (host, inner, opening)
}

// A file nobody told the host of tells the tree as opened from one walked again.
#[test]
fn mounts_what_it_opened_where_nothing_changed_since() {
  let root: PathBuf = directory("opening_kept", &["inner/configs/system.ltx"]);
  let (host, inner, opening) = open_inner(&root);

  xrf_fs::write(root.join("inner/configs/behind.ltx"), "behind").expect("file written");

  assert_eq!(list(&mount(&host, &inner, opening)), ["configs\\system.ltx"]);
}

#[test]
fn opens_again_where_a_commit_published_since() {
  let root: PathBuf = directory(
    "opening_committed",
    &["inner/configs/system.ltx", "inner/configs/old.ltx"],
  );
  let (host, inner, opening) = open_inner(&root);
  let outer: XraySearch = host.search(&roots(&root)).expect("the outer root is found");

  host
    .commit(
      &XrayTransaction::new(&outer)
        .with_write("inner\\configs\\new.ltx", "new")
        .and_then(|transaction| transaction.with_delete("inner\\configs\\old.ltx"))
        .expect("the transaction names files"),
    )
    .expect("the commit lands");

  assert_eq!(
    list(&mount(&host, &inner, opening)),
    ["configs\\new.ltx", "configs\\system.ltx"]
  );
}

// A commit that failed publishes no revision, yet its files stood on disk until it put them back.
#[test]
fn opens_again_where_a_commit_failed_since() {
  let root: PathBuf = directory("opening_failed", &["inner/configs/system.ltx"]);
  let (host, inner, opening) = open_inner(&root);
  let outer: XraySearch = host.search(&roots(&root)).expect("the outer root is found");
  let revision = host.get_vfs().get_revision();

  xrf_fs::write(root.join("inner/configs/behind.ltx"), "behind").expect("file written");

  // Refused, as the file it would create stands there already.
  assert!(
    host
      .commit(
        &XrayTransaction::new(&outer)
          .with_write("inner\\configs\\behind.ltx", "new")
          .expect("the transaction names a file"),
      )
      .is_err()
  );
  assert_eq!(host.get_vfs().get_revision(), revision);
  assert_eq!(
    list(&mount(&host, &inner, opening)),
    ["configs\\behind.ltx", "configs\\system.ltx"]
  );
}

// The journal could be a commit's still swapping files, so opening leaves it and what it names alone; the mount, which
// no commit runs beside, settles it before indexing.
#[test]
fn leaves_a_journal_to_the_mount() {
  let root: PathBuf = directory("opening_journal", &["configs/system.ltx"]);
  let configs: PathBuf = root.join("configs");
  let (system, created) = (configs.join("system.ltx"), configs.join("created.ltx"));
  let kept: PathBuf = configs.join(".system.ltx.xrf-replaced-1-1");
  let journal: PathBuf = configs.join(".system.ltx.xrf-commit-1-3");

  xrf_fs::copy(&system, &kept).expect("the original is kept");
  xrf_fs::write(&system, "swapped").expect("file swapped");
  xrf_fs::write(&created, "created").expect("file created");
  XrayDiskJournal::write_for_test(
    &journal,
    false,
    &[
      (&system, Some(&configs.join(".system.ltx.xrf-staged-1-0")), Some(&kept)),
      (&created, Some(&configs.join(".created.ltx.xrf-staged-1-4")), None),
    ],
  );

  let host: XrayVfsHost = XrayVfsHost::default();
  let plan: XraySearchPlan = plan(&root);
  let opening: XrayHostOpening = host.open(&plan, false);
  // Opened beside the first, and stale once that one's mount settles the journal.
  let beside: XrayHostOpening = host.open(&plan, false);

  assert!(journal.exists() && kept.exists() && created.exists());
  assert_eq!(xrf_fs::read(&system).expect("the file reads"), b"swapped");

  assert_eq!(list(&mount(&host, &plan, opening)), ["configs\\system.ltx"]);
  assert!(!journal.exists() && !kept.exists() && !created.exists());
  assert_eq!(xrf_fs::read(&system).expect("the file reads"), b"opening_journal");

  assert!(!beside.sources.is_whole());
  assert_ne!(
    beside.disk_changes,
    host.open(&plan, false).disk_changes,
    "a mount that settled a journal counts as a change on disk"
  );
}

// Every worker of a small pool opens roots at once, the same ones too: a walk's thread takes other opens while it waits,
// and none of them may find its own thread holding the lock it waits for.
#[test]
fn opens_the_same_and_other_roots_at_once_on_one_pool() {
  let trees: Vec<PathBuf> = (0..4)
    .map(|index| {
      let files: Vec<String> = (0..24).map(|file| format!("configs/group_{file}/a.ltx")).collect();

      directory(
        &format!("opening_pool_{index}"),
        &files.iter().map(String::as_str).collect::<Vec<&str>>(),
      )
    })
    .collect();
  let host: XrayVfsHost = XrayVfsHost::default();
  let pool: ThreadPool = create_test_pool(2);

  let counts: Vec<usize> = pool.install(|| {
    (0..64)
      .into_par_iter()
      .map(|index| {
        list(
          &host
            .search(&roots(&trees[index % trees.len()]))
            .expect("the roots mount"),
        )
        .len()
      })
      .collect()
  });

  assert_eq!(counts, vec![24; 64]);
  assert_eq!(
    host.get_vfs().get_mounts().len(),
    trees.len(),
    "each root is mounted once"
  );
}
