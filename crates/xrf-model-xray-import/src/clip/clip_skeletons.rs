use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_vfs::{XrayAsset, XrayAssetType, XrayLogicalPath, XraySearch};

use crate::clip::clip_skeleton::ClipSkeleton;

/// Skeletons of every model of a search, among which a bank finds the one its motions move.
pub(crate) struct ClipSkeletons {
  pub(crate) skeletons: Vec<ClipSkeleton>,
  /// Models that do not read, and why.
  pub(crate) unread: BTreeMap<XrayLogicalPath, String>,
}

impl ClipSkeletons {
  /// Reads the skeletons of every model of `search`, but for the models that have none.
  pub(crate) fn read(search: &XraySearch) -> Self {
    let models: Vec<XrayAsset> = search.list_assets(XrayAssetType::Ogf);
    let read: Vec<XrfResult<Option<ClipSkeleton>>> =
      models.par_iter().map(|it| ClipSkeleton::read(search, it)).collect();
    let mut found: Self = Self {
      skeletons: Vec::with_capacity(read.len()),
      unread: BTreeMap::new(),
    };

    for (model, skeleton) in models.iter().zip(read) {
      match skeleton {
        Ok(skeleton) => found.skeletons.extend(skeleton),
        Err(error) => {
          found.unread.insert(model.get_logical_path().clone(), error.to_string());
        }
      }
    }

    found
  }

  /// Finds the skeleton that a bank's motions move: of the models that play the bank, or else of all, the smallest that
  /// has all of its `bones`.
  ///
  /// # Errors
  ///
  /// Returns an error when no model has them, or when two that do not play the bank connect them in other ways.
  pub(crate) fn find(&self, bank: &XrayLogicalPath, bones: &[&str]) -> XrfResult<&ClipSkeleton> {
    let bones: Vec<String> = bones.iter().map(|it| it.to_lowercase()).collect();
    let mut fitting: Vec<&ClipSkeleton> = self.skeletons.iter().filter(|it| it.has_bones(&bones)).collect();
    let is_played: bool = fitting.iter().any(|it| it.plays(bank));

    if is_played {
      fitting.retain(|it| it.plays(bank));
    }

    fitting.sort_by_key(|it| (it.bones.len(), it.model.as_str()));

    let Some(found) = fitting.first() else {
      return Err(self.refuse_unfound());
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

  /// Creates the error of a bank whose bones no model has, with the first model that may have them and does not read.
  fn refuse_unfound(&self) -> XrfError {
    let unread: String = self
      .unread
      .first_key_value()
      .map(|(model, reason)| {
        format!(
          ". {} model(s) do not read, {model} among them: {reason}",
          self.unread.len()
        )
      })
      .unwrap_or_default();

    XrfError::not_found(format!(
      "No model that is searched has all the bones the motions move, so nothing tells how they hang together{unread}"
    ))
  }
}
