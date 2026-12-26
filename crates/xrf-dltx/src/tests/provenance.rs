//! Field origins under DLTX, read through the shared provenance.

use xrf_error::XrfResult;
use xrf_ltx::{LtxDialect, LtxFieldOrigin, LtxResolution, LtxResolveRequest};

use crate::dltx_dialect::DltxDialect;
use crate::tests::dltx_map_source::DltxMapSource;

const TREE: &[(&str, &str)] = &[
  (
    "system.ltx",
    "[wpn_ak74]\ncost = 4000\nammo = 30\nammo_class = ammo_a, ammo_b\n",
  ),
  ("mod_system_a.ltx", "![wpn_ak74]\ncost = 9000\n>ammo_class = ammo_c\n"),
];

fn resolve(request: LtxResolveRequest) -> XrfResult<LtxResolution> {
  DltxDialect.resolve("system.ltx", &DltxMapSource::new(TREE)?, request)
}

#[test]
fn a_patched_field_names_the_mod_file_that_won_it() -> XrfResult {
  let resolved: LtxResolution = resolve(LtxResolveRequest::with_provenance())?;

  let Some(LtxFieldOrigin::Loaded { file, depth, operation }) = resolved.get_origin("wpn_ak74", "cost") else {
    panic!("a patched field to carry a load-order origin");
  };

  assert_eq!(&**file, "mod_system_a.ltx");
  assert_eq!(*depth, -200, "a mod file to outrank the base tree");
  assert_eq!(&**operation, "", "an override writing a plain assignment");

  Ok(())
}

#[test]
fn an_uncontested_field_still_names_its_own_file() -> XrfResult {
  let resolved: LtxResolution = resolve(LtxResolveRequest::with_provenance())?;

  // An uncontested base field has an origin too.
  assert_eq!(
    resolved
      .get_origin("wpn_ak74", "ammo")
      .and_then(LtxFieldOrigin::get_file),
    Some("system.ltx")
  );

  assert_eq!(
    resolved
      .get_origin("wpn_ak74", "ammo")
      .and_then(LtxFieldOrigin::get_depth),
    Some(0)
  );

  Ok(())
}

#[test]
fn a_resolution_that_was_not_asked_records_nothing() -> XrfResult {
  let resolved: LtxResolution = resolve(LtxResolveRequest::plain())?;

  assert!(resolved.provenance.is_empty(), "a plain resolution to record nothing");

  assert_eq!(
    resolved.ltx.get_from("wpn_ak74", "cost"),
    Some("9000"),
    "while resolving the same values"
  );

  Ok(())
}

#[test]
fn a_list_append_reports_the_statement_that_appended_rather_than_a_plain_assignment() -> XrfResult {
  let resolved: LtxResolution = resolve(LtxResolveRequest::with_provenance())?;

  assert_eq!(
    resolved.ltx.get_from("wpn_ak74", "ammo_class"),
    Some("ammo_a,ammo_b,ammo_c"),
    "the append to reach the resolved value"
  );

  // The resolved item holds the merged list as a plain assignment, so the origin must keep the authored `>`.
  assert_eq!(
    resolved
      .get_origin("wpn_ak74", "ammo_class")
      .and_then(LtxFieldOrigin::get_operation),
    Some(">"),
    "the authored operation to survive into the record"
  );

  assert_eq!(
    resolved
      .get_origin("wpn_ak74", "ammo_class")
      .and_then(LtxFieldOrigin::get_file),
    Some("mod_system_a.ltx")
  );

  Ok(())
}
