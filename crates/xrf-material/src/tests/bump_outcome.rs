use xrf_vfs::XrayResolution;

use crate::material::{XrayBumpFallback, XrayBumpOutcome};

#[test]
fn the_outcome_of_a_pair_is_the_worse_input() {
  let resolved: XrayResolution = XrayResolution::Resolved {
    search_path: String::from("tree"),
    assets: Vec::new(),
  };
  let dummy: XrayResolution = XrayResolution::Substituted {
    search_path: String::from("tree"),
    fallback: String::from(XrayBumpFallback::DummyBump.reference()),
    assets: Vec::new(),
  };
  let missing: XrayResolution = XrayResolution::Missing { roots: Vec::new() };

  assert_eq!(XrayBumpOutcome::of_pair(&resolved, &resolved), XrayBumpOutcome::Bumped);
  assert_eq!(XrayBumpOutcome::of_pair(&resolved, &dummy), XrayBumpOutcome::Dummy);
  assert_eq!(XrayBumpOutcome::of_pair(&dummy, &missing), XrayBumpOutcome::Missing);
  assert!(XrayBumpOutcome::Dummy.is_degraded());
  assert!(!XrayBumpOutcome::Bumped.is_degraded());
  assert!(!XrayBumpOutcome::Flat.is_bump_path());
}
