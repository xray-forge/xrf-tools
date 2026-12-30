use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::level::LevelPart;
use crate::rule::AssetUnit;

/// Unit as a build record names and checks it: a unit of the plan, or one part of a level.
pub(crate) struct RecordedUnit<'a> {
  /// Unit of the plan that it is, or is a part of.
  pub(crate) unit: &'a AssetUnit,
  /// Key in the record.
  pub(crate) key: String,
  /// Version of the rule or part that builds it.
  pub(crate) version: u32,
  /// Rawdata files it is compiled from, each of which its record must name.
  pub(crate) files: &'a [XrayLogicalPath],
}

impl<'a> RecordedUnit<'a> {
  /// Creates the unit of one part of a level. Only the build reads the level's own files.
  pub(crate) fn of_part(planned: &'a CompileUnit, part: LevelPart) -> Self {
    Self {
      unit: &planned.unit,
      key: part.get_key(&planned.unit.asset),
      version: part.get_version(),
      files: match part {
        LevelPart::Build => &planned.files,
        LevelPart::Geometry | LevelPart::Details | LevelPart::Ai => &[],
      },
    }
  }
}

impl<'a> From<&'a CompileUnit> for RecordedUnit<'a> {
  fn from(planned: &'a CompileUnit) -> Self {
    Self {
      unit: &planned.unit,
      key: planned.unit.to_string(),
      version: planned.unit.rule.get_version(),
      files: &planned.files,
    }
  }
}
