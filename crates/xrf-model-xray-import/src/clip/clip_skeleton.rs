use xray_ogf::OgfSkeleton;
use xrf_collections::{BTreeMap, HashSet};
use xrf_error::XrfResult;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};
use xrf_visual::{VisualBone, VisualDependencies, VisualSkeleton};

use crate::model_skeleton::ModelSkeleton;

/// Skeleton of a model, for the clips of a bank, which names its bones and not how they hang together.
pub(crate) struct ClipSkeleton {
  /// Place of the model.
  pub(crate) model: XrayLogicalPath,
  pub(crate) bones: Vec<VisualBone>,
  /// Names of the bones in lower case.
  names: HashSet<String>,
  /// Banks the model plays.
  banks: HashSet<String>,
}

impl ClipSkeleton {
  /// Reads the skeleton of the model `asset`, or returns `None` for one that has none.
  ///
  /// # Errors
  ///
  /// Returns an error when the model does not read, or its skeleton cannot be imported.
  pub(crate) fn read(search: &XraySearch, asset: &XrayAsset) -> XrfResult<Option<Self>> {
    let skeleton: OgfSkeleton = OgfSkeleton::read_from_bytes(search.read_asset(asset)?)?;
    let Some(chunk) = &skeleton.bones else {
      return Ok(None);
    };
    let bones: Vec<VisualBone> =
      VisualSkeleton::convert_bones(&chunk.bones, skeleton.ik_data.as_ref().map(|it| it.bones.as_slice()));

    ModelSkeleton::read_binds(&bones)?;

    Ok(Some(Self {
      model: asset.get_logical_path().clone(),
      names: bones.iter().map(|it| it.name.to_lowercase()).collect(),
      banks: VisualDependencies::resolve_motions(&skeleton, search)
        .motions
        .iter()
        .flat_map(|it| it.resolution.get_assets())
        .map(|it| it.get_logical_path().as_str().to_owned())
        .collect(),
      bones,
    }))
  }

  /// Returns whether the model plays the bank at `bank`.
  pub(crate) fn plays(&self, bank: &XrayLogicalPath) -> bool {
    self.banks.contains(bank.as_str())
  }

  /// Returns whether the model has all of `names`, in lower case.
  pub(crate) fn has_bones(&self, names: &[String]) -> bool {
    names.iter().all(|it| self.names.contains(it))
  }

  /// Returns the parent of each of `names`, all in lower case.
  pub(crate) fn map_parents(&self, names: &[String]) -> BTreeMap<String, String> {
    self
      .bones
      .iter()
      .map(|it| (it.name.to_lowercase(), it.parent.to_lowercase()))
      .filter(|(name, _)| names.contains(name))
      .collect()
  }
}
