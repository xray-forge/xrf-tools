//! Covers the always-run collisions check, over a source built to collide.

use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_ltx_project::{LtxProject, LtxProjectOptions};
use xrf_vfs::{
  XrayAssetContainer, XrayAssetSource, XrayCollisionSite, XrayLogicalPath, XrayLookupScope, XrayPathCollision,
  XraySearch, XraySourceKind, XrayVfs,
};

use crate::project::collisions::collisions_verifier::CollisionsVerifier;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_report::GamedataVerificationReport;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;
use crate::project::gamedata_verification_type::GamedataVerificationType;

/// A mount that holds nothing and reports the collisions it was built with.
#[derive(Debug)]
struct CollidingSource {
  collisions: Vec<XrayPathCollision>,
  root: PathBuf,
}

impl CollidingSource {
  fn new(collisions: Vec<XrayPathCollision>) -> Self {
    Self {
      collisions,
      root: PathBuf::from("gamedata"),
    }
  }
}

impl XrayAssetSource for CollidingSource {
  fn get_label(&self) -> &str {
    "colliding"
  }

  fn get_kind(&self) -> XraySourceKind {
    XraySourceKind::Directory
  }

  fn is_writable(&self) -> bool {
    false
  }

  fn get_root_path(&self) -> &Path {
    &self.root
  }

  fn locate(&self, _path: &str) -> Option<XrayAssetContainer> {
    None
  }

  fn read(&self, path: &str) -> XrfResult<Vec<u8>> {
    Err(XrfError::new_not_found_error(format!("No entry '{path}'")))
  }

  fn list_entries<'a>(&'a self, _prefix: Option<&'a str>) -> Box<dyn Iterator<Item = String> + 'a> {
    Box::new(std::iter::empty())
  }

  fn get_size(&self, _path: &str) -> Option<u64> {
    None
  }

  fn get_collisions(&self) -> &[XrayPathCollision] {
    &self.collisions
  }
}

/// One loose file made unreachable by another under the same engine identity.
fn collision(logical_path: &str, kept: &str, unreachable: &str) -> XrayPathCollision {
  XrayPathCollision {
    logical_path: XrayLogicalPath::new(logical_path).expect("a valid logical path"),
    kept: XrayCollisionSite::Loose(PathBuf::from("gamedata").join(kept)),
    unreachable: XrayCollisionSite::Loose(PathBuf::from("gamedata").join(unreachable)),
  }
}

/// A project whose single mount holds nothing but records `collisions`.
fn project(collisions: Vec<XrayPathCollision>) -> GamedataProject {
  let mut vfs: XrayVfs = XrayVfs::new();

  vfs
    .mount("", Box::new(CollidingSource::new(collisions)))
    .expect("the test source mounts at the logical root");

  let search: XraySearch = XraySearch::new(vfs).with_search_path("gamedata", XrayLookupScope::all());

  GamedataProject {
    dialog_partners: std::sync::OnceLock::new(),
    engine: xrf_engine_target::XrayEngineResolution::named(xrf_engine_target::XrayEngine::Vanilla),
    ltx_project: LtxProject::open_at_search_opt(PathBuf::new(), &search, None, LtxProjectOptions::default())
      .expect("a project over an empty mount assembles"),
    root: PathBuf::new(),
    search,
  }
}

fn options(checks: Vec<GamedataVerificationType>) -> GamedataProjectVerifyOptions {
  GamedataProjectVerifyOptions {
    checks,
    ..Default::default()
  }
}

