use serde::Serialize;
use xray_omf::OmfFile;
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;

use crate::describe::omf::archive_omf_bank::ArchiveOmfBank;
use crate::describe::omf::archive_omf_motion::ArchiveOmfMotion;
use crate::describe::omf::archive_omf_part::ArchiveOmfPart;
use crate::describe::source::ArchiveDescribeSource;

/// Description of one motion bank.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveOmfDescription {
  pub bank: ArchiveOmfBank,
  pub parts: Vec<ArchiveOmfPart>,
  /// Motions in file order, by which the engine pairs them too.
  pub motions: Vec<ArchiveOmfMotion>,
}

impl ArchiveOmfDescription {
  /// Reads the motion bank of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, has an unsupported version, or its two motion lists differ in
  /// length.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let bank: SkeletonMotionBank = OmfFile::read_from_bytes(source.read_bytes(name)?)?.bank;

    let motions: Vec<ArchiveOmfMotion> = bank
      .motions
      .iter()
      .map(|motion| ArchiveOmfMotion::of(motion, &bank.parts))
      .collect();

    Ok(Self {
      bank: ArchiveOmfBank::of(&bank, &motions),
      parts: ArchiveOmfPart::of_all(&bank),
      motions,
    })
  }
}
