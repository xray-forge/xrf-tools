//! Dialect selection through a project over a real directory.

use std::path::PathBuf;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{Ltx, LtxDialect, LtxResolution, LtxStandardDialect};
use xrf_ltx_project::{LtxProject, LtxProjectOptions, LtxProjectVerifyResult};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayMountMode, XrayRoots};

use crate::dltx_dialect::DltxDialect;

fn patched_tree(name: &str) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("dltx_project/{name}"))?;

  xrf_fs::write(
    root.join("system.ltx"),
    "[wpn_base]\ncost = 100\nammo_class = ammo_a, ammo_b\n\n[wpn_ak74]:wpn_base\ncost = 4000\n",
  )?;
  xrf_fs::write(
    root.join("mod_system_patch.ltx"),
    "![wpn_ak74]\ncost = 9999\n>ammo_class = ammo_c\n",
  )?;

  Ok(root)
}

fn open(root: &PathBuf, dialect: Arc<dyn LtxDialect>) -> XrfResult<LtxProject> {
  LtxProject::open_at_path_opt(root, LtxProjectOptions::default().with_dialect(dialect))
}

#[test]
fn standard_mode_refuses_the_patch_file_and_names_the_flag() -> XrfResult {
  let root: PathBuf = patched_tree("standard")?;
  let project: LtxProject = open(&root, Arc::new(LtxStandardDialect))?;

  // Standard LTX takes the patch file for an entry point, which fails to resolve.
  assert_eq!(project.ltx_file_entries.len(), 2);

  let error: String = project
    .read_resolution(&XrayLogicalPath::new("mod_system_patch.ltx")?)
    .expect_err("standard resolution to refuse a patch file")
    .to_string();

  assert!(error.contains("needs the dltx dialect"), "{error}");
  assert!(error.contains("--dltx"), "{error}");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn dltx_mode_treats_the_patch_file_as_an_attachment() -> XrfResult {
  let root: PathBuf = patched_tree("attachment")?;
  let project: LtxProject = open(&root, Arc::new(DltxDialect))?;

  assert_eq!(
    project.ltx_file_entries,
    vec![XrayLogicalPath::new("system.ltx")?],
    "the patch file is an attachment, not a config of its own"
  );
  assert_eq!(project.ltx_files.len(), 2, "though it is still a file in the project");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn dltx_mode_names_the_patch_file_a_syntax_error_is_in() -> XrfResult {
  let root: PathBuf = patched_tree("syntax")?;

  xrf_fs::write(root.join("mod_system_patch.ltx"), "![wpn_ak74\n")?;

  let error: String = open(&root, Arc::new(DltxDialect))?
    .read_resolution(&XrayLogicalPath::new("system.ltx")?)
    .expect_err("the patch file is refused")
    .to_string();

  assert!(error.ends_with("(mod_system_patch.ltx)"), "{error}");

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn dltx_mode_resolves_the_patched_values() -> XrfResult {
  let root: PathBuf = patched_tree("resolved")?;
  let project: LtxProject = open(&root, Arc::new(DltxDialect))?;
  let resolved: Arc<LtxResolution> = project.read_resolution(&XrayLogicalPath::new("system.ltx")?)?;

  assert_eq!(
    resolved.ltx.get_from("wpn_ak74", "cost"),
    Some("9999"),
    "the patch wins"
  );
  assert_eq!(
    resolved.ltx.get_from("wpn_ak74", "ammo_class"),
    Some("ammo_a,ammo_b,ammo_c"),
    "inherited from the base, then appended to by the patch"
  );
  assert_eq!(
    resolved.ltx.get_from("wpn_base", "cost"),
    Some("100"),
    "the base is untouched"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn the_same_tree_resolves_differently_under_each_dialect() -> XrfResult {
  let root: PathBuf = patched_tree("comparison")?;
  let entry: XrayLogicalPath = XrayLogicalPath::new("system.ltx")?;

  let standard: Arc<LtxResolution> = open(&root, Arc::new(LtxStandardDialect))?.read_resolution(&entry)?;
  let dltx: Arc<LtxResolution> = open(&root, Arc::new(DltxDialect))?.read_resolution(&entry)?;

  // Standard LTX never reads the patch file, since nothing includes it.
  assert_eq!(standard.ltx.get_from("wpn_ak74", "cost"), Some("4000"));
  assert_eq!(dltx.ltx.get_from("wpn_ak74", "cost"), Some("9999"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_config_read_by_a_forward_slash_path_still_finds_its_patches() -> XrfResult {
  // A host path with forward slashes, whose directory holds the patch files and the includes.
  let root: PathBuf = patched_tree("forward_slash")?;
  let path: String = format!("{}/system.ltx", root.to_string_lossy().replace('\\', "/"));
  let ltx: Ltx = Ltx::read_from_file_with_dialect(&path, &DltxDialect)?;

  assert_eq!(
    ltx.get_from("wpn_ak74", "cost"),
    Some("9999"),
    "the patch beside it wins"
  );

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn dltx_mode_reports_a_dialect_name_a_caller_can_show() {
  assert_eq!(DltxDialect.get_name(), "dltx");
  assert_eq!(LtxStandardDialect.get_name(), "ltx");
}

#[test]
fn a_lean_project_resolves_the_patched_values_it_never_listed() -> XrfResult {
  let root: PathBuf = patched_tree("lean")?;
  let project: LtxProject = LtxProject::open_lean_at_search_opt(
    &root,
    &XrayRoots::one(root.clone(), XrayMountMode::Directory)
      .to_search_plan()?
      .open()?,
    None,
    LtxProjectOptions::default().with_dialect(Arc::new(DltxDialect)),
  )?;
  let system: Arc<LtxResolution> = project.system_ltx()?;
  let weapon = system.ltx.section("wpn_ak74").expect("the weapon to resolve");

  assert!(project.ltx_files.is_empty(), "nothing is listed up front");
  // The patch beside `system.ltx` is found on resolving, without a listing of the project.
  assert_eq!(weapon.get("cost"), Some("9999"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}

#[test]
fn a_defect_of_a_scheme_file_named_as_a_patch_is_reported() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("dltx_project/scheme_patch")?;

  xrf_fs::write(root.join("system.ltx"), "[a]\n$scheme = $ammo\ncost = 1\n")?;
  xrf_fs::write(root.join("mod_system_x.scheme.ltx"), "[$ammo]\ncost = u23\n")?;

  let result: LtxProjectVerifyResult = LtxProject::open_at_path_opt(
    &root,
    LtxProjectOptions {
      dialect: Arc::new(DltxDialect),
      is_with_schemes_check: true,
      ..Default::default()
    },
  )?
  .verify_entries()?;

  assert_eq!(result.findings.len(), 1, "{:?}", result.findings);
  assert_eq!(result.findings[0].entry, "mod_system_x.scheme.ltx");
  assert_eq!(result.findings[0].field.as_deref(), Some("cost"));

  xrf_fs::remove_dir_all(root)?;

  Ok(())
}
