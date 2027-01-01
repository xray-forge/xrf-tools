use xray_skeleton::{SkeletonPart, SkeletonPartBone};
use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::model_place::ModelPlace;

/// X-Ray's `<model>.ltx`, which lists the bones of the partitions of the model's banks anew.
pub(crate) struct PartitionFile;

impl PartitionFile {
  /// Field of a section that is the partition's name and no bone.
  const NAME_FIELD: &'static str = "partition_name";

  /// Finds the file beside X-Ray's model at `model`.
  ///
  /// # Errors
  ///
  /// Returns an error when its path is none that a tree can have.
  pub(crate) fn find(model: &XrayLogicalPath, search: &XraySearch) -> XrfResult<Option<XrayAsset>> {
    search.find(&format!("{}.ltx", ModelPlace::strip_extension(model.as_str())))
  }

  /// Gives each of `parts` the bones that `file` lists for it. The parts keep their names, by which the clips of the
  /// bank know them.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, and the parts are then as they were.
  pub(crate) fn replace_bones(parts: &mut [SkeletonPart], file: &XrayAsset, search: &XraySearch) -> XrfResult {
    let config: Ltx = Ltx::read_from_str(&String::from_utf8_lossy(&search.read_asset(file)?))?;

    for (index, part) in parts.iter_mut().enumerate() {
      // The engine keeps the bones of a partition whose section is empty.
      let Some(section) = config.section(&Self::name_section(index)).filter(|it| !it.is_empty()) else {
        continue;
      };

      part.bones = Self::list_bones(section);
    }

    Ok(())
  }

  fn list_bones(section: &Section) -> Vec<SkeletonPartBone> {
    (0..)
      .zip(section.iter().filter(|(name, _)| *name != Self::NAME_FIELD))
      .map(|(run, (name, _))| SkeletonPartBone {
        name: name.to_owned(),
        run,
      })
      .collect()
  }

  fn name_section(index: usize) -> String {
    format!("part_{index}")
  }
}
