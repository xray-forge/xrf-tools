use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_unit::CompileUnit;
use crate::level::LevelPart;
use crate::rule::AssetUnit;

/// A unit as a build record names it and checks it: a unit of the plan, or one part of a level.
pub(crate) struct RecordedUnit<'a> {
  /// The unit of the plan it is, or is a part of.
  pub(crate) unit: &'a AssetUnit,
  /// The key the record names it by.
  pub(crate) key: String,
  /// The version of what builds it.
  pub(crate) version: u32,
  /// The rawdata files it is compiled from, each of which its record must name.
  pub(crate) files: &'a [XrayLogicalPath],
}

impl<'a> RecordedUnit<'a> {
  /// The part `part` of the level `planned`: only its build reads the level's own files.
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