/// The finding a person acts on: which identity is claimed, and which of the two files to remove.
#[test]
fn reports_both_sites_of_every_unreachable_file() {
  let project: GamedataProject = project(vec![
    collision("textures\\a.dds", "textures\\a.dds", "textures\\A.dds"),
    collision("meshes\\b.ogf", "meshes\\B.OGF", "meshes\\b.ogf"),
  ]);
  let result = CollisionsVerifier::new(&project, &options(Vec::new()))
    .verify()
    .expect("the collisions check completes");

  assert_eq!(result.get_status(), GamedataVerificationStatus::Failed);
  assert_eq!(
    result.get_summary(),
    "2 file(s) cannot be reached, another file claims their path"
  );

  let findings: Vec<(Option<&str>, &str, &str)> = result
    .get_findings()
    .iter()
    .map(|finding| (finding.subject(), finding.rule_id().as_str(), finding.message()))
    .collect();

  assert_eq!(
    findings,
    vec![
      (
        Some("textures/a.dds"),
        "collisions.unreachable",
        "File 'gamedata/textures/A.dds' cannot be reached, 'gamedata/textures/a.dds' claims this path",
      ),
      (
        Some("meshes/b.ogf"),
        "collisions.unreachable",
        "File 'gamedata/meshes/b.ogf' cannot be reached, 'gamedata/meshes/B.OGF' claims this path",
      ),
    ]
  );
}

/// A reachable index is not a passing verdict, or a run whose selected checks judged nothing would read as success.
#[test]
fn adds_nothing_to_the_verdict_when_every_file_is_reachable() {
  let project: GamedataProject = project(Vec::new());
  let result = CollisionsVerifier::new(&project, &options(Vec::new()))
    .verify()
    .expect("the collisions check completes");

  assert_eq!(result.get_status(), GamedataVerificationStatus::Skipped);
  assert_eq!(result.get_summary(), "No unreachable files");
  assert!(result.get_findings().is_empty());
}

/// The point of the issue: a narrow selection must not hide a file the game cannot load.
#[test]
fn fails_a_run_whose_selected_check_is_unrelated() {
  let project: GamedataProject = project(vec![collision("textures\\a.dds", "textures\\a.dds", "textures\\A.dds")]);

  let report: GamedataVerificationReport = project
    .verify(&options(vec![GamedataVerificationType::Ltx]))
    .expect("verification completes");

  assert_eq!(
    report.get_status(),
    GamedataVerificationStatus::Failed,
    "an unreachable file is a failing project, whichever kinds were selected"
  );

  let checks: Vec<(GamedataVerificationType, GamedataVerificationStatus)> = report
    .get_checks()
    .iter()
    .map(|check| (check.get_verification_type(), check.get_status()))
    .collect();

  assert_eq!(
    checks,
    vec![
      (GamedataVerificationType::Coverage, GamedataVerificationStatus::Skipped),
      (GamedataVerificationType::Collisions, GamedataVerificationStatus::Failed),
      (GamedataVerificationType::Ltx, GamedataVerificationStatus::Passed),
    ],
    "the collisions check runs before the selection rather than inside it"
  );

  assert_eq!(
    report.get_failure_messages(),
    vec![String::from(
      "1 file(s) cannot be reached, another file claims their path"
    )]
  );

  let shared = report.to_report();

  assert_eq!(shared.checks()[1].id().as_str(), "collisions");
  assert_eq!(
    shared.checks()[1].findings()[0].rule_id().as_str(),
    "collisions.unreachable"
  );
  assert_eq!(shared.status(), GamedataVerificationStatus::Failed);
}

/// Selecting nothing is still a usage error, and the always-run check does not paper over it.
#[test]
fn refuses_a_run_with_no_selected_checks() {
  assert!(project(Vec::new()).verify(&options(Vec::new())).is_err());
}

/// A clean project keeps reporting the check, so a consumer can tell "nothing collided" from "never looked".
#[test]
fn reports_the_collisions_check_on_a_clean_run() {
  let report: GamedataVerificationReport = project(Vec::new())
    .verify(&options(vec![GamedataVerificationType::Scripts]))
    .expect("verification completes");

  assert_eq!(report.get_status(), GamedataVerificationStatus::Passed);
  assert_eq!(
    report.get_checks()[1].get_verification_type(),
    GamedataVerificationType::Collisions
  );
  assert_eq!(report.get_checks()[1].get_summary(), "No unreachable files");
}
