use xray_skeleton::{SkeletonPart, SkeletonPartBone};
use xrf_ltx::{Ltx, Section};
use xrf_vfs::{XrayLogicalPath, XraySearch};

use crate::model_place::ModelPlace;

/// X-Ray's `<model>.ltx`, which lists the bones of the partitions of the model's banks anew.
pub(crate) struct PartitionFile;

impl PartitionFile {
  /// Field of a section that is the partition's name and no bone.
  const NAME_FIELD: &'static str = "partition_name";

  /// Returns whether `config` is such a file.
  pub(crate) fn is_read_from(config: &Ltx) -> bool {
    config.has_section(&Self::name_section(0))
  }

  /// Gives each of `parts` the bones that the file of the model at `model` lists for it, if there is one. The parts keep
  /// their names, by which the clips of the bank know them.
  pub(crate) fn replace_bones(parts: &mut [SkeletonPart], model: &XrayLogicalPath, search: &XraySearch) {
    let Some(config) = Self::read(model, search) else {
      return;
    };

    for (index, part) in parts.iter_mut().enumerate() {
      // The engine keeps the bones of a partition whose section is empty.
      let Some(section) = config.section(&Self::name_section(index)).filter(|it| !it.is_empty()) else {
        continue;
      };

      part.bones = Self::list_bones(section);
    }
  }

  fn read(model: &XrayLogicalPath, search: &XraySearch) -> Option<Ltx> {
    let content: Vec<u8> = search
      .read(&format!("{}.ltx", ModelPlace::strip_extension(model.as_str())))
      .ok()?;

    Ltx::read_from_str(&String::from_utf8_lossy(&content)).ok()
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
