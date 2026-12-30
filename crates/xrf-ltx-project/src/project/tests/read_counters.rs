//! Counts of a project's reads and parses.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{LtxDialect, LtxResolution, LtxResolveRequest, LtxStandardDialect};
use xrf_testing::GeneratedResources;
use xrf_vfs::XrayLogicalPath;

use crate::project::{LtxProject, LtxProjectOptions, LtxReadCounters, LtxReadCountersSnapshot};
use crate::source::LtxVfsSource;

fn open_nested_project(name: &str, is_caching_resolutions: bool) -> XrfResult<LtxProject> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("ltx_read_counters/{name}"))?;

  xrf_fs::write(
    root.join("system.ltx"),
    "#include \"first.ltx\"\n#include \"second.ltx\"\n[entry]\nvalue = 1\n",
  )?;
  xrf_fs::write(root.join("first.ltx"), "#include \"nested.ltx\"\n[first]\na = 1\n")?;
  xrf_fs::write(root.join("second.ltx"), "[second]\nb = 2\n")?;
  xrf_fs::write(root.join("nested.ltx"), "[nested]\nc = 3\n")?;

  LtxProject::open_at_path_opt(
    &root,
    LtxProjectOptions {
      is_caching_resolutions,
      ..Default::default()
    },
  )
}

#[test]
fn opening_a_project_reads_and_parses_every_config_exactly_once() -> XrfResult {
  let project: LtxProject = open_nested_project("open", false)?;
  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  // Entry-point discovery reads every config once, and a resolution reuses those documents.
  assert_eq!(counters.reads, 4);
  assert_eq!(counters.parses, 4);
  assert_eq!(counters.include_scans, 4);
  assert_eq!(counters.resolutions, 0);
  assert!(counters.bytes_read > 0);

  Ok(())
}

#[test]
fn schema_files_are_read_once_and_only_when_asked_for() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("ltx_read_counters/schemas")?;

  xrf_fs::write(root.join("system.ltx"), "[entry]\nvalue = 1\n")?;
  xrf_fs::write(root.join("a.schema.ltx"), "[$a]\nvalue = u32\n")?;
  xrf_fs::write(root.join("b.schema.ltx"), "[$b]\nvalue = u32\n")?;

  let project: LtxProject = LtxProject::open_at_path(&root)?;
  let opened: LtxReadCountersSnapshot = project.get_read_counters();

  project.get_schemas();

  let read: LtxReadCountersSnapshot = project.get_read_counters();

  project.get_schemas();

  assert_eq!(opened.reads, 1, "opening reads the config alone");
  assert_eq!(read.reads, 3);
  assert_eq!(project.get_read_counters(), read);

  Ok(())
}

#[test]
fn resolving_an_entry_reuses_the_configs_assembly_already_read() -> XrfResult {
  let project: LtxProject = open_nested_project("resolve_once", true)?;
  let entry: XrayLogicalPath = XrayLogicalPath::new("system.ltx")?;

  project.read_resolution(&entry)?;

  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  // Nothing is read or parsed again.
  assert_eq!(counters.reads, 4);
  assert_eq!(counters.parses, 4);
  assert_eq!(counters.resolutions, 1);

  Ok(())
}

#[test]
fn resolving_the_same_entry_again_answers_the_first_resolution() -> XrfResult {
  let project: LtxProject = open_nested_project("resolve_twice", true)?;
  let entry: XrayLogicalPath = XrayLogicalPath::new("system.ltx")?;

  let first: Arc<LtxResolution> = project.read_resolution(&entry)?;
  let second: Arc<LtxResolution> = project.read_resolution(&entry)?;

  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  assert_eq!(
    counters.resolutions, 1,
    "one resolution however many times it is asked for"
  );
  assert_eq!(counters.reads, 4);
  assert_eq!(counters.parses, 4);

  // The same resolution, not an equal copy of it.
  assert!(Arc::ptr_eq(&first, &second));

  Ok(())
}

#[test]
fn every_caller_that_wants_the_root_config_shares_one_resolution() -> XrfResult {
  let project: LtxProject = open_nested_project("shared_root", true)?;

  let first: Arc<LtxResolution> = project.system_ltx()?;
  let second: Arc<LtxResolution> = project.system_ltx()?;
  let third: Arc<LtxResolution> = project.read_resolution(&project.system_ltx_path()?)?;

  assert_eq!(project.get_read_counters().resolutions, 1);
  assert!(Arc::ptr_eq(&first, &second));
  assert!(Arc::ptr_eq(&first, &third));

  Ok(())
}

#[test]
fn verifying_the_project_adds_one_resolution_per_entry_point() -> XrfResult {
  let project: LtxProject = open_nested_project("verify", false)?;

  project.verify_entries()?;

  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  assert_eq!(counters.resolutions, 1, "one entry point");
  assert_eq!(counters.reads, 4, "nothing re-read for it");
  assert_eq!(counters.parses, 4);

  Ok(())
}

#[test]
fn verifying_twice_repeats_no_work_at_all_when_the_project_keeps_what_it_resolved() -> XrfResult {
  let project: LtxProject = open_nested_project("verify_twice", true)?;

  project.verify_entries()?;
  project.verify_entries()?;

  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  // Two whole-project passes, as the gamedata `ltx` check does; the second reads nothing.
  assert_eq!(counters.resolutions, 1);
  assert_eq!(counters.reads, 4);
  assert_eq!(counters.parses, 4);

  Ok(())
}

#[test]
fn verifying_twice_resolves_twice_when_the_project_keeps_nothing() -> XrfResult {
  let project: LtxProject = open_nested_project("verify_twice_uncached", false)?;

  project.verify_entries()?;
  project.verify_entries()?;

  let counters: LtxReadCountersSnapshot = project.get_read_counters();

  // Without `is_caching_resolutions` a second pass resolves again, but the cached documents are not read again.
  assert_eq!(counters.resolutions, 2);
  assert_eq!(counters.reads, 4);
  assert_eq!(counters.parses, 4);

  Ok(())
}

#[test]
fn a_read_outside_the_project_is_not_counted() -> XrfResult {
  let project: LtxProject = open_nested_project("outside", false)?;
  let before: LtxReadCountersSnapshot = project.get_read_counters();

  // A plain VFS read outside the project is not counted.
  LtxStandardDialect.resolve(
    "second.ltx",
    &LtxVfsSource::new(project.search().clone(), &LtxReadCounters::default()),
    LtxResolveRequest::plain(),
  )?;

  assert_eq!(project.get_read_counters(), before);

  Ok(())
}
