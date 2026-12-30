use xray_ogf::OgfSkeleton;
use xrf_collections::{BTreeMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};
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
  /// Reads the skeletons of every model of `search`. A model that has none, or whose skeleton cannot be
  /// imported, is left out.
  pub(crate) fn list(search: &XraySearch) -> Vec<Self> {
    search
      .list_assets(XrayAssetType::Ogf)
      .par_iter()
      .filter_map(|it| Self::read(search, it))
      .collect()
  }

  /// Finds the skeleton that a bank's motions move: of the models that play the bank, or else of all, the smallest that
  /// has all of its `bones`.
  ///
  /// # Errors
  ///
  /// Returns an error when no model has them, or when two that do not play the bank connect them in other ways.
  pub(crate) fn find<'a>(skeletons: &'a [Self], bank: &XrayLogicalPath, bones: &[&str]) -> XrfResult<&'a Self> {
    let bones: Vec<String> = bones.iter().map(|it| it.to_lowercase()).collect();
    let mut fitting: Vec<&Self> = skeletons
      .iter()
      .filter(|it| bones.iter().all(|bone| it.names.contains(bone)))
      .collect();
    let is_played: bool = fitting.iter().any(|it| it.banks.contains(bank.as_str()));

    if is_played {
      fitting.retain(|it| it.banks.contains(bank.as_str()));
    }

    fitting.sort_by_key(|it| (it.bones.len(), it.model.as_str()));

    let Some(found) = fitting.first() else {
      return Err(XrfError::not_found(
        "No model has all the bones the motions move, so nothing tells how they hang together. Name the root of one \
         that has",
      ));
    };

    if !is_played {
      let parents: BTreeMap<String, String> = found.map_parents(&bones);

      if let Some(other) = fitting.iter().find(|it| it.map_parents(&bones) != parents) {
        return Err(XrfError::invalid(format!(
          "No model that plays the motions has all their bones, connected in one way in {} and in another in {}",
          found.model, other.model
        )));
      }
    }

    Ok(found)
  }

  fn read(search: &XraySearch, asset: &XrayAsset) -> Option<Self> {
    let skeleton: OgfSkeleton = OgfSkeleton::read_from_bytes(search.read_asset(asset).ok()?).ok()?;
    let bones: Vec<VisualBone> = VisualSkeleton::convert_bones(
      &skeleton.bones.as_ref()?.bones,
      skeleton.ik_data.as_ref().map(|it| it.bones.as_slice()),
    );

    ModelSkeleton::read_binds(&bones).ok()?;

    Some(Self {
      model: asset.get_logical_path().clone(),
      names: bones.iter().map(|it| it.name.to_lowercase()).collect(),
      banks: VisualDependencies::resolve_motions(&skeleton, search)
        .motions
        .iter()
        .flat_map(|it| it.resolution.get_assets())
        .map(|it| it.get_logical_path().as_str().to_owned())
        .collect(),
      bones,
    })
  }

  /// Returns the parent of each of `names`, all in lower case.
  fn map_parents(&self, names: &[String]) -> BTreeMap<String, String> {
    self
      .bones
      .iter()
      .map(|it| (it.name.to_lowercase(), it.parent.to_lowercase()))
      .filter(|(name, _)| names.contains(name))
      .collect()
  }
}
