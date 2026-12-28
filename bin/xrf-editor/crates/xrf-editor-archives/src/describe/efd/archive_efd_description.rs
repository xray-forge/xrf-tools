use serde::Serialize;
use xray_efd::{EfdFile, EfdVariable};
use xrf_error::XrfResult;

use crate::describe::efd::archive_efd_pattern::ArchiveEfdPattern;
use crate::describe::source::ArchiveDescribeSource;

/// Description of one trained evaluation function.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveEfdDescription {
  pub builder_version: u32,
  pub data_format: u32,
  /// Slot of the base function table that this function registers in.
  pub function_type: u32,
  pub minimum_result: f64,
  pub maximum_result: f64,
  /// Number of discrete buckets of each input, in file order.
  pub variable_ranges: Vec<u32>,
  /// Base function each input reads its value from.
  pub variable_kinds: Vec<u32>,
  pub patterns: Vec<ArchiveEfdPattern>,
  /// Number of weights. The file stores no count, because the patterns determine it.
  pub weights: usize,
}

impl ArchiveEfdDescription {
  /// Reads the evaluation function of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not an evaluation function.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: EfdFile = EfdFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      builder_version: file.builder_version,
      data_format: file.data_format.to_value(),
      function_type: file.function_type,
      minimum_result: file.minimum_result,
      maximum_result: file.maximum_result,
      variable_ranges: file.variables.iter().map(|variable| variable.range).collect(),
      variable_kinds: file
        .variables
        .iter()
        .map(|variable: &EfdVariable| variable.kind)
        .collect(),
      patterns: ArchiveEfdPattern::of_all(&file.patterns, &file.variables),
      weights: file.parameters.len(),
    })
  }
}
