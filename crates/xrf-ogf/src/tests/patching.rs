//! Patching a visual the engine loads but the format does not describe.

use std::path::PathBuf;

use xrf_chunk::ChunkReader;
use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::ogf_file::OgfFile;
use crate::patch::ogf_motion_refs_processor::OgfMotionRefsProcessor;
use crate::patch::ogf_refs_patch_report::OgfRefsPatchReport;
use crate::patch::ogf_texture_refs_processor::OgfTextureRefsProcessor;
use crate::patch::ogf_texture_rename::OgfTextureRename;
use crate::residue::OgfNormalization;
use crate::tests::fixtures;

fn write_fixture(name: &str, bytes: Vec<u8>) -> XrfResult<PathBuf> {
  Ok(GeneratedResources::write(
    &GeneratedResources::sample_name(file!(), name),
    bytes,
  )?)
}

#[test]
fn rewriting_existing_refs_lands_on_the_normalized_source() -> XrfResult {
  let source: Vec<u8> = fixtures::split_motion_ref()?;
  let path: PathBuf = write_fixture("unchanged_rewrite.ogf", source.clone())?;
  let existing: Vec<String> = fixtures::DECLARED_REFS.map(String::from).to_vec();

  let rewritten: Vec<u8> =
    OgfMotionRefsProcessor::write_motion_refs(ChunkReader::from_vec(xrf_fs::read(&path)?)?, &existing)?;

  assert_ne!(
    rewritten, source,
    "Expect a rewrite to drop what the engine ignores rather than carry it"
  );
  assert_eq!(
    rewritten,
    OgfNormalization::normalize_bytes(&source)?,
    "Expect the rewrite to agree with the guard's target byte for byte"
  );

  Ok(())
}

#[test]
fn patching_a_split_reference_visual_is_allowed_and_reports_what_it_dropped() -> XrfResult {
  let source: Vec<u8> = fixtures::split_motion_ref()?;
  let path: PathBuf = write_fixture("patch_split_reference.ogf", source)?;
  let replacement: Vec<String> = vec![String::from("actors\\replacement_animation")];

  // The whole point of the issue: this call used to fail before it could reach the chunk it edits.
  let report: OgfRefsPatchReport =
    OgfMotionRefsProcessor::patch_motion_refs_to_path(&path, &path, &replacement, false)?;

  assert_eq!(
    report.discarded_size, 34,
    "Expect both fragments of the uncounted fifth path to be counted as discarded"
  );
  assert_eq!(report.patched_count, 1);

  let patched: OgfFile = OgfFile::read_from_path(&path)?;

  assert_eq!(patched.kinematics.map(|it| it.motion_refs), Some(replacement));
  assert!(
    patched.residue.is_none(),
    "Expect the patched file to be well formed, with nothing left for the engine to ignore"
  );

  Ok(())
}

#[test]
fn patching_a_well_formed_visual_still_reproduces_it_exactly() -> XrfResult {
  // The regression that matters most: normalization must be invisible to the 99% of visuals that need none.
  let source: Vec<u8> = fixtures::well_formed()?;
  let path: PathBuf = write_fixture("patch_well_formed.ogf", source.clone())?;
  let existing: Vec<String> = fixtures::DECLARED_REFS.map(String::from).to_vec();

  let rewritten: Vec<u8> =
    OgfMotionRefsProcessor::write_motion_refs(ChunkReader::from_vec(xrf_fs::read(&path)?)?, &existing)?;

  assert_eq!(rewritten, source, "Expect an unchanged rewrite to reproduce the source");

  let report: OgfRefsPatchReport = OgfMotionRefsProcessor::patch_motion_refs_to_path(&path, &path, &existing, true)?;

  assert_eq!(report.discarded_size, 0);
  assert_eq!(
    report.previous_refs, existing,
    "Expect the report to name what the source held"
  );

  Ok(())
}

#[test]
fn refuses_to_patch_a_visual_it_cannot_account_for() -> XrfResult {
  let path: PathBuf = write_fixture("patch_unexplained.ogf", fixtures::unexplained_residue()?)?;
  let original: Vec<u8> = xrf_fs::read(&path)?;

  assert!(
    OgfMotionRefsProcessor::patch_motion_refs_to_path(&path, &path, &[String::from("actors\\anything")], false)
      .is_err(),
    "Expect a file the reader refuses to stay unpatched rather than be rewritten to its last good chunk"
  );
  assert_eq!(
    xrf_fs::read(&path)?,
    original,
    "Expect the refused source to be untouched"
  );

  Ok(())
}

#[test]
fn renaming_a_texture_also_normalizes_the_motion_refs_chunk() -> XrfResult {
  // The texture patcher never touches chunk 24, but it rebuilds the file, so it has to agree with the same target.
  let source: Vec<u8> = fixtures::split_motion_ref()?;
  let path: PathBuf = write_fixture("texture_rename.ogf", source.clone())?;

  let rewritten: OgfTextureRename =
    OgfTextureRefsProcessor::write_texture_refs(ChunkReader::from_vec(xrf_fs::read(&path)?)?, "any", "any")?;

  assert_eq!(
    rewritten.patched_count, 0,
    "Expect no texture reference in this fixture"
  );
  assert_eq!(
    rewritten.bytes,
    OgfNormalization::normalize_bytes(&source)?,
    "Expect both raw patchers to produce the same normalized bytes for the same source"
  );

  Ok(())
}
